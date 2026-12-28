//! Speech into words with a Whisper model, on this machine and without a server.

use std::cell::Cell;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use rten::{Model, ModelOptions, RunOptions, ThreadPool};
use rten_generate::filter::LogitsFilter;
use rten_generate::{Generator, Logits};
use rten_tensor::NdTensor;
use rten_tensor::prelude::*;

/// What the model hears.
pub const RATE: usize = 16_000;
/// It always looks at half a minute.
const WINDOW: usize = 30 * RATE;
const HOP: usize = 160;
const FFT: usize = 400;
/// The most words it writes for one window, in its own pieces.
const LONGEST: usize = 440;

/// The packets of an Ogg stream, without the two that only describe it.
fn packets(ogg: &[u8]) -> Result<Vec<Vec<u8>>> {
    let (mut all, mut open, mut at) = (Vec::new(), Vec::new(), 0);
    while let Some(head) = ogg.get(at..at + 27) {
        ensure!(head.starts_with(b"OggS"), "the sound is damaged");
        let sizes = ogg.get(at + 27..at + 27 + usize::from(head[26])).context("the sound ends too early")?;
        at += 27 + sizes.len();
        for &size in sizes {
            // A sound that was cut off is still heard up to there.
            let Some(piece) = ogg.get(at..at + usize::from(size)) else { return Ok(all) };
            open.extend_from_slice(piece);
            at += usize::from(size);
            if size < 255 {
                all.push(std::mem::take(&mut open));
            }
        }
    }
    ensure!(all.first().is_some_and(|p| p.starts_with(b"OpusHead")), "this is no Ogg Opus sound");
    Ok(all.split_off(all.len().min(2)))
}

/// A voice note as the model wants it: one channel, 16,000 samples a second.
pub fn samples(ogg: &[u8]) -> Result<Vec<f32>> {
    let mut decoder = opus::Decoder::new(RATE as u32, opus::Channels::Mono)?;
    let (mut all, mut room) = (Vec::new(), vec![0.0; RATE * 120 / 1000]);
    for packet in packets(ogg)? {
        // One bad packet is a click, not a reason to lose the rest.
        if let Ok(n) = decoder.decode_float(&packet, &mut room, false) {
            all.extend_from_slice(&room[..n]);
        }
    }
    ensure!(!all.is_empty(), "there is no sound in it");
    Ok(all)
}

/// The Fourier transform of a real signal, as pairs. Halves it as long as that works.
fn fourier(signal: &[f32], turns: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = signal.len();
    let step = turns.len() / n;
    if n % 2 == 1 {
        let one = |k: usize| {
            signal.iter().enumerate().fold((0.0, 0.0), |sum, (i, x)| {
                let (c, s) = turns[(i * k % n) * step];
                (sum.0 + x * c, sum.1 + x * s)
            })
        };
        return (0..n).map(one).collect();
    }
    let half = |from: usize| fourier(&signal.iter().skip(from).step_by(2).copied().collect::<Vec<_>>(), turns);
    let (even, odd) = (half(0), half(1));
    let mut out = vec![(0.0, 0.0); n];
    for k in 0..n / 2 {
        let ((c, s), (re, im)) = (turns[k * step], odd[k]);
        let (re, im) = (c * re - s * im, c * im + s * re);
        out[k] = (even[k].0 + re, even[k].1 + im);
        out[k + n / 2] = (even[k].0 - re, even[k].1 - im);
    }
    out
}

/// The bands of hearing: for each one the weights of the frequencies in it.
fn bands(count: usize) -> Vec<Vec<f32>> {
    let logstep = 6.4_f32.ln() / 27.0;
    let hertz = |mel: f32| if mel < 15.0 { mel * 200.0 / 3.0 } else { 1000.0 * (logstep * (mel - 15.0)).exp() };
    let top = 15.0 + 8.0_f32.ln() / logstep;
    let edge = |i: usize| hertz(top * i as f32 / (count + 1) as f32);
    let one = |i: usize| {
        let (low, mid, high) = (edge(i), edge(i + 1), edge(i + 2));
        let weight = |bin: usize| {
            let f = (bin * RATE) as f32 / FFT as f32;
            ((f - low) / (mid - low)).min((high - f) / (high - mid)).max(0.0) * 2.0 / (high - low)
        };
        (0..=FFT / 2).map(weight).collect()
    };
    (0..count).map(one).collect()
}

