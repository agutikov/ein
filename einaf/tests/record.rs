//! **The experiment record**, with no model: a plan registered and run from
//! recorded calls, the record it writes, its evaluation, and the table made
//! from records ([the experiment record](../../docs/einaf/11-record.md)).
//!
//! The record is made once, by `einaf run` on [`PLAN`] with its clock a day
//! (no verdict depends on how fast the machine is), two one shots
//! recorded before (`zebra-contradiction`, whose program is dead at root, and
//! `bob1`, whose program prints *Bob has 1, 3 and 5 apples*), each answered from its
//! calls; every check that needs a record reads that one or a copy of it.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use ein_corpus::Scratch;
use einaf::metrics;
use einaf::model::{Recorded, Slim};
use einaf::record::report::{ReportOptions, report};
use einaf::record::{self, Record, config, plan::Plan};

/// The plan the record is made from, from the repository's root.
const PLAN: &str = "einaf/tests/fixtures/record/plan.json";

fn einaf<S: AsRef<OsStr>>(args: &[S]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_einaf"))
        .args(args)
        .current_dir(ein_corpus::repo_root())
        .output()
        .expect("einaf runs");
    (
        out.status.code().expect("an exit code"),
        String::from_utf8(out.stdout).expect("UTF-8"),
        String::from_utf8(out.stderr).expect("UTF-8"),
    )
}

fn plan() -> Plan {
    let text = std::fs::read_to_string(ein_corpus::repo_root().join(PLAN)).expect("the plan");
    serde_json::from_str(&text).expect("a plan")
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), &target).unwrap();
        }
    }
}

/// Edit a record's `config.json` as JSON, then evaluate it again, as
/// `einaf evaluate` would.
fn edit_config(dir: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = dir.join(record::CONFIG);
    let mut v: serde_json::Value = serde_json::from_str(&read(&path)).unwrap();
    edit(&mut v);
    std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
    let r = Record::open(dir).expect("the record");
    std::fs::write(dir.join(record::METRICS), metrics::evaluate(&r).to_json()).unwrap();
}

#[test]
fn a_plan_is_checked_before_it_is_registered() {
    let p = plan();
    p.check().expect("the fixture's plan");
    let refused = |edit: &dyn Fn(&mut Plan), why: &str| {
        let mut q = p.clone();
        edit(&mut q);
        let e = q.check().expect_err(why);
        assert!(e.contains(why), "{e}");
    };
    refused(&|q| q.arm = "B5".to_string(), "make B2");
    refused(
        &|q| {
            q.arm = "B5".to_string();
            q.strategy = "repair".to_string();
            q.level = Some("F8".to_string());
        },
        "runs the arms B2 and not B5",
    );
    refused(&|q| q.benchmark.split = "test".to_string(), "opens_test");
    refused(
        &|q| q.instances[1].id = q.instances[0].id.clone(),
        "named twice",
    );
    refused(
        &|q| q.instances[0].id = "a/b".to_string(),
        "a name of letters",
    );
    refused(
        &|q| q.instances[0].answer_line = "poem".to_string(),
        "answer line poem",
    );
    refused(&|q| q.instances[0].replay = None, "recorded calls");
    refused(&|q| q.readings.clear(), "reading each outcome");
    refused(
        &|q| q.instances[0].gold.class = Some("maybe".to_string()),
        "gold class",
    );
    refused(
        &|q| q.runtime = "server".to_string(),
        "model, replay or replay-in-order",
    );
    let mut in_order = p.clone();
    in_order.runtime = "replay-in-order".to_string();
    in_order.check().expect("in order");
    let mut opened = p.clone();
    opened.benchmark.split = "test".to_string();
    opened.benchmark.opens_test = Some("the Level B run".to_string());
    opened.check().expect("test, with a reason");
}

