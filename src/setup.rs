//! `wavepost setup`: puts the program in its place, lets it start with the computer, links a number and opens the dashboard.
//! Run once more it repairs or updates the same installation, and `--remove` takes away what it made.

use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::settings;

const HELP: &str = "Installs WavePost on this computer and links your first number.

  wavepost setup [--https name] [--listen address] [--yes]
  wavepost setup --remove

  --https name      Open the dashboard from any browser, at https://name. The name points to this
                    server, such as wa.example.com. `yes` takes the public address of the server, and
                    `no` keeps it closed. WavePost gets and renews the certificate itself.
  --listen address  Where it answers, such as 0.0.0.0:3000 for other computers too. Left out:
                    127.0.0.1:3000, which only this computer reaches.
  --yes             Do not ask, and leave the number for the dashboard.
  --remove          Take the service away again. Your numbers and messages stay in their folder.

It copies the program to its place and starts it with the computer: with systemd on Linux, with
launchd on macOS and with the Task Scheduler on Windows. Run it again after a download to update.
Nothing is changed before you say yes. In a container it only links the number and shows the link.";

/// Stands in every file that this command writes, so that it never changes one that somebody else wrote.
const MARK: &str = "Written by `wavepost setup`";

/// What starts the program.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Starter {
    /// systemd, for everybody on this computer.
    System,
    /// systemd, for one user.
    User,
    Launchd,
    Tasks,
}

/// Where everything goes.
#[derive(Debug, PartialEq)]
struct Plan {
    starter: Starter,
    program: PathBuf,
    data: PathBuf,
    /// The file that tells the system about WavePost.
    entry: PathBuf,
    listen: String,
}

impl Plan {
    fn new(starter: Starter, home: &Path, listen: String) -> Self {
        let at = |program: &str, data: &str, entry: &str| Self {
            starter,
            // Put together from their parts, so that Windows shows them with its own strokes.
            program: home.join(program).components().collect(),
            data: home.join(data).components().collect(),
            entry: home.join(entry).components().collect(),
            listen,
        };
        match starter {
            Starter::System => {
                at("/usr/local/bin/wavepost", "/var/lib/wavepost", "/etc/systemd/system/wavepost.service")
            }
            Starter::User => {
                at(".local/bin/wavepost", ".local/share/wavepost", ".config/systemd/user/wavepost.service")
            }
            // The places that docs/install.md names, so an installation made by hand is found again.
            Starter::Launchd => at("wavepost/wavepost", "wavepost/data", "Library/LaunchAgents/wavepost.plist"),
            Starter::Tasks => {
                at("Program Files/WavePost/wavepost.exe", "ProgramData/WavePost/data", "ProgramData/WavePost/task.xml")
            }
        }
    }

