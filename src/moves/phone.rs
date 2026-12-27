//! The backup an Android phone makes of its own chats, `msgstore.db.crypt15`, opened with the 64-digit key of its owner.
//!
//! A short head names the cipher. After it comes the database, packed with zlib and locked with AES-256-GCM.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::Path;

use aes_gcm::aead::consts::U16;
use aes_gcm::aead::{AeadInOut, KeyInit};
use aes_gcm::{AesGcm, aes::Aes256};
use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use hmac::{Hmac, Mac};
use md5::{Digest, Md5};
use rusqlite::{Connection, Row};
use sha2::Sha256;

use super::gowa::{NUMBER, person};
use super::{Copy, Temporary, know, maybe};
use crate::engine::moved::{Earlier, earlier};
use crate::engine::{Known, Past, PastChat};

/// The whole file is held in memory while it is opened.
const LARGEST: u64 = 8 << 30;

/// The head has about 130 bytes.
const LONGEST_HEAD: usize = 4096;

/// What such a backup holds for one number.
pub struct Phone {
    pub past: Past,
    /// Messages of a kind that is not read from a backup: places, contacts, polls, calls.
    pub left: usize,
    /// The last digits of the number that made it, when the backup says so.
    pub ends: Option<String>,
}

/// Reads the 64 digits as a person writes them down, with spaces or dashes.
pub fn key(written: &str) -> Result<[u8; 32]> {
    let digits: String = written.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    let mut key = [0; 32];
    if hex::decode_to_slice(&digits, &mut key).is_err() {
        let n = digits.chars().count();
        bail!("The key has 64 characters, 0 to 9 and a to f. This one has {n}, or other characters.");
    }
    Ok(key)
}

/// `own` is the number the backup goes to, and `hidden` the number behind every hidden id it knows already.
pub fn read(
    file: &Path,
    key: &[u8; 32],
    scratch: &Path,
    own: &str,
    mut hidden: HashMap<String, String>,
) -> Result<Phone> {
    let (packed, ends) = unlock(load(file)?, key)?;
    let db = unpack(packed, file, scratch)?;
    let (past, left) = history(&db, own, &mut hidden)?;
    Ok(Phone { past, left, ends })
}

