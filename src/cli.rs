//! What the program does besides running: `check`, `move` for numbers of another gateway, and `history` for the backup
//! of a phone.

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use rusqlite::OptionalExtension;

use crate::core::{Core, Settings};
use crate::engine::Engine;
use crate::former;
use crate::moves::{self, Address, Old, Place, counted, phone};
use crate::people::keep_past;
use crate::settings;
use crate::store::Store;

const HELP: &str = "Moves the numbers of another gateway here, without a new QR code.

  wavepost move [folder] [address...] [--dry-run] [--yes] [--untested] [--stopped]
  wavepost move back device folder [--dry-run] [--yes] [--stopped]

  folder      Where the other gateway keeps its data, or the name of its container. Leave it
              out and WavePost looks for it, also in Docker.
  address     A PostgreSQL database it uses: postgres://user:password@host:5432/database
              Leave it out when the settings in the folder name it. Without a password in it,
              WavePost takes the one in PGPASSWORD.
  --dry-run   Show what would come along and change nothing.
  --yes       Do not ask.
  --untested  Move also when the other gateway is newer than WavePost was tested with, or when
              no key of a number can be read.
  --stopped   The old gateway is stopped, and whoever still uses its database is another
              program.

What the old gateway keeps is only read. It moves GOWA, WuzAPI, Evolution Go, Evolution API, WAHA
and OpenWA. When a gateway runs a browser, as WPPConnect Server does, each of its numbers needs one
QR code here. Everything else comes along.

`move back` returns a number to the gateway it came from, with its keys as they are now. Stop both
programs first. It works for a gateway that keeps its keys in SQLite. The number stays here, stopped.";

const HISTORY: &str = "Puts the chats of an Android phone into the history of a number that is linked here.

  wavepost history <device> <file> [--dry-run] [--yes] [--other-number]

  device          The name of the number in WavePost.
  file            msgstore.db.crypt15 from the phone, in
                  Android/media/com.whatsapp/WhatsApp/Databases
  --dry-run       Show what the backup holds and change nothing.
  --yes           Do not ask.
  --other-number  Take it also when the backup was made by another number.

WhatsApp shows the 64-digit key when you turn on the end-to-end encrypted backup. WavePost asks
for it, or takes it from WAVEPOST_BACKUP_KEY. Stop WavePost first. The file is only read, the link
with WhatsApp is not touched, and a message that is here already is not stored again.";

/// Another gateway in a folder near this one.
fn near() -> Option<Place> {
    let folders = [
        ".",
        "..",
        "gowa",
        "../gowa",
        "go-whatsapp-web-multidevice",
        "../go-whatsapp-web-multidevice",
        "wuzapi",
        "../wuzapi",
        "evolution-go",
        "../evolution-go",
    ];
    folders.iter().find_map(|folder| Place::near(Path::new(folder)))
}

/// Whether `wavepost move` would find another gateway without being told where.
pub(crate) fn has_other() -> bool {
    !moves::containers().is_empty() || near().is_some()
}

/// Finds the other gateway: the named places, else one in Docker, else one near this folder.
fn find(named: &[&str], scratch: &Path) -> Result<Old> {
    if let [name] = named
        && !Address::is(name)
        && !Path::new(name).exists()
    {
        let is = |place: &Place| place.container.as_ref().is_some_and(|c| c.0 == *name);
        let place = moves::containers().into_iter().find(is);
        return moves::read(
            place.with_context(|| format!("There is no folder and no gateway in Docker named {name}."))?,
            scratch,
        );
    }
    if !named.is_empty() {
        return moves::read(Place::named(named)?, scratch);
    }
    let mut found = moves::containers();
    if found.len() > 1 {
        let name = |place: &Place| place.container.as_ref().map(|c| c.0.clone()).unwrap_or_default();
        // An address on the command line would show its password, so a container is chosen by its name.
        let list: Vec<_> = found.iter().map(|c| format!("  wavepost move {}   ({c})", name(c))).collect();
        bail!("There is more than one gateway in Docker. Choose one:\n{}", list.join("\n"));
    }
    if let Some(place) = found.pop() {
        return moves::read(place, scratch);
    }
    match near() {
        Some(place) => moves::read(place, scratch),
        None => bail!("WavePost found no other gateway here. Name its folder: wavepost move /path/to/gowa"),
    }
}

