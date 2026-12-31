use std::io::IsTerminal;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use wavepost::core::Core;
use wavepost::engine::{Engine, fake::Fake, linked::Linked};
use wavepost::http::router;
use wavepost::https::Visitor;
use wavepost::settings::env;
use wavepost::store::Store;

fn random_secret() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

/// Reads a secret from the data folder, or makes one that only this user can read.
fn kept_secret(path: &Path, prefix: &str) -> Result<(String, bool)> {
    if path.try_exists()? {
        let found = std::fs::read_to_string(path)?;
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
    // The folder lock covers creation. A cut may leave a partial file, never a partial key in use.
    let part = path.with_extension("part");
    match std::fs::remove_file(&part) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    let mut file = options.open(&part)?;
    std::io::Write::write_all(&mut file, made.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&part, path)?;
    if let Some(parent) = path.parent() {
        wavepost::store::sync_dir(parent)?;
    }
    Ok((made, true))
}

const HELP: &str = "WavePost, a self-hosted WhatsApp gateway

  wavepost                 Start. The API key is written to a file in the data folder
  wavepost --demo          Start without a phone, to try and to build. Nothing is sent
  wavepost setup           Install it on this computer and link a number. `wavepost setup --help` says more
  wavepost doctor          Look at this installation and say what to repair
  wavepost check           Connect to WhatsApp once without a number and report what happened
  wavepost bench [gateway] Measure this program or another gateway on this computer. `wavepost bench --help` says more
  wavepost move [folder]   Bring numbers here from another gateway. `wavepost move --help` says more
  wavepost history <device> <file>
                         Put the chats of an Android backup into the history of a number. `wavepost history --help` says more
  wavepost backup [file]   Everything in one file with a password. `wavepost backup --help` says more
  wavepost restore <file>  Put a backup into an empty data folder, without a new QR code
  wavepost health          Asks the WavePost that runs here whether it answers, for Docker and other watchers
  wavepost dashboard <dir> Write the dashboard into a folder, for a web server of your own
  wavepost export [file]   Messages, chats and contacts as JSON Lines, for other programs
  wavepost call [operation] [field=value]...
                         Send, list or change something in the WavePost that runs. `wavepost call --help` says more
  wavepost mcp [address]   The tools for an AI program that starts others. `wavepost mcp --help` says more

Settings come from the environment or from settings.env in the data folder:
  WAVEPOST_LISTEN          Address and port (127.0.0.1:3000). With PORT alone: 0.0.0.0 and that port
  WAVEPOST_DATA            Data folder (data)
  WAVEPOST_WEBHOOK         Where events go: a web address, or a queue server such as amqp://, nats://, kafka:// or sqs://. Commas between more

All settings and the documentation: https://github.com/blackshrub/wavepost";

/// Starts the newer program in the data folder in place of this one, when there is one. It comes back only without.
#[cfg(unix)]
fn hand_over() -> Result<()> {
    let command = std::env::args().nth(1);
    // `health` only knocks at the door, `setup` installs the program that was downloaded, and the program that runs asks itself for the picture of a document.
    if matches!(command.as_deref(), Some("health" | "setup" | wavepost::pdf::COMMAND)) {
        return Ok(());
    }
    let (data, starting) = (wavepost::cli::data(), matches!(command.as_deref(), None | Some("--demo")));
    // An unfinished update can replace the database. Never roll it back under another process.
    let _alone = (starting && data.is_dir()).then(|| wavepost::store::alone(&data)).transpose()?;
    while let Some(program) = wavepost::renew::successor(&data, starting)? {
        let why = std::os::unix::process::CommandExt::exec(
            std::process::Command::new(&program).args(std::env::args_os().skip(1)),
        );
        eprintln!("{} could not be started: {why}", program.display());
        if !starting || !wavepost::renew::did_not_start(&data)? {
            break;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    wavepost::store::count_no_memory();
    #[cfg(unix)]
    hand_over()?;
    match std::env::args().nth(1).as_deref() {
        None
        | Some(
            "--demo" | "backup" | "bench" | "call" | "check" | "dashboard" | "doctor" | "export" | "health" | "history"
            | "mcp" | "move" | "restore" | "setup",
        ) => {}
        Some("--help" | "-h" | "help") => {
            println!("{HELP}");
            return Ok(());
        }
        Some("--version" | "-V") => {
            println!("wavepost {}", wavepost::update::running());
            return Ok(());
        }
        // Asked by the gateway itself, for the picture of a document.
        Some(wavepost::pdf::COMMAND) => {
            let path = std::env::args_os().nth(2).unwrap_or_default();
            return wavepost::pdf::print(path.as_ref());
        }
        // Asked by the gateway itself, to hear a voice note.
        Some(wavepost::inside::COMMAND) => {
            let folder = std::env::args_os().nth(2).unwrap_or_default();
            return wavepost::inside::listen(folder.as_ref());
        }
        Some(other) => {
            eprintln!("WavePost does not know \"{other}\".\n\n{HELP}");
            std::process::exit(2);
        }
    }
    // Before the settings are read, because the ones that count are those of the installation.
    if std::env::args().nth(1).as_deref() == Some("setup") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        let ended = runtime.block_on(wavepost::setup::run(&args));
        // A thread may still wait for the Enter key.
        runtime.shutdown_background();
        return ended;
    }
    // Before the settings are read, because it measures a copy with none of them.
    if std::env::args().nth(1).as_deref() == Some("bench") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
        return runtime.block_on(wavepost::bench::run(&args));
    }
    wavepost::settings::load(&wavepost::cli::data())?;
    wavepost::settings::certificates()?;
    if std::env::args().nth(1).as_deref() == Some("health") {
        return wavepost::doctor::answers(&wavepost::settings::listen()?, wavepost::settings::https()?.is_some());
    }
    if std::env::args().nth(1).as_deref() == Some("dashboard") {
        let folder = std::env::args_os().nth(2).context("wavepost dashboard needs a folder to write into")?;
        let base = wavepost::settings::base_path(&env(&["WAVEPOST_BASE_PATH"]).unwrap_or_default())?;
        wavepost::web::write(folder.as_ref(), &base, &wavepost::settings::face(&wavepost::cli::data())?)?;
        println!("The dashboard is in {}. Write it again after an update.", Path::new(&folder).display());
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        // What it prints is read by a program, so nothing else may print.
        let args: Vec<String> = std::env::args().skip(2).collect();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        return runtime.block_on(wavepost::mcp::pipe::run(&args, &wavepost::cli::data()));
    }
    if std::env::args().nth(1).as_deref() == Some("call") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        let done = runtime.block_on(wavepost::call::run(&args, &wavepost::cli::data()))?;
        std::process::exit(i32::from(!done));
    }
    wavepost::system::more_open_files();
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let threads = wavepost::settings::threads(cores)?;
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(threads).enable_all().build()?;
    let again = runtime.block_on(run())?;
    drop(runtime);
    if again { start_again() } else { Ok(()) }
}

