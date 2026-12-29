//! Makes a file fit for WhatsApp: the right format, a small preview, its length and its shape.
//! Pictures are handled here. Sound and video need `ffmpeg`, and files that already fit are sent without it.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::LazyLock;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageReader};
use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tokio::sync::Semaphore;

use crate::content::Content;
use crate::core::ApiError;
use crate::media::{MediaStore, kind_of};
use crate::ops::types::{Facts, Media};

/// Conversions take whole processor cores, and requests must stay fast while they run.
static PREVIEWS: Semaphore = Semaphore::const_new(2);
static WORKERS: LazyLock<Semaphore> =
    LazyLock::new(|| Semaphore::new(std::thread::available_parallelism().map_or(2, |n| (n.get() / 4).clamp(1, 4))));

/// A small file can hold a picture that takes gigabytes once it is unpacked.
const MOST_PIXELS: u64 = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Want {
    Image,
    SmallImage,
    Video,
    SmallVideo,
    Loop,
    Note,
    Voice,
    Audio,
    Document,
    Sticker,
    /// An image or a video, whichever it is.
    Either,
    /// The picture of a link preview.
    Preview,
}

/// What a conversion made. It is kept next to the original, so sending one file to many people converts it once.
#[derive(Serialize, Deserialize)]
struct Made {
    id: String,
    mime: String,
    facts: Facts,
}

fn unsupported(what: &str) -> ApiError {
    let text = format!("This file is not {what} that WhatsApp can show. Send it as a document instead.");
    ApiError::new(415, "MEDIA_UNSUPPORTED", text)
}

fn broken(what: &str) -> ApiError {
    ApiError::new(422, "MEDIA_BROKEN", format!("This {what} cannot be read. The file may be damaged or incomplete."))
}

fn needs_ffmpeg() -> ApiError {
    let text = "This file has to be converted, and ffmpeg is not installed next to the gateway. \
                Install ffmpeg, or send MP4 (H.264), OGG (Opus) or WebP.";
    ApiError::new(501, "MEDIA_NEEDS_FFMPEG", text)
}

fn internal(e: impl Into<anyhow::Error>) -> ApiError {
    e.into().into()
}

/// How ffmpeg must read each type. Naming the reader keeps it away from formats, such as playlists, that open other
/// files on this machine.
fn reader(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "image/jpeg" => "jpeg_pipe",
        "image/png" => "png_pipe",
        "image/webp" => "webp_pipe",
        "image/gif" => "gif",
        "video/mp4" | "video/quicktime" | "video/3gpp" | "audio/mp4" => "mov",
        "video/webm" => "matroska",
        "audio/ogg; codecs=opus" | "audio/ogg" => "ogg",
        "audio/mpeg" => "mp3",
        "audio/wav" => "wav",
        "audio/flac" => "flac",
        "audio/aac" => "aac",
        "audio/amr" => "amr",
        FRAMES => "rawvideo",
        _ => return None,
    })
}

/// What ffmpeg said and how it ended.
async fn output(args: Vec<String>) -> Result<std::process::Output, ApiError> {
    let child = Command::new("ffmpeg")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn();
    let child = match child {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(needs_ffmpeg()),
        other => other.map_err(internal)?,
    };
    let done = tokio::time::timeout(Duration::from_secs(180), child.wait_with_output()).await;
    done.map_err(|_| ApiError::new(422, "MEDIA_TOO_LONG", "Converting this file takes longer than three minutes."))?
        .map_err(internal)
}

async fn run(args: Vec<String>, what: &str) -> Result<Vec<u8>, ApiError> {
    let done = output(args).await?;
    if !done.status.success() {
        tracing::info!(error = %String::from_utf8_lossy(&done.stderr).trim(), "a file could not be converted");
        return Err(broken(what));
    }
    Ok(done.stdout)
}

/// Runs ffmpeg on a stored file. Without `extension` the answer is what it wrote to its output.
async fn ffmpeg(
    store: &MediaStore,
    from: &Path,
    kind: &str,
    what: &str,
    options: &str,
    extension: Option<&str>,
) -> Result<Vec<u8>, ApiError> {
    let format = reader(kind).ok_or_else(|| unsupported(what))?;
    let mut args: Vec<String> = "-nostdin -hide_banner -loglevel error -y -threads 4 -protocol_whitelist file"
        .split(' ')
        .map(String::from)
        .collect();
    if kind == FRAMES {
        args.extend("-pixel_format rgba -video_size 512x512 -framerate 15".split(' ').map(String::from));
    } else {
        args.extend(["-max_pixels".into(), MOST_PIXELS.to_string()]);
    }
    args.extend(["-f".into(), format.into(), "-i".into(), from.display().to_string()]);
    args.extend(options.split_whitespace().map(String::from));
    let Some(extension) = extension else {
        args.push("-".into());
        // Its own output is a pipe, which the list of allowed inputs does not cover.
        return run(args, what).await;
    };
    let out = Unfinished(store.part().with_extension(extension));
    args.push(out.0.display().to_string());
    run(args, what).await?;
    tokio::fs::read(&out.0).await.map_err(internal)
}