pub(crate) fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let parts: Vec<&str> = digits.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap()).collect();
    parts.join(",")
}

fn show(old: &Old, out: &mut impl Write) -> Result<()> {
    writeln!(out, "Found {} in {}\n", old.name, old.place)?;
    writeln!(out, "  {:<16} {:<20} {:>7} {:>10}  Without a new QR code", "Number", "Name", "Chats", "Messages")?;
    for n in &old.numbers {
        let (chats, messages) = (grouped(n.past.chats.len()), grouped(n.past.messages.len()));
        let name: String = n.keys.name.chars().take(20).collect();
        let how = if n.unlinked { "one QR code" } else { "yes" };
        writeln!(out, "  {:<16} {name:<20} {chats:>7} {messages:>10}  {how}", n.called())?;
    }
    for n in &old.numbers {
        let (conversations, writers) = n.unreadable();
        if conversations + writers > 0 {
            let of = format!("{conversations} of {}", counted(n.conversations(), "conversation"));
            let lost = [(conversations, of), (writers, counted(writers, "group writer"))];
            let lost: Vec<_> = lost.into_iter().filter(|(n, _)| *n > 0).map(|(_, what)| what).collect();
            writeln!(out, "\n{}: the keys of {} cannot be read.", n.phone(), lost.join(" and "))?;
            writeln!(out, "Those people get new keys with their next message.")?;
        }
    }
    let webhooks: usize = old.numbers.iter().map(|n| usize::from(n.webhook.is_some()) + n.more_webhooks.len()).sum();
    let has = |name: &str| old.settings.iter().find(|(n, _)| *n == name);
    let mut along = Vec::new();
    if let Some((_, logins)) = has("WAVEPOST_BASIC_AUTH") {
        along.push(format!("{} for the API", counted(settings::logins(logins).len(), "login")));
    }
    let tokens = old.numbers.iter().filter(|n| n.token.is_some()).count();
    if tokens > 0 {
        along.push(format!("{}, now an API key for its own number", counted(tokens, "token")));
    }
    if webhooks > 0 {
        along.push(format!("{} of its own numbers", counted(webhooks, "webhook")));
    }
    if has("WAVEPOST_WEBHOOK").is_some() {
        along.push("the webhook of all numbers".into());
    }
    if let Some((_, listen)) = has("WAVEPOST_LISTEN") {
        along.push(format!("the address {listen}"));
    }
    let plans = old.numbers.iter().map(|n| n.plans.len()).sum();
    if plans > 0 {
        along.push(counted(plans, "text message") + " for later");
    }
    if !along.is_empty() {
        writeln!(out, "\nAlso comes along: {}.", along.join(", "))?;
    }
    if !old.left.is_empty() {
        writeln!(out, "\nDoes not come along:")?;
        old.left.iter().try_for_each(|what| writeln!(out, "  - {what}"))?;
    }
    if old.numbers.iter().any(|n| !n.unlinked) {
        writeln!(
            out,
            "\nThe old gateway keeps everything. Do not start a moved number there again by itself.\nTo return one to a gateway with SQLite, run: wavepost move back. Otherwise it needs a new QR code."
        )?;
    }
    if old.numbers.iter().any(|n| n.unlinked) {
        writeln!(
            out,
            "\nA browser keeps its keys to itself, so a number from there gets a link of its own here with one QR code.\nThe old link goes on until you stop {}.",
            old.name
        )?;
    }
    let doubts = old.doubts();
    if !doubts.is_empty() {
        writeln!(out, "\nThis move could lose something:")?;
        doubts.iter().try_for_each(|why| writeln!(out, "  - {why}"))?;
        writeln!(out, "Look for an update of WavePost first. To move anyway, add --untested.")?;
    }
    Ok(())
}

