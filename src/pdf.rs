//! The first page of a PDF as a small picture. It is drawn by a program of its own, so a strange file can stop nothing but that
//! one, and only for a few seconds.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::Duration;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use serde::{Deserialize, Serialize};

/// The word that asks this program for a page.
pub const COMMAND: &str = "pdf-page";
/// A larger file goes out without a picture.
const LARGEST: u64 = 100 * 1024 * 1024;
/// The longer side of the picture, in dots.
const SIDE: f32 = 480.0;
const ROOM: u64 = 1024 * 1024 * 1024;

/// The program to start. It is this one, and tests name it.
pub static PROGRAM: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub pages: u32,
    pub width: u32,
    pub height: u32,
    /// JPEG, in base64.
    pub picture: String,
}

/// What the other program does: reads the file and prints the page.
pub fn print(path: &Path) -> anyhow::Result<()> {
    use rustix::process::{Resource, Rlimit, setrlimit};
    setrlimit(Resource::As, Rlimit { current: Some(ROOM), maximum: Some(ROOM) })?;
    // A deep page needs more room than the first thread of a program has.
    let path = path.to_owned();
    let page = std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(move || draw(std::fs::read(path)?))?;
    let page = page.join().map_err(|_| anyhow::anyhow!("the page cannot be drawn"))??;
    std::io::stdout().write_all(&serde_json::to_vec(&page)?)?;
    Ok(())
}

fn draw(file: Vec<u8>) -> anyhow::Result<Page> {
    let pdf = Pdf::new(file).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let pages = pdf.pages();
    let first = pages.first().ok_or_else(|| anyhow::anyhow!("it has no page"))?;
    let (width, height) = first.render_dimensions();
    let scale = SIDE / width.max(height).max(1.0);
    let size = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
    let how = InterpreterSettings::default();
    let drawn = hayro::render(first, &RenderCache::new(), &how, &RenderSettings::default(), &size);
    let (width, height) = (u32::from(drawn.width()), u32::from(drawn.height()));
    let colours = drawn.data_as_u8_slice().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let picture = image::RgbImage::from_raw(width, height, colours).ok_or_else(|| anyhow::anyhow!("an empty page"))?;
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 65).encode_image(&picture)?;
    let picture = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, jpeg);
    Ok(Page { pages: pages.len() as u32, width, height, picture })
}

/// The first page, or nothing when it cannot be drawn. A document always goes out.
pub async fn first_page(path: &Path, size: u64) -> Option<Page> {
    if size > LARGEST {
        return None;
    }
    let program = PROGRAM.get().cloned().or_else(|| std::env::current_exe().ok())?;
    let child = tokio::process::Command::new(program)
        .arg(COMMAND)
        .arg(path)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let done = tokio::time::timeout(Duration::from_secs(10), child.wait_with_output()).await.ok()?.ok()?;
    serde_json::from_slice(&done.stdout).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PDF with this many pages, and a black bar over the upper half of the first.
    fn sheet(pages: usize) -> Vec<u8> {
        let mut objects = vec!["<< /Type /Catalog /Pages 2 0 R >>".to_owned()];
        let kids: Vec<String> = (0..pages).map(|n| format!("{} 0 R", n + 4)).collect();
        objects.push(format!("<< /Type /Pages /Count {pages} /Kids [{}] >>", kids.join(" ")));
        let bar = "0 g 0 100 200 100 re f";
        objects.push(format!("<< /Length {} >>\nstream\n{bar}\nendstream", bar.len()));
        for _ in 0..pages {
            objects.push("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 3 0 R >>".into());
        }
        let mut file = b"%PDF-1.4\n".to_vec();
        let mut places = Vec::new();
        for (n, object) in objects.iter().enumerate() {
            places.push(file.len());
            file.extend(format!("{} 0 obj\n{object}\nendobj\n", n + 1).bytes());
        }
        let start = file.len();
        file.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
        for place in places {
            file.extend(format!("{place:010} 00000 n \n").bytes());
        }
        file.extend(
            format!("trailer << /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF", objects.len() + 1).bytes(),
        );
        file
    }

    #[test]
    fn the_first_page_is_drawn_and_a_broken_file_is_not() {
        let page = draw(sheet(3)).unwrap();
        assert_eq!((page.pages, page.width, page.height), (3, 480, 480));
        let jpeg = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &page.picture).unwrap();
        let picture = image::load_from_memory(&jpeg).unwrap().to_luma8();
        assert!(picture.get_pixel(240, 60).0[0] < 30 && picture.get_pixel(240, 420).0[0] > 225);
        assert!(draw(b"%PDF-1.7\nnothing in it".to_vec()).is_err());
        assert!(draw(Vec::new()).is_err());
    }
}