    fn how(&self) -> &'static str {
        match self.starter {
            Starter::System => "when the computer starts, as the service wavepost",
            Starter::User => "when the computer starts, as your own service wavepost",
            Starter::Launchd => "when you log in",
            Starter::Tasks => "when the computer starts, as the task WavePost",
        }
    }

    /// What the system reads.
    fn text(&self) -> String {
        let (program, data) = (self.program.display(), self.data.display());
        match self.starter {
            Starter::System => format!(
                "# {MARK}. A change here is lost when it runs again: put yours into wavepost.service.d.
[Unit]
Description=WavePost
After=network-online.target
Wants=network-online.target

[Service]
ExecStart={program}
Environment=WAVEPOST_DATA={data}
DynamicUser=yes
StateDirectory=wavepost
StateDirectoryMode=0700
AmbientCapabilities=CAP_NET_BIND_SERVICE
Restart=always
RestartSec=2

[Install]
WantedBy=multi-user.target
"
            ),
            Starter::User => format!(
                "# {MARK}. A change here is lost when it runs again: put yours into wavepost.service.d.
[Unit]
Description=WavePost

[Service]
ExecStart=\"{program}\"
Environment=\"WAVEPOST_DATA={data}\"
Restart=always
RestartSec=2

[Install]
WantedBy=default.target
"
            ),
            Starter::Launchd => {
                let log = self.data.with_file_name("wavepost.log");
                let paths = "/opt/homebrew/opt/ffmpeg-full/bin:/usr/local/opt/ffmpeg-full/bin:/opt/homebrew/bin:\
                             /usr/local/bin:/usr/bin:/bin";
                let [program, data, log] = [&self.program, &self.data, &log].map(|at| xml(&at.to_string_lossy()));
                format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
<!-- {MARK} -->
<plist version=\"1.0\">
<dict>
  <key>Label</key><string>wavepost</string>
  <key>ProgramArguments</key><array><string>{program}</string></array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>WAVEPOST_DATA</key><string>{data}</string>
    <key>PATH</key><string>{paths}</string>
  </dict>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>{log}</string>
  <key>StandardErrorPath</key><string>{log}</string>
</dict>
</plist>
"
                )
            }
            // The account LOCAL SERVICE, which has few rights and no password. Without a time limit, because Windows ends a
            // task after three days otherwise. The data is the folder `data` where it starts. RestartOnFailure does not
            // see a program that was killed, so a second trigger starts it every minute, which does nothing while it runs.
            Starter::Tasks => {
                let folder = self.data.parent().unwrap_or(&self.data);
                let [program, folder] = [&self.program, folder].map(|at| xml(&at.to_string_lossy().replace('/', "\\")));
                format!(
                    "<?xml version=\"1.0\"?>
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">
  <RegistrationInfo><Description>{MARK}</Description></RegistrationInfo>
  <Triggers>
    <BootTrigger><Enabled>true</Enabled></BootTrigger>
    <TimeTrigger>
      <Repetition><Interval>PT1M</Interval></Repetition>
      <StartBoundary>2026-01-01T00:00:00</StartBoundary>
      <Enabled>true</Enabled>
    </TimeTrigger>
  </Triggers>
  <Principals><Principal id=\"Author\"><UserId>S-1-5-19</UserId><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>255</Count></RestartOnFailure>
  </Settings>
  <Actions Context=\"Author\"><Exec>
    <Command>{program}</Command>
    <WorkingDirectory>{folder}</WorkingDirectory>
  </Exec></Actions>
</Task>
"
                )
            }
        }
    }
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Runs a command of the system without its chatter. What it complained about comes with the error.
fn tell(program: &str, args: &[&str]) -> Result<()> {
    let done = Command::new(program).args(args).stdin(Stdio::null()).output();
    let done = done.with_context(|| format!("start {program}"))?;
    let said = String::from_utf8_lossy(&done.stderr);
    ensure!(done.status.success(), "{program} {}: {}", args.join(" "), said.trim());
    Ok(())
}

#[cfg(unix)]
fn is_root() -> bool {
    rustix::process::geteuid().is_root()
}

/// How this computer starts programs by itself, or why it cannot.
fn starter() -> Result<Starter> {
    if cfg!(windows) {
        // Only an administrator may ask this.
        ensure!(
            tell("fltmc", &[]).is_ok(),
            "Windows lets only an administrator do this. Open the start menu, type PowerShell, choose \"Run as \
             administrator\" and run it there."
        );
        return Ok(Starter::Tasks);
    }
    if cfg!(target_os = "macos") {
        return Ok(Starter::Launchd);
    }
    ensure!(
        Path::new("/run/systemd/system").is_dir(),
        "This system has no systemd, so setup cannot make it start WavePost. Run `wavepost`, and let your system start it."
    );
    #[cfg(unix)]
    return Ok(if is_root() { Starter::System } else { Starter::User });
    #[cfg(not(unix))]
    Ok(Starter::System)
}

fn home(starter: Starter) -> Result<PathBuf> {
    match starter {
        Starter::System => Ok("/".into()),
        Starter::Tasks => Ok(PathBuf::from(std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "/")),
        _ => Ok(std::env::var_os("HOME").filter(|home| !home.is_empty()).context("HOME is not set")?.into()),
    }
}

/// The address that is free, beginning with the wanted one. The next ports are tried only for the usual address.
fn free(wanted: &str, exact: bool) -> Result<String> {
    let taken = |at: &str| std::net::TcpListener::bind(at).err();
    let Some(why) = taken(wanted) else { return Ok(wanted.to_owned()) };
    if exact {
        bail!("{wanted} cannot be used: {why}. Choose another one with --listen.");
    }
    let (host, port) = wanted.rsplit_once(':').context("an address without a port")?;
    let port: u16 = port.parse()?;
    let next = (port + 1..port + 100).map(|port| format!("{host}:{port}")).find(|at| taken(at).is_none());
    next.with_context(|| format!("{wanted} and the ports after it are taken. Choose an address with --listen."))
}

fn ask(question: &str) -> Result<bool> {
    // The end of the input is no yes.
    Ok(answer(&format!("{question} Press Enter, or type no: "))?
        .is_some_and(|a| ["", "y", "yes"].contains(&a.as_str())))
}