/// What ffmpeg writes. It goes in every case, also when the one who asked went away in the middle.
struct Unfinished(PathBuf);

impl Drop for Unfinished {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[derive(Default)]
struct Probe {
    seconds: Option<u32>,
    width: Option<u32>,
    height: Option<u32>,
    video: Option<String>,
    audio: Option<String>,
}

/// Asks ffmpeg itself. ffprobe would answer too, but many computers have one without the other, and so has the Docker image.
async fn probe(path: &Path, kind: &str, what: &str) -> Result<Probe, ApiError> {
    let format = reader(kind).ok_or_else(|| unsupported(what))?;
    let mut args: Vec<String> =
        "-nostdin -hide_banner -loglevel info -protocol_whitelist file -f".split(' ').map(String::from).collect();
    args.extend([format.into(), "-i".into(), path.display().to_string()]);
    // Without anything to write it always ends with an error. What it could read stands above that.
    let said = output(args).await?;
    let said = String::from_utf8_lossy(&said.stderr);
    described(&said).ok_or_else(|| {
        tracing::info!(error = %said.trim(), "a file could not be read");
        broken(what)
    })
}

/// Reads how ffmpeg describes a file. Words that the maker of the file wrote into it stand further to the right than these lines.
fn described(said: &str) -> Option<Probe> {
    let mut probe = Probe::default();
    let mut lines = said.lines().skip_while(|line| !line.starts_with("Input #0, "));
    lines.next()?;
    let mut in_video = false;
    for line in lines {
        if let Some(rest) = line.strip_prefix("  Duration: ") {
            let time = rest.split(',').next().unwrap_or_default();
            let seconds = time.split(':').try_fold(0.0, |sum, part| part.parse::<f64>().ok().map(|n| sum * 60.0 + n));
            probe.seconds = seconds.map(|s| s.round().max(1.0) as u32);
        } else if line.starts_with("  Stream #0:") {
            in_video = false;
            let codec = |rest: &str| rest.split([' ', ',']).next().map(str::to_owned);
            if let Some((_, rest)) = line.split_once(": Video: ") {
                if probe.video.is_none() {
                    in_video = true;
                    probe.video = codec(rest);
                    let size = rest.split(", ").skip(1).find_map(|part| {
                        let (width, height) = part.split(' ').next()?.split_once('x')?;
                        Some((width.parse().ok()?, height.parse().ok()?))
                    });
                    (probe.width, probe.height) = size.unzip();
                }
            } else if let Some((_, rest)) = line.split_once(": Audio: ")
                && probe.audio.is_none()
            {
                probe.audio = codec(rest);
            }
        } else if in_video && let Some(angle) = line.strip_prefix("      displaymatrix: rotation of ") {
            let angle = angle.split(' ').next().and_then(|a| a.parse::<f64>().ok()).unwrap_or_default();
            if (angle.round() as i64).rem_euclid(180) == 90 {
                std::mem::swap(&mut probe.width, &mut probe.height);
            }
        }
    }
    Some(probe)
}

/// A picture as JPEG, for places that take nothing else.
pub async fn as_jpeg(bytes: Vec<u8>) -> Result<Vec<u8>, ApiError> {
    if bytes.starts_with(&[0xff, 0xd8]) {
        return Ok(bytes);
    }
    tokio::task::spawn_blocking(move || jpeg(&picture(&bytes)?, 90)).await.map_err(anyhow::Error::from)?
}

/// The picture of a person, a group or a channel: a square JPEG, cut from the middle as the phone does it. WhatsApp refuses
/// everything else.
pub async fn as_avatar(bytes: Vec<u8>) -> Result<Vec<u8>, ApiError> {
    const SIDE: u32 = 640;
    let work = move || {
        let whole = picture(&bytes)?;
        let side = whole.width().min(whole.height());
        let square = whole.crop_imm((whole.width() - side) / 2, (whole.height() - side) / 2, side, side);
        let filter = image::imageops::FilterType::Lanczos3;
        jpeg(&if side > SIDE { square.resize_exact(SIDE, SIDE, filter) } else { square }, 90)
    };
    tokio::task::spawn_blocking(work).await.map_err(anyhow::Error::from)?
}

fn jpeg(picture: &DynamicImage, quality: u8) -> Result<Vec<u8>, ApiError> {
    let mut out = Vec::new();
    // JPEG has no transparency. Without this, see-through parts of a logo turn black.
    let flat = if picture.color().has_alpha() {
        let mut white = image::RgbaImage::from_pixel(picture.width(), picture.height(), image::Rgba([255; 4]));
        image::imageops::overlay(&mut white, &picture.to_rgba8(), 0, 0);
        DynamicImage::ImageRgba8(white).to_rgb8()
    } else {
        picture.to_rgb8()
    };
    JpegEncoder::new_with_quality(&mut out, quality).encode_image(&flat).map_err(internal)?;
    Ok(out)
}

/// Reads a picture the way up its camera held it.
fn picture(bytes: &[u8]) -> Result<DynamicImage, ApiError> {
    let bad = |_| broken("image");
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(internal)?;
    let mut decoder = reader.into_decoder().map_err(bad)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MOST_PIXELS {
        let text = format!("This image is {width} by {height} pixels. The most is 100 megapixels.");
        return Err(ApiError::new(413, "MEDIA_TOO_LARGE", text));
    }
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).map_err(bad)?;
    picture.apply_orientation(orientation);
    Ok(picture)
}