/// The same command once more, with the settings as they are now. On Unix it takes the place of this program, so Docker
/// and systemd see one that never ended. Windows cannot do that, so there this program waits for the next one and ends
/// as it does.
fn start_again() -> Result<()> {
    let data = wavepost::cli::data();
    let program = std::env::current_exe()?;
    // Linux says so when a newer file has taken its place, and that one is meant.
    let program = program.to_str().and_then(|p| p.strip_suffix(" (deleted)")).map_or(program.clone(), Into::into);
    // An update that was taken back while it ran is not started again.
    let back = wavepost::renew::way_back(&data);
    let mut next = std::process::Command::new(back.as_ref().unwrap_or(&program));
    next.args(std::env::args_os().skip(1));
    if back.is_some() {
        // What a test told the new version to be is not what the one before is.
        next.env_remove("TRY_VERSION");
    }
    #[cfg(unix)]
    let started = Err(std::os::unix::process::CommandExt::exec(&mut next));
    // Whoever ends this program means the next one too, which hears it itself. This one stays until that has ended.
    #[cfg(windows)]
    let _heard = signals();
    #[cfg(not(unix))]
    let started = next.status().map(|ended| std::process::exit(ended.code().unwrap_or(1)));
    started.with_context(|| format!("start {} again", program.display()))
}

/// Ends this run at once, because another server may start. The next one waits for its turn.
fn leave() {
    let why = start_again().err();
    eprintln!("{}", why.map(|e| format!("{e:#}")).unwrap_or_default());
    std::process::exit(1);
}

