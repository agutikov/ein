//! **The metrics of the first part**, on a fixture record whose every value
//! is worked by hand ([`fixtures/metrics/README.md`](fixtures/metrics/README.md),
//! [the metrics](../../docs/einaf/12-metrics.md)).
//!
//! The record is made once, by `einaf run` on the fixture's plan: twelve
//! programs written by hand for their outcomes, three families (`who`,
//! `count`, `logic`) and the three classes, each given as the answer of one
//! call in the whole program's mode, replayed in order. The calls are made
//! here, in a scratch directory, from the programs and one envelope of a
//! committed recording; the call of the plan's `n`-th instance generated
//! `10 n` tokens of a prompt of 1 000. Then `einaf run` takes the readings at
//! its end, `einaf kernel-cost` replays every question, and `einaf evaluate`
//! writes the metrics; each value below is the page's.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use ein_corpus::Scratch;
use einaf::metrics::{self, Metrics};
use einaf::readings::ReadingLine;
use einaf::record::{self, Record};

const FIXTURE: &str = "einaf/tests/fixtures/metrics";
/// The committed recording whose first call's envelope every fixture call
/// takes.
const ENVELOPE: &str = "einaf/tests/fixtures/steps/bob1/calls.jsonl";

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

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// **The fixture's record**, made under `s`: the calls, the plan pointing
/// at them, registered and run. Returns the experiment's folder.
fn make_record(s: &Scratch) -> PathBuf {
    let root = ein_corpus::repo_root();
    let mut plan: serde_json::Value =
        serde_json::from_str(&read(&root.join(FIXTURE).join("plan.json"))).unwrap();
    let first = read(&root.join(ENVELOPE));
    let template: serde_json::Value = serde_json::from_str(first.lines().next().unwrap()).unwrap();
    let calls = s.path().join("calls");
    std::fs::create_dir_all(&calls).unwrap();
    for (n, inst) in plan["instances"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        let id = inst["id"].as_str().unwrap().to_string();
        let program = read(
            &root
                .join(FIXTURE)
                .join("programs")
                .join(format!("{id}.ein")),
        );
        let mut g = template["generation"].clone();
        g["thinking"] = "".into();
        g["answer"] = format!("```ein\n{program}```\n").into();
        g["logprobs"] = serde_json::Value::Null;
        let e = &mut g["envelope"];
        e["prompt"]["tokens"] = 1000.into();
        e["generation"]["tokens"] = serde_json::json!([]);
        e["generation"]["tokens_sha256"] = "sha256:fixture".into();
        e["generation"]["thinking"] = 0.into();
        e["generation"]["answer"] = (10 * (n + 1)).into();
        e["generation"]["stop"] = "end-of-turn".into();
        let line = serde_json::json!({
            "schema": "einaf-call/1",
            "digest": format!("sha256:fixture-{id}"),
            "generation": g,
            "failure": null,
        });
        let path = calls.join(format!("{id}.jsonl"));
        std::fs::write(&path, format!("{line}\n")).unwrap();
        inst["replay"] = path.to_str().unwrap().into();
    }
    let plan_path = s.path().join("plan.json");
    std::fs::write(&plan_path, serde_json::to_string_pretty(&plan).unwrap()).unwrap();
    let exp = s.path().join("exp");
    let (code, out, err) = einaf(&[
        "register",
        plan_path.to_str().unwrap(),
        "--experiments",
        exp.to_str().unwrap(),
    ]);
    assert_eq!((code, out.as_str()), (0, "exp-0001\n"), "{err}");
    let (code, _, err) = einaf(&[
        "run",
        "exp-0001",
        "--experiments",
        exp.to_str().unwrap(),
        "--allow-dirty",
    ]);
    assert_eq!(code, 0, "{err}");
    exp.join("exp-0001")
}

/// A metric's numerator, denominator and value, the value to four decimals.
fn nd(m: &Metrics, name: &str) -> (Option<u64>, Option<u64>, Option<f64>) {
    let x = m.get(name).unwrap_or_else(|| panic!("{name} is defined"));
    (
        x.numerator,
        x.denominator,
        x.value.as_ref().and_then(|v| v.as_f64()),
    )
}

/// A share's part: `(n, d)`.
fn part(m: &Metrics, name: &str, key: &str) -> (u64, u64) {
    let c = m
        .get(name)
        .and_then(|x| x.by.get(key))
        .unwrap_or_else(|| panic!("{name} [{key}]"));
    (c.numerator, c.denominator)
}

