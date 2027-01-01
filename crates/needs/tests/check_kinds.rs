//! What `check: service`, `check: gpu` and `check: env` answer, so a missing need never reads ok.

use std::collections::BTreeMap;
use std::time::Duration;

use needs::check::check_needs;
use needs::host::Host;
use needs::repo::load_needs;

/// A machine with the listed command lines (each succeeds), variables and render node.
#[derive(Default)]
struct Machine {
    commands: Vec<&'static str>,
    env: BTreeMap<&'static str, &'static str>,
    render_node: Option<bool>,
}

impl Host for Machine {
    fn os(&self) -> &'static str {
        "linux"
    }
    fn which(&self, name: &str) -> bool {
        self.commands
            .iter()
            .any(|line| line.split(' ').next() == Some(name))
    }
    fn env(&self, name: &str) -> Option<String> {
        self.env.get(name).map(|value| (*value).to_owned())
    }
    fn run(&self, argv: &[&str], _timeout: Duration) -> Option<String> {
        self.commands
            .contains(&argv.join(" ").as_str())
            .then(String::new)
    }
    fn render_node(&self) -> Option<bool> {
        self.render_node
    }
    fn head(&self, _url: &str) -> bool {
        false
    }
}

/// The state and detail of one required need with the extra lines `keys`, checked in `develop`.
#[expect(
    clippy::unwrap_used,
    reason = "test setup: a failed write fails the test"
)]
fn answer(machine: &Machine, keys: &str) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    let text = format!(
        "version: 1\nneeds:\n  - contexts: [develop]\n    level: required\n    why: run\n    {keys}\n"
    );
    std::fs::write(dir.path().join("needs.yaml"), text).unwrap();
    let (needs, problems) = load_needs(dir.path());
    assert_eq!(problems, Vec::<String>::new());
    let mut rows = check_needs(machine, &needs, dir.path(), "develop", "", false);
    assert_eq!(rows.len(), 1);
    let row = rows.remove(0);
    (row.state, row.detail)
}

fn service(machine: &Machine, provided_by: &str) -> (String, String) {
    let keys =
        format!("kind: service\n    name: db\n    check: service\n    provided_by: {provided_by}");
    answer(machine, &keys)
}

#[test]
fn a_service_is_ok_only_when_its_provider_is_there() {
    let bare = Machine::default();
    let (state, detail) = service(&bare, "env:SAMPLE_URL");
    assert_eq!(state, "MISS");
    assert!(detail.contains("set SAMPLE_URL"), "{detail}");
    assert_eq!(service(&bare, "compose").0, "MISS");
    let (unknown, why) = service(&bare, "someone");
    assert_eq!(unknown, "MISS");
    assert!(why.contains("not provided"), "{why}");

    let set = Machine {
        env: BTreeMap::from([("SAMPLE_URL", "x")]),
        ..Machine::default()
    };
    assert_eq!(service(&set, "env:SAMPLE_URL").0, "ok");
    let docker = Machine {
        commands: vec!["docker info"],
        ..Machine::default()
    };
    assert_eq!(service(&docker, "compose").0, "ok");
}

fn gpu(machine: &Machine, extra: &str) -> (String, String) {
    let keys = format!("kind: hardware\n    name: gpu\n    check: gpu{extra}");
    answer(machine, &keys)
}

#[test]
fn a_missing_gpu_is_not_ok() {
    let none = Machine::default();
    // Every detail ends with the need's `why`.
    let (state, detail) = gpu(&none, "");
    assert_eq!(state, "MISS");
    assert!(detail.starts_with("no GPU found"), "{detail}");
    assert_eq!(gpu(&none, "\n    software_ok: true").0, "soft");
    let software_only = Machine {
        render_node: Some(false),
        ..Machine::default()
    };
    assert_eq!(gpu(&software_only, "").0, "MISS");
    // `nvidia-smi` is there, `nvidia-smi -L` fails.
    let broken = Machine {
        commands: vec!["nvidia-smi"],
        render_node: Some(true),
        ..Machine::default()
    };
    assert_eq!(gpu(&broken, "\n    api: cuda").0, "MISS");
    let cuda = Machine {
        commands: vec!["nvidia-smi -L"],
        ..Machine::default()
    };
    assert_eq!(gpu(&cuda, "\n    api: cuda").0, "ok");
}

#[test]
fn an_env_need_fails_while_any_variable_is_unset() {
    let keys = "kind: env\n    names: [FIRST_VAR, SECOND_VAR]\n    check: env";
    let mut machine = Machine {
        env: BTreeMap::from([("FIRST_VAR", "1")]),
        ..Machine::default()
    };
    let (state, detail) = answer(&machine, keys);
    assert_eq!(state, "MISS");
    assert!(detail.starts_with("unset: SECOND_VAR"), "{detail}");
    machine.env.insert("SECOND_VAR", "2");
    assert_eq!(answer(&machine, keys).0, "ok");
}
