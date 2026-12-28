//! With a hundred thousand messages a list is as quick as with ten, because each question to the database has an index.

use std::collections::BTreeMap;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

use rusqlite::ffi;
use serde_json::{Value, json};
use wavepost::core::now;

use crate::common::Api;
use crate::content::{received, words};

/// Every question any gateway of these tests asked, with the file it went to and how often its plan was made again.
static ASKED: Mutex<BTreeMap<(String, String), c_int>> = Mutex::new(BTreeMap::new());

unsafe extern "C" fn heard(_: c_uint, _: *mut c_void, statement: *mut c_void, _: *mut c_void) -> c_int {
    unsafe {
        let statement = statement.cast::<ffi::sqlite3_stmt>();
        let text = CStr::from_ptr(ffi::sqlite3_sql(statement)).to_string_lossy().into_owned();
        let file = ffi::sqlite3_db_filename(ffi::sqlite3_db_handle(statement), c"main".as_ptr());
        let file = if file.is_null() { String::new() } else { CStr::from_ptr(file).to_string_lossy().into_owned() };
        let again = ffi::sqlite3_stmt_status(statement, ffi::SQLITE_STMTSTATUS_REPREPARE, 0);
        let mut asked = ASKED.lock().unwrap();
        let most = asked.entry((text, file)).or_default();
        *most = again.max(*most);
    }
    0
}

unsafe extern "C" fn listen(db: *mut ffi::sqlite3, _: *mut *mut c_char, _: *const ffi::sqlite3_api_routines) -> c_int {
    unsafe { ffi::sqlite3_trace_v2(db, ffi::SQLITE_TRACE_STMT as c_uint, Some(heard), std::ptr::null_mut()) }
}

#[tokio::test]
async fn no_list_reads_a_whole_table_or_plans_twice() {
    unsafe { rusqlite::auto_extension::register_auto_extension(listen).unwrap() };
    let mut api = Api::linked().await;
    let friend = "6281234567890";
    for n in 0..5 {
        api.whatsapp.deliver("shop", received(&format!("M{n}"), words("Bread"), None)).await.unwrap();
    }
    let text = json!({ "to": friend, "text": "Yes", "wait_seconds": 5 });
    let mine = api.call("messages.send_text", text).await["id"].clone();
    let hook = api.call("webhooks.create", json!({ "url": "http://127.0.0.1:9/hook" })).await["id"].clone();
    let today = now();
    let lists: [(&str, Value); 30] = [
        ("messages.list", json!({})),
        ("messages.list", json!({ "count": true })),
        ("messages.list", json!({ "chat": friend })),
        ("messages.list", json!({ "chat": friend, "since": today - 60, "until": today })),
        ("messages.list", json!({ "since": today - 60, "until": today })),
        ("messages.list", json!({ "state": "failed" })),
        ("messages.list", json!({ "from_me": true })),
        ("messages.list", json!({ "with_files": true })),
        ("messages.list", json!({ "query": "bread" })),
        ("messages.list", json!({ "offset": 3 })),
        ("messages.list", json!({ "chat": friend, "query": "bread" })),
        ("messages.search", json!({ "query": "bread" })),
        ("messages.get", json!({ "id": "M1" })),
        ("messages.story", json!({ "id": "M1" })),
        ("chats.list", json!({})),
        ("chats.list", json!({ "kind": "group" })),
        ("chats.list", json!({ "unread": true })),
        ("chats.list", json!({ "archived": true })),
        ("chats.list", json!({ "pinned": true })),
        ("contacts.list", json!({})),
        ("calls.list", json!({})),
        ("events.list", json!({ "after": 0 })),
        ("messages.receipts", json!({ "id": mine })),
        ("webhooks.deliveries", json!({ "id": hook })),
        ("devices.list", json!({})),
        ("devices.get", json!({})),
        ("devices.health", json!({})),
        ("server.metrics", json!({})),
        ("blasts.list", json!({})),
        ("follow_ups.list", json!({})),
    ];
    let count = lists.len();
    for (name, input) in lists.iter().chain(&lists) {
        api.call(name, input.clone()).await;
    }
    let file = api.folder().join("wavepost.db").canonicalize().unwrap();
    let asked: Vec<(String, c_int)> = {
        let all = ASKED.lock().unwrap();
        let here = all.iter().filter(|((_, f), _)| std::path::Path::new(f) == file);
        here.map(|((text, _), again)| (text.clone(), *again)).collect()
    };
    assert!(asked.len() > count, "{count} lists asked only {} questions", asked.len());
    // Making a plan costs many times what the answer does.
    // The search inside SQLite asks its own questions, and makes them again when a table is new.
    let ours = asked.iter().filter(|(text, _)| !text.contains("'main'.'words_"));
    let twice = ours.filter(|(_, again)| *again > 0).map(|(text, _)| text.as_str()).collect::<Vec<_>>();
    assert!(twice.is_empty(), "{} of {} were planned again:\n{}", twice.len(), asked.len(), twice.join("\n"));
    let db = rusqlite::Connection::open(&file).unwrap();
    let mut slow = Vec::new();
    for text in
        asked.iter().map(|(text, _)| text).filter(|t| !t.starts_with("--") && !t.to_uppercase().starts_with("PRAGMA"))
    {
        let Ok(mut plan) = db.prepare(&format!("EXPLAIN QUERY PLAN {text}")) else { continue };
        let steps = plan.raw_query().mapped(|r| r.get::<_, String>(3)).flatten().collect::<Vec<_>>();
        // Everything of one number is as good as the whole table when there is one number.
        let large = |step: &str| {
            let all = ["messages", "events", "deliveries", "steps"];
            // These hold only what waits, what failed and what became of the connection.
            let small = ["messages_queue", "messages_refused", "events_device"].iter().any(|i| step.contains(i));
            let whole = |t: &&str| {
                step == format!("SCAN {t}")
                    || step.starts_with(&format!("SEARCH {t} USING INDEX {t}_")) && step.ends_with("(device_id=?)")
            };
            !small && all.iter().any(whole)
        };
        // An index gives a page in its order. Without one everything is read and sorted first.
        let sorts = steps.iter().any(|s| s.contains("ORDER BY"));
        let bounded = !sorts && text.contains("LIMIT");
        if !bounded && steps.iter().any(|s| large(s)) {
            slow.push(format!(
                "{}\n    {}",
                text.split_whitespace().collect::<Vec<_>>().join(" "),
                steps.join("\n    ")
            ));
        }
    }
    assert!(slow.is_empty(), "{} of {} questions:\n{}", slow.len(), asked.len(), slow.join("\n"));
}
