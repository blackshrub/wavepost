//! Brings the file of a received message: from WhatsApp's servers, and from the phone when those no longer have it.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use whatsapp_rust::download::{
    ClientDownloadError, DownloadCause, DownloadLimits, DownloadParams, Downloadable, MediaType,
};
use whatsapp_rust::prelude::*;
use whatsapp_rust::wacore::media_retry::MediaRetryResult;
use whatsapp_rust::wacore::proto_helpers::MessageExt;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::waproto::whatsapp::message as part;

use super::actions::Target;
use crate::core::ApiError;
use crate::ops::types::Key;

/// Why a file did not come.
enum Missed {
    /// WhatsApp's servers have it no longer, or only a damaged copy. Its writer's phone or ours may still have it.
    AskThePhone(String),
    /// It came, and does not open with the kind that the message names.
    Closed,
    /// Something that passes, such as a line that broke.
    Later(String),
}

/// The library has two errors with the same names, one for each of its two ways to fetch a file.
macro_rules! missed {
    ($Kind:ident, $error:expr) => {{
        let error = $error;
        let damaged = matches!(&error, $Kind::HostsUnreachable(why) if matches!(why.as_ref(), DownloadCause::Decryption(_)));
        match error {
            $Kind::ReferenceRejected(_) | $Kind::NoHostsAfterRefresh(_) => {
                Missed::AskThePhone("WhatsApp's servers no longer have it".into())
            }
            $Kind::Preparation(_) => Missed::AskThePhone("the message does not say where it is".into()),
            _ if damaged => Missed::Closed,
            other => Missed::Later(other.to_string()),
        }
    }};
}

/// Where files come from. The tests have servers and a phone of their own.
#[async_trait]
trait Source: Sync {
    async fn bring(&self, file: &dyn Downloadable, to: &Path) -> Result<(), Missed>;
    /// Asks the phone to send the file up again.
    async fn ask(&self, message: &Target, key: &[u8; 32]) -> Result<MediaRetryResult, ApiError>;
}

#[async_trait]
impl Source for Client {
    async fn bring(&self, file: &dyn Downloadable, to: &Path) -> Result<(), Missed> {
        let to = std::fs::File::create(to).map_err(|e| Missed::Later(e.to_string()))?;
        let done = self.download_to_writer(file, to, DownloadLimits::default()).await;
        done.map(drop).map_err(|e| missed!(ClientDownloadError, e))
    }

    async fn ask(&self, message: &Target, key: &[u8; 32]) -> Result<MediaRetryResult, ApiError> {
        use whatsapp_rust::features::MediaReuploadRequest;
        let request = MediaReuploadRequest { target: message.get()?, media_key: key };
        self.media_reupload().request(&request).await.map_err(|e| {
            let text =
                "WhatsApp's servers no longer have this file, and the phone did not send it again. Open WhatsApp";
            ApiError::new(502, "MEDIA_UNREACHABLE", format!("{text} on the phone and try once more. ({e})"))
        })
    }
}

/// The file inside a message, whichever kind it is.
fn file_of(m: &wa::Message) -> Option<&dyn Downloadable> {
    use part::{buttons_message::Header, interactive_message::header::Media as Inside};
    use part::{template_message::Format, template_message::hydrated_four_row_template::Title};
    fn inside(m: &part::InteractiveMessage) -> Option<&dyn Downloadable> {
        Some(match m.header.as_option()?.media.as_ref()? {
            Inside::ImageMessage(x) => x.as_ref(),
            Inside::VideoMessage(x) => x.as_ref(),
            Inside::DocumentMessage(x) => x.as_ref(),
            _ => return None,
        })
    }
    macro_rules! first {
        ($($field:ident),*) => { $(if let Some(x) = m.$field.as_option() { return Some(x); })* };
    }
    first!(image_message, video_message, ptv_message, audio_message, document_message, sticker_message);
    if let Some(p) = m.product_message.as_option() {
        return Some(p.product.as_option()?.product_image.as_option()?);
    }
    if let Some(b) = m.buttons_message.as_option() {
        return Some(match b.header.as_ref()? {
            Header::ImageMessage(x) => x.as_ref(),
            Header::VideoMessage(x) => x.as_ref(),
            Header::DocumentMessage(x) => x.as_ref(),
            _ => return None,
        });
    }
    let sent = m.highly_structured_message.as_option().and_then(|h| h.hydrated_hsm.as_option());
    if let Some(t) = m.template_message.as_option().or(sent) {
        let four = match &t.format {
            Some(Format::InteractiveMessageTemplate(i)) => return inside(i),
            Some(Format::HydratedFourRowTemplate(four)) => Some(&**four),
            _ => None,
        };
        return Some(match t.hydrated_template.as_option().or(four)?.title.as_ref()? {
            Title::ImageMessage(x) => x.as_ref(),
            Title::VideoMessage(x) => x.as_ref(),
            Title::DocumentMessage(x) => x.as_ref(),
            _ => return None,
        });
    }
    inside(m.interactive_message.as_option()?)
}