fn small(picture: &DynamicImage, side: u32) -> Result<String, ApiError> {
    let small =
        if picture.width().max(picture.height()) > side { picture.thumbnail(side, side) } else { picture.clone() };
    Ok(STANDARD.encode(jpeg(&small, 70)?))
}

/// Animated pictures in WebP have a flag for it in their extended header.
fn moves(kind: &str, bytes: &[u8]) -> bool {
    match kind {
        "image/webp" => bytes.get(12..16) == Some(b"VP8X") && bytes.get(20).is_some_and(|flags| flags & 2 != 0),
        "image/gif" | "video/mp4" | "video/webm" | "video/quicktime" | "video/3gpp" => true,
        _ => false,
    }
}

/// WhatsApp drops animated stickers that are larger.
const LARGEST_STICKER: usize = 500_000;
/// Pictures one after another, 512 by 512 with four bytes for each dot, 15 in a second.
const FRAMES: &str = "frames";

/// Writes the pictures of an animated WebP to a file, as many of each as it stands on the screen.
fn unrolled(bytes: Vec<u8>, to: &Path) -> Result<(), ApiError> {
    use image::AnimationDecoder;
    use std::io::Write;
    let bad = |_| broken("sticker");
    let decoder = image::codecs::webp::WebPDecoder::new(Cursor::new(bytes)).map_err(bad)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MOST_PIXELS / 10 {
        return Err(ApiError::new(413, "MEDIA_TOO_LARGE", "The sticker has more than 10 megapixels. Make it smaller."));
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(to).map_err(internal)?);
    let (mut shown, mut written) = (0.0, 0);
    for frame in decoder.into_frames() {
        let frame = frame.map_err(bad)?;
        let (over, under) = frame.delay().numer_denom_ms();
        // Browsers show a picture without a time for a tenth of a second.
        let stands = f64::from(over) / f64::from(under.max(1));
        shown += if stands < 11.0 { 100.0 } else { stands };
        let until = ((shown * 15.0 / 1000.0).round() as usize).clamp(1, 8 * 15);
        if until <= written {
            continue;
        }
        let small = DynamicImage::ImageRgba8(frame.into_buffer());
        let small = small.resize(512, 512, image::imageops::FilterType::CatmullRom).into_rgba8();
        let mut whole = image::RgbaImage::new(512, 512);
        let (left, top) = ((512 - small.width()) / 2, (512 - small.height()) / 2);
        image::imageops::replace(&mut whole, &small, left.into(), top.into());
        for _ in written..until {
            out.write_all(&whole).map_err(internal)?;
        }
        written = until;
        if written == 8 * 15 {
            break;
        }
    }
    if written == 0 {
        return Err(broken("sticker"));
    }
    out.flush().map_err(internal)
}

/// 64 steps of loudness from 0 to 100, which the phone draws under a voice note.
fn waveform(samples: &[i16]) -> Vec<u8> {
    let step = samples.len().div_ceil(64).max(1);
    let mut loud: Vec<f64> = samples
        .chunks(step)
        .map(|part| (part.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / part.len() as f64).sqrt())
        .collect();
    loud.resize(64, 0.0);
    let most = loud.iter().copied().fold(1.0, f64::max);
    loud.iter().map(|l| (l / most * 100.0) as u8).collect()
}