/// `wavepost move back`. The number stops here first, because two programs must never use the same keys.
pub(crate) async fn back(args: &[String], data: &Path, engine: Arc<dyn Engine>) -> Result<()> {
    let flag = |name: &str| args.iter().any(|a| a == name);
    let named: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
    let [device, to @ ..] = &named[..] else { bail!("name the device and the folder of the old gateway\n\n{HELP}") };
    if to.is_empty() {
        bail!("name the folder of the old gateway: wavepost move back {device} /path/to/gowa");
    }
    let _alone = crate::store::alone(data).context("stop WavePost first, because it may still use this number")?;
    let store = Store::open(&former::database(data)?)?;
    let wanted = (*device).to_owned();
    let (id, session): (String, i32) = store
        .read(move |c| {
            c.query_row("SELECT id, session FROM devices WHERE id = ?1", [wanted], |r| Ok((r.get(0)?, r.get(1)?)))
        })
        .await
        .with_context(|| format!("there is no device \"{device}\" here"))?;
    let old = find(to, data)?;
    let keys = moves::back::current(&*engine, session, data).await?;
    let file = moves::back::ready(&old, &keys.jid, flag("--stopped"))?;
    let conversations = counted(keys.sessions.len(), "conversation");
    println!("{device} goes back to {} with the keys of {conversations}.\n  {}", old.name, file.display());
    println!("Messages and settings from here do not go along. The number stays here, stopped.");
    if flag("--dry-run") {
        return Ok(());
    }
    if !flag("--yes") {
        if !std::io::stdin().is_terminal() {
            bail!("add --yes to move without being asked");
        }
        print!("\nMove back now? [Y/n] ");
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().lock().read_line(&mut answer)?;
        if !["", "y", "yes"].contains(&answer.trim().to_lowercase().as_str()) {
            println!("Nothing was changed.");
            return Ok(());
        }
        // Somebody may have started it while the question stood there.
        moves::back::ready(&old, &keys.jid, flag("--stopped"))?;
    }
    let own = id.clone();
    let sql = "INSERT OR IGNORE INTO stopped (device_id, at) VALUES (?1, ?2)";
    let new = store.write(move |c| c.execute(sql, rusqlite::params![own, crate::core::now()])).await?;
    let done = match moves::back::write(&keys, &file) {
        Ok(done) => done,
        Err(e) => {
            // Nothing went there, so the number can go on here.
            if new > 0 {
                store.write(move |c| c.execute("DELETE FROM stopped WHERE device_id = ?1", [id])).await?;
            }
            return Err(e);
        }
    };
    println!("\nDone. {} went back. Start {} now.", counted(done.conversations, "conversation"), old.name);
    if done.anew > 0 {
        println!("{} will start with new keys.", counted(done.anew, "conversation"));
    }
    println!("Its file as it was before: {}", done.copy.display());
    println!("Do not start {device} here again. WhatsApp ends a link that two programs use at once.");
    Ok(())
}