/// Fetches the file of a stored message and decrypts it into `to`. `of` names the message, for the phone.
pub(super) async fn download(client: &Client, raw: &[u8], of: Option<Key>, to: PathBuf) -> Result<(), ApiError> {
    fetch(client, raw, of, &to).await
}

async fn fetch(source: &dyn Source, raw: &[u8], of: Option<Key>, to: &Path) -> Result<(), ApiError> {
    let whole = wa::Message::decode_from_slice(raw).map_err(|e| ApiError::from(anyhow::anyhow!("{e}")))?;
    let none = || ApiError::new(404, "NO_FILE", "This message has no file.");
    let file = file_of(whole.get_base_message()).ok_or_else(none)?;
    let later = |why: String| {
        let text = format!("The file could not be fetched from WhatsApp now. Try again in a moment. ({why})");
        ApiError::new(502, "MEDIA_UNREACHABLE", text)
    };
    let why = match source.bring(file, to).await {
        Ok(()) => return Ok(()),
        Err(Missed::Later(why)) => return Err(later(why)),
        Err(Missed::AskThePhone(why)) => why,
        Err(Missed::Closed) if as_another_kind(source, file, to).await => return Ok(()),
        Err(Missed::Closed) => "it came damaged from WhatsApp's servers".into(),
    };
    let gone = |phone: &str| ApiError::new(410, "MEDIA_GONE", format!("This file is lost: {why}, and {phone}."));
    let key: Option<&[u8; 32]> = file.media_key().and_then(|k| k.try_into().ok());
    let (Some(key), Some(of)) = (key, of) else { return Err(gone("nobody can be asked for it again")) };
    match source.ask(&Target::of(of)?, key).await? {
        MediaRetryResult::Success { direct_path, .. } => {
            let (hash, size) = (file.file_sha256().unwrap_or_default(), file.file_length().unwrap_or_default());
            let again = DownloadParams::reupload(direct_path, key, hash, size, file.app_info());
            let again = again.map_err(|e| gone(&e.to_string()))?;
            source.bring(&again, to).await.map_err(|e| match e {
                Missed::Later(why) => later(why),
                _ => gone("the copy that the phone sent cannot be opened"),
            })
        }
        MediaRetryResult::NotFound => Err(gone("the phone does not have it either")),
        _ => Err(gone("the phone could not send it again")),
    }
}