/// Whoever started a container also starts it again, so nothing is installed in it.
fn in_container() -> bool {
    Path::new("/.dockerenv").exists() || Path::new("/run/.containerenv").exists()
}

/// Colour helps a person at a terminal and disturbs in a file.
fn bold(text: &str) -> String {
    let shown = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    if shown { format!("\x1b[1m{text}\x1b[0m") } else { text.to_owned() }
}

/// One line from the keyboard. Nothing means that the input has ended.
fn answer(prompt: &str) -> Result<Option<String>> {
    print!("{prompt}");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    let there = std::io::stdin().read_line(&mut answer)? > 0;
    Ok(there.then(|| answer.trim().to_lowercase()))
}

/// Where people open the dashboard of a server that has no screen. Nothing means only through ssh.
async fn ask_where() -> Result<Option<String>> {
    let free = std::net::TcpListener::bind("[::]:443").or_else(|_| std::net::TcpListener::bind("0.0.0.0:443"));
    if free.is_err() {
        println!(
            "Port 443 belongs to another program here, so the dashboard opens through ssh, or through that program:"
        );
        println!("https://wavepost.dev/docs/install#behind-a-proxy");
        return Ok(None);
    }
    let own = crate::https::seen_from_outside().await.ok();
    println!("{}\n", bold("Where do you want to open the dashboard?"));
    match &own {
        Some(own) => println!("  1  At https://{own}, from any browser"),
        None => println!("  1  At the public address of this server, once it has one"),
    }
    println!("  2  At a name of yours, such as wa.example.com");
    println!("  3  Only from here, through ssh\n");
    if crate::https::behind_a_router() {
        println!(
            "This computer is behind a router or a cloud network. 1 and 2 open once port 443 is passed on to it.\n"
        );
    }
    loop {
        let Some(choice) = answer("Press Enter for 1, or type 2 or 3: ")? else { return Ok(None) };
        match choice.as_str() {
            "" | "1" => return Ok(Some(own.unwrap_or_else(|| "yes".into()))),
            "2" => return ask_name(own.as_deref()).await,
            "3" => return Ok(None),
            // Somebody who types the name at once is right too.
            name if name.contains('.') => match crate::https::Own::read(name, None) {
                Ok(one) => return Ok(Some(one.names.join(","))),
                Err(e) => println!("{e}"),
            },
            _ => {}
        }
    }
}

/// A name, once it points to this server or the person says that it will.
async fn ask_name(own: Option<&str>) -> Result<Option<String>> {
    let mut kept = None;
    loop {
        let Some(text) = answer("The name: ")? else { return Ok(None) };
        let name = match (text.as_str(), kept.take()) {
            ("", Some(name)) => return Ok(Some(name)),
            ("", None) => continue,
            _ => match crate::https::Own::read(&text, None) {
                Ok(one) => one.names[0].clone(),
                Err(e) => {
                    println!("{e}");
                    continue;
                }
            },
        };
        let found = tokio::net::lookup_host((name.as_str(), 443)).await;
        let found: Vec<String> = found.into_iter().flatten().map(|at| at.ip().to_string()).collect();
        match own {
            Some(own) if !found.iter().any(|at| at == own) => {
                println!(
                    "\n{name} does not point to this server yet. Where you manage the name, set its A record to {own}."
                );
                println!("Press Enter when that is done, or type another name.");
                kept = Some(name);
            }
            _ => return Ok(Some(name)),
        }
    }
}