/// `wavepost move`. `engine` holds the sessions of this gateway.
pub async fn moving(args: &[String], data: &Path, engine: Arc<dyn Engine>, settings: Settings) -> Result<()> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if args.first().is_some_and(|a| a == "back") {
        return back(&args[1..], data, engine).await;
    }
    let flag = |name: &str| args.iter().any(|a| a == name);
    let named: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
    let old = find(&named, data)?;
    let mut out = std::io::stdout();
    show(&old, &mut out)?;
    if old.numbers.is_empty() {
        println!("\nNo number is linked there, so there is nothing to move.");
        return Ok(());
    }
    let container = old.place.container.as_ref();
    let open = old.place.folder.as_deref().and_then(moves::in_use) == Some(true);
    let busy = !old.busy.is_empty() && !flag("--stopped");
    // A number that gets a new link shares no keys with the old gateway, so that one may run until its code is scanned.
    let shares = old.numbers.iter().any(|n| !n.unlinked);
    if shares && (container.is_some_and(|c| c.1) || open || busy) {
        let how =
            container.map_or_else(|| "Stop its program or service.".into(), |c| format!("Run: docker stop {}", c.0));
        let why = format!("{} still runs. WhatsApp ends a link that two programs use at once.", old.name);
        println!("\n{why}\n{how}\nThen run this command again.");
        if busy {
            println!("\nOpen connections to {}", old.busy.join("\nOpen connections to "));
            println!("If they belong to another program, stop {} and add --stopped.", old.name);
        }
        if flag("--dry-run") {
            return Ok(());
        }
        bail!("nothing was moved");
    }
    if shares && container.is_none() && !old.place.servers.is_empty() {
        println!("\nA database does not always tell whether {} still runs. Stop it before you go on.", old.name);
    }
    if flag("--dry-run") {
        return Ok(());
    }
    if !old.doubts().is_empty() && !flag("--untested") {
        bail!("nothing was moved");
    }
    if !flag("--yes") {
        if !std::io::stdin().is_terminal() {
            bail!("add --yes to move without being asked");
        }
        print!("\nMove now? [Y/n] ");
        out.flush()?;
        let mut answer = String::new();
        std::io::stdin().lock().read_line(&mut answer)?;
        if !["", "y", "yes"].contains(&answer.trim().to_lowercase().as_str()) {
            println!("Nothing was changed.");
            return Ok(());
        }
    }
    let _alone = crate::store::alone(data).context("stop WavePost first, because it may still use these numbers")?;
    let core = Core::start(Store::open(&former::database(data)?)?, engine, settings).await?;
    println!();
    let mut failed = 0;
    let mut waiting = Vec::new();
    for number in old.numbers {
        let (id, phone, unlinked) = (number.id.clone(), number.called().to_owned(), number.unlinked);
        let result = match core.take(number).await {
            Ok(moved) if !unlinked => core.reconnect(&id).await.map(|()| moved),
            other => other,
        };
        match result {
            Ok(_) if unlinked => {
                println!("  {phone}: everything around it is here. It waits for its QR code.");
                waiting.push(id);
            }
            Ok(moved) => {
                let online = tokio::time::timeout(Duration::from_secs(30), async {
                    while !core.is_online(&id) {
                        // WhatsApp may also answer that it knows this link no more.
                        if core.is_linked(&id).is_ok_and(|linked| !linked) {
                            return "refused";
                        }
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                    "connected to WhatsApp"
                });
                let state = online.await.unwrap_or("moved");
                let kept = counted(moved.messages, "message");
                if state == "refused" {
                    failed += 1;
                    println!(
                        "  {phone}: WhatsApp ended this link before the move, or the phone did. Its chats are here."
                    );
                    println!("    Link it again with a QR code.");
                    continue;
                }
                println!(
                    "  {phone}: {state}, with {kept} and the keys of {}.",
                    counted(moved.conversations, "conversation")
                );
                if state == "moved" {
                    println!("    WhatsApp has not answered yet. WavePost tries again when it starts.");
                }
                if moved.plans > 0 {
                    println!("    {} for later will be sent from here.", counted(moved.plans, "text message"));
                }
                if moved.unreadable > 0 {
                    let records = counted(moved.unreadable, "key record");
                    println!("    {records} could not be read. Those people get new keys with their next message.");
                }
            }
            Err(e) => {
                failed += 1;
                println!("  {phone}: not moved. {e}");
            }
        }
    }
    anyhow::ensure!(core.hang_up().await, "Some connections did not finish saving their state after the move");
    settings::keep(data, &old.settings)?;
    if failed > 0 {
        bail!("{} not moved", counted(failed, "number"));
    }
    println!("\nDone. Now start WavePost. Logins and device names are the same as before.");
    if !waiting.is_empty() {
        println!("Then open the dashboard, choose Link it now and scan one QR code for {}.", waiting.join(", "));
        println!("Stop {} after that, or your app hears of every message twice.", old.name);
    }
    if !old.left.is_empty() {
        println!("Look at the list above for what you still have to set.");
    }
    Ok(())
}