struct Job<'a> {
    store: &'a MediaStore,
    path: &'a Path,
    kind: &'a str,
    id: String,
    size: u64,
}

impl Job<'_> {
    async fn keep(&self, bytes: Vec<u8>, mime: &str, facts: Facts) -> Result<Made, ApiError> {
        let size = bytes.len() as u64;
        Ok(Made { id: self.store.put(&bytes).await?, mime: mime.into(), facts: Facts { size, ..facts } })
    }

    fn same(&self, mime: &str, facts: Facts) -> Made {
        Made { id: self.id.clone(), mime: mime.into(), facts: Facts { size: self.size, ..facts } }
    }

    async fn image(&self, side: Option<u32>, preview: u32) -> Result<Made, ApiError> {
        if !matches!(self.kind, "image/jpeg" | "image/png" | "image/webp" | "image/gif") {
            return Err(unsupported("an image"));
        }
        let bytes = tokio::fs::read(self.path).await.map_err(internal)?;
        let fits = matches!(self.kind, "image/jpeg" | "image/png") && side.is_none();
        let work = tokio::task::spawn_blocking(move || {
            let mut picture = picture(&bytes)?;
            if let Some(side) = side
                && picture.width().max(picture.height()) > side
            {
                picture = picture.resize(side, side, image::imageops::FilterType::CatmullRom);
            }
            let facts = Facts {
                width: Some(picture.width()),
                height: Some(picture.height()),
                thumbnail: Some(small(&picture, preview)?),
                ..Facts::default()
            };
            Ok::<_, ApiError>((if fits { None } else { Some(jpeg(&picture, 82)?) }, facts))
        });
        match work.await.map_err(internal)?? {
            (None, facts) => Ok(self.same(self.kind, facts)),
            (Some(bytes), facts) => self.keep(bytes, "image/jpeg", facts).await,
        }
    }

    async fn frame(&self, path: &Path, kind: &str) -> Result<String, ApiError> {
        let options = "-frames:v 1 -vf scale=100:100:force_original_aspect_ratio=decrease -c:v mjpeg -f mjpeg";
        let frame = ffmpeg(self.store, path, kind, "video", options, Some("jpg")).await?;
        Ok(STANDARD.encode(frame))
    }

    async fn video(&self, want: Want) -> Result<Made, ApiError> {
        let video = self.kind.starts_with("video/") || (self.kind == "image/gif" && want != Want::Video);
        if !video {
            return Err(unsupported("a video"));
        }
        let probe = match probe(self.path, self.kind, "video").await {
            // Without ffmpeg an MP4 still goes out, only without a preview.
            Err(e) if e.code == "MEDIA_NEEDS_FFMPEG" && self.kind == "video/mp4" => {
                return Ok(self.same(self.kind, Facts::default()));
            }
            other => other?,
        };
        if probe.video.is_none() {
            return Err(unsupported("a video"));
        }
        let plain = self.kind == "video/mp4"
            && probe.video.as_deref() == Some("h264")
            && probe.audio.as_deref().is_none_or(|a| a == "aac");
        let mut facts = Facts { seconds: probe.seconds, ..Facts::default() };
        if plain && matches!(want, Want::Video | Want::Loop) {
            (facts.width, facts.height) = (probe.width, probe.height);
            facts.thumbnail = Some(self.frame(self.path, self.kind).await?);
            return Ok(self.same("video/mp4", facts));
        }
        // H.264 needs even sides.
        let shape = match want {
            Want::Note => "crop='min(iw,ih)':'min(iw,ih)',scale=640:640",
            Want::SmallVideo => {
                "scale='min(1280,iw)':'min(1280,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2"
            }
            _ => "scale=trunc(iw/2)*2:trunc(ih/2)*2",
        };
        let sound = if want == Want::Loop { "-an" } else { "-c:a aac -b:a 128k" };
        let quality = if want == Want::SmallVideo { 28 } else { 24 };
        let options = format!(
            "-vf {shape} -c:v libx264 -preset veryfast -crf {quality} -pix_fmt yuv420p {sound} -movflags +faststart -f mp4"
        );
        let bytes = ffmpeg(self.store, self.path, self.kind, "video", &options, Some("mp4")).await?;
        let mut made = self.keep(bytes, "video/mp4", facts).await?;
        let path = self.store.path(&made.id).unwrap_or_default();
        let after = self::probe(&path, "video/mp4", "video").await?;
        (made.facts.width, made.facts.height) = (after.width, after.height);
        made.facts.thumbnail = Some(self.frame(&path, "video/mp4").await?);
        Ok(made)
    }

    async fn voice(&self) -> Result<Made, ApiError> {
        if !self.kind.starts_with("audio/") && !self.kind.starts_with("video/") {
            return Err(unsupported("a sound"));
        }
        let mut made = if self.kind == "audio/ogg; codecs=opus" && plain_voice(self.path).await? {
            self.same(self.kind, Facts::default())
        } else {
            let options = "-vn -c:a libopus -b:a 32k -ar 48000 -ac 1 -application voip -map_metadata -1 -f ogg";
            match ffmpeg(self.store, self.path, self.kind, "sound", options, Some("ogg")).await {
                Err(e) if e.code == "MEDIA_NEEDS_FFMPEG" && self.kind == "audio/ogg; codecs=opus" => {
                    self.same(self.kind, Facts::default())
                }
                made => self.keep(made?, "audio/ogg; codecs=opus", Facts::default()).await?,
            }
        };
        let path = self.store.path(&made.id).unwrap_or_default();
        let options = "-ac 1 -ar 8000 -c:a pcm_s16le -f s16le";
        match ffmpeg(self.store, &path, "audio/ogg; codecs=opus", "sound", options, None).await {
            Err(e) if e.code == "MEDIA_NEEDS_FFMPEG" => {}
            Err(e) => return Err(e),
            Ok(sound) => {
                let samples: Vec<i16> = sound.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
                made.facts.seconds = Some((samples.len() as u32).div_ceil(8000).max(1));
                made.facts.waveform = Some(STANDARD.encode(waveform(&samples)));
            }
        }
        Ok(made)
    }

    async fn audio(&self) -> Result<Made, ApiError> {
        if !self.kind.starts_with("audio/") && !self.kind.starts_with("video/") {
            return Err(unsupported("a sound"));
        }
        if matches!(self.kind, "audio/mpeg" | "audio/mp4" | "audio/aac" | "audio/amr" | "audio/ogg; codecs=opus") {
            let seconds = match probe(self.path, self.kind, "sound").await {
                Err(e) if e.code == "MEDIA_NEEDS_FFMPEG" => None,
                other => other?.seconds,
            };
            return Ok(self.same(self.kind, Facts { seconds, ..Facts::default() }));
        }
        let options = "-vn -c:a aac -b:a 128k -movflags +faststart -f ipod";
        let bytes = ffmpeg(self.store, self.path, self.kind, "sound", options, Some("m4a")).await?;
        let mut made = self.keep(bytes, "audio/mp4", Facts::default()).await?;
        let path = self.store.path(&made.id).unwrap_or_default();
        made.facts.seconds = probe(&path, "audio/mp4", "sound").await?.seconds;
        Ok(made)
    }

    async fn sticker(&self) -> Result<Made, ApiError> {
        if !self.kind.starts_with("image/") && !self.kind.starts_with("video/") {
            return Err(unsupported("an image"));
        }
        let facts = |animated| Facts { width: Some(512), height: Some(512), animated, ..Facts::default() };
        let bytes = tokio::fs::read(self.path).await.map_err(internal)?;
        let animated = moves(self.kind, &bytes);
        if self.kind == "image/webp" {
            let square = ImageReader::with_format(Cursor::new(&bytes), image::ImageFormat::WebP).into_dimensions();
            if square.is_ok_and(|side| side == (512, 512)) && !(animated && bytes.len() > LARGEST_STICKER) {
                return Ok(self.same("image/webp", facts(animated)));
            }
        }
        let fit = "scale=512:512:force_original_aspect_ratio=decrease,format=rgba,pad=512:512:-1:-1:color=#00000000";
        if !animated {
            let options = format!("-frames:v 1 -vf {fit} -c:v libwebp -quality 80 -f webp");
            let made = ffmpeg(self.store, self.path, self.kind, "image", &options, Some("webp")).await?;
            return self.keep(made, "image/webp", facts(false)).await;
        }
        // ffmpeg cannot read a WebP that moves, so its pictures are taken out here.
        let frames = Unfinished(self.store.part().with_extension("rgba"));
        let from = if self.kind == "image/webp" {
            let to = frames.0.clone();
            let work = tokio::task::spawn_blocking(move || unrolled(bytes, &to));
            work.await.map_err(internal)??;
            (frames.0.as_path(), FRAMES)
        } else {
            (self.path, self.kind)
        };
        let mut made = Vec::new();
        for (fps, quality) in [(15, 60), (12, 35), (8, 15)] {
            let options = format!("-t 8 -an -vf fps={fps},{fit} -c:v libwebp_anim -loop 0 -quality {quality} -f webp");
            made = ffmpeg(self.store, from.0, from.1, "video", &options, Some("webp")).await?;
            if made.len() <= LARGEST_STICKER {
                return self.keep(made, "image/webp", facts(true)).await;
            }
        }
        let size = made.len() / 1000;
        let text =
            format!("The sticker is {size} KB after compressing. WhatsApp allows 500 KB, so use a shorter clip.");
        Err(ApiError::new(413, "MEDIA_TOO_LARGE", text))
    }

    async fn make(&self, want: Want) -> Result<Made, ApiError> {
        match want {
            Want::Image => self.image(None, 100).await,
            Want::SmallImage => self.image(Some(1600), 100).await,
            Want::Preview => self.image(Some(1200), 300).await,
            Want::Either if self.kind.starts_with("image/") => self.image(None, 100).await,
            Want::Either => self.video(Want::Video).await,
            Want::Video | Want::SmallVideo | Want::Loop | Want::Note => self.video(want).await,
            Want::Voice => self.voice().await,
            Want::Audio => self.audio().await,
            Want::Sticker => self.sticker().await,
            Want::Document => Ok(self.same(self.kind, Facts::default())),
        }
    }
}