fn load(path: &Path) -> Result<Vec<u8>> {
    let file = std::fs::File::open(path).with_context(|| format!("{} cannot be opened", path.display()))?;
    let about = file.metadata()?;
    ensure!(about.is_file(), "{} is not a file.", path.display());
    ensure!(about.len() <= LARGEST, "{} is larger than 8 GB, which is more than WavePost opens.", path.display());
    let mut bytes = Vec::with_capacity(about.len() as usize);
    file.take(LARGEST).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// A number as protobuf writes it: seven bits a byte, the smallest first.
fn varint(bytes: &mut &[u8]) -> Option<u64> {
    let mut n = 0;
    for place in 0..10 {
        let (first, rest) = bytes.split_first()?;
        *bytes = rest;
        n |= u64::from(first & 127).checked_shl(place * 7)?;
        if *first < 128 {
            return Some(n);
        }
    }
    None
}

/// The parts of a protobuf message that hold bytes, by their number. Nothing when it is no such message.
fn parts(mut bytes: &[u8]) -> Option<HashMap<u64, &[u8]>> {
    let mut found = HashMap::new();
    while !bytes.is_empty() {
        let tag = varint(&mut bytes)?;
        let skip = match tag & 7 {
            0 => {
                varint(&mut bytes)?;
                continue;
            }
            1 => 8,
            2 => usize::try_from(varint(&mut bytes)?).ok()?,
            5 => 4,
            _ => return None,
        };
        let (part, rest) = bytes.split_at_checked(skip)?;
        found.insert(tag >> 3, part);
        bytes = rest;
    }
    Some(found)
}

/// Takes the lock off. What comes back is still packed, with the last digits of the number that made it.
fn unlock(mut file: Vec<u8>, key: &[u8; 32]) -> Result<(Vec<u8>, Option<String>)> {
    const OTHER: &str = "This is no crypt15 backup of WhatsApp. The file is called msgstore.db.crypt15.";
    let mut rest = &file[..];
    let size = varint(&mut rest).and_then(|n| usize::try_from(n).ok()).filter(|n| *n <= LONGEST_HEAD);
    let head = size.and_then(|n| rest.split_at_checked(n)).context(OTHER)?.0;
    let start = file.len() - rest.len() + head.len();
    let head = parts(head).context(OTHER)?;
    let Some(iv) = head.get(&3).and_then(|part| parts(part)?.get(&1).copied()) else {
        ensure!(
            !head.contains_key(&2),
            "This is a crypt14 backup, whose key only WhatsApp has. On the phone open Settings, Chats, Chat backup, \
             End-to-end encrypted backup, choose the 64-digit key and make a new backup."
        );
        bail!(OTHER);
    };
    let iv: [u8; 16] = iv.try_into().ok().context(OTHER)?;
    let ends = head.get(&4).and_then(|about| parts(about)?.get(&3).copied());
    let ends = ends.and_then(|e| std::str::from_utf8(e).ok()).filter(|e| !e.is_empty() && digits(e)).map(str::to_owned);

    // The sum at the end needs no key, so it tells a wrong key from a damaged file.
    let whole =
        file.len().checked_sub(16).filter(|end| *end >= start && Md5::digest(&file[..*end])[..] == file[*end..]);
    if let Some(end) = whole {
        file.truncate(end);
    }
    file.drain(..start);
    let cipher = AesGcm::<Aes256, U16>::new(&derived(key).into());
    if cipher.decrypt_in_place(&iv.into(), b"", &mut file).is_err() {
        ensure!(
            whole.is_none(),
            "This key does not open the backup. The file itself is whole, so look at the key again."
        );
        bail!("The backup is damaged or not complete. Copy it from the phone again.");
    }
    Ok((file, ends))
}

/// The key of the file, which WhatsApp makes from the one a person keeps: HKDF with SHA-256, one round.
fn derived(key: &[u8; 32]) -> [u8; 32] {
    let mac = |key: &[u8], text: &[u8]| -> [u8; 32] {
        let mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes a key of any length");
        mac.chain_update(text).finalize().into_bytes().into()
    };
    mac(&mac(&[0; 32], key), b"backup encryption\x01")
}

/// Unpacks the database into a folder of its own, which goes away with it.
fn unpack(packed: Vec<u8>, path: &Path, scratch: &Path) -> Result<Copy> {
    const DAMAGED: &str = "The key fits, but the database inside the backup is damaged.";
    let folder = Temporary::new(scratch)?;
    let to = folder.0.join("msgstore.db");
    // Real ones grow three to six times. Without an end, a small file could fill the disk.
    let most = (packed.len() as u64).saturating_mul(50).max(256 << 20);
    let mut from = flate2::read::ZlibDecoder::new(&packed[..]).take(most);
    let mut first = Vec::new();
    from.by_ref()
        .take(16)
        .read_to_end(&mut first)
        .context("This backup holds no messages. Take msgstore.db.crypt15.")?;
    ensure!(first == b"SQLite format 3\0", "This backup holds no messages. Take msgstore.db.crypt15.");
    let mut file = std::fs::File::create(&to)?;
    file.write_all(&first)?;
    let mut block = vec![0; 1 << 16];
    loop {
        let n = from.read(&mut block).context(DAMAGED)?;
        if n == 0 {
            break;
        }
        file.write_all(&block[..n]).context("The unpacked backup does not fit on the disk")?;
    }
    ensure!(from.limit() > 0, "{DAMAGED}");
    let conn = Connection::open(&to)?;
    // The file comes from outside, so nothing written in its tables may run.
    conn.execute_batch("PRAGMA trusted_schema = OFF; PRAGMA cell_size_check = ON").context(DAMAGED)?;
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(())).context(DAMAGED)?;
    Ok(Copy { name: path.display().to_string(), server: false, busy: Vec::new(), conn, _folder: folder })
}

fn digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

