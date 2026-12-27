use std::io::IsTerminal;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use wigwag::core::{Core, Settings};
use wigwag::engine::{Engine, fake::Fake, linked::Linked};
use wigwag::http::router;
use wigwag::https::Visitor;
use wigwag::keep::Keep;
use wigwag::settings::env;
use wigwag::store::Store;

fn random_secret() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

/// Reads a secret from the data folder, or makes one that only this user can read.
fn kept_secret(path: &Path, prefix: &str) -> Result<(String, bool)> {
    if let Ok(found) = std::fs::read_to_string(path) {
        let found = found.trim().to_owned();
        anyhow::ensure!(
            !found.is_empty(),
            "{} is empty. Remove it, and the next start makes a new one",
            path.display()
        );
        return Ok((found, false));
    }
    let made = format!("{prefix}{}", random_secret());
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    std::io::Write::write_all(&mut options.open(path)?, made.as_bytes())?;
    Ok((made, true))
}

/// More threads than this made nothing faster on a 64 core machine, and the slowest first requests 80 times slower.
const THREADS: usize = 8;

const HELP: &str = "Wigwag, a self-hosted WhatsApp gateway

  wigwag                 Start. The API key is written to a file in the data folder
  wigwag --demo          Start without a phone, to try and to build. Nothing is sent
  wigwag doctor          Look at this installation and say what to repair
  wigwag check           Connect to WhatsApp once without a number and report what happened
  wigwag move [folder]   Bring numbers here from another gateway. `wigwag move --help` says more
  wigwag backup [file]   Everything in one file with a password. `wigwag backup --help` says more
  wigwag restore <file>  Put a backup into an empty data folder, without a new QR code
  wigwag health          Asks the Wigwag that runs here whether it answers, for Docker and other watchers
  wigwag export [file]   Messages, chats and contacts as JSON Lines, for other programs
  wigwag mcp [address]   The tools for an AI program that starts others. `wigwag mcp --help` says more

Settings come from the environment or from settings.env in the data folder:
  WIGWAG_LISTEN          Address and port (127.0.0.1:3000). With PORT alone: 0.0.0.0 and that port
  WIGWAG_DATA            Data folder (data)
  WIGWAG_WEBHOOK         Where events go: a web address, or a queue server such as amqp://, nats://, kafka:// or sqs://. Commas between more

All settings and the documentation: https://github.com/blackshrub/wigwag";

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        None | Some("--demo" | "backup" | "check" | "doctor" | "export" | "health" | "mcp" | "move" | "restore") => {}
        Some("--help" | "-h" | "help") => {
            println!("{HELP}");
            return Ok(());
        }
        Some("--version" | "-V") => {
            println!("wigwag {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        // Asked by the gateway itself, for the picture of a document.
        Some(wigwag::pdf::COMMAND) => {
            let path = std::env::args_os().nth(2).unwrap_or_default();
            return wigwag::pdf::print(path.as_ref());
        }
        Some(other) => {
            eprintln!("Wigwag does not know \"{other}\".\n\n{HELP}");
            std::process::exit(2);
        }
    }
    wigwag::settings::load(&wigwag::cli::data())?;
    wigwag::settings::certificates()?;
    if std::env::args().nth(1).as_deref() == Some("health") {
        return wigwag::doctor::answers(&wigwag::settings::listen()?, wigwag::settings::https()?.is_some());
    }
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        // What it prints is read by a program, so nothing else may print.
        let args: Vec<String> = std::env::args().skip(2).collect();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        return runtime.block_on(wigwag::mcp::pipe::run(&args, &wigwag::cli::data()));
    }
    wigwag::health::more_open_files();
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let threads = env(&["WIGWAG_THREADS"]).map_or(Ok(cores.min(THREADS)), |v| v.parse())?;
    tokio::runtime::Builder::new_multi_thread().worker_threads(threads.max(1)).enable_all().build()?.block_on(run())
}