/// Any sound or video as the samples of a call: 16 kHz, mono.
pub async fn sound(store: &MediaStore, media: &Media, longest: usize) -> Result<Vec<i16>, ApiError> {
    let path = media.file.as_deref().ok_or_else(|| unsupported("a sound"))?;
    let kind = media.mime.as_deref().unwrap_or_default();
    if !kind.starts_with("audio/") && !kind.starts_with("video/") {
        return Err(unsupported("a sound"));
    }
    let options = format!("-vn -t {} -ac 1 -ar 16000 -c:a pcm_s16le -f s16le", longest + 1);
    let sound = ffmpeg(store, path, kind, "sound", &options, None).await?;
    if sound.len() > longest * 32_000 {
        let why = format!("A call can play at most {} minutes at once.", longest / 60);
        return Err(ApiError::new(422, "MEDIA_TOO_LONG", why));
    }
    Ok(sound.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect())
}

/// Drawn once for each file, also when it goes to many people.
async fn first_page(path: &Path, size: u64) -> Option<crate::pdf::Page> {
    let note = path.with_extension("page");
    if let Ok(text) = tokio::fs::read(&note).await {
        return serde_json::from_slice(&text).ok()?;
    }
    let _turn = PREVIEWS.acquire().await.ok()?;
    let page = crate::pdf::first_page(path, size).await;
    // Also when there is none, so nobody tries again with each message.
    let _ = tokio::fs::write(&note, serde_json::to_vec(&page).ok()?).await;
    page
}