/// The picture of the sound that the model reads. What is missing of the half minute is silence.
fn picture(sound: &[f32], count: usize) -> NdTensor<f32, 3> {
    let turns: Vec<_> = (0..FFT).map(|i| -2.0 * PI * i as f32 / FFT as f32).map(|a| (a.cos(), a.sin())).collect();
    let bands = bands(count);
    let columns = WINDOW / HOP;
    let mut out = NdTensor::full([1, count, columns], -10.0);
    let mut loudest = -10.0_f32;
    for column in 0..columns.min((sound.len() + FFT / 2).div_ceil(HOP)) {
        let at = |i: usize| (column * HOP + i).abs_diff(FFT / 2);
        let window = |i: usize| 0.5 - 0.5 * turns[i].0;
        let piece: Vec<f32> = (0..FFT).map(|i| sound.get(at(i)).copied().unwrap_or(0.0) * window(i)).collect();
        let power: Vec<f32> = fourier(&piece, &turns)[..=FFT / 2].iter().map(|(re, im)| re * re + im * im).collect();
        for (row, band) in bands.iter().enumerate() {
            let sum: f32 = band.iter().zip(&power).map(|(w, p)| w * p).sum();
            let value = sum.max(1e-10).log10();
            loudest = loudest.max(value);
            out[[0, row, column]] = value;
        }
    }
    out.apply(|x| (x.max(loudest - 8.0) + 4.0) / 4.0);
    out
}

/// An error of the engine in words, because its own kind cannot travel between threads.
fn own(e: impl std::fmt::Display) -> anyhow::Error {
    anyhow::anyhow!("{e}")
}

/// The numbers of the model's own signs.
struct Signs {
    start: u32,
    end: u32,
    write: u32,
    plain: u32,
    silence: u32,
    first_time: u32,
    languages: HashMap<String, u32>,
}

pub struct Ear {
    encoder: Model,
    decoder: Model,
    pieces: Vec<Vec<u8>>,
    /// Pieces that never stand for something said, such as notes and brackets.
    never: Vec<bool>,
    signs: Signs,
    run: RunOptions,
    bands: usize,
}

/// Which piece may come next, and how sure the model is of what it wrote.
struct Rules<'a> {
    ear: &'a Ear,
    prompt: usize,
    times: bool,
    sure: &'a Cell<f32>,
}

impl LogitsFilter for Rules<'_> {
    fn filter(&self, logits: Logits, before: &[u32]) -> Logits {
        let (mut values, ids) = logits.into_logits_indices();
        let Signs { end, first_time, .. } = self.ear.signs;
        let written = &before[self.prompt.min(before.len())..];
        let time = |id: Option<&u32>| id.is_some_and(|id| *id >= first_time);
        let last = written.last();
        // Times come in pairs around a sentence, and the first thing is a time.
        let pair = time(last) && (written.len() < 2 || time(written.get(written.len() - 2)));
        let newest = written.iter().rev().find(|id| **id >= first_time).copied().unwrap_or(first_time);
        for (value, &id) in values.iter_mut().zip(&ids) {
            let allowed = if id >= first_time {
                self.times && !pair && id >= newest && (!written.is_empty() || id <= first_time + 50)
            } else if id == end {
                !written.is_empty()
            } else {
                !self.ear.never.get(id as usize).copied().unwrap_or(true)
                    && (!self.times || (!written.is_empty() && (!time(last) || pair)))
            };
            if !allowed {
                *value = f32::NEG_INFINITY;
            }
        }
        let top = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if self.times {
            let (mut times, mut word) = (0.0, 0.0_f32);
            for (value, id) in values.iter().zip(&ids) {
                let share = (value - top).exp();
                if *id >= first_time { times += share } else { word = word.max(share) }
            }
            if times > word {
                let words = values.iter_mut().zip(&ids).filter(|(_, id)| **id < first_time);
                words.for_each(|(value, _)| *value = f32::NEG_INFINITY);
            }
        }
        self.sure.set(self.sure.get() - values.iter().map(|v| (v - top).exp()).sum::<f32>().ln());
        Logits::sparse(values, ids)
    }
}

/// Keeps what the model thinks of the first sign it hears: the language, and whether anybody speaks.
struct First<'a> {
    signs: &'a Signs,
    silence: &'a Cell<f32>,
}

impl LogitsFilter for First<'_> {
    fn filter(&self, logits: Logits, _: &[u32]) -> Logits {
        let (mut values, ids) = logits.into_logits_indices();
        let top = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let all: f32 = values.iter().map(|v| (v - top).exp()).sum();
        for (value, id) in values.iter_mut().zip(&ids) {
            if *id == self.signs.silence {
                self.silence.set((*value - top).exp() / all);
            }
            if !self.signs.languages.values().any(|l| l == id) {
                *value = f32::NEG_INFINITY;
            }
        }
        Logits::sparse(values, ids)
    }
}

