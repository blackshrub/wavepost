//! Voice to text on this machine: fetches the model once and runs it in a process of its own, which ends when nothing waits.
//! So the gateway stays small, and a crash there loses no message.

use std::io::{BufRead, Read, Write};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use futures_util::StreamExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

use crate::ear::Ear;

/// The hidden word that starts the listener.
pub const COMMAND: &str = "listen-inside";
/// How long the listener stays after its last job. Reading the model again takes a second or two.
const STAYS: Duration = Duration::from_secs(60);
/// A recorded call of an hour on a slow machine.
const PATIENCE: Duration = Duration::from_secs(3 * 3600);

/// One file of a model, as it is at its address.
#[derive(Debug)]
pub struct Piece {
    name: &'static str,
    from: &'static str,
    size: u64,
    sha256: &'static str,
}

#[derive(Debug)]
pub struct Model {
    word: &'static str,
    home: &'static str,
    pieces: [Piece; 3],
}

/// Whisper in 4 bits. The files with 8 bits are smaller, but processors without VNNI count over with them and hear nonsense.
/// The large one may be used under MIT, the others under Apache 2.0.
static MODELS: [Model; 3] = [
    Model {
        word: "inside",
        home: "https://huggingface.co/onnx-community/whisper-small/resolve/36050c46d777d46dc4b5f43f6d90574fc38f8732",
        pieces: [
            Piece {
                name: "encoder.onnx",
                from: "onnx/encoder_model_q4.onnx",
                size: 66_182_104,
                sha256: "9f088ad0fe15ba2cf094c9fb22ac7fe1111fc9ef317c1e4d1f6a3bca38a931ba",
            },
            Piece {
                name: "decoder.onnx",
                from: "onnx/decoder_model_merged_q4.onnx",
                size: 233_149_327,
                sha256: "795c61b344576719c2b249cc9911c78b4cc552c8c6a5407be21a3380a0791b13",
            },
            Piece {
                name: "tokenizer.json",
                from: "tokenizer.json",
                size: 2_480_466,
                sha256: "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
            },
        ],
    },
    Model {
        word: "inside-light",
        home: "https://huggingface.co/onnx-community/whisper-base/resolve/27a07b4b52b3a4c5886134bb4320e93e1a4bbc7c",
        pieces: [
            Piece {
                name: "encoder.onnx",
                from: "onnx/encoder_model_q4.onnx",
                size: 18_772_451,
                sha256: "9d4e9c31e8559e71de3e0e49d60b830951484699ef53747a4a06261bbbc8cb88",
            },
            Piece {
                name: "decoder.onnx",
                from: "onnx/decoder_model_merged_q4.onnx",
                size: 123_602_419,
                sha256: "09f83b71ceedc97dab1d90b914715dc532a646a147abda11d83c64867b7c319c",
            },
            Piece {
                name: "tokenizer.json",
                from: "tokenizer.json",
                size: 2_480_466,
                sha256: "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
            },
        ],
    },
    Model {
        word: "inside-large",
        home: "https://huggingface.co/onnx-community/whisper-large-v3-turbo/resolve/20ccdf3fb3c2a33b7f66a4da0ce50b4b1c2db0c0",
        pieces: [
            Piece {
                name: "encoder.onnx",
                from: "onnx/encoder_model_q4.onnx",
                size: 424_942_775,
                sha256: "7e64b20dd7b556cb7a2c1c65d9fbf31af985323c006f993d2a9dd10083547d78",
            },
            Piece {
                name: "decoder.onnx",
                from: "onnx/decoder_model_merged_q4.onnx",
                size: 334_147_222,
                sha256: "8b933ac24074a24a1635084d06a4ed37e387ef22d980f184a5fc27418e9ceeb8",
            },
            Piece {
                name: "tokenizer.json",
                from: "tokenizer.json",
                size: 2_480_617,
                sha256: "6d8cbd7cd0d8d5815e478dac67b85a26bbe77c1f5e0c6d76d1ce2abc0e5f21ca",
            },
        ],
    },
];

/// The model behind a value of `WAVEPOST_TRANSCRIPT_MODEL`, or nothing when a server does the work.
pub fn model(word: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.word == word)
}

struct Listener {
    _child: Child,
    to: ChildStdin,
    from: Lines<BufReader<ChildStdout>>,
    model: &'static str,
}