async fn ready(store: &MediaStore, media: &mut Media, want: Want) -> Result<(), ApiError> {
    let asked = media.mime.clone();
    store.fill(media).await?;
    let (id, path) = (media.id.clone().unwrap_or_default(), media.file.clone().unwrap_or_default());
    let size = tokio::fs::metadata(&path).await.map_err(internal)?.len();
    if want == Want::Document {
        // The person who sends a document knows its type better than its first bytes do.
        let found = media.mime.take();
        let page = if found.as_deref() == Some("application/pdf") { first_page(&path, size).await } else { None };
        media.facts = Some(match page {
            Some(p) => {
                let (width, height) = (Some(p.width), Some(p.height));
                Facts { size, width, height, pages: Some(p.pages), thumbnail: Some(p.picture), ..Facts::default() }
            }
            None => Facts { size, ..Facts::default() },
        });
        media.mime = asked.or(found);
        if media.name.as_ref().is_none_or(|n| n.trim().is_empty()) {
            media.name = Some(format!("file.{}", crate::media::extension(media.mime.as_deref().unwrap_or_default())));
        }
        return Ok(());
    }
    let note = path.with_extension(format!("{want:?}").to_lowercase());
    let earlier = tokio::fs::read(&note).await.ok().and_then(|text| serde_json::from_slice::<Made>(&text).ok());
    let made = match earlier.filter(|made| store.path(&made.id).is_some_and(|p| p.is_file())) {
        Some(made) => made,
        None => {
            // The picture of a link takes a moment, so it never waits for the videos of others.
            let workers = if want == Want::Preview { &PREVIEWS } else { &WORKERS };
            let _turn = workers.acquire().await.map_err(internal)?;
            let kind = crate::media::kind(&path).await?.ok_or_else(|| unsupported("a kind of file"))?;
            let made = Job { store, path: &path, kind, id, size }.make(want).await?;
            tokio::fs::write(&note, serde_json::to_vec(&made).map_err(internal)?).await.map_err(internal)?;
            made
        }
    };
    media.file = store.path(&made.id);
    (media.id, media.mime, media.facts) = (Some(made.id), Some(made.mime), Some(made.facts));
    Ok(())
}

