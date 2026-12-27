//! docs/complaints.json promises an answer to each trouble other gateways' users reported. A promise needs its proof.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

fn tests_in(folder: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            tests_in(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let code = std::fs::read_to_string(&path).unwrap();
            for part in code.split("test]\n").skip(1).chain(code.split("test(").skip(1)) {
                let name = part.split_once("fn ").and_then(|(_, rest)| rest.split_once('('));
                found.extend(name.map(|(name, _)| name.to_owned()));
            }
        }
    }
}

#[test]
fn every_complaint_has_one_answer_and_every_yes_a_test() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ledger = std::fs::read_to_string(root.join("docs/complaints.json")).unwrap();
    let ledger: Value = serde_json::from_str(&ledger).unwrap();
    let mut tests = BTreeSet::new();
    tests_in(&root.join("src"), &mut tests);
    tests_in(&root.join("tests/it"), &mut tests);

    let (mut wrong, mut seen, mut ids) = (Vec::new(), BTreeMap::new(), BTreeSet::new());
    for trouble in ledger["troubles"].as_array().unwrap() {
        let id = trouble["id"].as_str().unwrap();
        if !ids.insert(id) {
            wrong.push(format!("{id} is there twice"));
        }
        let area = trouble["area"].as_str().unwrap();
        if ledger["areas"][area].is_null() {
            wrong.push(format!("{id} is in the area {area}, which has no title"));
        }
        let answered = trouble["answer"].as_str().is_some_and(|a| !a.is_empty());
        let proofs: Vec<_> = trouble["tests"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        match trouble["state"].as_str().unwrap() {
            "done" if proofs.is_empty() || !answered => wrong.push(format!("{id} is done without a test or an answer")),
            "outside" if !answered => wrong.push(format!("{id} does not apply, and does not say why")),
            "done" | "outside" | "open" => {}
            other => wrong.push(format!("{id} has the state {other}")),
        }
        wrong.extend(proofs.iter().filter(|t| !tests.contains(**t)).map(|t| format!("{id} names the test {t}")));
        for (project, issues) in trouble["issues"].as_object().unwrap() {
            for issue in issues.as_array().unwrap() {
                if let Some(other) = seen.insert((project.clone(), issue.as_u64().unwrap()), id) {
                    wrong.push(format!("{project} {issue} is under {other} and {id}"));
                }
            }
        }
    }
    for (project, about) in ledger["projects"].as_object().unwrap() {
        let have = seen.keys().filter(|(p, _)| p == project).count() as u64;
        if about["read"].as_u64() != Some(have) {
            wrong.push(format!("{project}: {} issues were read and {have} have an answer", about["read"]));
        }
    }
    assert!(wrong.is_empty(), "{} things to repair:\n{}", wrong.len(), wrong.join("\n"));
}