/// The one place at which a voice note is heard. Who comes later waits here.
struct Seat {
    listener: Option<Listener>,
    jobs: u64,
}

/// Models whose files were found whole since the start.
static WHOLE: Mutex<Vec<&'static str>> = Mutex::const_new(Vec::new());
static SEAT: Mutex<Seat> = Mutex::const_new(Seat { listener: None, jobs: 0 });

fn sum(path: &Path) -> Result<String> {
    let (mut file, mut hash, mut room) = (std::fs::File::open(path)?, Sha256::new(), vec![0; 1 << 20]);
    loop {
        match file.read(&mut room)? {
            0 => return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            n => hash.update(&room[..n]),
        }
    }
}

/// True when the file is there and is what it has to be.
async fn right(path: &Path, piece: &Piece) -> Result<bool> {
    if !tokio::fs::metadata(path).await.is_ok_and(|m| m.len() == piece.size) {
        return Ok(false);
    }
    let path = path.to_owned();
    Ok(tokio::task::spawn_blocking(move || sum(&path)).await?? == piece.sha256)
}

/// Brings one file. What an earlier try left is continued.
async fn fetch(http: &reqwest::Client, home: &str, folder: &Path, piece: &Piece) -> Result<()> {
    let (path, part) = (folder.join(piece.name), folder.join(format!("{}.part", piece.name)));
    if right(&path, piece).await? {
        return Ok(());
    }
    let url = format!("{home}/{}", piece.from);
    let mut why = String::new();
    for _ in 0..5 {
        match load(http, &url, &part, piece.size).await {
            Ok(()) if right(&part, piece).await? => return Ok(tokio::fs::rename(&part, &path).await?),
            Ok(()) => {
                tokio::fs::remove_file(&part).await?;
                why = "it is not the file that was expected".into();
            }
            Err(e) => why = format!("{e:#}"),
        }
    }
    bail!("{url} could not be fetched: {why}. You can also save it yourself as {}", path.display())
}

async fn load(http: &reqwest::Client, url: &str, part: &Path, size: u64) -> Result<()> {
    let mut have = tokio::fs::metadata(part).await.map_or(0, |m| m.len());
    if have == size {
        return Ok(());
    }
    let ask = http.get(url).header("range", format!("bytes={have}-")).timeout(PATIENCE);
    let answer = ask.send().await?.error_for_status()?;
    // A server that cannot continue begins again, and so does a file that grew too long.
    let goes_on = answer.status() == 206 && have < size;
    let mut way = tokio::fs::OpenOptions::new();
    way.create(true).append(goes_on).write(true).truncate(!goes_on);
    let mut file = way.open(part).await?;
    have = if goes_on { have } else { 0 };
    let mut pieces = answer.bytes_stream();
    let quiet = Duration::from_secs(60);
    while let Some(piece) = tokio::time::timeout(quiet, pieces.next()).await.context("nothing came for a minute")? {
        let piece = piece?;
        have += piece.len() as u64;
        ensure!(have <= size, "it is larger than expected");
        file.write_all(&piece).await?;
        // What is written stays when the next piece never comes.
        file.flush().await?;
    }
    ensure!(have == size, "the connection ended early");
    Ok(())
}

impl Listener {
    fn start(mut command: Command, model: &'static str) -> Result<Listener> {
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
        let mut child = command.spawn()?;
        let to = child.stdin.take().context("no way in")?;
        let from = BufReader::new(child.stdout.take().context("no way out")?).lines();
        Ok(Listener { _child: child, to, from, model })
    }

    async fn ask(&mut self, sound: &[u8], language: Option<&str>) -> Result<Value> {
        let line = format!("{}\n", json!({ "size": sound.len(), "language": language }));
        // One that could not begin says why, and then it reads nothing.
        let sent = async {
            self.to.write_all(line.as_bytes()).await?;
            self.to.write_all(sound).await?;
            self.to.flush().await
        };
        let _ = sent.await;
        let answer = self.from.next_line().await?;
        let answer = answer.context("the listener stopped, perhaps because there was not enough memory")?;
        Ok(serde_json::from_str(&answer)?)
    }
}