/// Fetches, converts and measures every file of a message.
pub async fn prepare(store: &MediaStore, content: &mut Content) -> Result<(), ApiError> {
    let want = match content {
        Content::Image { compress, .. } => {
            if *compress {
                Want::SmallImage
            } else {
                Want::Image
            }
        }
        Content::Video { compress, .. } => {
            if *compress {
                Want::SmallVideo
            } else {
                Want::Video
            }
        }
        Content::Gif { .. } => Want::Loop,
        Content::VideoNote { .. } => Want::Note,
        Content::Voice { .. } => Want::Voice,
        Content::Audio { .. } => Want::Audio,
        Content::Document { .. } | Content::Invoice { .. } => Want::Document,
        Content::Sticker { .. } => Want::Sticker,
        Content::Link { .. } => Want::Preview,
        Content::Location { picture, .. } | Content::LiveLocation { picture, .. } => {
            // One that arrived has its small picture only, and is passed on with it.
            if let Some(p) = picture
                && [&p.id, &p.url, &p.base64].iter().all(|v| v.is_none())
            {
                p.base64 = p.facts.take().and_then(|f| f.thumbnail);
            }
            Want::Preview
        }
        Content::Product { .. } => Want::Image,
        _ => Want::Either,
    };
    for file in content.files() {
        ready(store, file, want).await?;
    }
    Ok(())
}

/// What a file is made fit for.
#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    Image,
    Video,
    /// A video without sound that plays again and again.
    Gif,
    /// A round video.
    VideoNote,
    /// A voice message, with its waveform.
    Voice,
    Audio,
    Sticker,
}

/// Fetches one file and makes it fit, without a message.
pub async fn fit(store: &MediaStore, media: &mut Media, to: Fit) -> Result<(), ApiError> {
    let want = match to {
        Fit::Image => Want::Image,
        Fit::Video => Want::Video,
        Fit::Gif => Want::Loop,
        Fit::VideoNote => Want::Note,
        Fit::Voice => Want::Voice,
        Fit::Audio => Want::Audio,
        Fit::Sticker => Want::Sticker,
    };
    ready(store, media, want).await
}

/// Whether sound and video can be converted here. Looked up once.
pub async fn can_convert() -> bool {
    static FOUND: tokio::sync::OnceCell<bool> = tokio::sync::OnceCell::const_new();
    *FOUND.get_or_init(async || run(vec!["-version".into()], "file").await.is_ok()).await
}

/// One side of a call.
#[derive(Debug, Clone, Copy)]
pub enum Side {
    Left,
    Right,
}

/// Any sound as OGG with one channel.
pub async fn spoken(store: &MediaStore, path: &Path, kind: &str) -> Result<Vec<u8>, ApiError> {
    ffmpeg(store, path, kind, "sound", "-vn -ac 1 -c:a libopus -b:a 24k -f ogg", Some("ogg")).await
}

/// One side of a recording as OGG, small enough for a server that writes it down: an hour takes 11 MB.
pub async fn side(store: &MediaStore, path: &Path, side: Side) -> Result<Vec<u8>, ApiError> {
    let from = match side {
        Side::Left => "c0",
        Side::Right => "c1",
    };
    let options = format!("-vn -af pan=mono|c0={from} -c:a libopus -b:a 24k -f ogg");
    ffmpeg(store, path, "audio/wav", "sound", &options, Some("ogg")).await
}

/// The picture has until `end` to arrive. Making it small is our own work and has its own time.
pub async fn preview_picture(store: &MediaStore, url: String, end: tokio::time::Instant) -> Result<Media, ApiError> {
    let late = |_| ApiError::new(422, "MEDIA_UNREACHABLE", "The picture did not come in time.");
    let mut media = Media { url: Some(url), ..Media::default() };
    tokio::time::timeout_at(end, store.fill(&mut media)).await.map_err(late)??;
    ready(store, &mut media, Want::Preview).await?;
    Ok(media)
}