/// `wavepost history`. It opens the database of messages, and never the one with the keys of the numbers.
pub async fn history(args: &[String], data: &Path) -> Result<()> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HISTORY}");
        return Ok(());
    }
    let flags = ["--dry-run", "--yes", "--other-number"];
    if let Some(other) = args.iter().find(|a| a.starts_with('-') && !flags.contains(&a.as_str())) {
        bail!("There is no option {other}. `wavepost history --help` shows what there is.");
    }
    let flag = |name: &str| args.iter().any(|a| a == name);
    let named: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
    let [device, file] = named[..] else {
        bail!("Name the number and the backup: wavepost history <device> msgstore.db.crypt15");
    };
    let database = former::database(data)?;
    ensure!(database.is_file(), "There is no WavePost in {}. Name its folder with WAVEPOST_DATA.", data.display());
    crate::doctor::take_folder(data)?;
    let _alone = crate::store::alone(data)?;
    let store = Store::open(&database)?;
    let sql = "SELECT jid FROM devices WHERE id = ?1";
    let jid = store.read_now(|c| c.query_row(sql, [device], |r| r.get::<_, Option<String>>(0)).optional())?;
    let own = jid.with_context(|| format!("There is no device named {device} here."))?;
    let own = own.with_context(|| format!("{device} is not linked to a number yet. Link it first."))?;
    let hidden = store.read_now(|c| {
        let sql = "SELECT lid, id FROM people WHERE device_id = ?1 AND lid IS NOT NULL AND id LIKE '%@s.whatsapp.net'";
        let user = |jid: String| jid.split('@').next().unwrap_or_default().to_owned();
        c.prepare(sql)?.query_map([device], |r| Ok((user(r.get(0)?), user(r.get(1)?))))?.collect()
    })?;

    let written = settings::env(&["WAVEPOST_BACKUP_KEY"]);
    let written =
        written.map_or_else(|| crate::backup::ask("64-digit key of the backup", "WAVEPOST_BACKUP_KEY"), Ok)?;
    let found = phone::read(Path::new(file), &phone::key(&written)?, data, &own, hidden)?;
    let number = own.split('@').next().unwrap_or_default();
    let messages = found.past.messages.len();
    let grouped = |n: usize, what: &str| counted(n, what).replacen(&n.to_string(), &grouped(n), 1);
    println!("The backup holds {} in {}.", grouped(messages, "message"), grouped(found.past.chats.len(), "chat"));
    if found.left > 0 {
        println!(
            "{} more of other kinds stay out, such as places, contacts, polls and calls.",
            grouped(found.left, "message")
        );
    }
    let other = found.ends.filter(|ends| !number.ends_with(ends.as_str()));
    if let Some(ends) = &other {
        println!("It was made by a number that ends in {ends}, and {device} is {number}.");
    }
    if flag("--dry-run") {
        return Ok(());
    }
    if other.is_some() && !flag("--other-number") {
        bail!("nothing was changed. To take it anyway, add --other-number");
    }
    if !flag("--yes") {
        if !std::io::stdin().is_terminal() {
            bail!("add --yes to go on without being asked");
        }
        print!("\nPut them into the history of {device} ({number})? [Y/n] ");
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().lock().read_line(&mut answer)?;
        if !["", "y", "yes"].contains(&answer.trim().to_lowercase().as_str()) {
            println!("Nothing was changed.");
            return Ok(());
        }
    }
    let (row, mut past) = (device.to_owned(), found.past);
    let (new, left_out) = store
        .write(move |c| {
            // The backup is older than what is here, so a chat that is here keeps its place in the archive.
            let sql = "SELECT archived FROM chats WHERE device_id = ?1 AND chat = ?2";
            for chat in &mut past.chats {
                let now = c.prepare_cached(sql)?.query_row([&row, &chat.id], |r| r.get(0)).optional()?;
                chat.archived = now.unwrap_or(chat.archived);
            }
            let count = || c.query_row("SELECT count(*) FROM messages WHERE device_id = ?1", [&row], |r| r.get(0));
            let before: i64 = count()?;
            let (left_out, _) = keep_past(c, &row, past)?;
            Ok(((count()? - before) as usize, left_out))
        })
        .await?;
    println!("{} added. Start WavePost again.", grouped(new, "message"));
    if new < messages {
        println!("The others are here already, or this number is set to keep no messages.");
    }
    if left_out > 0 {
        println!("{} could not be stored.", grouped(left_out, "record"));
    }
    Ok(())
}

/// The folder everything is kept in.
pub fn data() -> PathBuf {
    PathBuf::from(settings::env(&["WAVEPOST_DATA"]).unwrap_or_else(|| "data".into()))
}