/// People and groups by their row. Stories, channels and broadcast lists are left out.
fn addresses(db: &Copy, hidden: &mut HashMap<String, String>) -> Result<HashMap<i64, String>> {
    let mut found = HashMap::new();
    for (row, user, server) in db.all("jid", "WHERE ?1 = ''", "", |r| {
        let text = |column| maybe::<String>(r, column).unwrap_or_default();
        Ok((r.get::<_, i64>("_id")?, text("user"), text("server")))
    })? {
        let known = match server.as_str() {
            NUMBER | "lid" => digits(&user),
            "g.us" => user.bytes().all(|b| b.is_ascii_digit() || b == b'-'),
            _ => false,
        };
        if known && !user.is_empty() {
            found.insert(row, format!("{user}@{server}"));
        }
    }
    let pairs = db.all("jid_map", "WHERE ?1 = ''", "", |r| {
        Ok((maybe::<i64>(r, "lid_row_id").unwrap_or_default(), maybe::<i64>(r, "jid_row_id").unwrap_or_default()))
    })?;
    for (lid, number) in pairs {
        let user = |row, server| found.get(&row)?.strip_suffix(server)?.strip_suffix('@');
        if let (Some(lid), Some(number)) = (user(lid, "lid"), user(number, NUMBER)) {
            hidden.entry(lid.into()).or_insert_with(|| number.into());
        }
    }
    Ok(found)
}

/// The names people chose, as far as the backup has them, and the number behind each hidden id.
fn people(db: &Copy, all: &HashMap<i64, String>, hidden: &HashMap<String, String>) -> Result<Vec<Known>> {
    let names = db.all("lid_display_name", "WHERE ?1 = ''", "", |r| {
        let name = maybe::<String>(r, "display_name").filter(|n| !n.is_empty());
        Ok((maybe::<i64>(r, "lid_row_id").unwrap_or_default(), name))
    })?;
    let names: HashMap<i64, String> = names.into_iter().filter_map(|(row, name)| Some((row, name?))).collect();
    let mut people = Vec::new();
    for (row, lid) in all.iter().filter(|(_, id)| id.ends_with("@lid")) {
        let id = person(lid.clone(), hidden);
        let own_name = names.get(row).cloned();
        if id != *lid || own_name.is_some() {
            know(&mut people, Known { id, lid: Some(lid.clone()), own_name, ..Known::default() });
        }
    }
    Ok(people)
}

/// The kind of a file, from what WhatsApp calls its content. Two numbers of WhatsApp say more than that.
fn kind(number: i64, mime: &str) -> &'static str {
    match (number, mime.split('/').next().unwrap_or_default()) {
        (9, _) => "document",
        (20, _) => "sticker",
        (81, _) => "video_note",
        (_, "image") => "image",
        (_, "video") => "video",
        (_, "audio") if mime.contains("opus") => "ptt",
        (_, "audio") => "audio",
        _ => "document",
    }
}