/// Whether it is Opus the way a phone records it: one channel, and no picture between the sound.
async fn plain_voice(path: &Path) -> Result<bool, ApiError> {
    let mut head = Vec::new();
    let file = tokio::fs::File::open(path).await.map_err(anyhow::Error::from)?;
    let mut file = tokio::io::AsyncReadExt::take(file, 8192);
    tokio::io::AsyncReadExt::read_to_end(&mut file, &mut head).await.map_err(anyhow::Error::from)?;
    let place = |mark: &[u8]| head.windows(mark.len()).position(|w| w.eq_ignore_ascii_case(mark));
    // After the mark come the version and the number of channels.
    let channels = place(b"OpusHead").and_then(|at| head.get(at + 9));
    Ok(channels == Some(&1) && place(b"METADATA_BLOCK_PICTURE").is_none())
}

/// The type of a stored file from its content.
pub fn kind_in(head: &[u8]) -> Option<&'static str> {
    match kind_of(head) {
        // OGG is only a container. WhatsApp plays Opus inside it and nothing else.
        Some("audio/ogg; codecs=opus") if !head.windows(8).any(|w| w == b"OpusHead") => Some("audio/ogg"),
        kind => kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As ffmpeg 5 and ffmpeg 8 write it, with a title that tries to look like a stream.
    #[test]
    fn ffmpeg_alone_says_what_a_file_is() {
        let film = "[mov] a remark\nInput #0, mov,mp4,m4a,3gp,3g2,mj2, from 'r.mov':\n  Metadata:\n    title           : a\n\
                    \u{20}                   :   Stream #0:0: Video: h264, 9x9\n\
                    \u{20} Duration: 01:02:03.60, start: 0.000000, bitrate: 121 kb/s\n\
                    \u{20} Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p(tv, bt709, progressive), 1920x1080 [SAR 1:1 DAR 16:9], 41 kb/s\n\
                    \u{20}   Side data:\n      displaymatrix: rotation of -90.00 degrees\n\
                    \u{20} Stream #0:1[0x2](und): Audio: aac (LC) (mp4a / 0x6134706D), 44100 Hz, mono, fltp, 69 kb/s (default)\n\
                    At least one output file must be specified\n";
        let probe = described(film).unwrap();
        assert_eq!((probe.seconds, probe.width, probe.height), (Some(3724), Some(1080), Some(1920)));
        assert_eq!((probe.video.as_deref(), probe.audio.as_deref()), (Some("h264"), Some("aac")));

        let gif = "Input #0, gif, from 'g.gif':\n  Duration: N/A, bitrate: N/A\n  Stream #0:0: Video: gif, bgra, 320x240, 15 fps\n";
        let probe = described(gif).unwrap();
        assert_eq!(
            (probe.seconds, probe.width, probe.video.as_deref(), probe.audio),
            (None, Some(320), Some("gif"), None)
        );
        assert!(described("r.mov: Invalid data found when processing input\n").is_none());
    }

    /// The one who sent the file went away in the middle of the work.
    #[tokio::test]
    async fn nothing_is_left_of_a_conversion_that_was_broken_off() {
        let dir = tempfile::tempdir().unwrap();
        let store = MediaStore::open(dir.path().join("media"), Vec::new(), None).unwrap();
        let from = dir.path().join("long.wav");
        // An hour and a half of silence, which takes no room on the disk.
        let size = 1_000_000_000u32;
        let mut head = b"RIFF".to_vec();
        head.extend((size + 36).to_le_bytes());
        head.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        head.extend(48_000u32.to_le_bytes());
        head.extend(192_000u32.to_le_bytes());
        head.extend(b"\x04\0\x10\0data");
        head.extend(size.to_le_bytes());
        std::fs::write(&from, head).unwrap();
        std::fs::File::options().append(true).open(&from).unwrap().set_len(u64::from(size) + 44).unwrap();

        let ours = || {
            let all = std::process::Command::new("pgrep").arg("-f").arg(dir.path()).output().unwrap();
            !all.stdout.is_empty()
        };
        let made = || walk(dir.path()).into_iter().filter(|p| p.extension().is_some_and(|e| e == "ogg")).count();
        {
            let work = ffmpeg(&store, &from, "audio/wav", "sound", "-c:a libopus", Some("ogg"));
            let mut work = std::pin::pin!(work);
            while made() == 0 {
                let soon = tokio::time::timeout(Duration::from_millis(20), work.as_mut()).await;
                assert!(soon.is_err(), "it ended before it could be broken off");
            }
            assert!(ours());
        }
        assert_eq!(made(), 0);
        for _ in 0..100 {
            if !ours() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("ffmpeg still runs");
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() { found.extend(walk(&path)) } else { found.push(path) }
        }
        found
    }
}