async fn run() -> Result<()> {
    let command = std::env::args().nth(1);
    let moving = command.as_deref() == Some("move");
    // Somebody reads what `move` prints, and it says itself what went wrong.
    let looking = command.as_deref() == Some("doctor");
    let filing = matches!(command.as_deref(), Some("backup" | "restore" | "export"));
    let usual = if moving || looking || filing { "off" } else { "wigwag=info,warn" };
    let filter = tracing_subscriber::EnvFilter::new(env(&["WIGWAG_LOG"]).unwrap_or_else(|| usual.into()));
    // Colours are for a person at a terminal. Panels and log collectors would show the signs that make them.
    let lines =
        tracing_subscriber::fmt::layer().with_ansi(std::io::stdout().is_terminal()).with_writer(|| wigwag::log::Out);
    tracing_subscriber::registry().with(filter).with(lines).with(wigwag::log::Kept).init();
    wigwag::guard::watch();
    let listen = wigwag::settings::listen()?;
    if looking {
        let offline = std::env::args().any(|a| a == "--offline");
        let well = wigwag::doctor::run(&wigwag::cli::data(), &listen, offline).await;
        std::process::exit(i32::from(!well));
    }
    if let (true, Some(command)) = (filing, &command) {
        let args: Vec<String> = std::env::args().skip(2).collect();
        return wigwag::backup::run(command, &args, &wigwag::cli::data()).await;
    }
    if command.as_deref() == Some("check") {
        let folder = std::env::temp_dir().join(format!("check-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&folder)?;
        let report = wigwag::engine::linked::check(&folder, std::time::Duration::from_secs(40)).await;
        std::fs::remove_dir_all(&folder)?;
        let report = report?;
        println!("{}", serde_json::to_string(&report)?);
        std::process::exit(i32::from(!report.ok));
    }
    let demo = std::env::args().any(|a| a == "--demo");
    let data = wigwag::cli::data();
    wigwag::doctor::take_folder(&data)?;

    let days = |name: &'static str| {
        env(&[name]).map(|v| v.parse::<i64>()).transpose().with_context(|| format!("{name} is a number of days"))
    };
    let keep = Keep::days(
        days("WIGWAG_KEEP_EVENTS_DAYS")?.unwrap_or(30),
        days("WIGWAG_KEEP_MESSAGES_DAYS")?.unwrap_or(0),
        days("WIGWAG_KEEP_FILES_DAYS")?,
        wigwag::settings::turned_off("WIGWAG_KEEP_CONTENT"),
    );
    // Side by side, because making both files one after the other is most of the first start.
    let file = data.join("wigwag.db");
    let opened = (!moving).then(|| tokio::task::spawn_blocking(move || Store::open(&file)));
    let engine: Arc<dyn Engine> = if demo {
        Arc::new(Fake::lively())
    } else {
        let proxy = env(&["WIGWAG_PROXY", "WHATSAPP_PROXY"]);
        Arc::new(Linked::open(&data.join("sessions.db")).await?.keeping(keep).through(proxy.as_deref())?)
    };
    let webhook_secret = match env(&["WIGWAG_WEBHOOK_SECRET", "WHATSAPP_WEBHOOK_SECRET"]) {
        Some(secret) => secret,
        None => kept_secret(&data.join("webhook-secret"), "")?.0,
    };
    let key_file = data.join("api-key");
    let (key, first) = kept_secret(&key_file, "wigwag_")?;
    let logins = env(&["WIGWAG_BASIC_AUTH", "APP_BASIC_AUTH"]);
    let logins = logins.map(|text| wigwag::settings::logins(&text)).unwrap_or_default();
    if logins.iter().any(|l| l.ends_with(':')) {
        anyhow::bail!("WIGWAG_BASIC_AUTH has a user without a password. Write user:password.");
    }
    let guests: usize = env(&["WIGWAG_GUESTS"]).map_or(Ok(0), |v| v.parse()).context("WIGWAG_GUESTS is a number")?;
    if guests > 0 && !demo {
        anyhow::bail!("WIGWAG_GUESTS gives keys to anyone who asks, so it works only together with --demo.");
    }
    let settings = Settings {
        link_wait: None,
        guests,
        demo,
        keep,
        base_path: wigwag::settings::base_path(&env(&["WIGWAG_BASE_PATH", "APP_BASE_PATH"]).unwrap_or_default())?,
        owner_secrets: logins.into_iter().chain([key.clone()]).collect(),
        webhook_url: env(&["WIGWAG_WEBHOOK", "WHATSAPP_WEBHOOK"]),
        webhook_secret,
        webhook_events: env(&["WIGWAG_WEBHOOK_EVENTS", "WHATSAPP_WEBHOOK_EVENTS"]),
        chatwoot: wigwag::settings::chatwoot()?,
        new_chats_per_minute: env(&["WIGWAG_NEW_CHATS_PER_MINUTE"]).map_or(Ok(6), |v| v.parse())?,
        new_chats_per_day: env(&["WIGWAG_NEW_CHATS_PER_DAY"]).map(|v| v.parse()).transpose()?,
        answer_within: 30,
        media_hosts: env(&["WIGWAG_MEDIA_HOSTS"])
            .map(|hosts| hosts.split(',').map(|h| h.trim().to_owned()).filter(|h| !h.is_empty()).collect())
            .unwrap_or_default(),
        bucket: wigwag::settings::bucket(),
        postgres: wigwag::settings::postgres()?,
        cors: wigwag::settings::cors()?,
        proxy: env(&["WIGWAG_PROXY", "WHATSAPP_PROXY"]),
        name_on_phone: env(&["WIGWAG_DEVICE_NAME", "APP_OS"]),
        closed_reference: wigwag::settings::turned_off("WIGWAG_OPEN_REFERENCE"),
        no_names: wigwag::settings::turned_off("WIGWAG_KEEP_CONTACTS"),
        releases: wigwag::settings::releases()?.filter(|_| !demo),
    };
    let Some(opened) = opened else {
        let args: Vec<String> = std::env::args().skip(2).filter(|a| a != "--demo").collect();
        return wigwag::cli::moving(&args, &data, engine, settings).await;
    };
    let _alone = wigwag::store::alone(&data)?;
    // It goes when this run ends in order. One that is still here tells of a run that did not.
    let mark = data.join("running");
    if let Ok(begun) = std::fs::metadata(&mark).and_then(|m| m.modified()) {
        let hours = begun.elapsed().unwrap_or_default().as_secs() / 3600;
        tracing::warn!(
            "The run before this one, begun {hours} hours ago, was cut off: killed, out of memory, or the power went. \
             Messages that waited go out now."
        );
    }
    std::fs::write(&mark, "")?;
    let core = Core::start(opened.await??, engine, settings).await?;

    for name in wigwag::settings::unknown() {
        tracing::warn!("There is no setting {name}. Compare its spelling with the README.");
    }
    let events = env(&["WIGWAG_WEBHOOK_EVENTS", "WHATSAPP_WEBHOOK_EVENTS"]).unwrap_or_default();
    for text in events.split(',').filter_map(wigwag::webhook::no_event) {
        tracing::warn!("WIGWAG_WEBHOOK_EVENTS: {text}");
    }
    let socket = tokio::net::TcpListener::bind(&listen).await.with_context(|| format!("listen on {listen}"))?;
    let look_every = std::time::Duration::from_secs(60);
    let (plain, secure) = match wigwag::settings::https()? {
        None => (Some(socket), None),
        Some(files) => (None, Some(wigwag::https::Listener::new(socket, files, look_every)?)),
    };
    let http = if secure.is_some() { "https" } else { "http" };
    tracing::info!("Wigwag {} is ready on {http}://{listen}", env!("CARGO_PKG_VERSION"));
    if first {
        tracing::info!("Your API key is in {}", key_file.display());
    }
    // An address that listens everywhere is not one to open.
    let place = listen.replace("0.0.0.0", "localhost").replace("[::]", "localhost");
    if core.access.is_new() {
        let code = core.access.link(&key);
        tracing::info!("Open the dashboard with this link. It works once, within an hour:");
        tracing::info!("{http}://{place}{}/dashboard/#start={code}", core.settings.base_path);
    } else {
        tracing::info!("Dashboard: {http}://{place}{}/dashboard/", core.settings.base_path);
    }
    // Docker and systemd start a program again when it ends, but not when it hangs.
    let store = core.clone();
    wigwag::guard::answering(std::time::Duration::from_secs(30), 10, move || {
        let core = store.clone();
        async move { core.store.read(|c| c.query_row("SELECT 1", [], |_| Ok(()))).await.is_ok() }
    });
    // Built once here. Given as a plain router, axum copies and rebuilds every route for each new connection.
    let told = Arc::new(tokio::sync::Notify::new());
    let stop = told.clone();
    let ending = async move {
        asked_to_stop().await;
        stop.notify_one();
    };
    let app = router(core).with_state(());
    let serve = async move {
        if let Some(socket) = plain {
            let app = app.into_make_service_with_connect_info::<Visitor>();
            axum::serve(socket, app).with_graceful_shutdown(ending).await
        } else if let Some(socket) = secure {
            let app = wigwag::https::told(app).into_make_service_with_connect_info::<Visitor>();
            axum::serve(socket, app).with_graceful_shutdown(ending).await
        } else {
            Ok(())
        }
    };
    // A live stream of events never ends by itself, and Docker kills a program that takes ten seconds.
    let patience = async {
        told.notified().await;
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    };
    tokio::select! {
        ended = serve => ended?,
        () = patience => {}
    }
    let _ = std::fs::remove_file(mark);
    Ok(())
}

/// Ctrl+C, or what `docker stop` and systemd send. As the first program of a container, nothing else would end it.
async fn asked_to_stop() {
    #[cfg(unix)]
    if let Ok(mut terminate) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}