/// Takes the seat, does one job and leaves the listener there for the next one. `program` is only asked for when a listener
/// has to start.
async fn job(
    seat: &'static Mutex<Seat>,
    model: &'static str,
    program: impl Future<Output = Result<Command>> + Send,
    sound: &[u8],
    language: Option<&str>,
) -> Result<String> {
    let mut place = seat.lock().await;
    // It is out of the seat while it works. When nobody waits for the words any more, it ends with the job.
    let mut listener = match place.listener.take().filter(|l| l.model == model) {
        Some(listener) => listener,
        None => Listener::start(program.await?, model)?,
    };
    let answer = tokio::time::timeout(PATIENCE, listener.ask(sound, language)).await.context("it took too long")??;
    place.listener = Some(listener);
    place.jobs += 1;
    let jobs = place.jobs;
    tokio::spawn(async move {
        tokio::time::sleep(STAYS).await;
        let mut place = seat.lock().await;
        if place.jobs == jobs {
            place.listener = None;
        }
    });
    match answer["text"].as_str() {
        Some(text) => Ok(text.to_owned()),
        None => bail!("{}", answer["error"].as_str().unwrap_or("no words came back")),
    }
}

/// The words of an Ogg Opus sound. The first time this fetches the model into the data folder.
pub async fn hear(
    http: &reqwest::Client,
    data: &Path,
    model: &'static Model,
    sound: &[u8],
    language: Option<&str>,
) -> Result<String> {
    let folder = data.join("speech").join(model.word);
    let program = async {
        let mut whole = WHOLE.lock().await;
        if !whole.contains(&model.word) {
            tokio::fs::create_dir_all(&folder).await?;
            for piece in &model.pieces {
                fetch(http, model.home, &folder, piece).await?;
            }
            whole.push(model.word);
        }
        let program = crate::pdf::PROGRAM.get().cloned().map_or_else(std::env::current_exe, Ok)?;
        let mut command = Command::new(program);
        command.arg(COMMAND).arg(&folder).env_clear();
        Ok(command)
    };
    job(&SEAT, model.word, program, sound, language).await
}

/// The other side: what the program does when it was started with [`COMMAND`].
pub fn listen(folder: &Path) -> Result<()> {
    // Half of the machine stays free for everything else.
    let threads = std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 8));
    let ear = Ear::open(folder, threads);
    let hear = |sound: &[u8], language: Option<&str>| match &ear {
        Ok(ear) => ear.hear(&crate::ear::samples(sound)?, language),
        Err(e) => bail!("the model cannot be read: {e:#}"),
    };
    serve(std::io::stdin().lock(), std::io::stdout(), hear)
}