#[test]
fn the_fixture_record_evaluates_to_its_values_worked_by_hand() {
    let s = Scratch::new("einaf-metrics");
    let dir = make_record(&s);
    let out = dir.join(record::OUT);

    // The readings were taken at the run's end, and the metrics written
    // from them.
    assert!(out.join(record::READINGS).is_file());
    let r = Record::open(&dir).expect("the record");
    let m = metrics::evaluate(&r);
    assert_eq!(m.to_json(), read(&out.join(record::METRICS)));
    let names: Vec<&str> = m.metrics.iter().map(|x| x.name.as_str()).collect();
    let defined: Vec<&str> = metrics::DEFINITIONS.iter().map(|d| d.name).collect();
    assert_eq!(names, defined, "every metric, once, in its order");
    let mut unique = defined.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), defined.len(), "a name is defined once");

    // Each episode, as the page works it out.
    let row = |id: &str| {
        m.episodes
            .iter()
            .find(|e| e.instance == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let o = |x: &Option<String>| x.clone().unwrap_or_else(|| "-".to_string());
    for (id, outcome, case, said, verdict, stand_in, readings, certified, claim) in [
        (
            "who-one",
            "one",
            "lines",
            "one",
            "right",
            "right",
            "one one one",
            "single maximal described",
            "held",
        ),
        (
            "who-several",
            "several",
            "several",
            "ambiguous",
            "right",
            "right",
            "ambiguous ambiguous ambiguous",
            "",
            "not-taken",
        ),
        (
            "who-wrong",
            "one",
            "lines",
            "one",
            "wrong",
            "right",
            "one one one",
            "single maximal described",
            "refuted",
        ),
        (
            "who-contradiction",
            "inconsistent",
            "inconsistent",
            "unsatisfiable",
            "right",
            "right",
            "unsatisfiable unsatisfiable unsatisfiable",
            "",
            "not-taken",
        ),
        (
            "count-gap",
            "one",
            "no-row",
            "ambiguous",
            "right",
            "right",
            "one one one",
            "single maximal described",
            "not-taken",
        ),
        (
            "count-passes",
            "one",
            "lines",
            "one",
            "wrong",
            "wrong",
            "one one one",
            "single maximal described",
            "not-comparable",
        ),
        (
            "count-incomplete",
            "incomplete",
            "incomplete",
            "-",
            "no-answer",
            "no-answer",
            "incomplete incomplete incomplete",
            "",
            "not-taken",
        ),
        (
            "count-not-decided",
            "not-decided",
            "not-decided",
            "-",
            "no-answer",
            "no-answer",
            "not-decided not-decided not-decided",
            "",
            "not-taken",
        ),
        (
            "logic-flagged",
            "flagged",
            "flagged",
            "-",
            "no-answer",
            "no-answer",
            "flagged flagged flagged",
            "",
            "not-taken",
        ),
        (
            "logic-invalid",
            "invalid",
            "invalid",
            "-",
            "no-answer",
            "no-answer",
            "invalid invalid invalid",
            "",
            "not-taken",
        ),
        (
            "logic-differ",
            "several",
            "several",
            "ambiguous",
            "right",
            "right",
            "ambiguous one ambiguous",
            "maximal",
            "not-taken",
        ),
        (
            "logic-lower",
            "several",
            "lines",
            "one",
            "right",
            "right",
            "ambiguous one ambiguous",
            "maximal",
            "not-comparable",
        ),
    ] {
        let e = row(id);
        let got = (
            o(&e.outcome),
            e.case.clone(),
            o(&e.said),
            o(&e.verdict),
            o(&e.stand_in),
            format!("{} {} {}", o(&e.single), o(&e.maximal), o(&e.described)),
            e.certified.join(" "),
            o(&e.claim),
        );
        let want = (
            outcome.to_string(),
            case.to_string(),
            said.to_string(),
            verdict.to_string(),
            stand_in.to_string(),
            readings.to_string(),
            certified.to_string(),
            claim.to_string(),
        );
        assert_eq!(got, want, "{id}");
    }
    // The one the stand-in reads right and stated/1 wrong: the gold value in
    // another place's clause.
    assert!(
        row("who-wrong")
            .why
            .as_deref()
            .is_some_and(|w| w.contains("no clause states ann")),
        "{:?}",
        row("who-wrong").why
    );
    assert_eq!(
        row("count-incomplete")
            .verdict_incomplete_unsatisfiable
            .as_deref(),
        Some("right")
    );
    assert_eq!(
        (row("logic-lower").exact, row("logic-lower").contains),
        (Some(false), Some(true))
    );

    // The metrics, numerator, denominator and value: the page's arithmetic.
    let macro_ = |name: &str, n: u64, d: u64, v: f64| {
        assert_eq!(nd(&m, name), (Some(n), Some(d), Some(v)), "{name}");
        assert_eq!(
            m.get(name).unwrap().average.as_deref(),
            Some("macro"),
            "{name}"
        );
    };
    macro_("h1.accuracy", 6, 12, 0.5);
    assert_eq!(part(&m, "h1.accuracy", "family=who"), (3, 4));
    assert_eq!(part(&m, "h1.accuracy", "family=count"), (1, 4));
    assert_eq!(part(&m, "h1.accuracy", "family=logic"), (2, 4));
    macro_("h1.wrong", 2, 12, 0.1667);
    macro_("h1.no-answer", 4, 12, 0.3333);
    macro_("h1.accuracy.incomplete-unsatisfiable", 7, 12, 0.5833);
    macro_("h1.exact-match", 5, 12, 0.4167);
    macro_("h1.containment", 6, 12, 0.5);
    macro_("h1.accuracy.one", 2, 6, 0.3333);
    macro_("h1.ambiguity.precision", 3, 3, 1.0);
    macro_("h1.ambiguity.recall", 3, 3, 1.0);
    macro_("h1.contradiction.precision", 1, 1, 1.0);
    macro_("h1.contradiction.recall", 1, 3, 0.3333);
    assert!(m.get("h1.right-for-its-reason").unwrap().na.is_some());
    macro_("h1.claim.held", 1, 4, 0.1667);
    macro_("h1.claim.refuted", 1, 4, 0.1667);
    macro_("h1.claim.not-comparable", 2, 4, 0.6667);
    macro_("h1.claim.not-decided", 0, 4, 0.0);
    for (name, n) in [
        ("h1.claim-rule.held-right", 1),
        ("h1.claim-rule.held-wrong", 0),
        ("h1.claim-rule.refuted-right", 0),
        ("h1.claim-rule.refuted-wrong", 1),
    ] {
        assert_eq!(nd(&m, name).0, Some(n), "{name}");
    }
    for (name, n, d) in [
        ("h1.outcome.one.one", 3, 6),
        ("h1.outcome.one.several", 1, 6),
        ("h1.outcome.one.not-decided", 1, 6),
        ("h1.outcome.one.flagged", 1, 6),
        ("h1.outcome.one.invalid", 0, 6),
        ("h1.outcome.ambiguous.several", 2, 3),
        ("h1.outcome.ambiguous.one", 1, 3),
        ("h1.outcome.unsatisfiable.inconsistent", 1, 3),
        ("h1.outcome.unsatisfiable.incomplete", 1, 3),
        ("h1.outcome.unsatisfiable.invalid", 1, 3),
        ("h1.outcome.unsatisfiable.no-program", 0, 3),
    ] {
        assert_eq!(
            (nd(&m, name).0, nd(&m, name).1),
            (Some(n), Some(d)),
            "{name}"
        );
    }
    macro_("h1.single.ambiguity.precision", 2, 3, 0.75);
    macro_("h1.single.ambiguity.recall", 2, 3, 0.6667);
    macro_("h1.single.contradiction.recall", 1, 3, 0.3333);
    macro_("h1.single.differs", 2, 12, 0.1667);
    macro_("h1.maximal.ambiguity.precision", 1, 1, 1.0);
    macro_("h1.maximal.ambiguity.recall", 1, 3, 0.3333);
    macro_("h1.maximal.differs", 2, 12, 0.1667);
    macro_("h1.described.ambiguity.precision", 2, 3, 0.75);
    macro_("h1.described.differs", 2, 12, 0.1667);

    macro_("h2.parse", 12, 12, 1.0);
    macro_("h2.load", 11, 12, 0.9167);
    macro_("h2.acceptance", 9, 12, 0.75);
    for (name, n) in [
        ("outcome.invalid", 1),
        ("outcome.flagged", 1),
        ("outcome.not-decided", 1),
        ("outcome.inconsistent", 1),
        ("outcome.incomplete", 1),
        ("outcome.several", 3),
        ("outcome.one", 4),
        ("outcome.no-program", 0),
    ] {
        assert_eq!(
            (nd(&m, name).0, nd(&m, name).1),
            (Some(n), Some(12)),
            "{name}"
        );
    }

    for (name, want) in [
        ("calls", 12),
        ("tokens.prompt", 12_000),
        ("tokens.generated", 780),
        ("tokens.thinking", 0),
        // One question for each complete program's --no-search and
        // --single, and the description logic-lower's answer needed.
        ("kernel.questions", 25),
        ("kernel.faults", 0),
    ] {
        assert_eq!(nd(&m, name).0, Some(want), "{name}");
    }
    assert!(m.get("wall.model").unwrap().na.is_some(), "replayed");
    let saturations = nd(&m, "kernel.saturations").0.unwrap();
    assert_eq!(
        saturations,
        r.kernel
            .iter()
            .filter_map(|k| k.feedback.work.saturations)
            .sum::<u64>()
    );
    assert_eq!(
        nd(&m, "cost.tokens-per-right"),
        (Some(780), Some(6), Some(130.0))
    );
    assert_eq!(
        nd(&m, "cost.calls-per-right"),
        (Some(12), Some(6), Some(2.0))
    );
    assert_eq!(
        (
            nd(&m, "cost.saturations-per-right").0,
            nd(&m, "cost.saturations-per-right").1
        ),
        (Some(saturations), Some(6))
    );

    macro_("certified.single", 4, 12, 0.3333);
    macro_("certified.maximal", 6, 12, 0.5);
    macro_("certified.described", 4, 12, 0.3333);
    macro_("certified.single.p-correct", 2, 4, 0.5);
    macro_("certified.maximal.p-correct", 4, 6, 0.6667);
    macro_("certified.described.p-correct", 2, 4, 0.5);
    assert_eq!(part(&m, "certified.single.p-correct", "class=one"), (1, 3));
    assert_eq!(
        part(&m, "certified.single.p-correct", "class=ambiguous"),
        (1, 1)
    );
    assert_eq!(
        part(&m, "certified.maximal.p-correct", "family=logic"),
        (2, 2)
    );
    assert_eq!(
        part(&m, "certified.maximal.p-correct", "universe=0"),
        (2, 4)
    );
    assert_eq!(
        part(&m, "certified.maximal.p-correct", "universe=1-16"),
        (2, 2)
    );
    assert_eq!(part(&m, "certified.maximal.p-correct", "owes=no"), (4, 6));
    for rd in metrics::READINGS {
        macro_(&format!("certified.{rd}.not-decided"), 1, 12, 0.0833);
        assert!(
            m.get(&format!("certified.{rd}.p-faithful"))
                .unwrap()
                .na
                .is_some()
        );
    }
    macro_("certified.flagged", 1, 12, 0.0833);
    assert_eq!(nd(&m, "certified.disagree").0, Some(0));
    assert_eq!(nd(&m, "stand-in.right"), (Some(7), Some(12), Some(0.5833)));
    assert_eq!(nd(&m, "stand-in.wrong"), (Some(1), Some(12), Some(0.0833)));
    assert_eq!(
        nd(&m, "stand-in.agrees"),
        (Some(11), Some(12), Some(0.9167))
    );

    readings_are_taken_once_and_held_to_each_other(&r);
    evaluated_twice_one_text_and_from_the_record_alone(&s, &dir, &m);
    the_evaluator_names_what_it_could_not_compute(&s, &dir);
    the_kernels_cost_is_replayed_with_the_records_work(&dir);
}

/// **The readings**: a question the episode asked is read from the record,
/// the others asked once; the three of a program held to each other.
fn readings_are_taken_once_and_held_to_each_other(r: &Record) {
    let lines: &Vec<ReadingLine> = r.readings.as_ref().expect("readings.jsonl");
    assert_eq!(lines.len(), 12);
    let line = |id: &str| lines.iter().find(|l| l.instance == id).unwrap();
    let differ = line("logic-differ");
    let (s, x, d) = (
        differ.single.as_ref().unwrap(),
        differ.maximal.as_ref().unwrap(),
        differ.described.as_ref().unwrap(),
    );
    assert_eq!(
        (s.word.as_deref(), x.word.as_deref(), d.k_s, d.k_c),
        (Some("Ambiguity"), Some("Solution"), Some(5), Some(8)),
        "the three readings of the hash collision's program differ"
    );
    assert_eq!(
        (s.from.as_str(), x.from.as_str(), d.from.as_str()),
        ("record", "readings", "readings")
    );
    assert_eq!(differ.asked.len(), 2);
    // logic-lower's answer needed the description, so the record holds it.
    let lower = line("logic-lower");
    assert_eq!(lower.described.as_ref().unwrap().from, "record");
    assert_eq!(lower.asked.len(), 1);
    assert_eq!(
        lower.classes.as_ref().map(|c| (c.rows.clone(), c.exact)),
        Some((vec![1], true))
    );
    for l in lines {
        assert!(l.disagree.is_empty(), "{}: {:?}", l.episode, l.disagree);
    }
    assert!(line("logic-flagged").flagged);
    let gap = line("count-gap");
    assert_eq!(
        (
            gap.shape.family.as_deref(),
            gap.shape.class.as_deref(),
            gap.shape.candidates,
            gap.shape.owes
        ),
        (Some("count"), Some("ambiguous"), Some(0), Some(false))
    );
    assert_eq!(line("count-incomplete").shape.owes, Some(true));
    assert!(
        line("count-passes").claim.why.contains("refused together"),
        "{:?}",
        line("count-passes").claim
    );
    assert!(
        line("logic-lower").claim.why.contains("Zed"),
        "{:?}",
        line("logic-lower").claim
    );
}

/// **Two evaluations of one record are one text, read from the record
/// alone**: the command twice, and a copy of the record moved elsewhere.
fn evaluated_twice_one_text_and_from_the_record_alone(s: &Scratch, dir: &Path, m: &Metrics) {
    let out = dir.join(record::OUT);
    let (code, _, err) = einaf(&["evaluate", dir.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    let once = read(&out.join(record::METRICS));
    let (code, _, err) = einaf(&["evaluate", dir.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(&out.join(record::METRICS)), once);
    assert_eq!(once, m.to_json());
    // The record alone: its programs, the plan and the calls elsewhere are
    // not read.
    let copy = s.path().join("copy");
    copy_dir(&out, &copy);
    std::fs::remove_dir_all(s.path().join("calls")).unwrap();
    let r = Record::open(&copy).expect("the copy");
    assert_eq!(metrics::evaluate(&r).to_json(), once);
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

/// **Each file of the record removed in turn**: a taken one is a record
/// refused, naming it; a derived one leaves the metrics that read it `n/a`,
/// naming the command that writes it.
fn the_evaluator_names_what_it_could_not_compute(s: &Scratch, dir: &Path) {
    let out = dir.join(record::OUT);
    for (i, f) in [
        record::CONFIG,
        record::MACHINE,
        record::INSTANCES,
        record::GENERATIONS,
        record::KERNEL,
        record::ANSWERS,
        record::EPISODES,
    ]
    .into_iter()
    .enumerate()
    {
        let copy = s.path().join(format!("without-{i}"));
        copy_dir(&out, &copy);
        std::fs::remove_file(copy.join(f)).unwrap();
        let e = Record::open(&copy).expect_err(f);
        assert!(e.contains(f), "{f}: {e}");
    }
    let copy = s.path().join("without-readings");
    copy_dir(&out, &copy);
    std::fs::remove_file(copy.join(record::READINGS)).unwrap();
    let m = metrics::evaluate(&Record::open(&copy).unwrap());
    for name in [
        "certified.single",
        "certified.described.p-correct",
        "h1.claim.held",
        "h1.single.differs",
        "certified.disagree",
    ] {
        let na = m.get(name).unwrap().na.as_deref().unwrap_or("");
        assert!(na.contains("einaf readings"), "{name}: {na}");
    }
    assert!(m.get("h1.accuracy").unwrap().na.is_none());
    for name in [
        "kernel.replay.questions",
        "kernel.replay.ask",
        "kernel.replay.peak-kib",
    ] {
        let na = m.get(name).unwrap().na.as_deref().unwrap_or("");
        assert!(na.contains("einaf kernel-cost"), "{name}: {na}");
    }
}

/// **The kernel's cost, by replay**: every question of the record and of its
/// readings asked again, one a process, its work the record's. On battery
/// the replay is refused, and says why.
fn the_kernels_cost_is_replayed_with_the_records_work(dir: &Path) {
    let (code, _, err) = einaf(&["kernel-cost", dir.to_str().unwrap()]);
    let on_battery = record::machine::take().on_battery();
    if on_battery {
        assert_eq!(code, 1);
        assert!(err.contains("on battery"), "{err}");
        return;
    }
    assert_eq!(code, 0, "{err}");
    let r = Record::open(dir).unwrap();
    let cost = r.kernel_cost.as_ref().expect("kernel_cost.jsonl");
    let readings: usize = r.readings.iter().flatten().map(|l| l.asked.len()).sum();
    assert_eq!(cost.len(), r.kernel.len() + readings);
    assert!(cost.iter().all(|c| c.work == "equal" || c.work == "clock"));
    assert!(cost.iter().all(|c| c.peak_kib.is_some_and(|p| p > 0)));
    let m = metrics::evaluate(&r);
    assert_eq!(nd(&m, "kernel.replay.questions").0, Some(cost.len() as u64));
}
