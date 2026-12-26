//! The real program: its settings, its start, its end, and what it says when it cannot start.
#![cfg(unix)]

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const NOBODY: u32 = 65534;

fn wigwag(data: &Path, settings: &[(&str, &str)]) -> Command {
    let mut program = Command::new(env!("CARGO_BIN_EXE_wigwag"));
    // Only what a test sets, so the environment of whoever runs it changes nothing.
    program.env_clear().env("PATH", std::env::var_os("PATH").unwrap_or_default());
    program.env("WIGWAG_DATA", data).envs(settings.iter().copied()).stdout(Stdio::piped()).stderr(Stdio::piped());
    program
}

/// Below the ports that the system hands out by itself, so that no other test gets it in the meantime.
fn free_port() -> String {
    let free = |port: &u16| std::net::TcpListener::bind(("0.0.0.0", *port)).is_ok();
    let mut any = std::iter::repeat_with(|| 20_000 + (uuid::Uuid::new_v4().as_u128() % 12_000) as u16);
    any.find(free).unwrap().to_string()
}

/// Starts it and reads its log up to the line with the dashboard.
fn started(data: &Path, settings: &[(&str, &str)]) -> (Child, String) {
    let mut child = wigwag(data, settings).arg("--demo").spawn().unwrap();
    let mut log = String::new();
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        log += &line.unwrap();
        log.push('\n');
        if log.contains("/dashboard/") {
            return (child, log);
        }
    }
    // Its log has ended, so the program has too.
    let why = told(&child.wait_with_output().unwrap());
    panic!("it did not start: {log}{why}");
}

fn stop(mut child: Child) {
    let id = rustix::process::Pid::from_child(&child);
    rustix::process::kill_process(id, rustix::process::Signal::TERM).unwrap();
    let from = Instant::now();
    assert!(child.wait().unwrap().success(), "it ends in order");
    assert!(from.elapsed() < Duration::from_secs(9), "Docker would have killed it");
}

fn told(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn health(data: &Path, settings: &[(&str, &str)]) -> bool {
    wigwag(data, settings).arg("health").output().unwrap().status.success()
}

#[test]
fn it_listens_where_the_settings_say_and_ends_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("made/by/it");
    let (panel, own) = (free_port(), free_port());
    let port = [("PORT", panel.as_str())];
    assert!(!health(&data, &port), "nobody is there yet");
    let (child, log) = started(&data, &port);
    assert!(log.contains(&format!("localhost:{panel}")) && log.contains("#start="), "{log}");
    assert!(health(&data, &port));
    stop(child);

    // Nobody has opened the link yet, so the next start shows a new one. Its own setting is stronger than the one of
    // the panel.
    let own = format!("127.0.0.1:{own}");
    let both = [("PORT", panel.as_str()), ("WIGWAG_LISTEN", own.as_str()), ("WIGWAG_BASE_PATH", "/wa")];
    let (child, log) = started(&data, &both);
    assert!(log.contains(&format!("{own}/wa/dashboard/#start=")), "{log}");
    assert!(health(&data, &both) && !health(&data, &port));
    stop(child);
}

#[test]
fn a_secret_can_stand_in_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let (login, data, port) = (dir.path().join("login"), dir.path().join("data"), free_port());
    std::fs::write(&login, "ana:from-a-file\n").unwrap();
    let settings = [("PORT", port.as_str()), ("WIGWAG_BASIC_AUTH_FILE", login.to_str().unwrap())];
    let (child, log) = started(&data, &settings);
    assert!(!log.contains("WIGWAG_BASIC_AUTH_FILE"), "it is a setting that is known: {log}");
    let ask = |login: &str| {
        let url = format!("http://{login}@127.0.0.1:{port}/v1/devices");
        let code = Command::new("curl").args(["-s", "-o", "/dev/null", "-w", "%{http_code}", &url]).output().unwrap();
        String::from_utf8(code.stdout).unwrap()
    };
    assert_eq!((ask("ana:from-a-file").as_str(), ask("ana:wrong").as_str()), ("200", "401"));
    stop(child);

    let gone = [("WIGWAG_BASIC_AUTH_FILE", "/not/there")];
    let refused = wigwag(&data, &gone).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains("WIGWAG_BASIC_AUTH_FILE names /not/there"));
}

#[test]
fn it_says_why_it_cannot_start() {
    let dir = tempfile::tempdir().unwrap();
    let open = std::os::unix::fs::PermissionsExt::from_mode;
    std::fs::set_permissions(dir.path(), open(0o755)).unwrap();
    let theirs = dir.path().join("theirs");
    std::fs::create_dir(&theirs).unwrap();
    std::fs::set_permissions(&theirs, open(0o555)).unwrap();
    // A volume that belongs to another user. The owner of a computer may write everywhere, so this one is nobody.
    let mut program = wigwag(&theirs, &[]);
    if rustix::process::geteuid().is_root() {
        program.uid(NOBODY).gid(NOBODY).current_dir("/");
        let refused = told(&program.arg("--demo").output().unwrap());
        assert!(refused.contains("cannot use the data folder") && refused.contains("theirs"), "{refused}");
        assert!(refused.contains("Give it to user 65534") && refused.contains("WIGWAG_DATA"), "{refused}");
    }

    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = taken.local_addr().unwrap().to_string();
    let data = dir.path().join("own");
    let refused = wigwag(&data, &[("WIGWAG_LISTEN", at.as_str())]).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains(&at), "{}", told(&refused));

    let refused = wigwag(&data, &[("PORT", "eighty")]).arg("--demo").output().unwrap();
    assert!(!refused.status.success() && told(&refused).contains("PORT is a number"), "{}", told(&refused));
    let refused = wigwag(&data, &[]).arg("--dmeo").output().unwrap();
    assert!(refused.status.code() == Some(2) && told(&refused).contains("does not know \"--dmeo\""));
}