/// Some programs lock a picture as a picture and send it on as a document. The kind is part of the lock, so the others are
/// tried as well.
async fn as_another_kind(source: &dyn Source, file: &dyn Downloadable, to: &Path) -> bool {
    let (Some(path), Some(key), Some(hash), Some(size)) =
        (file.direct_path(), file.media_key(), file.file_sha256(), file.file_length())
    else {
        return false;
    };
    let Ok(key) = <&[u8; 32]>::try_from(key) else { return false };
    for kind in [MediaType::Image, MediaType::Document, MediaType::Video, MediaType::Audio] {
        if kind == file.app_info() {
            continue;
        }
        let Ok(other) = DownloadParams::reupload(path.to_owned(), key, hash, size, kind) else { return false };
        match source.bring(&other, to).await {
            Ok(()) => return true,
            Err(Missed::Closed) => {}
            Err(_) => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use parking_lot::Mutex;
    use whatsapp_rust::TokioRuntime;
    use whatsapp_rust::download::{MediaDownloadError, MediaDownloader};
    use whatsapp_rust::http::{HttpClient, HttpError, HttpRequest, HttpResponse};
    use whatsapp_rust::wacore::upload::{encrypt_media, encrypt_media_with_key};

    use super::*;

    /// The servers of WhatsApp: paths and what they hold. Anything else is gone.
    #[derive(Default)]
    struct Servers {
        files: Mutex<HashMap<String, Vec<u8>>>,
        down: bool,
    }

    #[async_trait]
    impl HttpClient for Servers {
        async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
            if self.down {
                return Ok(HttpResponse::new(503, Vec::new()));
            }
            let files = self.files.lock();
            let found = files.iter().find(|(path, _)| request.url.contains(path.as_str()));
            Ok(found.map_or_else(|| HttpResponse::new(410, Vec::new()), |(_, b)| HttpResponse::new(200, b.clone())))
        }
    }

    /// Servers, and a phone that sends a file up again under the path it is told.
    struct World {
        servers: Arc<Servers>,
        phone: MediaRetryResult,
        asked: Mutex<Vec<Key>>,
    }

    #[async_trait]
    impl Source for World {
        async fn bring(&self, file: &dyn Downloadable, to: &Path) -> Result<(), Missed> {
            let from = MediaDownloader::with_default_hosts(self.servers.clone(), Arc::new(TokioRuntime));
            let to = std::fs::File::create(to).unwrap();
            let done = from.download_to_writer(file, to, DownloadLimits::default()).await;
            done.map(drop).map_err(|e| missed!(MediaDownloadError, e))
        }

        async fn ask(&self, message: &Target, _: &[u8; 32]) -> Result<MediaRetryResult, ApiError> {
            let asked = message.get()?;
            let sender = asked.sender().map(ToString::to_string);
            let (chat, id) = (asked.chat().to_string(), asked.id().as_str().to_owned());
            self.asked.lock().push(Key { chat, id, sender, from_me: asked.from_me() });
            Ok(self.phone.clone())
        }
    }

    fn world(phone: MediaRetryResult) -> World {
        World { servers: Arc::default(), phone, asked: Mutex::default() }
    }

    /// One kind of message with the file that `up` describes.
    macro_rules! with_file {
        ($field:ident, $Kind:ident, $up:expr) => {{
            let (up, mut file) = ($up, part::$Kind::default());
            file.direct_path = Some(up.0.into());
            file.media_key = Some(up.1.media_key.to_vec().into());
            file.file_sha256 = Some(up.1.file_sha256.to_vec().into());
            file.file_enc_sha256 = Some(up.1.file_enc_sha256.to_vec().into());
            file.file_length = Some(up.2 as u64);
            let mut whole = wa::Message::default();
            whole.$field = Some(file).into();
            whole.encode_to_vec()
        }};
    }

    fn of_a_group() -> Option<Key> {
        let sender = Some("6281234567890@s.whatsapp.net".into());
        Some(Key { chat: "120363000000000009@g.us".into(), id: "M1".into(), sender, from_me: false })
    }

    #[tokio::test]
    async fn every_kind_of_received_file_is_fetched_and_opened() {
        let (dir, world) = (tempfile::tempdir().unwrap(), world(MediaRetryResult::NotFound));
        let to = dir.path().join("file");
        let bytes: Vec<u8> = (0..300_000u32).map(|n| (n % 251) as u8).collect();
        let mut raws = Vec::new();
        macro_rules! kinds {
            ($($field:ident $Kind:ident $Type:ident),*) => {$(
                let up = encrypt_media(&bytes, MediaType::$Type).unwrap();
                let path = concat!("/v/t62.7118-24/", stringify!($field), "?ccb=11-4&oh=01&oe=6900&_nc_sid=5e03e0");
                world.servers.files.lock().insert(stringify!($field).into(), up.data_to_upload.clone());
                raws.push(with_file!($field, $Kind, (path, &up, bytes.len())));
            )*};
        }
        kinds!(
            image_message ImageMessage Image, video_message VideoMessage Video, ptv_message VideoMessage Video,
            audio_message AudioMessage Audio, document_message DocumentMessage Document,
            sticker_message StickerMessage Sticker
        );
        for raw in &raws {
            fetch(&world, raw, None, &to).await.unwrap_or_else(|e| panic!("{}", e.message));
            assert!(std::fs::read(&to).unwrap() == bytes);
        }
        assert!(world.asked.lock().is_empty());
        let mut words = wa::Message::default();
        words.conversation = Some("Hi".into());
        assert_eq!(fetch(&world, &words.encode_to_vec(), None, &to).await.unwrap_err().code, "NO_FILE");
    }

    /// The server of WhatsApp on this machine. Everything else is the client of the real gateway.
    struct Near(whatsapp_rust::http::UreqHttpClient, String);

    impl Near {
        fn turned(&self, mut request: HttpRequest) -> HttpRequest {
            request.url = self.1.clone();
            request
        }
    }

    #[async_trait]
    impl HttpClient for Near {
        async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
            self.0.execute(self.turned(request)).await
        }

        fn supports_streaming(&self) -> bool {
            self.0.supports_streaming()
        }

        fn execute_streaming(
            &self,
            request: HttpRequest,
        ) -> Result<whatsapp_rust::wacore::net::StreamingHttpResponse, HttpError> {
            self.0.execute_streaming(self.turned(request))
        }
    }

    /// A program of its own fetches a file of 100 MB and tells the most memory it ever had.
    #[test]
    fn a_very_large_file_goes_to_the_disk_and_not_to_memory() {
        const SIZE: u64 = 100 * 1024 * 1024;
        const AGAIN: &str = "WAVEPOST_TEST_LARGE_FILE";
        let raw_of = |up: &whatsapp_rust::wacore::upload::EncryptedMediaInfo| {
            with_file!(document_message, DocumentMessage, ("/v/large", up, SIZE))
        };
        if let Ok(told) = std::env::var(AGAIN) {
            let (url, folder) = told.split_once(' ').unwrap();
            let (raw, to) = (std::fs::read(format!("{folder}/raw")).unwrap(), Path::new(folder).join("open"));
            let near = Arc::new(Near(whatsapp_rust::http::UreqHttpClient::new(), url.to_owned()));
            let most = Arc::new(std::sync::atomic::AtomicU64::new(0));
            let seen = most.clone();
            std::thread::spawn(move || {
                loop {
                    seen.fetch_max(crate::system::program().memory_bytes, std::sync::atomic::Ordering::Relaxed);
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            });
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                let whole = wa::Message::decode_from_slice(&raw).unwrap();
                let from = MediaDownloader::with_default_hosts(near, Arc::new(TokioRuntime));
                let file = std::fs::File::create(&to).unwrap();
                from.download_to_writer(file_of(&whole).unwrap(), file, DownloadLimits::default()).await.unwrap();
            });
            assert_eq!(std::fs::metadata(&to).unwrap().len(), SIZE);
            println!("most memory: {}", most.load(std::sync::atomic::Ordering::Relaxed));
            return;
        }
        use std::io::{Read, Write};
        let dir = tempfile::tempdir().unwrap();
        let locked = dir.path().join("locked");
        let up = whatsapp_rust::wacore::upload::encrypt_media_streaming(
            std::io::repeat(7).take(SIZE),
            std::io::BufWriter::new(std::fs::File::create(&locked).unwrap()),
            MediaType::Document,
        );
        std::fs::write(dir.path().join("raw"), raw_of(&up.unwrap())).unwrap();
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/large", door.local_addr().unwrap());
        std::thread::spawn(move || {
            for line in door.incoming() {
                let (mut line, mut file) = (line.unwrap(), std::fs::File::open(&locked).unwrap());
                let _ = line.read(&mut [0; 4096]);
                let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n", file.metadata().unwrap().len());
                let _ = line.write_all(head.as_bytes()).and_then(|()| std::io::copy(&mut file, &mut line));
            }
        });
        let name = "engine::fetch::tests::a_very_large_file_goes_to_the_disk_and_not_to_memory";
        let mut again = std::process::Command::new(std::env::current_exe().unwrap());
        let told = format!("{url} {}", dir.path().display());
        let ran = again.args([name, "--exact", "--nocapture"]).env(AGAIN, told).output().unwrap();
        let said = String::from_utf8_lossy(&ran.stdout).into_owned() + &String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "{said}");
        let most = said.lines().find_map(|l| l.strip_prefix("most memory: ")).unwrap();
        let most = most.trim().parse::<u64>().unwrap() >> 20;
        println!("{most} MB for a file of 100 MB");
        assert!((1..70).contains(&most), "{most} MB");
    }

    /// A picture that another program sent on as a document, without locking it anew.
    #[tokio::test]
    async fn a_file_that_was_locked_as_another_kind_still_opens() {
        let (dir, bytes) = (tempfile::tempdir().unwrap(), b"the bytes of a photo".to_vec());
        for kind in [MediaType::Image, MediaType::Video, MediaType::Audio] {
            let (to, up) = (dir.path().join("file"), encrypt_media(&bytes, kind).unwrap());
            let world = world(MediaRetryResult::NotFound);
            world.servers.files.lock().insert("/v/photo".into(), up.data_to_upload.clone());
            let raw = with_file!(document_message, DocumentMessage, ("/v/photo", &up, bytes.len()));
            fetch(&world, &raw, of_a_group(), &to).await.unwrap_or_else(|e| panic!("{}", e.message));
            assert_eq!(std::fs::read(&to).unwrap(), bytes);
            assert!(world.asked.lock().is_empty(), "nobody has to send it again");
        }
    }

    /// Weeks later the servers have dropped the file. The phone sends it up again with other bytes under a new path.
    #[tokio::test]
    async fn the_phone_sends_a_file_again_that_the_servers_lost() {
        let dir = tempfile::tempdir().unwrap();
        let (to, bytes) = (dir.path().join("file"), b"%PDF-1.7 a price list".to_vec());
        let up = encrypt_media(&bytes, MediaType::Document).unwrap();
        let raw = with_file!(document_message, DocumentMessage, ("/v/old", &up, bytes.len()));

        let again = MediaRetryResult::Success { direct_path: "/v/new".into(), message_secret: None };
        let lost = world(again.clone());
        let anew = encrypt_media_with_key(&bytes, MediaType::Document, Some(&up.media_key)).unwrap();
        lost.servers.files.lock().insert("/v/new".into(), anew.data_to_upload);
        fetch(&lost, &raw, of_a_group(), &to).await.unwrap_or_else(|e| panic!("{}", e.message));
        assert_eq!(std::fs::read(&to).unwrap(), bytes);
        let asked = lost.asked.lock().pop().unwrap();
        assert_eq!((asked.id.as_str(), asked.sender), ("M1", of_a_group().unwrap().sender));

        // A copy that arrives damaged is no better than none.
        let damaged = world(again);
        let mut broken = up.data_to_upload.clone();
        broken[3] ^= 1;
        damaged.servers.files.lock().insert("/v/old".into(), broken);
        damaged.servers.files.lock().insert("/v/new".into(), up.data_to_upload.clone());
        fetch(&damaged, &raw, of_a_group(), &to).await.unwrap_or_else(|e| panic!("{}", e.message));
        assert_eq!(std::fs::read(&to).unwrap(), bytes);

        let nobody = world(MediaRetryResult::NotFound);
        let e = fetch(&nobody, &raw, of_a_group(), &to).await.unwrap_err();
        assert_eq!((e.status, e.code), (410, "MEDIA_GONE"), "{}", e.message);
        assert!(e.message.contains("the phone does not have it either"), "{}", e.message);
    }

    /// Servers that are busy lose nothing, so the phone is left alone.
    #[tokio::test]
    async fn servers_that_are_down_are_tried_again_later() {
        let dir = tempfile::tempdir().unwrap();
        let up = encrypt_media(b"photo", MediaType::Image).unwrap();
        let raw = with_file!(image_message, ImageMessage, ("/v/photo", &up, 5));
        let busy = World {
            servers: Arc::new(Servers { down: true, ..Servers::default() }),
            ..world(MediaRetryResult::NotFound)
        };
        let e = fetch(&busy, &raw, of_a_group(), &dir.path().join("file")).await.unwrap_err();
        assert_eq!((e.status, e.code), (502, "MEDIA_UNREACHABLE"), "{}", e.message);
        assert!(busy.asked.lock().is_empty());
    }
}