/// True when it should start once more.
async fn run() -> Result<bool> {
    let command = std::env::args().nth(1);
    let moving = command.as_deref() == Some("move");
    // Somebody reads what `move` prints, and it says itself what went wrong.
    let looking = command.as_deref() == Some("doctor");
    let filing = matches!(command.as_deref(), Some("backup" | "restore" | "export"));
    let past = command.as_deref() == Some("history");
    let usual = if moving || looking || filing || past { "off" } else { "wavepost=info,warn" };
    let filter = tracing_subscriber::EnvFilter::new(env(&["WAVEPOST_LOG"]).unwrap_or_else(|| usual.into()));
    // Colours are for a person at a terminal. Panels and log collectors would show the signs that make them.
    let lines =
        tracing_subscriber::fmt::layer().with_ansi(std::io::stdout().is_terminal()).with_writer(|| wavepost::log::Out);
    tracing_subscriber::registry()
        .with(filter)
        .with(wavepost::log::Calm::default())
        .with(lines)
        .with(wavepost::log::Kept)
        .init();
    wavepost::guard::watch();
    let listen = wavepost::settings::listen()?;
    if looking {
        let offline = std::env::args().any(|a| a == "--offline");
        let well = wavepost::doctor::run(&wavepost::cli::data(), &listen, offline).await;
        std::process::exit(i32::from(!well));
    }
    if let (true, Some(command)) = (filing, &command) {
        let args: Vec<String> = std::env::args().skip(2).collect();
        return wavepost::backup::run(command, &args, &wavepost::cli::data()).await.map(|()| false);
    }
    if past {
        let args: Vec<String> = std::env::args().skip(2).collect();
        return wavepost::cli::history(&args, &wavepost::cli::data()).await.map(|()| false);
    }
    if let (Some("check"), Some(folder)) = (command.as_deref(), std::env::args().nth(2)) {
        return wavepost::renew::opens(folder.as_ref()).await.map(|()| false);
    }
    if command.as_deref() == Some("check") {
        // A locked-down service or container may have no other folder that takes a file.
        let data = Some(wavepost::cli::data()).filter(|data| data.is_dir()).unwrap_or_else(std::env::temp_dir);
        let folder = data.join(format!("check-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&folder)?;
        let report = wavepost::engine::linked::check(&folder, std::time::Duration::from_secs(40)).await;
        std::fs::remove_dir_all(&folder)?;
        let report = report?;
        println!("{}", serde_json::to_string(&report)?);
        std::process::exit(i32::from(!report.ok));
    }
    let demo = std::env::args().any(|a| a == "--demo");
    let data = wavepost::cli::data();
    wavepost::doctor::take_folder(&data)?;
    if moving {
        let args: Vec<String> = std::env::args().skip(2).filter(|a| a != "--demo").collect();
        if args.iter().any(|s| s == "--help" || s == "-h")
            || (args.first().is_none_or(|s| s != "back") && args.iter().any(|s| s == "--dry-run"))
        {
            // Inspecting another gateway needs neither our phone sessions nor new credentials.
            return wavepost::cli::moving(&args, &data, Arc::new(Fake::default()), Default::default())
                .await
                .map(|()| false);
        }
    }
    // Before any database is opened, because opening one can change its tables.
    let _alone = wavepost::store::alone(&data)?;
    wavepost::store::use_temp_folder(&data)?;
    if let (false, Some(address)) = (moving, wavepost::cluster::wanted()?) {
        anyhow::ensure!(
            env(&["WAVEPOST_HTTPS"]).is_none(),
            "WAVEPOST_HTTPS is for one machine. Several of them share a certificate: name it in WAVEPOST_TLS_CERT and WAVEPOST_TLS_KEY."
        );
        return wavepost::cluster::run(&data, address, &listen, asked_to_stop()).await.map(|()| false);
    }
    let stand = if moving { None } else { wavepost::stand::Stand::open(&data, leave)? };
    let mut early = stand.is_some().then(|| Box::pin(asked_to_stop()));
    if let (Some(stand), Some(stopped)) = (&stand, &mut early) {
        let brought = tokio::select! {
            brought = stand.wait() => brought?,
            () = stopped => {
                stand.let_go().await;
                return Ok(false);
            }
        };
        if brought {
            return Ok(true);
        }
    }

    let wish = if moving { None } else { wavepost::settings::own_https()? };
    let webhook_secret = match env(&["WAVEPOST_WEBHOOK_SECRET", "WHATSAPP_WEBHOOK_SECRET"]) {
        Some(secret) => secret,
        None => kept_secret(&data.join("webhook-secret"), "")?.0,
    };
    let key_file = data.join("api-key");
    let (key, first) = kept_secret(&key_file, "wavepost_")?;
    let settings = wavepost::settings::server(demo, &key, &webhook_secret)?;
    // Side by side, because making both files one after the other is most of the first start.
    let file = wavepost::former::database(&data)?;
    let opened = (!moving).then(|| tokio::task::spawn_blocking(move || Store::open(&file)));
    let engine: Arc<dyn Engine> = if demo {
        Arc::new(Fake::lively())
    } else {
        let proxy = env(&["WAVEPOST_PROXY", "WHATSAPP_PROXY"]);
        Arc::new(Linked::open(&data.join("sessions.db")).await?.keeping(settings.keep).through(proxy.as_deref())?)
    };
    let Some(opened) = opened else {
        let args: Vec<String> = std::env::args().skip(2).filter(|a| a != "--demo").collect();
        // The command takes the lock for the actual move after asking for confirmation.
        drop(_alone);
        return wavepost::cli::moving(&args, &data, engine, settings).await.map(|()| false);
    };
    // It goes when this run ends in order. One that is still here tells of a run that did not.
    let mark = data.join("running");
    if let Ok(begun) = std::fs::metadata(&mark).and_then(|m| m.modified()) {
        let hours = begun.elapsed().unwrap_or_default().as_secs() / 3600;
        tracing::warn!(
            "The run before this one, begun {hours} hours ago, was cut off: killed, out of memory, or the power went. \
             Messages that waited go out now."
        );
    }
    for name in wavepost::settings::unknown() {
        tracing::warn!("There is no setting {name}. https://wavepost.dev/docs/settings lists all of them.");
    }
    let old = wavepost::settings::with_old_names(&data);
    if !old.is_empty() {
        tracing::info!(
            "Settings with their names of before still count: {}. Now they begin with WAVEPOST_.",
            old.join(", ")
        );
    }
    if env(&["WAVEPOST_KEY"]).is_some() {
        let file = data.join("api-key");
        tracing::warn!(
            "WAVEPOST_KEY is for `wavepost mcp` and sets no key here. The key of this gateway is in {}.",
            file.display()
        );
    }
    let events = env(&["WAVEPOST_WEBHOOK_EVENTS", "WHATSAPP_WEBHOOK_EVENTS"]).unwrap_or_default();
    for text in events.split(',').filter_map(wavepost::webhook::no_event) {
        tracing::warn!("WAVEPOST_WEBHOOK_EVENTS: {text}");
    }
    let socket = tokio::net::TcpListener::bind(&listen).await.with_context(|| format!("listen on {listen}"))?;
    let port = socket.local_addr()?.port();
    // With port 0 the system picks one, and nobody finds it when the log says 0.
    let listen = listen.strip_suffix(":0").map_or(listen.clone(), |host| format!("{host}:{port}"));
    let look_every = std::time::Duration::from_secs(60);
    let (plain, mut secure) = match wavepost::settings::https()? {
        None => (Some(socket), None),
        Some(files) => (None, Some(wavepost::https::Listener::new(socket, files, look_every)?)),
    };
    // A port or TLS setup error must not let a new version consume messages before it can serve them.
    let store = opened.await??;
    std::fs::write(&mark, "")?;
    let core = Core::start(store, engine, settings).await?;
    wavepost::cluster::answers_at(&data, port)?;
    if let Some(stand) = &stand {
        tokio::spawn(stand.clone().send());
    }
    let mut own = None;
    if let Some((wish, at)) = wish {
        match own_address(wish, &at, data.join("certificates")).await {
            Ok((listener, step, open)) => (secure, own) = (Some(listener), Some((open, step))),
            // Messages are worth more than the dashboard, so the gateway runs all the same.
            Err(e) => tracing::error!("There is no HTTPS: {e:#}"),
        }
    }
    // Before the first word that it is ready: whoever reads that may ask it to stop at once.
    let stopped = early.unwrap_or_else(|| Box::pin(asked_to_stop()));
    let gateway = core.clone();
    let http = if plain.is_some() { "http" } else { "https" };
    tracing::info!("WavePost {} is ready on {http}://{listen}", wavepost::update::running());
    if wavepost::renew::is_ready(&data) {
        tokio::spawn(wavepost::renew::watch(Arc::downgrade(&core)));
    }
    if first {
        tracing::info!("Your API key is in {}", key_file.display());
    }
    // An address that listens everywhere is not one to open.
    let place = listen.replace("0.0.0.0", "localhost").replace("[::]", "localhost");
    // In a cluster the first shard answers for the dashboard, at the address of its machine.
    let place = std::env::var("WAVEPOST_SHARD_PUBLIC").unwrap_or_else(|_| format!("{http}://{place}"));
    if wavepost::cluster::shard().is_none_or(|n| n == 1) {
        let base = core.settings.base_path.clone();
        let code = core.access.is_new().then(|| core.access.link(&key));
        let near = format!("{place}{base}/dashboard/");
        match own {
            Some((open, step)) => {
                drop(tokio::spawn(say_when_open(step, format!("{open}{base}/dashboard/"), near, code)))
            }
            None => say(&near, code.as_deref()),
        }
    }
    // Docker and systemd start a program again when it ends, but not when it hangs.
    let store = core.clone();
    wavepost::guard::answering(std::time::Duration::from_secs(30), 10, move || {
        let core = store.clone();
        async move { core.store.read(|c| c.query_row("SELECT 1", [], |_| Ok(()))).await.is_ok() }
    });
    // Built once here. Given as a plain router, axum copies and rebuilds every route for each new connection.
    let (again, asked) = (core.again.clone(), Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let once_more = asked.clone();
    let (close, closing) = tokio::sync::watch::channel(None);
    let told = closing.clone();
    tokio::spawn(async move {
        tokio::select! {
            () = stopped => {}
            () = again.notified() => once_more.store(true, std::sync::atomic::Ordering::Relaxed),
        }
        let _ = close.send(Some(tokio::time::Instant::now()));
    });
    let closed = |mut closing: tokio::sync::watch::Receiver<Option<tokio::time::Instant>>| async move {
        let _ = closing.wait_for(Option::is_some).await;
    };
    let app = router(core).with_state(());
    let serve = async move {
        let near = async {
            let Some(socket) = plain else { return Ok(()) };
            let app = app.clone().into_make_service_with_connect_info::<Visitor>();
            axum::serve(socket, app).with_graceful_shutdown(closed(closing.clone())).await
        };
        let open = async {
            let Some(socket) = secure else { return Ok(()) };
            let app = wavepost::https::told(app.clone()).into_make_service_with_connect_info::<Visitor>();
            axum::serve(socket, app).with_graceful_shutdown(closed(closing.clone())).await
        };
        tokio::try_join!(near, open)
    };
    // A live stream of events never ends by itself, and Docker kills a program that takes ten seconds.
    let patience = async {
        closed(told.clone()).await;
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    };
    tokio::select! {
        ended = serve => { ended?; }
        () = patience => {}
    }
    let began = told.borrow().unwrap_or_else(tokio::time::Instant::now);
    let deadline = began + std::time::Duration::from_secs(9);
    // Give the connections any time left over from serving HTTP. Reserve time for the last copy.
    let save_by = if stand.is_some() { began + std::time::Duration::from_secs(6) } else { deadline };
    let quiet = tokio::time::timeout_at(save_by, gateway.hang_up()).await.unwrap_or(false);
    if quiet {
        let _ = std::fs::remove_file(mark);
    } else {
        tracing::warn!("Some connections or pending writes did not finish before shutdown");
    }
    if let Some(stand) = stand {
        // Nothing may change the keys after the last copy. Without that the next server waits until the lease ends.
        let all_there = if !quiet {
            false
        } else if wavepost::cluster::shard().is_some() {
            stand.finish().await
        } else {
            tokio::time::timeout_at(deadline, stand.finish()).await.unwrap_or_else(|_| {
                tracing::warn!("The final standby copy or lease release did not finish before shutdown");
                false
            })
        };
        if !all_there && wavepost::cluster::shard().is_some() {
            // Its parent keeps the shard then, instead of giving it to a machine with an older copy.
            anyhow::bail!("The last changes of this shard are only in its own folder.");
        }
    }
    Ok(asked.load(std::sync::atomic::Ordering::Relaxed))
}

/// The address with a certificate of its own, and how far that is.
async fn own_address(
    wish: wavepost::https::Own,
    at: &str,
    folder: std::path::PathBuf,
) -> Result<(wavepost::https::Listener, tokio::sync::watch::Receiver<wavepost::https::Step>, String)> {
    let wish = wish.found().await?;
    let socket = open_to_all(at).await.with_context(|| {
        format!(
            "{at} cannot be used. Another program such as nginx may hold that port: end it, or let it pass the visitors on, \
             as docs/install.md shows"
        )
    })?;
    let open = wish.address(socket.local_addr()?.port());
    let (listener, step) = wavepost::https::Listener::own(socket, wish, folder)?;
    Ok((listener, step, open))
}

/// Every address of this computer. One without IPv6 has only the other kind.
async fn open_to_all(at: &str) -> std::io::Result<tokio::net::TcpListener> {
    match tokio::net::TcpListener::bind(at).await {
        Err(e) if at.starts_with("[::]") && e.kind() != std::io::ErrorKind::AddrInUse => {
            tokio::net::TcpListener::bind(at.replace("[::]", "0.0.0.0")).await
        }
        socket => socket,
    }
}

/// Where the dashboard is, with the code of the first visit when there was none.
fn say(place: &str, code: Option<&str>) {
    match code {
        Some(code) => {
            tracing::info!("Open the dashboard with this link. It works once, within an hour:");
            tracing::info!("{place}#start={code}");
            if place.starts_with("http://localhost") || place.starts_with("http://127.0.0.1") {
                tracing::info!(
                    "Is this a server somewhere else? https://wavepost.dev/docs/install#on-a-server opens it from your browser."
                );
            }
        }
        None => tracing::info!("Dashboard: {place}"),
    }
}

/// A link that opens nothing yet helps nobody, so it is told when the certificate is there.
async fn say_when_open(
    mut step: tokio::sync::watch::Receiver<wavepost::https::Step>,
    open: String,
    near: String,
    code: Option<String>,
) {
    use wavepost::https::Step;
    // One of an earlier start is there at once.
    let soon = std::time::Duration::from_secs(1);
    if tokio::time::timeout(soon, step.wait_for(|now| *now == Step::Here)).await.is_err() {
        tracing::info!("Getting a certificate for {open} It takes some seconds.");
    }
    let mut told = false;
    loop {
        let now = step.borrow_and_update().clone();
        match now {
            Step::Here => return say(&open, code.as_deref()),
            Step::Missing(why) if !told => {
                told = true;
                tracing::warn!(
                    "There is no certificate for {open} yet: {why}. Two things have to be right: the name points to this \
                     server, and port 443 is open, also in the firewall of your provider. WavePost goes on trying."
                );
                say(&near, code.as_deref());
            }
            _ => {}
        }
        if step.changed().await.is_err() {
            return;
        }
    }
}

/// Ctrl+C and Ctrl+Break, and when somebody closes the window or the computer shuts down.
#[cfg(windows)]
fn signals() -> Signals {
    use tokio::signal::windows::{ctrl_break, ctrl_c, ctrl_close, ctrl_shutdown};
    wavepost::system::hear_ctrl_c();
    (ctrl_c(), ctrl_close(), ctrl_shutdown(), ctrl_break())
}

#[cfg(windows)]
type Signals = (
    std::io::Result<tokio::signal::windows::CtrlC>,
    std::io::Result<tokio::signal::windows::CtrlClose>,
    std::io::Result<tokio::signal::windows::CtrlShutdown>,
    std::io::Result<tokio::signal::windows::CtrlBreak>,
);

/// Ctrl+C, or what `docker stop` and systemd send. As the first program of a container, nothing else would end it.
/// It listens from the moment it is called, not from the first time somebody waits for it.
fn asked_to_stop() -> impl Future<Output = ()> {
    #[cfg(unix)]
    let asked = {
        use tokio::signal::unix::{SignalKind, signal};
        (signal(SignalKind::terminate()), signal(SignalKind::interrupt()))
    };
    #[cfg(windows)]
    let asked = signals();
    async move {
        if wavepost::cluster::shard().is_some() {
            // Its parent closes this pipe. A signal is for the parent, although a terminal and systemd send it to both.
            let (over, closed) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
                let _ = over.send(());
            });
            let _ = closed.await;
            return;
        }
        #[cfg(unix)]
        if let (Ok(mut terminate), Ok(mut interrupt)) = asked {
            tokio::select! {
                _ = terminate.recv() => {}
                _ = interrupt.recv() => {}
            }
            return;
        }
        #[cfg(windows)]
        if let (Ok(mut interrupt), Ok(mut close), Ok(mut shutdown), Ok(mut pause)) = asked {
            tokio::select! {
                _ = interrupt.recv() => {}
                _ = close.recv() => {}
                _ = shutdown.recv() => {}
                _ = pause.recv() => {}
            }
            return;
        }
        let _ = tokio::signal::ctrl_c().await;
    }
}
