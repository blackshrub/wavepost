//! `wavepost setup` as somebody runs it, with a `systemctl` that only starts and stops the program.
#![cfg(target_os = "linux")]

use std::os::unix::fs::{PermissionsExt, chown};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use crate::start::free_port;

const NOBODY: u32 = 65534;

const SYSTEMCTL: &str = r#"#!/bin/sh
echo "$*" >> "$HOME/asked"
case "$*" in
  "--user stop "* | "--user restart "*) [ -f "$HOME/pid" ] && kill "$(cat "$HOME/pid")"; rm -f "$HOME/pid" ;;
esac
case "$*" in
  "--user restart "*)
    WAVEPOST_DATA="$HOME/.local/share/wavepost" "$HOME/.local/bin/wavepost" --demo > "$HOME/log" 2>&1 &
    echo $! > "$HOME/pid" ;;
esac
"#;

/// The home of somebody who is not root, because root would install it for this whole computer.
struct Home(tempfile::TempDir);

impl Home {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let tools = home.path().join("tools");
        std::fs::create_dir(&tools).unwrap();
        for (name, text) in [("systemctl", SYSTEMCTL), ("loginctl", "#!/bin/sh\n")] {
            std::fs::write(tools.join(name), text).unwrap();
            std::fs::set_permissions(tools.join(name), PermissionsExt::from_mode(0o755)).unwrap();
        }
        if rustix::process::geteuid().is_root() {
            chown(home.path(), Some(NOBODY), Some(NOBODY)).unwrap();
        }
        Self(home)
    }

    fn setup(&self, args: &[&str]) -> (bool, String) {
        let mut program = Command::new(env!("CARGO_BIN_EXE_wavepost"));
        let path = format!("{}:/usr/bin:/bin", self.0.path().join("tools").display());
        program.arg("setup").args(args).env_clear().env("PATH", path).env("HOME", self.0.path());
        program.current_dir(self.0.path());
        if rustix::process::geteuid().is_root() {
            program.uid(NOBODY).gid(NOBODY);
        }
        let done = program.output().unwrap();
        let text = [done.stdout, done.stderr].map(|out| String::from_utf8(out).unwrap()).concat();
        (done.status.success(), text)
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.path().join(file)).unwrap_or_default()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = Command::new("kill").arg(self.read("pid").trim()).output();
    }
}

fn can_run() -> bool {
    Path::new("/run/systemd/system").is_dir() && !Path::new("/.dockerenv").exists()
}

#[tokio::test(flavor = "multi_thread")]
async fn setup_installs_updates_and_takes_away() {
    if !can_run() {
        return;
    }
    let home = Home::new();
    let at = format!("127.0.0.1:{}", free_port());
    let (fine, said) = home.setup(&["--yes", "--listen", &at]);
    assert!(fine, "{said}\n{}", home.read("log"));
    let unit = home.read(".config/systemd/user/wavepost.service");
    assert!(unit.contains("/.local/bin/wavepost") && unit.contains("WantedBy=default.target"), "{unit}");
    assert!(home.read("asked").contains("--user enable wavepost"), "{}", home.read("asked"));
    let data = home.0.path().join(".local/share/wavepost");
    assert_eq!(std::fs::metadata(&data).unwrap().permissions().mode() & 0o777, 0o700);

    // The link it prints signs a browser in, once.
    let code = said.split("#start=").nth(1).unwrap().split_whitespace().next().unwrap().to_owned();
    let enter = async || {
        let to = format!("http://{at}/v1/session");
        let ask = reqwest::Client::new().post(to).header("x-wavepost", "1").json(&json!({ "code": code }));
        ask.send().await.unwrap().status().as_u16()
    };
    assert_eq!((enter().await, enter().await), (201, 401));

    // Once more is an update: the same address and the same key.
    let key = home.read(".local/share/wavepost/api-key");
    let (fine, said) = home.setup(&["--yes"]);
    assert!(fine && said.contains("Update to") && said.contains(&at), "{said}");
    assert_eq!(home.read(".local/share/wavepost/api-key"), key);

    // Nobody gets a link without the key.
    let to = format!("http://{at}/v1/session/link");
    let client = reqwest::Client::new();
    assert_eq!(client.post(&to).send().await.unwrap().status(), 401);
    let made: Value = client.post(&to).bearer_auth(key.trim()).send().await.unwrap().json().await.unwrap();
    assert!(made["code"].as_str().is_some_and(|code| code.len() > 30), "{made}");

    let (fine, said) = home.setup(&["--remove"]);
    assert!(fine && said.contains("no longer starts"), "{said}");
    assert!(home.read(".config/systemd/user/wavepost.service").is_empty());
    assert_eq!(home.read(".local/share/wavepost/api-key"), key, "the data stays");
    let (fine, said) = home.setup(&["--remove"]);
    assert!(!fine && said.contains("nothing to take away"), "{said}");
}

#[test]
fn setup_leaves_a_service_of_somebody_else_alone() {
    if !can_run() {
        return;
    }
    let home = Home::new();
    let units = home.0.path().join(".config/systemd/user");
    std::fs::create_dir_all(&units).unwrap();
    std::fs::write(units.join("wavepost.service"), "[Service]\nExecStart=/opt/mine\n").unwrap();
    let (fine, said) = home.setup(&["--yes"]);
    assert!(!fine && said.contains("which setup did not make"), "{said}");
    let (fine, said) = home.setup(&["--remove"]);
    assert!(!fine && said.contains("nothing to take away"), "{said}");
    assert!(home.read(".config/systemd/user/wavepost.service").contains("/opt/mine"));

    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let other = Home::new();
    let (fine, said) = other.setup(&["--yes", "--listen", &taken.local_addr().unwrap().to_string()]);
    assert!(!fine && said.contains("cannot be used"), "{said}");
    let (fine, said) = other.setup(&[]);
    assert!(!fine && said.contains("--yes"), "{said}");
    assert!(!other.0.path().join(".local").exists(), "nothing is written before everything is clear");
}