#[test]
fn ids_are_allocated_in_order_and_never_reused() {
    let s = Scratch::new("einaf-record-ids");
    let dir = s.path().to_str().unwrap();
    let register = || einaf(&["register", PLAN, "--experiments", dir]);
    for want in ["exp-0001", "exp-0002"] {
        let (code, out, err) = register();
        assert_eq!(code, 0, "{err}");
        assert_eq!(out, format!("{want}\n"));
        assert!(s.path().join(want).join(record::PLAN).is_file());
        assert!(s.path().join(want).join(record::README).is_file());
    }
    let index = read(&s.path().join(record::README));
    let lines: Vec<&str> = index.lines().filter(|l| l.starts_with("| [exp-")).collect();
    assert_eq!(lines.len(), 2, "{index}");
    assert!(lines[0].starts_with("| [exp-0001]") && lines[1].starts_with("| [exp-0002]"));
    assert!(
        lines.iter().all(|l| l.ends_with("| registered |")),
        "{index}"
    );
    // The registered plan names its id and each text by its digest.
    let p: Plan =
        serde_json::from_str(&read(&s.path().join("exp-0001").join(record::PLAN))).unwrap();
    assert_eq!(p.id.as_deref(), Some("exp-0001"));
    assert!(p.instances.iter().all(|i| {
        i.text_sha256
            .as_deref()
            .is_some_and(|d| d.starts_with("sha256:"))
    }));
    // A folder gone leaves its line, and its id is not given again.
    std::fs::remove_dir_all(s.path().join("exp-0002")).unwrap();
    assert_eq!(register().1, "exp-0003\n");
    // A plan refused is given no id.
    let bad = s.path().join("bad.json");
    std::fs::write(
        &bad,
        read(&ein_corpus::repo_root().join(PLAN)).replace("\"B2\"", "\"B4\""),
    )
    .unwrap();
    let (code, _, err) = einaf(&["register", bad.to_str().unwrap(), "--experiments", dir]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(register().1, "exp-0004\n");
    // An experiment never registered is not run.
    let (code, _, err) = einaf(&["run", "exp-0009", "--experiments", dir]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("exp-0009 is not registered"), "{err}");
}

#[test]
fn a_record_is_written_once_evaluated_to_one_text_and_tabled_from_records_alone() {
    let s = Scratch::new("einaf-record");
    let dir = s.path().to_str().unwrap();
    // The fixture's plan with its clock a day: the run replays its calls
    // through the kernel, and the plan's 60 s is a bound no verdict here
    // should depend on the machine to stay under.
    let far = Scratch::new("einaf-record-plan");
    let far_plan = far.path().join("plan.json");
    let mut plan: serde_json::Value =
        serde_json::from_str(&read(&ein_corpus::repo_root().join(PLAN))).unwrap();
    plan["formalization"]["options"]["clock_s"] = ein_corpus::FAR.as_secs().into();
    std::fs::write(&far_plan, serde_json::to_string_pretty(&plan).unwrap()).unwrap();
    let far_plan = far_plan.to_str().unwrap();
    let (code, out, err) = einaf(&["register", far_plan, "--experiments", dir]);
    assert_eq!((code, out.as_str()), (0, "exp-0001\n"), "{err}");

    // A replay plan takes no runtime.
    let (code, _, err) = einaf(&["run", "exp-0001", "--experiments", dir, "--model", "m.gguf"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("give no runtime"), "{err}");
    // Where the code is not its commit's, the run is refused unless told.
    let identity: serde_json::Value = serde_json::from_str(&einaf(&["identity"]).1).unwrap();
    if identity["repository"]["dirty"] == true {
        let (code, _, err) = einaf(&["run", "exp-0001", "--experiments", dir]);
        assert_eq!(code, 1, "{err}");
        assert!(err.contains("--allow-dirty runs it"), "{err}");
        assert!(!s.path().join("exp-0001").join(record::OUT).exists());
    }

    let (code, out, err) = einaf(&["run", "exp-0001", "--experiments", dir, "--allow-dirty"]);
    assert_eq!(code, 0, "{err}");
    let out_dir = s.path().join("exp-0001").join(record::OUT);
    assert_eq!(out.trim(), out_dir.to_str().unwrap());
    // Written once: a second run is refused, and writes nothing.
    let before = read(&out_dir.join(record::CONFIG));
    let (code, _, err) = einaf(&["run", "exp-0001", "--experiments", dir, "--allow-dirty"]);
    assert_eq!(code, 1);
    assert!(err.contains("has a record already"), "{err}");
    assert_eq!(read(&out_dir.join(record::CONFIG)), before);
    let index = read(&s.path().join(record::README));
    assert!(index.contains("| recorded at `"), "{index}");

    // The layout.
    for f in [
        record::CONFIG,
        record::MACHINE,
        record::INSTANCES,
        record::GENERATIONS,
        record::KERNEL,
        record::ANSWERS,
        record::EPISODES,
        record::METRICS,
    ] {
        assert!(out_dir.join(f).is_file(), "{f}");
    }
    for inst in ["zebra-contradiction", "bob1"] {
        let at = out_dir.join(record::PROGRAMS).join(inst).join("1");
        for f in [
            "step1.ein",
            "step2.ein",
            "step3.ein",
            "program.ein",
            "program.sidecar.json",
        ] {
            assert!(at.join(f).is_file(), "{inst}/1/{f}");
        }
    }
    let r = Record::open(&s.path().join("exp-0001")).expect("the record");
    let c = &r.config;
    assert_eq!(c.id, "exp-0001");
    assert_eq!(
        (c.arm.as_str(), c.grammar.as_str(), c.calls.as_str()),
        ("B2", "steps", "whole")
    );
    assert_eq!(c.model.answered_by, "replay");
    assert_eq!(c.model.replayed.len(), 2);
    assert!(c.model.calls_agree);
    assert_eq!(c.kernel.stdlib_from, "checkout");
    assert!(
        c.kernel.stdlib_differ.is_empty(),
        "{:?}",
        c.kernel.stdlib_differ
    );
    assert_eq!(c.kernel.config.len(), 2);
    assert_eq!(c.kernel.region_budget, 1 << 20);
    assert_eq!(c.kernel.deadline_s, Some(ein_corpus::FAR.as_secs()));
    assert_eq!(
        c.benchmark.split_digest,
        record::digest(read(&out_dir.join(record::INSTANCES)).as_bytes())
    );
    assert!(c.prompts.contains_key("steps/step1.v1.md") && c.prompts.contains_key("catalogue"));
    assert_eq!(c.repository.dirty, !c.repository.why.is_empty());
    // Every feedback object names the record's commit.
    // Each question once: steps 1 and 2 at root, the complete program (step
    // 3's judgement is its, the same call) under --no-search and --single.
    assert_eq!(r.kernel.len(), 8);
    let steps: Vec<&str> = r
        .kernel
        .iter()
        .filter(|k| k.episode == "bob1/1")
        .map(|k| k.step.as_str())
        .collect();
    assert_eq!(steps, ["1", "2", "complete", "complete"]);
    assert!(
        r.kernel
            .iter()
            .all(|k| k.feedback.kernel.commit == c.repository.commit)
    );
    assert!(r.kernel.iter().all(|k| k.program.is_some()));
    assert_eq!(r.calls.len(), 6);
    assert!(r.calls.iter().all(|k| k.step.is_some()));

    // Evaluated twice, one text, the one the run wrote; by the command too.
    let m = metrics::evaluate(&r);
    assert_eq!(m.to_json(), metrics::evaluate(&r).to_json());
    assert_eq!(m.to_json(), read(&out_dir.join(record::METRICS)));
    let (code, _, err) = einaf(&["evaluate", s.path().join("exp-0001").to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(&out_dir.join(record::METRICS)), m.to_json());
    // The values, worked from the two recordings: zebra-contradiction's three
    // calls (4 793 + 12 652 + 14 006 prompt tokens, 1 065 + 1 304 + 233
    // generated) and bob1's three (28 548 and 493); both programs complete,
    // one dead at root and one with a state; the answers the contradiction's
    // text, which the stand-in reads right, and *Bob has 1, 3 and 5 apples*,
    // three rows, wrong.
    let value = |name: &str| {
        let x = m.get(name).unwrap_or_else(|| panic!("{name}"));
        (x.numerator, x.denominator, x.na.is_some())
    };
    for (name, want) in [
        ("episodes", (Some(2), None, false)),
        ("calls", (Some(6), None, false)),
        ("calls.failed", (Some(0), Some(6), false)),
        ("tokens.prompt", (Some(59_999), None, false)),
        ("tokens.generated", (Some(3_095), None, false)),
        ("tokens.thinking", (Some(0), None, false)),
        ("stop.end-of-turn", (Some(6), Some(6), false)),
        ("wall.model", (None, None, true)),
        ("kernel.questions", (Some(8), None, false)),
        ("programs.complete", (Some(2), Some(2), false)),
        ("outcome.inconsistent", (Some(1), Some(2), false)),
        ("outcome.one", (Some(1), Some(2), false)),
        ("outcome.no-program", (Some(0), Some(2), false)),
        ("answer.inconsistent", (Some(1), Some(2), false)),
        ("answer.lines", (Some(1), Some(2), false)),
        ("answer.given", (Some(2), Some(2), false)),
        ("stand-in.right", (Some(1), Some(2), false)),
        ("stand-in.wrong", (Some(1), Some(2), false)),
        ("record.replayed", (Some(1), None, false)),
    ] {
        assert_eq!(value(name), want, "{name}");
    }
    assert_eq!(m.metrics.len(), metrics::DEFINITIONS.len());
    assert!(
        m.metrics
            .iter()
            .zip(metrics::DEFINITIONS)
            .all(|(x, d)| x.name == d.name)
    );

    // A slim call written again from a replay keeps the digest it carries.
    let slim: Vec<Slim> = read(
        &ein_corpus::repo_root()
            .join("einaf/tests/fixtures/from_text/zebra-contradiction/generations.jsonl"),
    )
    .lines()
    .map(|l| serde_json::from_str(l).unwrap())
    .collect();
    let whole: Vec<Recorded> = read(&out_dir.join(record::GENERATIONS))
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    for s in &slim {
        let again = whole
            .iter()
            .find(|w| w.digest == s.digest)
            .expect("the call, whole, in the record")
            .slim();
        let tokens = |x: &Slim| {
            x.generation
                .as_ref()
                .unwrap()
                .envelope
                .generation
                .tokens_sha256
                .clone()
        };
        assert_eq!(tokens(&again), tokens(s));
    }

    // A missing field is named, and an unknown schema refused.
    for path in config::REQUIRED {
        let mut v: serde_json::Value = serde_json::from_str(&before).unwrap();
        let keys: Vec<&str> = path.split('.').collect();
        let mut at = &mut v;
        for k in &keys[..keys.len() - 1] {
            at = at.get_mut(*k).unwrap();
        }
        assert!(
            at.as_object_mut()
                .unwrap()
                .remove(keys[keys.len() - 1])
                .is_some(),
            "{path}"
        );
        let e = config::check(&v.to_string()).expect_err(path);
        assert_eq!(e, format!("config.json lacks the field {path}"));
    }
    let lacking = Scratch::new("einaf-record-lacking");
    copy_dir(&out_dir, lacking.path());
    let path = lacking.path().join(record::CONFIG);
    std::fs::write(
        &path,
        before.replace("\"stdlib_manifest_sha256\"", "\"stdlib_manifest\""),
    )
    .unwrap();
    let (code, _, err) = einaf(&["evaluate", lacking.path().to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(
        err.contains("lacks the field kernel.stdlib_manifest_sha256"),
        "{err}"
    );
    std::fs::write(&path, before.replace("einaf-record/1", "einaf-record/2")).unwrap();
    let (code, _, err) = einaf(&["evaluate", lacking.path().to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(err.contains("this EinAf reads einaf-record/1"), "{err}");
    std::fs::remove_file(lacking.path().join(record::KERNEL)).unwrap();
    std::fs::write(&path, &before).unwrap();
    let e = Record::open(lacking.path()).expect_err("no kernel.jsonl");
    assert!(e.ends_with("lacks kernel.jsonl"), "{e}");

    // The table: two copies of one record give one table; it names the
    // record and its config's digest.
    let (a, b) = (
        Scratch::new("einaf-record-a"),
        Scratch::new("einaf-record-b"),
    );
    copy_dir(&out_dir, a.path());
    copy_dir(&out_dir, b.path());
    let mixed = ReportOptions {
        title: Some("The fixture".to_string()),
        allow_mixed: true,
        ..ReportOptions::default()
    };
    let table = report(&[a.path().to_path_buf()], &mixed).expect("a table");
    assert_eq!(table, report(&[b.path().to_path_buf()], &mixed).unwrap());
    assert!(
        table.contains(&format!("`exp-0001` (config `{}`", r.config_sha256)),
        "{table}"
    );
    assert!(
        table.contains("| stand-in.right | stand-in | 1/2 (0.5) |"),
        "{table}"
    );
    let (code, out, _) = einaf(&[
        "report",
        a.path().to_str().unwrap(),
        "--title",
        "The fixture",
        "--allow-mixed",
    ]);
    assert_eq!((code, out.as_str()), (0, table.as_str()));

    // Clean, one commit: no flag. Dirty, or two commits: refused, and with
    // the flag the caption says so.
    let clean = |v: &mut serde_json::Value| {
        v["repository"]["dirty"] = false.into();
        v["repository"]["why"] = serde_json::json!([]);
    };
    edit_config(a.path(), clean);
    edit_config(b.path(), clean);
    let plain = ReportOptions::default();
    let t = report(&[a.path().to_path_buf(), b.path().to_path_buf()], &plain)
        .expect("one clean commit");
    assert!(!t.contains("**Dirty**") && !t.contains("**Mixed**"), "{t}");
    edit_config(b.path(), |v| {
        v["repository"]["commit"] = "0000000000000000000000000000000000000000".into();
    });
    let both = [a.path().to_path_buf(), b.path().to_path_buf()];
    let e = report(&both, &plain).expect_err("two commits");
    assert!(
        e.contains("of 2 commits") && e.contains("--allow-mixed"),
        "{e}"
    );
    assert!(
        report(&both, &mixed)
            .unwrap()
            .contains("**Mixed**: the records are of 2 commits")
    );
    edit_config(b.path(), |v| {
        v["repository"]["dirty"] = true.into();
        v["repository"]["why"] = serde_json::json!(["a test says so"]);
        v["repository"]["commit"] = c.repository.commit.clone().into();
    });
    let e = report(&both, &plain).expect_err("dirty");
    assert!(
        e.contains("not the code of its commit (a test says so)"),
        "{e}"
    );
    assert!(report(&both, &mixed).unwrap().contains("**Dirty**"));
    // On battery: no wall clock in the table, and the caption says why.
    let machine = a.path().join(record::MACHINE);
    std::fs::write(
        &machine,
        read(&machine)
            .replace("\"source\": \"ac\"", "\"source\": \"battery\"")
            .replace("\"source\": \"unknown\"", "\"source\": \"battery\""),
    )
    .unwrap();
    let t = report(&[a.path().to_path_buf()], &plain).unwrap();
    assert!(t.contains("**On battery**: exp-0001 ran on battery"), "{t}");
    assert!(t.contains("| wall.model | h4 | — |"), "{t}");
    // A table reads metrics.json, evaluated from the config as it stands.
    std::fs::remove_file(a.path().join(record::METRICS)).unwrap();
    let e = report(&[a.path().to_path_buf()], &plain).expect_err("no metrics");
    assert!(e.contains("einaf evaluate writes it"), "{e}");
    let stale = b.path().join(record::CONFIG);
    std::fs::write(
        &stale,
        read(&stale).replace("\"title\": \"", "\"title\": \"again: "),
    )
    .unwrap();
    let e = report(&[b.path().to_path_buf()], &mixed).expect_err("stale metrics");
    assert!(e.contains("evaluate it again"), "{e}");
}

#[test]
fn a_run_whose_calls_come_back_from_another_model_is_abandoned_and_its_line_stays() {
    let s = Scratch::new("einaf-record-pin");
    let mut p = plan();
    p.model.file_sha256 = Some("sha256:00".to_string());
    // Answered in order, as a record made under other prompts is.
    p.runtime = "replay-in-order".to_string();
    p.instances.reverse();
    p.instances.truncate(1);
    let path = s.path().join("plan.json");
    std::fs::write(&path, serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let dir = s.path().join("experiments");
    let dir = dir.to_str().unwrap();
    let (code, _, err) = einaf(&[
        OsStr::new("register"),
        path.as_os_str(),
        OsStr::new("--experiments"),
        OsStr::new(dir),
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = einaf(&["run", "exp-0001", "--experiments", dir, "--allow-dirty"]);
    assert_eq!(code, 1);
    assert!(err.contains("and the plan pins sha256:00"), "{err}");
    let index = read(&PathBuf::from(dir).join(record::README));
    assert!(
        index.contains("| abandoned: episode bob1/1: a call came back from the model sha256:"),
        "{index}"
    );
    // Its folder stays, and a run again is a new id.
    assert!(
        PathBuf::from(dir)
            .join("exp-0001")
            .join(record::OUT)
            .is_dir()
    );
    let (code, _, err) = einaf(&["run", "exp-0001", "--experiments", dir, "--allow-dirty"]);
    assert_eq!(code, 1);
    assert!(err.contains("has a record already"), "{err}");
}

#[test]
fn identity_names_the_repository_the_kernel_and_the_machine() {
    let (code, out, err) = einaf(&["identity"]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("JSON");
    assert!(v["repository"]["commit"].is_string() || v["repository"]["dirty"] == true);
    assert_eq!(v["kernel"]["stdlib"]["from"], "checkout");
    assert_eq!(v["kernel"]["stdlib"]["differ"], serde_json::json!([]));
    assert!(v["kernel"]["stdlib"]["files"].as_u64().unwrap() > 0);
    assert_eq!(
        v["kernel"]["config"]["record-alternative-justifications"],
        true
    );
    assert_eq!(v["kernel"]["jobs"], 1);
    assert_eq!(v["machine"]["schema"], "einaf-machine/1");
    assert!(
        ["ac", "battery", "unknown"].contains(&v["machine"]["power"]["source"].as_str().unwrap())
    );
}
