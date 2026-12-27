//! Puts the files of the dashboard into the program. `web/dist` is made by `pnpm build` in `web`. Without it the program
//! still builds, and its dashboard says how to make them. Also puts in a short list of the forms that WhatsApp's messages
//! have, made from the description that comes with `waproto`, for `src/form.rs`.

use std::fmt::Write;
use std::path::{Path, PathBuf};

fn files(folder: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() { files(&path, into) } else { into.push(path) }
    }
}

/// The fields of a protobuf message: their number, and the number or the bytes in them.
fn fields(bytes: &[u8]) -> Vec<(u64, u64, &[u8])> {
    let (mut at, mut out) = (0, Vec::new());
    let number = |at: &mut usize| {
        let (mut value, mut shift) = (0u64, 0);
        loop {
            let byte = bytes[*at];
            *at += 1;
            value |= u64::from(byte & 127) << shift;
            shift += 7;
            if byte < 128 {
                return value;
            }
        }
    };
    while at < bytes.len() {
        let key = number(&mut at);
        let (value, size) = match key & 7 {
            0 => (number(&mut at), 0),
            1 => (0, 8),
            2 => (0, number(&mut at) as usize),
            _ => (0, 4),
        };
        out.push((key >> 3, value, &bytes[at..at + size]));
        at += size;
    }
    out
}

fn name(of: &[(u64, u64, &[u8])], field: u64) -> String {
    of.iter().find(|f| f.0 == field).map(|f| String::from_utf8_lossy(f.2).into_owned()).unwrap_or_default()
}

/// One line for each form a message can hold: its name, then `number:repeated:kind:name[:form]` for each field. An enum
/// begins with `=`, and has `number:name` for each value.
fn forms(described: &[u8]) -> String {
    use std::collections::BTreeMap;
    fn walk(before: &str, bytes: &[u8], into: &mut BTreeMap<String, (String, Vec<String>)>) {
        let parts = fields(bytes);
        let own = format!("{before}.{}", name(&parts, 1));
        let (mut line, mut leads) = (own.clone(), Vec::new());
        for (_, _, field) in parts.iter().filter(|f| f.0 == 2) {
            let f = fields(field);
            let value = |n| f.iter().find(|x| x.0 == n).map_or(0, |x| x.1);
            let form = name(&f, 6);
            write!(line, " {}:{}:{}:{}", value(3), u8::from(value(4) == 3), value(5), name(&f, 1)).unwrap();
            if !form.is_empty() {
                write!(line, ":{form}").unwrap();
                leads.push(form);
            }
        }
        into.insert(own.clone(), (line, leads));
        parts.iter().filter(|f| f.0 == 3).for_each(|f| walk(&own, f.2, into));
        parts.iter().filter(|f| f.0 == 4).for_each(|f| values(&own, f.2, into));
    }
    fn values(before: &str, bytes: &[u8], into: &mut BTreeMap<String, (String, Vec<String>)>) {
        let parts = fields(bytes);
        let own = format!("{before}.{}", name(&parts, 1));
        let mut line = format!("={own}");
        for (_, _, value) in parts.iter().filter(|f| f.0 == 2) {
            let v = fields(value);
            write!(line, " {}:{}", v.iter().find(|x| x.0 == 2).map_or(0, |x| x.1), name(&v, 1)).unwrap();
        }
        into.insert(own, (line, Vec::new()));
    }
    let mut all = BTreeMap::new();
    for (_, _, file) in fields(described).into_iter().filter(|f| f.0 == 1) {
        let parts = fields(file);
        let package = format!(".{}", name(&parts, 2));
        parts.iter().filter(|f| f.0 == 4).for_each(|f| walk(&package, f.2, &mut all));
        parts.iter().filter(|f| f.0 == 5).for_each(|f| values(&package, f.2, &mut all));
    }
    let (mut out, mut next) = (String::new(), vec![".whatsapp.Message".to_owned()]);
    while let Some(one) = next.pop() {
        if let Some((line, leads)) = all.remove(&one) {
            out.push_str(&line);
            out.push('\n');
            next.extend(leads);
        }
    }
    out
}

fn main() {
    let described = Path::new("vendor/waproto/src/whatsapp.desc");
    println!("cargo:rerun-if-changed={}", described.display());
    let to = Path::new(&std::env::var("OUT_DIR").unwrap()).join("forms.txt");
    std::fs::write(to, forms(&std::fs::read(described).unwrap())).unwrap();
    let dist = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("web/dist");
    // Cargo looks again only at what is there. An empty folder is enough for it to notice the files later.
    let _ = std::fs::create_dir_all(&dist);
    println!("cargo:rerun-if-changed=web/dist");
    let mut all = Vec::new();
    files(&dist, &mut all);
    all.sort();
    let mut out = String::from("&[");
    for path in all.iter().filter(|p| !matches!(p.extension().and_then(|e| e.to_str()), Some("br" | "gz"))) {
        let name = path.strip_prefix(&dist).unwrap().to_string_lossy().replace('\\', "/");
        let packed = |end: &str| {
            let packed = PathBuf::from(format!("{}.{end}", path.display()));
            if packed.exists() { format!("Some(include_bytes!({packed:?}))") } else { "None".into() }
        };
        let (br, gzip) = (packed("br"), packed("gz"));
        write!(out, "File {{ name: {name:?}, plain: include_bytes!({path:?}), br: {br}, gzip: {gzip} }},").unwrap();
    }
    out.push(']');
    let to = Path::new(&std::env::var("OUT_DIR").unwrap()).join("web.rs");
    std::fs::write(to, out).unwrap();
}