fn history(db: &Copy, own: &str, hidden: &mut HashMap<String, String>) -> Result<(Past, usize)> {
    for (table, columns) in [
        ("jid", &["_id", "user", "server"][..]),
        ("chat", &["_id", "jid_row_id"]),
        (
            "message",
            &["chat_row_id", "from_me", "key_id", "sender_jid_row_id", "timestamp", "message_type", "text_data"],
        ),
    ] {
        for column in columns {
            ensure!(
                db.has_column(table, column)? && db.has(table)?,
                "The backup opened, but WhatsApp keeps its messages in other tables there than WavePost knows ({table}, \
                 {column}). Update WhatsApp on the phone, make a new backup, and look for an update of WavePost."
            );
        }
    }
    let all = addresses(db, hidden)?;
    let hidden = &*hidden;
    let at = |r: &Row, column| maybe::<i64>(r, column).map(|ms| ms / 1000).filter(|at| *at > 0);
    let of = |row: Option<i64>| row.and_then(|row| all.get(&row)).map(|id| person(id.clone(), hidden));

    let mut chats = BTreeMap::new();
    let mut unseen = HashSet::new();
    for (chat, is_hidden) in db
        .all("chat", "WHERE ?1 = ''", "", |r| {
            let Some(id) = of(maybe(r, "jid_row_id")) else { return Ok(None) };
            let chat = PastChat {
                id,
                name: maybe::<String>(r, "subject").filter(|n| !n.is_empty()),
                last_at: at(r, "sort_timestamp"),
                archived: maybe(r, "archived").unwrap_or_default(),
                disappearing: maybe(r, "ephemeral_expiration").unwrap_or_default(),
                ..PastChat::default()
            };
            Ok(Some((chat, maybe(r, "hidden").unwrap_or_default())))
        })?
        .into_iter()
        .flatten()
    {
        if is_hidden {
            unseen.insert(chat.id.clone());
        }
        chats.entry(chat.id.clone()).or_insert(chat);
    }

    // A table or column that this version of WhatsApp does not have is read as empty.
    let mut fields = String::new();
    let mut joins = String::new();
    for (table, short, columns) in [
        (
            "message_media",
            "f",
            &[
                "mime_type",
                "media_name",
                "media_caption",
                "message_url",
                "direct_path",
                "media_key",
                "file_hash",
                "enc_file_hash",
                "file_length",
            ][..],
        ),
        ("message_quoted", "q", &["key_id"]),
    ] {
        if db.has(table)? && db.has_column(table, "message_row_id")? && db.has_column("message", "_id")? {
            joins += &format!(" LEFT JOIN {table} {short} ON {short}.message_row_id = m._id");
            for column in columns {
                if db.has_column(table, column)? {
                    fields += &format!(", {short}.{column} AS {short}_{column}");
                }
            }
        }
    }
    let sql = format!(
        "SELECT m.key_id, m.from_me, m.timestamp, m.message_type, m.text_data, m.sender_jid_row_id, c.jid_row_id{fields}
         FROM message m JOIN chat c ON c._id = m.chat_row_id{joins}"
    );
    let (mut messages, mut left) = (Vec::new(), 0);
    let mut query = db.prepare(&sql).context("read message")?;
    let mut rows = query.query([])?;
    while let Some(r) = rows.next().context("The key fits, but the database inside the backup is damaged")? {
        let text = |column| maybe::<String>(r, column).filter(|t| !t.is_empty());
        let hash = |column| base64::engine::general_purpose::STANDARD.decode(text(column)?).ok();
        let (Some(id), Some(chat), Some(at)) = (text("key_id"), of(maybe(r, "jid_row_id")), at(r, "timestamp")) else {
            continue;
        };
        let number = maybe::<i64>(r, "message_type").unwrap_or_default();
        // Notes of WhatsApp itself, such as who joined, and messages that were deleted.
        if [7, 15].contains(&number) {
            continue;
        }
        let kind = text("f_mime_type").map(|mime| kind(number, &mime));
        let words = text("text_data");
        // The other kinds keep only a part of themselves in the text, if anything.
        if kind.is_none() && (number != 0 || words.is_none()) {
            left += usize::from(number != 0);
            continue;
        }
        let from_me = maybe(r, "from_me").unwrap_or_default();
        let sender = match from_me {
            true => own.to_owned(),
            false if chat.ends_with("@g.us") => of(maybe(r, "sender_jid_row_id")).unwrap_or_default(),
            false => chat.clone(),
        };
        let message = earlier(Earlier {
            id,
            chat,
            sender,
            from_me,
            at,
            text: text("f_media_caption").filter(|_| kind.is_some()).or(words),
            kind: kind.map(str::to_owned),
            file_name: text("f_media_name"),
            url: text("f_message_url"),
            path: text("f_direct_path"),
            key: maybe::<Vec<u8>>(r, "f_media_key").filter(|k| !k.is_empty()),
            sha256: hash("f_file_hash"),
            sealed_sha256: hash("f_enc_file_hash"),
            size: maybe::<i64>(r, "f_file_length").and_then(|n| u64::try_from(n).ok()).unwrap_or_default(),
        });
        let Some(mut message) = message else { continue };
        message.reply_to = text("q_key_id");
        unseen.remove(&message.chat);
        messages.push(message);
    }
    chats.retain(|id, _| !unseen.contains(id));
    // A chat under a hidden id and under its number is one chat, and may hold the same message.
    messages.sort_by(|a, b| (&a.chat, &a.id).cmp(&(&b.chat, &b.id)));
    messages.dedup_by(|a, b| a.chat == b.chat && a.id == b.id);
    let people = people(db, &all, hidden)?;
    Ok((Past { chats: chats.into_values().collect(), messages, people, ..Past::default() }, left))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [7; 32];
    const OWN: &str = "6281200000001@s.whatsapp.net";
    const TABLES: &str = "
        CREATE TABLE jid (_id INTEGER PRIMARY KEY, user TEXT, server TEXT);
        CREATE TABLE jid_map (lid_row_id INTEGER PRIMARY KEY, jid_row_id INTEGER);
        CREATE TABLE lid_display_name (lid_row_id INTEGER PRIMARY KEY, display_name TEXT);
        CREATE TABLE chat (_id INTEGER PRIMARY KEY, jid_row_id INTEGER, hidden INTEGER, subject TEXT, archived INTEGER,
            sort_timestamp INTEGER, ephemeral_expiration INTEGER);
        CREATE TABLE message (_id INTEGER PRIMARY KEY, chat_row_id INTEGER, from_me INTEGER, key_id TEXT,
            sender_jid_row_id INTEGER, timestamp INTEGER, message_type INTEGER, text_data TEXT);
        CREATE TABLE message_media (message_row_id INTEGER PRIMARY KEY, mime_type TEXT, media_caption TEXT);
        CREATE TABLE message_quoted (message_row_id INTEGER PRIMARY KEY, key_id TEXT);
        INSERT INTO jid VALUES (1, '6281200000002', 's.whatsapp.net'), (2, '900000000000002', 'lid'),
            (3, '120363000000000001', 'g.us'), (4, 'status', 'broadcast'), (5, '6281200000003', 's.whatsapp.net');
        INSERT INTO jid_map VALUES (2, 1);
        INSERT INTO lid_display_name VALUES (2, 'Ana');
        INSERT INTO chat VALUES (1, 2, 0, NULL, 1, 1790000005000, 0), (2, 3, 0, 'Team', 0, 1790000009000, 86400),
            (3, 4, 0, NULL, 0, 1, 0), (4, 5, 1, NULL, 0, 1, 0);
        INSERT INTO message VALUES (1, 1, 0, 'A1', 0, 1790000001999, 0, 'Hello'), (2, 1, 1, 'A2', 0, 1790000002000, 0, 'Yes'),
            (3, 2, 0, 'A3', 2, 1790000003000, 1, NULL), (4, 3, 0, 'A4', 1, 1790000004000, 0, 'A story'),
            (5, 2, 0, 'A5', 1, 1790000005000, 7, NULL), (6, 2, 0, 'A6', 1, 1790000006000, 5, NULL);
        INSERT INTO message_media VALUES (3, 'image/jpeg', 'The view');
        INSERT INTO message_quoted VALUES (2, 'A1');";

    fn field(number: u8, bytes: &[u8]) -> Vec<u8> {
        [&[number << 3 | 2, bytes.len() as u8], bytes].concat()
    }

    /// Locks these bytes the way the phone does. `cipher` is the part of the head that names it.
    fn locked(inside: &[u8], cipher: u8) -> Vec<u8> {
        let mut packed = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        packed.write_all(inside).unwrap();
        let mut text = packed.finish().unwrap();
        AesGcm::<Aes256, U16>::new(&derived(&KEY).into()).encrypt_in_place(&[9; 16].into(), b"", &mut text).unwrap();
        // A long version makes the size of the head take two bytes, as in real ones.
        let about = [field(1, &[b'2'; 100]), field(3, b"01")].concat();
        let head = [vec![8, 1], field(cipher, &field(1, &[9; 16])), field(4, &about)].concat();
        let mut file = [vec![head.len() as u8 | 128, 1], head, text].concat();
        assert!((128..256).contains(&(file.len().min(200))));
        let sum = Md5::digest(&file);
        file.extend_from_slice(&sum);
        file
    }

    fn database(tables: &str) -> Vec<u8> {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("made.db");
        Connection::open(&path).unwrap().execute_batch(tables).unwrap();
        std::fs::read(path).unwrap()
    }

    fn opened(file: &[u8], key: &[u8; 32]) -> Result<Phone> {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("msgstore.db.crypt15");
        std::fs::write(&path, file).unwrap();
        let read = read(&path, key, folder.path(), OWN, HashMap::new());
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1, "the unpacked copy is gone");
        read
    }

    fn fails(file: &[u8], key: &[u8; 32]) -> String {
        format!("{:#}", opened(file, key).err().expect("this must not open"))
    }

    #[test]
    fn chats_and_messages_of_a_phone() {
        let phone = opened(&locked(&database(TABLES), 3), &KEY).unwrap();
        assert_eq!((phone.left, phone.ends.as_deref()), (1, Some("01")));
        let (ana, team) = ("6281200000002@s.whatsapp.net", "120363000000000001@g.us");
        let chats: Vec<_> = phone.past.chats.iter().map(|c| (c.id.as_str(), c.name.as_deref(), c.archived)).collect();
        assert_eq!(chats, [(team, Some("Team"), false), (ana, None, true)]);
        assert_eq!((phone.past.chats[0].disappearing, phone.past.chats[1].last_at), (86400, Some(1790000005)));
        let people: Vec<_> = phone.past.people.iter().map(|p| (p.id.as_str(), p.own_name.as_deref())).collect();
        assert_eq!(people, [(ana, Some("Ana"))]);
        let mut messages = phone.past.messages;
        messages.sort_by_key(|m| m.at);
        let short: Vec<_> = messages.iter().map(|m| (&*m.id, &*m.chat, &*m.sender, m.from_me, m.at)).collect();
        assert_eq!(
            short,
            [
                ("A1", ana, ana, false, 1790000001),
                ("A2", ana, OWN, true, 1790000002),
                ("A3", team, ana, false, 1790000003)
            ]
        );
        assert_eq!(messages[0].content.text(), Some("Hello"));
        assert_eq!(messages[1].reply_to.as_deref(), Some("A1"));
        assert_eq!((messages[2].content.kind(), messages[2].content.text()), ("image", Some("The view")));
    }

    #[test]
    fn a_wrong_key_and_a_damaged_file_are_told_apart() {
        let mut file = locked(&database(TABLES), 3);
        assert!(fails(&file, &[8; 32]).contains("This key does not open the backup"));
        let middle = file.len() / 2;
        file[middle] ^= 1;
        assert!(fails(&file, &KEY).contains("damaged or not complete"));
    }

    #[test]
    fn other_files_say_what_they_are() {
        assert!(fails(&locked(b"", 2), &KEY).contains("crypt14"));
        assert!(fails(&locked(b"PK and stickers in a zip", 3), &KEY).contains("holds no messages"));
        assert!(fails(&locked(&database("CREATE TABLE messages (_id INTEGER)"), 3), &KEY).contains("other tables"));
        let cut = database(TABLES);
        assert!(fails(&locked(&cut[..cut.len() / 2], 3), &KEY).contains("damaged"));
    }

    #[test]
    fn no_hostile_file_ends_the_program() {
        let file = locked(b"x", 3);
        for end in 0..file.len() {
            fails(&file[..end], &KEY);
        }
        for bytes in [&[255; 64][..], &[0], &[0; 40], &[2, 26, 255], b"SQLite format 3\0"] {
            fails(bytes, &KEY);
        }
        let mut file = file;
        for place in 0..file.len() - 16 {
            file[place] ^= 255;
            fails(&file, &KEY);
            file[place] ^= 255;
        }
    }

    #[test]
    fn a_key_as_people_write_it() {
        assert_eq!(key(&"0707 0707-".repeat(8)).unwrap(), KEY);
        for wrong in ["", "07", &"g".repeat(64), &"0".repeat(65), &"é".repeat(32)] {
            assert!(key(wrong).is_err());
        }
    }
}