/// Waits for the certificate. The address when it is there, and otherwise why not.
async fn opened(here: &Here) -> Result<String> {
    let begun = Instant::now();
    loop {
        let server = here.call(reqwest::Method::GET, "/v1/server", Value::Null).await?;
        if let Some(address) = server["https_address"].as_str() {
            return Ok(address.to_owned());
        }
        let health = here.call(reqwest::Method::GET, "/v1/server/health", Value::Null).await?;
        let facts = health["facts"].as_array().into_iter().flatten();
        let why = facts.into_iter().find(|fact| fact["about"] == "certificate");
        if let Some(why) = why.filter(|_| begun.elapsed() > Duration::from_secs(20)) {
            bail!("{} {}", why["text"].as_str().unwrap_or_default(), why["next"].as_str().unwrap_or_default());
        }
        ensure!(begun.elapsed() < Duration::from_secs(90), "The certificate takes longer than usual.");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

fn done(what: &str) {
    println!("  ok  {what}");
}

/// Copies this program to its place. The new file takes the name in one step, so a running one is not harmed.
fn place(program: &Path) -> Result<()> {
    let own = std::env::current_exe()?;
    if own.canonicalize().ok() == program.canonicalize().ok().or(Some(PathBuf::new())) {
        return Ok(());
    }
    let folder = program.parent().context("a program without a folder")?;
    std::fs::create_dir_all(folder).with_context(|| format!("make {}", folder.display()))?;
    let new = program.with_extension("new");
    std::fs::copy(&own, &new).with_context(|| format!("write {}", new.display()))?;
    #[cfg(unix)]
    std::fs::set_permissions(&new, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    // Windows does not let a running program be replaced, but it may have another name.
    if cfg!(windows) && program.exists() {
        let old = program.with_extension("old");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(program, old)?;
    }
    std::fs::rename(&new, program).with_context(|| format!("write {}", program.display()))
}

/// Keeps a setting where the program reads it. The file belongs to whoever has the folder, which is the user that
/// systemd made for the service.
fn keep(data: &Path, name: &str, value: &str) -> Result<()> {
    settings::set(data, name, value)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let owner = std::fs::metadata(data)?;
        std::os::unix::fs::chown(settings::file(data), Some(owner.uid()), Some(owner.gid()))?;
    }
    Ok(())
}

/// A folder that only its owner opens, because the keys of the numbers lie in it.
fn private(plan: &Plan) -> Result<()> {
    let data = &plan.data;
    #[cfg(unix)]
    if plan.starter == Starter::System {
        return beside(data);
    }
    if data.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(data).with_context(|| format!("make {}", data.display()))?;
    #[cfg(unix)]
    std::fs::set_permissions(data, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    if plan.starter == Starter::Tasks {
        // Full rights for the system, for administrators and for the account that runs it. Nobody else inherits any.
        let rights = ["*S-1-5-18", "*S-1-5-32-544", "*S-1-5-19"].map(|who| format!("{who}:(OI)(CI)F"));
        let [a, b, c] = rights.each_ref().map(String::as_str);
        tell("icacls", &[&data.to_string_lossy(), "/inheritance:r", "/grant:r", a, b, c])?;
    }
    Ok(())
}

/// systemd keeps the data of a service with a user of its own in /var/lib/private and leaves a link in /var/lib. It
/// moves a folder there by itself, but SELinux forbids it that on AlmaLinux and its relatives, and then the service
/// never starts. So setup makes the folder where systemd wants it, and moves one that is still in the old place.
#[cfg(unix)]
fn beside(data: &Path) -> Result<()> {
    use std::os::unix::fs::{DirBuilderExt, symlink};
    if data.is_symlink() {
        return Ok(());
    }
    let (Some(folder), Some(name)) = (data.parent(), data.file_name()) else { bail!("a folder without a name") };
    let closed = folder.join("private");
    let own = closed.join(name);
    let made = |at: &Path| std::fs::DirBuilder::new().recursive(true).mode(0o700).create(at);
    made(&closed).with_context(|| format!("make {}", closed.display()))?;
    if data.exists() {
        std::fs::rename(data, &own).with_context(|| format!("move {} to {}", data.display(), own.display()))?;
        std::fs::set_permissions(&own, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    } else {
        made(&own).with_context(|| format!("make {}", own.display()))?;
    }
    symlink(Path::new("private").join(name), data).with_context(|| format!("make {}", data.display()))
}

fn mine(plan: &Plan) -> Result<bool> {
    match std::fs::read_to_string(&plan.entry) {
        Ok(text) => Ok(text.contains(MARK)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("read {}", plan.entry.display())),
    }
}

fn stop(plan: &Plan) {
    // It may not run, or not be known yet. Whether the new one starts is asked afterwards.
    let _ = match plan.starter {
        Starter::System => tell("systemctl", &["stop", "wavepost"]),
        Starter::User => tell("systemctl", &["--user", "stop", "wavepost"]),
        Starter::Launchd => tell("launchctl", &["bootout", &format!("{}/wavepost", gui())]),
        // Switched off first, or its next minute could start the old program again. The new task is on by itself.
        Starter::Tasks => tell("schtasks", &["/Change", "/TN", "WavePost", "/DISABLE"])
            .and_then(|()| tell("schtasks", &["/End", "/TN", "WavePost"])),
    };
}

/// The name launchd has for the desktop of this user.
fn gui() -> String {
    #[cfg(unix)]
    return format!("gui/{}", rustix::process::getuid().as_raw());
    #[cfg(not(unix))]
    String::new()
}

fn start(plan: &Plan) -> Result<()> {
    if let Some(folder) = plan.entry.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&plan.entry, plan.text()).with_context(|| format!("write {}", plan.entry.display()))?;
    match plan.starter {
        Starter::System => {
            tell("systemctl", &["daemon-reload"])?;
            tell("systemctl", &["enable", "wavepost"])?;
            tell("systemctl", &["restart", "wavepost"])
        }
        Starter::User => {
            tell("systemctl", &["--user", "daemon-reload"])?;
            tell("systemctl", &["--user", "enable", "wavepost"])?;
            tell("systemctl", &["--user", "restart", "wavepost"])
        }
        Starter::Launchd => {
            // It takes a moment until an old one is gone, and until then launchd refuses the new one.
            let begun = Instant::now();
            loop {
                match tell("launchctl", &["bootstrap", &gui(), &plan.entry.to_string_lossy()]) {
                    Err(_) if begun.elapsed() < Duration::from_secs(10) => {
                        std::thread::sleep(Duration::from_millis(300));
                    }
                    done => return done,
                }
            }
        }
        Starter::Tasks => {
            tell("schtasks", &["/Create", "/TN", "WavePost", "/XML", &plan.entry.to_string_lossy(), "/F"])?;
            tell("schtasks", &["/Run", "/TN", "WavePost"])
        }
    }
}

/// Where its last words are, for when it does not start.
fn words(plan: &Plan) -> String {
    match plan.starter {
        Starter::System => "journalctl -u wavepost -n 30".into(),
        Starter::User => "journalctl --user -u wavepost -n 30".into(),
        Starter::Launchd => format!("tail -n 30 {}", plan.data.with_file_name("wavepost.log").display()),
        Starter::Tasks => format!("$env:WAVEPOST_DATA = \"{}\"; wavepost doctor", plan.data.display()),
    }
}

fn remove(plan: &Plan) -> Result<()> {
    if !mine(plan)? {
        bail!("Setup has not installed WavePost here, so there is nothing to take away.");
    }
    stop(plan);
    match plan.starter {
        Starter::System => tell("systemctl", &["disable", "wavepost"])?,
        Starter::User => tell("systemctl", &["--user", "disable", "wavepost"])?,
        Starter::Launchd => {}
        Starter::Tasks => tell("schtasks", &["/Delete", "/TN", "WavePost", "/F"])?,
    }
    std::fs::remove_file(&plan.entry)?;
    match plan.starter {
        Starter::System => tell("systemctl", &["daemon-reload"])?,
        Starter::User => tell("systemctl", &["--user", "daemon-reload"])?,
        Starter::Launchd | Starter::Tasks => {}
    }
    println!("WavePost no longer starts by itself. Two things stay, and you may delete them:");
    println!("  the program  {}", plan.program.display());
    println!("  your data    {}   with the keys of your numbers and all messages", plan.data.display());
    Ok(())
}

/// The gateway that was just started.
struct Here {
    http: reqwest::Client,
    base: String,
    key: String,
}

impl Here {
    async fn call(&self, method: reqwest::Method, path: &str, body: Value) -> Result<Value> {
        let request = self.http.request(method, format!("{}{path}", self.base)).bearer_auth(&self.key);
        let answer = if body.is_null() { request } else { request.json(&body) }.send().await?;
        let (status, said) = (answer.status(), answer.json::<Value>().await.unwrap_or_default());
        ensure!(status.is_success(), "{}", said["message"].as_str().unwrap_or(status.as_str()));
        Ok(said)
    }
}

/// The code as half blocks, two of its rows in one line of text.
fn drawn(code: &str) -> Result<Vec<String>> {
    let code = qrcode::QrCode::with_error_correction_level(code, qrcode::EcLevel::L)?;
    let picture = code.render::<qrcode::render::unicode::Dense1x2>().quiet_zone(true).build();
    Ok(picture.lines().map(str::to_owned).collect())
}

/// Shows the code until a phone has scanned it. False when the person wants to do it later.
async fn link(here: &Here) -> Result<bool> {
    let get = reqwest::Method::GET;
    let devices = here.call(get.clone(), "/v1/devices", Value::Null).await?;
    if devices.as_array().is_some_and(|all| all.iter().any(|d| !d["jid"].is_null())) {
        return Ok(true);
    }
    let waits = devices.as_array().and_then(|all| all.first()).and_then(|d| d["id"].as_str()).map(str::to_owned);
    let device = match waits {
        Some(id) => id,
        None => {
            let made = here.call(reqwest::Method::POST, "/v1/devices", json!({ "id": "main" })).await?;
            made["id"].as_str().context("a device without a name")?.to_owned()
        }
    };
    let path =
        format!("/v1/devices/{}", percent_encoding::utf8_percent_encode(&device, percent_encoding::NON_ALPHANUMERIC));
    println!("\n{}\n", bold("Link your WhatsApp number"));
    println!("On your phone open WhatsApp, Settings, Linked devices, Link a device, and scan this code.");
    println!("Press Enter to do it later in the dashboard.\n");
    #[cfg(windows)]
    crate::system::colours();
    let (later, mut said) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = std::io::stdin().read_line(&mut String::new());
        let _ = later.send(());
    });
    let (mut shown, mut lines) = (String::new(), 0);
    loop {
        let scan = here.call(get.clone(), &format!("{path}/qr"), Value::Null).await?;
        if scan["linked"] == true {
            break;
        }
        let code = scan["code"].as_str().unwrap_or_default();
        if code != shown && !code.is_empty() {
            let picture = drawn(code)?;
            // The new code takes the place of the old one.
            if lines > 0 {
                print!("\x1b[{lines}A\x1b[J");
            }
            lines = picture.len();
            // Black on white, whatever colours the terminal has.
            picture.iter().for_each(|line| println!("\x1b[38;5;16;48;5;231m{line}\x1b[0m"));
            code.clone_into(&mut shown);
        }
        tokio::select! {
            _ = &mut said => return Ok(false),
            () = tokio::time::sleep(Duration::from_millis(700)) => {}
        }
    }
    let device = here.call(get, &path, Value::Null).await?;
    let number = device["jid"].as_str().and_then(|jid| jid.split('@').next()).unwrap_or_default().to_owned();
    println!();
    done(&format!("{number} is linked"));
    Ok(true)
}

/// Whether the program for sound and video is there. A service of launchd has a path of its own.
fn has_ffmpeg() -> bool {
    let quiet = |program: &str| Command::new(program).arg("-version").output().is_ok_and(|done| done.status.success());
    let brew = ["/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg", "/usr/local/opt/ffmpeg-full/bin/ffmpeg"];
    quiet("ffmpeg") || brew.iter().any(|at| Path::new(at).is_file())
}

pub async fn run(args: &[String]) -> Result<()> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let (mut wanted, mut open) = (None, None);
    let (mut yes, mut away) = (false, false);
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        match arg.as_str() {
            "--yes" => yes = true,
            "--remove" => away = true,
            "--listen" => {
                wanted = Some(left.next().context("--listen needs an address, such as 0.0.0.0:3000")?.clone())
            }
            "--https" => {
                let name = left.next().context("--https needs a name, such as wa.example.com, or yes")?;
                open = Some(match name.as_str() {
                    "no" => "no".to_owned(),
                    name => crate::https::Own::read(name, None)?.found().await?.names.join(","),
                });
            }
            other => bail!("There is no option {other}. `wavepost setup --help` shows what there is."),
        }
    }
    if in_container() {
        ensure!(
            !away,
            "In a container there is nothing to remove. `docker compose down` ends it, and the volume keeps your data."
        );
        return welcome(&crate::cli::data(), None, yes).await;
    }
    let starter = starter()?;
    let mut plan = Plan::new(starter, &home(starter)?, String::new());
    if away {
        return remove(&plan);
    }
    let (ours, there) = (mine(&plan)?, plan.entry.exists());
    ensure!(
        ours || !there,
        "There is a service for WavePost already, which setup did not make: {}. It stays as it is.",
        plan.entry.display()
    );
    if !yes && !std::io::stdin().is_terminal() {
        bail!("add --yes to install without being asked");
    }
    // An installation keeps its address. Its own program holds the port now, so nobody asks whether it is free.
    let kept = settings::read(&plan.data).ok().and_then(|all| all.get("WAVEPOST_LISTEN").cloned());
    let usual = kept.clone().unwrap_or_else(|| "127.0.0.1:3000".into());
    plan.listen = match &wanted {
        Some(address) if !address.contains(':') => bail!("{address} has no port. Write it like 0.0.0.0:3000."),
        Some(address) if ours && *address == usual => address.clone(),
        Some(address) => free(address, true)?,
        None if ours => usual,
        None => free(&usual, false)?,
    };
    println!(
        "{}\n",
        bold(&format!("{} WavePost {}", if ours { "Update to" } else { "Install" }, crate::update::running()))
    );
    println!("  Program  {}", plan.program.display());
    println!("  Data     {}", plan.data.display());
    println!("  Starts   {}", plan.how());
    if ours || wanted.is_some() || !plan.listen.ends_with(":3000") {
        let reach = if is_near_only(&plan.listen) {
            "only from this computer"
        } else {
            "from every computer that reaches this one"
        };
        println!("  Address  {}, {reach}", plan.listen);
    }
    println!(
        "\nYour numbers and messages stay on this computer. `wavepost setup --remove` takes the program away again.\n"
    );
    if !yes && !ask(if ours { "Update it?" } else { "Install it?" })? {
        println!("Nothing was changed.");
        return Ok(());
    }
    println!();
    let opened_before = settings::read(&plan.data).is_ok_and(|all| all.contains_key("WAVEPOST_HTTPS"));
    let has_screen =
        ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|name| std::env::var_os(name).is_some_and(|v| !v.is_empty()));
    if open.is_none() && !opened_before && !ours && !yes && starter == Starter::System && !has_screen {
        open = ask_where().await?;
        println!();
    }
    if ours {
        stop(&plan);
    }
    place(&plan.program)?;
    done("The program is in its place");
    private(&plan)?;
    if kept.as_deref() != Some(&plan.listen) && (kept.is_some() || plan.listen != "127.0.0.1:3000") {
        keep(&plan.data, "WAVEPOST_LISTEN", &plan.listen)?;
    }
    if let Some(name) = &open {
        keep(&plan.data, "WAVEPOST_HTTPS", name)?;
    }
    if !ours && !yes && crate::cli::has_other() {
        // It shows what would come along, and asks by itself. Whatever it says, the installation goes on.
        println!("\nThere is another gateway on this computer.\n");
        let moved = Command::new(&plan.program).arg("move").env("WAVEPOST_DATA", &plan.data).status();
        if !moved.is_ok_and(|how| how.success()) {
            println!("Its numbers stay there for now. `wavepost move --help` says how to bring them later.");
        }
        println!();
    }
    start(&plan)?;
    if plan.starter == Starter::User && tell("loginctl", &["enable-linger"]).is_err() {
        println!("  look  It ends when you log out. Run `sudo loginctl enable-linger {}` to keep it on.", user());
    }
    // Windows keeps a replaced program for as long as it ran.
    let _ = std::fs::remove_file(plan.program.with_extension("old"));
    welcome(&plan.data, Some(&plan), yes).await
}