/// Answers one job after the other until nobody asks any more.
fn serve(
    mut from: impl BufRead,
    mut to: impl Write,
    hear: impl Fn(&[u8], Option<&str>) -> Result<String>,
) -> Result<()> {
    let mut line = String::new();
    while from.read_line(&mut line)? > 0 {
        let wish: Value = serde_json::from_str(&line)?;
        let mut sound = Vec::new();
        from.by_ref().take(wish["size"].as_u64().unwrap_or(0)).read_to_end(&mut sound)?;
        let answer = match hear(&sound, wish["language"].as_str()) {
            Ok(text) => json!({ "text": text }),
            Err(e) => json!({ "error": format!("{e:#}") }),
        };
        writeln!(to, "{answer}")?;
        to.flush()?;
        line.clear();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGITS: Piece = Piece {
        name: "digits",
        from: "digits.txt",
        size: 10,
        sha256: "84d89877f0d4041efb6bf91a16f0248f2fd573e6af05c19f96bedb9f882f7882",
    };

    /// Gives one answer after the other, and tells what was asked for.
    fn server(answers: Vec<String>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let home = format!("http://{}", door.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            let one = |answer: &str| {
                let (mut way, _) = door.accept().unwrap();
                let lines = std::io::BufReader::new(way.try_clone().unwrap()).lines().map(Result::unwrap);
                let range = lines.take_while(|l| !l.is_empty()).find(|l| l.to_lowercase().starts_with("range"));
                way.write_all(answer.as_bytes()).unwrap();
                range.unwrap_or_default().to_lowercase()
            };
            answers.iter().map(|answer| one(answer)).collect()
        });
        (home, asked)
    }

    #[tokio::test]
    async fn a_model_that_broke_off_is_continued_and_a_wrong_one_is_fetched_again() {
        let folder = tempfile::tempdir().unwrap();
        let _ = crate::settings::certificates();
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let head = "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-length: 10\r\n\r\n";
        let (home, asked) = server(vec![
            format!("{head}0123"),
            "HTTP/1.1 206 Partial Content\r\nconnection: close\r\ncontent-length: 6\r\n\r\n45678X".into(),
            format!("{head}0123456789"),
        ]);
        fetch(&http, &home, folder.path(), &DIGITS).await.unwrap();
        assert_eq!(asked.join().unwrap(), ["range: bytes=0-", "range: bytes=4-", "range: bytes=0-"]);
        assert_eq!(std::fs::read(folder.path().join("digits")).unwrap(), b"0123456789");
        // It is there now, so nobody is asked again. The server is gone.
        fetch(&http, &home, folder.path(), &DIGITS).await.unwrap();
        std::fs::write(folder.path().join("digits"), "9876543210").unwrap();
        let why = fetch(&http, &home, folder.path(), &DIGITS).await.unwrap_err().to_string();
        assert!(why.contains("could not be fetched") && why.contains("save it yourself"), "{why}");
    }

    #[test]
    fn a_sound_that_cannot_be_heard_does_not_end_the_listener() {
        let asked = b"{\"size\":3,\"language\":\"id\"}\nabc{\"size\":0}\n{\"size\":1}\nx";
        let mut said = Vec::new();
        let hear = |sound: &[u8], language: Option<&str>| {
            ensure!(!sound.is_empty(), "nothing");
            Ok(format!("{} {language:?}", String::from_utf8_lossy(sound)))
        };
        serve(&asked[..], &mut said, hear).unwrap();
        let said = String::from_utf8(said).unwrap();
        assert_eq!(said, "{\"text\":\"abc Some(\\\"id\\\")\"}\n{\"error\":\"nothing\"}\n{\"text\":\"x None\"}\n");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn one_listener_hears_one_after_the_other_and_a_crash_costs_one_job() {
        static HERE: Mutex<Seat> = Mutex::const_new(Seat { listener: None, jobs: 0 });
        // Says which process it is and how many jobs it did. It crashes at the third.
        let script = r#"n=0; while read -r l; do n=$((n+1)); [ $n = 3 ] && exit 1; sleep 0.05; echo "{\"text\":\"$$ $n\"}"; done"#;
        let one = async || {
            let program = async {
                let mut command = Command::new("sh");
                command.args(["-c", script]);
                Ok(command)
            };
            job(&HERE, "test", program, b"", None).await
        };
        let (a, b) = tokio::join!(one(), one());
        let (a, b) = (a.unwrap(), b.unwrap());
        assert_eq!((a.split(' ').next(), a.ends_with(" 1"), b.ends_with(" 2")), (b.split(' ').next(), true, true));
        assert!(one().await.is_err());
        assert!(one().await.unwrap().ends_with(" 1"));
    }

    /// `VOICE=note.ogg cargo test --release real_voice -- --ignored --nocapture`, with `MODEL=inside-large` for another
    /// model and `DATA` for a folder that keeps it.
    #[tokio::test]
    #[ignore = "fetches a model"]
    async fn real_voice() {
        let _ = crate::settings::certificates();
        let env = |name: &str| std::env::var(name).ok();
        let (data, voice) =
            (env("DATA").unwrap_or_else(|| "data".into()), std::fs::read(env("VOICE").unwrap()).unwrap());
        let model = model(&env("MODEL").unwrap_or_else(|| "inside".into())).unwrap();
        let folder = std::path::PathBuf::from(data).join("speech").join(model.word);
        std::fs::create_dir_all(&folder).unwrap();
        for piece in &model.pieces {
            fetch(&reqwest::Client::new(), model.home, &folder, piece).await.unwrap();
        }
        let begun = std::time::Instant::now();
        let ear = Ear::open(&folder, 8).unwrap();
        println!("read in {:.1?}", begun.elapsed());
        let sound = crate::ear::samples(&voice).unwrap();
        let begun = std::time::Instant::now();
        let text = ear.hear(&sound, None).unwrap();
        println!("{} s of sound in {:.1?}: {text}", sound.len() / crate::ear::RATE, begun.elapsed());
        assert!(!text.is_empty());
    }
}