/// True when the end says the same thing again and again, which a model does when it lost the thread.
fn stuck(ids: &[u32]) -> bool {
    (1..=24).any(|n| {
        let times = if n < 4 { 12 } else { 4 };
        ids.len() >= n * times && ids[ids.len() - n * times..].chunks(n).all(|c| c == &ids[ids.len() - n..])
    })
}

/// The bytes behind the signs in which the list of pieces is written.
fn bytes_of(piece: &str, table: &HashMap<char, u8>) -> Vec<u8> {
    piece.chars().filter_map(|c| table.get(&c).copied()).collect()
}

impl Ear {
    /// Reads the three files of a model.
    pub fn open(folder: &Path, threads: usize) -> Result<Ear> {
        let model = |name: &str| {
            ModelOptions::with_all_ops().load_file(folder.join(name)).map_err(|e| anyhow::anyhow!("{name}: {e}"))
        };
        let list: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("tokenizer.json"))?)?;
        let plain = |b: &u8| matches!(b, b'!'..=b'~' | 0xA1..=0xAC | 0xAE..=0xFF);
        let odd = (0..=255u8).filter(|b| !plain(b)).zip(256u32..).filter_map(|(b, c)| Some((char::from_u32(c)?, b)));
        let table: HashMap<char, u8> = (0..=255u8).filter(plain).map(|b| (char::from(b), b)).chain(odd).collect();
        let vocabulary = list["model"]["vocab"].as_object().context("tokenizer.json has no list")?;
        let named: HashMap<&str, u32> = list["added_tokens"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| Some((t["content"].as_str()?, t["id"].as_u64()? as u32)))
            .collect();
        let sign = |names: &[&str]| {
            names.iter().find_map(|n| named.get(n).copied()).with_context(|| format!("no sign {names:?}"))
        };
        let end = sign(&["<|endoftext|>"])?;
        let mut pieces = vec![Vec::new(); end as usize];
        for (piece, id) in vocabulary {
            if let Some(place) = id.as_u64().and_then(|id| pieces.get_mut(id as usize)) {
                *place = bytes_of(piece, &table);
            }
        }
        let signs = |b: &Vec<u8>| {
            std::str::from_utf8(b).is_ok_and(|t| {
                t.trim_start().starts_with([
                    '♪', '♩', '♫', '♬', '♭', '♮', '♯', '[', '(', '{', '<', '「', '『', '*', '#', '_', '~', '|',
                ])
            })
        };
        let never = pieces.iter().map(signs).collect();
        let (start, translate) = (sign(&["<|startoftranscript|>"])?, sign(&["<|translate|>"])?);
        let languages = named.iter().filter(|(_, id)| (start + 1..translate).contains(*id));
        let languages = languages.map(|(n, id)| (n.trim_matches(['<', '|', '>']).to_owned(), *id)).collect();
        let signs = Signs {
            start,
            end,
            languages,
            write: sign(&["<|transcribe|>"])?,
            plain: sign(&["<|notimestamps|>"])?,
            silence: sign(&["<|nospeech|>", "<|nocaptions|>"])?,
            first_time: sign(&["<|notimestamps|>"])? + 1,
        };
        let encoder = model("encoder.onnx")?;
        // The largest model hears 128 bands, the others 80.
        let bands = if signs.languages.len() > 99 { 128 } else { 80 };
        let run = RunOptions::default().with_thread_pool(Some(ThreadPool::with_num_threads(threads).into()));
        Ok(Ear { encoder, decoder: model("decoder.onnx")?, pieces, never, signs, run, bands })
    }

    /// The words of a sound. The language is heard from the sound when nobody names it.
    pub fn hear(&self, sound: &[f32], language: Option<&str>) -> Result<String> {
        let signs = &self.signs;
        // `id-ID` and `ID` are the same language to it.
        let named = language.map(|l| l.split(['-', '_']).next().unwrap_or(l).to_lowercase());
        let mut spoken = named.and_then(|l| signs.languages.get(&l).copied());
        let (mut text, mut at) = (Vec::new(), 0);
        while at < sound.len() {
            let left = &sound[at..];
            let piece = &left[..left.len().min(WINDOW)];
            // A rest shorter than a tenth of a second holds no word.
            if piece.len() < RATE / 10 {
                break;
            }
            // In silence the model makes up words.
            if piece.iter().all(|x| x.abs() < 0.005) {
                at += WINDOW;
                continue;
            }
            let input = self.encoder.node_id("input_features")?;
            let output = self.encoder.node_id("last_hidden_state")?;
            let [heard] = self.encoder.run_n(
                vec![(input, picture(piece, self.bands).into())],
                [output],
                Some(self.run.clone()),
            )?;
            let heard: NdTensor<f32, 3> = heard.try_into()?;
            let write = |prompt: &[u32]| -> Result<_> {
                Ok(Generator::from_model(&self.decoder)
                    .map_err(own)?
                    .with_prompt(prompt)
                    .with_run_options(Some(self.run.clone()))
                    .with_constant_input(self.decoder.node_id("encoder_hidden_states")?, heard.view().into()))
            };
            let (silence, sure) = (Cell::new(0.0), Cell::new(0.0));
            let first = write(&[signs.start])?
                .with_logits_filter(First { signs, silence: &silence })
                .next()
                .context("no language")?
                .map_err(own)?;
            let language = *spoken.get_or_insert(first);
            let times = left.len() > WINDOW;
            let mut prompt = vec![signs.start, language, signs.write];
            if !times {
                prompt.push(signs.plain)
            }
            let rules = Rules { ear: self, prompt: prompt.len(), times, sure: &sure };
            let mut ids: Vec<u32> = Vec::new();
            for id in write(&prompt)?.with_logits_filter(rules).take(LONGEST) {
                let id = id.map_err(own)?;
                if id == signs.end || stuck(&ids) {
                    break;
                }
                ids.push(id);
            }
            // The next window starts where the last whole sentence ended.
            let mut next = WINDOW;
            if times && let Some(end) = ids.iter().rposition(|id| *id >= signs.first_time) {
                let second = (ids[end] - signs.first_time) as usize * RATE / 50;
                if second > RATE && end + 1 < ids.len() || ids.len() >= 2 && ids[end - 1] >= signs.first_time {
                    next = second.max(RATE);
                    ids.truncate(end);
                }
            }
            if silence.get() < 0.6 || sure.get() / (ids.len() + 1) as f32 > -1.0 {
                text.extend(ids.iter().filter_map(|id| self.pieces.get(*id as usize)).flatten());
            }
            at += next;
        }
        Ok(String::from_utf8_lossy(&text).trim().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: usize, hertz: f32) -> Vec<f32> {
        (0..rate).map(|i| 0.5 * (2.0 * PI * hertz * i as f32 / rate as f32).sin()).collect()
    }

    /// One page of an Ogg stream with these packets.
    fn page(packets: &[&[u8]]) -> Vec<u8> {
        let mut sizes = Vec::new();
        for packet in packets {
            sizes.extend(std::iter::repeat_n(255, packet.len() / 255));
            sizes.push((packet.len() % 255) as u8);
        }
        let mut page = b"OggS".to_vec();
        page.extend([0; 22]);
        page.push(sizes.len() as u8);
        page.extend(sizes);
        page.extend(packets.concat());
        page
    }

    #[test]
    fn a_voice_note_becomes_samples_and_the_picture_shows_its_tone() {
        let mut encoder = opus::Encoder::new(48_000, opus::Channels::Mono, opus::Application::Voip).unwrap();
        let mut note = page(&[b"OpusHead\x01\x01", b"OpusTags"]);
        for piece in tone(48_000, 1000.0).chunks(960) {
            note.extend(page(&[&encoder.encode_vec_float(piece, 1000).unwrap()]));
        }
        let sound = samples(&note).unwrap();
        assert_eq!(sound.len(), RATE);
        let picture = picture(&sound, 80);
        let row = |column: usize| (0..80).max_by(|a, b| picture[[0, *a, column]].total_cmp(&picture[[0, *b, column]]));
        assert!((25..=27).contains(&row(50).unwrap()), "{:?}", row(50));
        // Cut off in the middle, the first half is still heard.
        assert!((4000..12_000).contains(&samples(&note[..note.len() / 2]).unwrap().len()));
        for bad in [&b"RIFF"[..], &[0; 100], &note[..60]] {
            assert!(samples(bad).is_err());
        }
    }

    #[test]
    fn a_model_that_repeats_itself_is_stopped() {
        assert!(stuck(&[1, 2, 3, 4, 5, 6, 3, 4, 5, 6, 3, 4, 5, 6, 3, 4, 5, 6]));
        assert!(!stuck(&[7, 7, 7, 7, 7]));
        assert!(stuck(&[7; 12]));
    }
}
