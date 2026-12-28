//! `wavepost bench` measures this program, here with a run that is far too small to say anything.
#![cfg(unix)]

use serde_json::Value;

use crate::start::wavepost;

#[test]
fn a_small_bench_loses_nothing_and_leaves_nothing_behind() {
    let dir = tempfile::tempdir().unwrap();
    // The settings of the gateway that runs here do not reach the copy, or this address would stop its start.
    let mut bench = wavepost(&dir.path().join("data"), &[("WAVEPOST_LISTEN", "nowhere")]);
    bench.env("TMPDIR", dir.path()).args(["bench", "--json", "--messages", "200", "--kills", "3", "--rest", "1"]);
    let output = bench.output().unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["promised"], 200, "{report}");
    assert_eq!(
        (&report["kills"], &report["lost"], &report["sent_twice"]),
        (&3.into(), &0.into(), &0.into()),
        "{report}"
    );
    for measured in ["first_answer_seconds", "answers_per_second", "messages_per_second", "back_after_kill_seconds"] {
        assert!(report[measured].as_f64().is_some_and(|n| n > 0.0), "{measured}: {report}");
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "it left a folder behind");
}

#[test]
fn bench_says_which_gateways_it_knows() {
    let dir = tempfile::tempdir().unwrap();
    let output = wavepost(dir.path(), &[]).args(["bench", "nobody"]).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("These are: gowa, wuzapi, evolution-api"));
}