/// From a program that starts to a linked number and an open dashboard. Without a plan it runs in a container.
async fn welcome(data: &Path, plan: Option<&Plan>, yes: bool) -> Result<()> {
    // From here on it reads what the new gateway reads.
    settings::load(data)?;
    let (listen, https) = (settings::listen()?, settings::https()?.is_some());
    let begun = Instant::now();
    while crate::doctor::answers(&listen, https).is_err() {
        ensure!(
            begun.elapsed() < Duration::from_secs(60),
            "WavePost gives no answer yet. Its last words: {}",
            plan.map_or("docker compose logs wavepost".into(), words)
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    if plan.is_some() {
        done("WavePost runs and starts by itself");
        if !has_ffmpeg() {
            println!("  look  Voice notes and video need ffmpeg. Install it when you want to send them.");
        }
    }
    let base = crate::call::here()?;
    let http = crate::call::client(false, &base.parse()?)?;
    let here = Here { http, base, key: crate::call::key(data)? };
    // In a container the address of this network means nothing to anybody outside it.
    let mut place = if plan.is_some() { seen(&here.base) } else { here.base.replace("127.0.0.1", "localhost") };
    let mut tunnel = plan.is_some_and(|plan| plan.starter == Starter::System) && is_near_only(&listen);
    if settings::own_https()?.is_some() {
        println!("  ...   Getting the certificate for HTTPS, some seconds");
        match opened(&here).await {
            Ok(address) => {
                done(&format!("{address} is open, and WavePost renews its certificate"));
                (place, tunnel) = (address + &settings::base_path_now()?, false);
            }
            Err(e) => println!("  look  {e} WavePost goes on trying."),
        }
    }
    if !yes && std::io::stdin().is_terminal() {
        match link(&here).await {
            Ok(true) => {}
            Ok(false) => println!("Choose \"Link a number\" in the dashboard when you are ready."),
            // The dashboard says why, and has the same code.
            Err(e) => println!("The code cannot be shown here: {e}"),
        }
    }
    let start = here.call(reqwest::Method::POST, "/v1/session/link", Value::Null).await?;
    let code = start["code"].as_str().unwrap_or_default();
    println!("\n{}\n", bold("Open the dashboard"));
    if tunnel {
        let port = listen.rsplit(':').next().unwrap_or("3000");
        println!("First run this on your own computer, and leave it open:");
        println!("  ssh -L {port}:127.0.0.1:{port} {}\n", settings::ssh_target());
        println!("Then open this link in your browser. It works once, within an hour:");
    } else {
        println!("This link works once, within an hour:");
    }
    println!("  {place}/dashboard/#start={code}");
    match plan {
        Some(_) => println!("\nLater you sign in with your API key. It is in {}", data.join("api-key").display()),
        None => println!("\nLater you sign in with your API key: docker compose exec wavepost cat /data/api-key"),
    }
    if plan.is_some_and(|plan| plan.starter == Starter::Launchd) {
        println!("WavePost runs while you are logged in. A Mac that sleeps sends nothing.");
    }
    Ok(())
}

fn is_near_only(listen: &str) -> bool {
    ["127.", "localhost:", "[::1]:"].iter().any(|near| listen.starts_with(near))
}

/// The address for a browser. One that listens everywhere is seen at the address this computer has in its network.
fn seen(base: &str) -> String {
    let everywhere = settings::listen().is_ok_and(|at| at.starts_with("0.0.0.0:") || at.starts_with("[::]:"));
    match crate::https::address_in_network() {
        Some(own) if everywhere => base.replace("127.0.0.1", &own.to_string()).replace("[::1]", &own.to_string()),
        _ => base.to_owned(),
    }
}

fn user() -> String {
    std::env::var("USER").unwrap_or_else(|_| "NAME".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_gets_the_paths_and_the_mark() {
        for (starter, home) in [
            (Starter::System, "/"),
            (Starter::User, "/home/ana"),
            (Starter::Launchd, "/Users/ana & co"),
            (Starter::Tasks, "C:/"),
        ] {
            let plan = Plan::new(starter, Path::new(home), "127.0.0.1:3000".into());
            let text = plan.text();
            let program =
                plan.program.to_string_lossy().replace('/', if starter == Starter::Tasks { "\\" } else { "/" });
            assert!(text.contains(MARK) && text.contains(&xml(&program)), "{text}");
            let folder = plan.data.to_string_lossy().into_owned();
            // Windows starts it in the folder that holds the data.
            assert!(starter == Starter::Tasks || text.contains(&xml(&folder)), "{text}");
        }
        let system = Plan::new(Starter::System, Path::new("/"), String::new());
        assert_eq!(system.data, Path::new("/var/lib/wavepost"));
        let mine = Plan::new(Starter::User, Path::new("/home/ana"), String::new());
        assert_eq!(mine.program, Path::new("/home/ana/.local/bin/wavepost"));
    }

    #[cfg(unix)]
    #[test]
    fn a_system_service_finds_its_folder_where_systemd_wants_it() {
        use std::os::unix::fs::PermissionsExt;
        let lib = tempfile::tempdir().unwrap();
        let data = lib.path().join("wavepost");
        // One that an earlier setup left in the old place.
        std::fs::create_dir(&data).unwrap();
        std::fs::write(data.join("settings.env"), "WAVEPOST_LISTEN=127.0.0.1:3001").unwrap();
        for _ in 0..2 {
            beside(&data).unwrap();
            assert_eq!(std::fs::read_link(&data).unwrap(), Path::new("private/wavepost"));
            assert!(data.join("settings.env").exists());
            let mode = std::fs::metadata(lib.path().join("private")).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700, "nobody else looks in");
        }
        let new = lib.path().join("new");
        beside(&new).unwrap();
        assert!(new.is_dir() && new.is_symlink());
    }

    #[test]
    fn a_taken_port_leads_to_the_next_one() {
        let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = taken.local_addr().unwrap();
        if at.port() > 65_000 {
            return;
        }
        let next = free(&at.to_string(), false).unwrap();
        assert!(next != at.to_string() && next.starts_with("127.0.0.1:"), "{next}");
        let why = free(&at.to_string(), true).unwrap_err().to_string();
        assert!(why.contains("--listen"), "{why}");
    }

    #[test]
    fn a_code_of_whatsapp_fits_a_terminal() {
        let code = format!("2@{}", "aB3/".repeat(58));
        let lines = drawn(&code).unwrap();
        let wide = lines.iter().map(|line| line.chars().count()).max().unwrap();
        assert!(lines.len() <= 40 && wide <= 80, "{} lines, {wide} wide", lines.len());
    }
}
