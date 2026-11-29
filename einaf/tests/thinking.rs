//! **Guided thinking, with no model**: the question files, the guide and the
//! scaffold held by their digests; each analysis by hand, of the contract's
//! six texts and of the prompts' three examples, held to the step it was
//! written before, in both directions (step 1's things, kinds, relations,
//! sentences, numbers and question to its names, memberships, declarations,
//! sources, numerals and answer query; a step 2's and a step 3's structure
//! to the forms the step selects with, its markers, its rules and the
//! mechanism the kernel reports); each analysis joined to its step accepted
//! by the thinking's grammar joined to the step's, from the first heading and
//! from the scaffold's; the bounds of the grammar costing no analysis by hand
//! a line; texts sampled from each joined grammar of the questions' shape, and
//! their programs parsing; and a guided request as the formalizer makes it.

use std::collections::BTreeMap;
use std::path::PathBuf;

use einaf::catalogue::{Catalogue, Size};
use einaf::formalize::{self, Input, Options, RequestMode};
use einaf::grammar::gbnf::{Compiled, Rng};
use einaf::grammar::steps::{self as gsteps, Params, Step};
use einaf::grammar::thinking::{self as gthinking, Begun, Bounds};
use einaf::kernel::{self, Bounds as KBounds, Source};
use einaf::model::{Failure, Generation, Recorded, Request, Runtime};
use einaf::prompts::{self, EXAMPLES};
use einaf::thinking::{self, Analysis, Of};

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(package().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The contract's six texts.
const TEXTS: [&str; 6] = ["youngest", "zebra", "seating", "apples", "together", "more"];

/// **The digests of the files a guided thinking is given**: a changed file is
/// a new experiment, made on purpose.
const DIGESTS: [(&str, &str); 6] = [
    (
        "thinking/step1.v1.md",
        "sha256:2175a8a671e8724ce4962b31cfa0f59913bdce2992374615c9f9a9784241ecf0",
    ),
    (
        "thinking/step2.v1.md",
        "sha256:47dc86c07f374258710575118e57777efcec827e07c7bad32e7a487745066356",
    ),
    (
        "thinking/step3.v1.md",
        "sha256:b2047b98940cc5ab17318fb61390e8b904fe237c634847fc6c470801db3b1cd1",
    ),
    (
        "thinking/guide.v1.md",
        "sha256:38bae4995fb534f73a336338d51b416180e7457ffaad16eb326d02e34bc90412",
    ),
    (
        "thinking/guide.v2.md",
        "sha256:eda6ddbdb2e6936b3cbb578e97e149933146293792aff4d48658d26e6ca6647a",
    ),
    (
        "thinking/scaffold.v1.md",
        "sha256:33da5b6091a0eba43fbaaabc0ad892a470d0d0823f4f559f2b9f33b76c86fa18",
    ),
];

#[test]
fn the_question_files_the_guide_and_the_scaffold_are_held_by_their_digests() {
    let mut wrong = Vec::new();
    for t in prompts::THINKING_TEMPLATES {
        let pinned = DIGESTS
            .iter()
            .find(|(f, _)| *f == t.file)
            .unwrap_or_else(|| panic!("{} has no pinned digest", t.file));
        if pinned.1 != t.sha256() {
            wrong.push(format!("    (\"{}\", \"{}\"),", t.file, t.sha256()));
        }
    }
    assert!(wrong.is_empty(), "digests moved:\n{}", wrong.join("\n"));
    // Each step's questions, read off its file: the headings the grammar and
    // the scaffold are written from.
    assert_eq!(
        thinking::headings(Of::Step1),
        [
            "## Sentences",
            "## Things",
            "## Kinds",
            "## Relations",
            "## Properties",
            "## Attributes",
            "## Quantities",
            "## Changes",
            "## Question"
        ]
    );
    assert_eq!(
        thinking::headings(Of::Step2),
        [
            "## Groups",
            "## Orders",
            "## One to one",
            "## Dependencies",
            "## Selections"
        ]
    );
    assert_eq!(
        thinking::headings(Of::Step3),
        ["## Read-back", "## Rules", "## Left open", "## Mechanism"]
    );
    assert_eq!(thinking::headings(Of::Whole).len(), 18);
    assert!(thinking::scaffold(Of::Step1).ends_with("\n\n## Sentences\n"));
    // The second guide writes its questions with no heading line, each by its
    // name in a numbered list, so a thinking begun at a heading finds no
    // question under it to copy: its only headings are the examples' thinking,
    // each followed by an answer.
    let list = thinking::questions_list(Of::Step1);
    assert!(!list.lines().any(|l| l.starts_with("## ")), "{list}");
    let second = thinking::guide_of(Of::Step1, 2);
    assert!(second.contains(&list));
    assert!(second.contains("1. **Sentences.** Which sentences state"));
    assert!(second.contains("9. **Question.**"));
    assert_eq!(thinking::guide_of(Of::Step1, 1), thinking::guide(Of::Step1));
    assert!(thinking::scaffold(Of::Step2).ends_with("\n\n## Groups\n"));
}

/// The analysis by hand of a text before a step, `1` to `3`: of the
/// contract's texts, or of the prompts' examples.
fn analysis(dir: &str, n: usize) -> String {
    match EXAMPLES.iter().find(|e| e.id == dir) {
        Some(e) => e.thinking[n - 1].to_string(),
        None => read(&format!("contract/{dir}/thinking{n}.txt")),
    }
}

/// What each step by hand wrote, its own part: of the contract's texts, or
/// of the prompts' examples.
fn parts(dir: &str) -> [String; 3] {
    match EXAMPLES.iter().find(|e| e.id == dir) {
        Some(e) => [
            e.steps[0].to_string(),
            e.steps[1].to_string(),
            e.steps[2].to_string(),
        ],
        None => {
            let file = |n: &str| read(&format!("contract/{dir}/{n}"));
            formalize::hand_parts(&file("step1.ein"), &file("step2.ein"), &file("step3.ein"))
        }
    }
}

/// Every text an analysis by hand is of: the contract's six, then the
/// prompts' three examples.
fn every_text() -> Vec<&'static str> {
    TEXTS
        .iter()
        .copied()
        .chain(EXAMPLES.iter().map(|e| e.id))
        .collect()
}

/// The text of a contract's text or of an example.
fn text_of(dir: &str) -> String {
    match EXAMPLES.iter().find(|e| e.id == dir) {
        Some(e) => e.text.to_string(),
        None => read(&format!("contract/{dir}/text.txt")),
    }
}

#[test]
fn each_analysis_by_hand_determines_its_step_1_in_both_directions() {
    let mut out = Vec::new();
    for dir in every_text() {
        let a = Analysis::parse(&analysis(dir, 1));
        let shape = a.shape(&thinking::headings(Of::Step1));
        assert!(shape.in_order, "{dir}: {shape:?}");
        let r = thinking::read1(&a);
        assert!(
            r.unread.is_empty(),
            "{dir}: lines no reading took: {:?}",
            r.unread
        );
        let p = thinking::program1(&parts(dir)[0]).expect("step 1 parses");
        // Every sentence that asks is a question of the text, and step 1
        // writes the answer query.
        let questions: Vec<String> = einaf::contract::sentences(&text_of(dir))
            .into_iter()
            .filter(|s| s.ends_with('?'))
            .collect();
        assert_eq!(
            r.asks.iter().cloned().collect::<Vec<_>>(),
            {
                let mut q = questions.clone();
                q.sort();
                q
            },
            "{dir}: the sentences that ask"
        );
        assert!(p.query, "{dir}: step 1 writes the answer query");
        for part in thinking::compare1(&r, &p) {
            if !part.agrees() {
                out.push(format!(
                    "{dir}, {}: the analysis alone {:?}, step 1 alone {:?}",
                    part.part, part.analysis_only, part.program_only
                ));
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// The writer of H the kernel reports of a program.
fn writer(program: &str, name: &str) -> Option<String> {
    let b = KBounds {
        clock: Some(ein_corpus::FAR),
        ..KBounds::default()
    };
    kernel::root(
        Source::Text {
            text: program,
            name,
            base_dir: None,
        },
        b,
    )
    .writer
}

#[test]
fn each_analysis_by_hand_names_what_its_steps_2_and_3_select() {
    let mut out = Vec::new();
    for dir in every_text() {
        let p = parts(dir);
        let (statements, _) = formalize::split_step1(&p[0]);
        let program3 = formalize::assemble_parts(&statements, &[&p[1], &p[2]]);
        let w = writer(&program3, dir);
        for (n, of) in [(2, Of::Step2), (3, Of::Step3)] {
            let a = Analysis::parse(&analysis(dir, n));
            let shape = a.shape(&thinking::headings(of));
            assert!(shape.in_order, "{dir}, step {n}: {shape:?}");
            let said = thinking::read_selected(&a);
            let done = thinking::part_selected(&p[n - 1]);
            for part in thinking::compare_selected(&said, &done, w.as_deref()) {
                if !part.agrees() {
                    out.push(format!(
                        "{dir}, step {n}, {}: the analysis alone {:?}, the step alone {:?}",
                        part.part, part.analysis_only, part.program_only
                    ));
                }
            }
            if n == 3 {
                assert!(
                    said.mechanism.is_some(),
                    "{dir}: step 3's analysis says a mechanism"
                );
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// **A step's grammar, rendered as a run renders it** on the hand's program
/// of the steps before it.
fn step_grammar(dir: &str, k: usize) -> gsteps::Rendered {
    let narrow = Catalogue::new(Size::Whole).grammar();
    let p = parts(dir);
    let sentences = einaf::contract::sentences(&text_of(dir));
    let (statements, _) = formalize::split_step1(&p[0]);
    let programs = [
        None,
        Some(p[0].clone()),
        Some(formalize::assemble_parts(&statements, &[&p[1]])),
    ];
    let mut params = Params {
        sentences: Some(sentences),
        ..Params::default()
    };
    if let Some(program) = &programs[k] {
        params.catalogue = narrow;
        params.program = kernel::vocabulary(program, dir).expect("parses");
    }
    gsteps::render([Step::One, Step::Two, Step::Three][k], &params)
}

#[test]
fn each_analysis_by_hand_joined_to_its_step_is_accepted_by_the_joined_grammar() {
    for dir in every_text() {
        let p = parts(dir);
        for (k, of) in [Of::Step1, Of::Step2, Of::Step3].into_iter().enumerate() {
            let g = step_grammar(dir, k);
            let headings = thinking::headings(of);
            let whole = thinking::joined_text(&analysis(dir, k + 1), &p[k]);
            let joined = gthinking::joined(
                &g.text,
                &g.root,
                &headings,
                Begun::AtFirstHeading,
                Bounds::STAGE,
            );
            let c = Compiled::parse(&joined.text).expect("a joined grammar reads");
            assert!(
                c.accepts(&joined.root, &whole).unwrap().accepted(),
                "{dir}: step {}'s analysis and part are refused by the joined grammar:\n{whole}",
                k + 1
            );
            // Begun with the scaffold, whose last line is the first heading.
            let first = format!("{}\n", headings[0]);
            let rest = whole
                .strip_prefix(&first)
                .expect("an analysis begins with its first heading");
            let begun = gthinking::joined(
                &g.text,
                &g.root,
                &headings,
                Begun::AtFirstLines,
                Bounds::STAGE,
            );
            let c = Compiled::parse(&begun.text).expect("a joined grammar reads");
            assert!(
                c.accepts(&begun.root, rest).unwrap().accepted(),
                "{dir}: step {}'s analysis after the scaffold is refused",
                k + 1
            );
            // A section out of order is refused, and a marker of the template.
            let swapped = whole.replacen(&headings[1], "## Nothing", 1);
            assert!(!c.accepts(&joined.root, &swapped).unwrap().accepted());
        }
    }
}

#[test]
fn the_bounds_cost_no_analysis_by_hand_a_line() {
    let (mut lines, mut chars) = (0, 0);
    for dir in every_text() {
        for n in 1..=3 {
            for s in Analysis::parse(&analysis(dir, n)).sections {
                lines = lines.max(s.lines.len());
                chars = chars.max(s.lines.iter().map(|l| l.chars().count()).max().unwrap_or(0));
            }
        }
    }
    println!(
        "the analyses by hand: at most {lines} lines a section, {chars} characters a line; the bounds {} and {}",
        Bounds::STAGE.lines,
        Bounds::STAGE.chars
    );
    assert!(lines <= Bounds::STAGE.lines as usize && chars <= Bounds::STAGE.chars as usize);
    assert_eq!(
        (lines, chars),
        (30, 176),
        "the bounds' own documentation names these"
    );
}

/// The characters no grammar a model writes under allows, outside a sentence
/// of the input.
fn excluded_outside(text: &str, sentences: &[String]) -> Option<char> {
    let mut rest = text.to_string();
    for s in sentences {
        rest = rest.replace(s.as_str(), "");
    }
    rest.chars().find(|c| einaf::grammar::EXCLUDED.contains(c))
}

#[test]
fn texts_sampled_from_a_joined_grammar_are_analyses_and_their_programs_parse() {
    let mut rng = Rng::new(20261129);
    let mut bad = Vec::new();
    let mut n = 0;
    for dir in ["youngest", "apples", "seating"] {
        let sentences = einaf::contract::sentences(&text_of(dir));
        for (k, of) in [Of::Step1, Of::Step2, Of::Step3].into_iter().enumerate() {
            let g = step_grammar(dir, k);
            let headings = thinking::headings(of);
            let joined = gthinking::joined(
                &g.text,
                &g.root,
                &headings,
                Begun::AtFirstHeading,
                Bounds::STAGE,
            );
            let c = Compiled::parse(&joined.text).expect("reads");
            for _ in 0..6 {
                let text = c
                    .sample(&joined.root, &mut rng, 14, 3_000, &[])
                    .expect("derives");
                n += 1;
                let Some((thought, after)) = text.split_once("</think>") else {
                    bad.push(format!("{dir}: no closing tag\n{text}"));
                    continue;
                };
                if thought
                    .chars()
                    .any(|c| einaf::grammar::EXCLUDED.contains(&c))
                {
                    bad.push(format!(
                        "{dir}: a character left out, in the thinking\n{thought}"
                    ));
                }
                let shape = Analysis::parse(thought).shape(&headings);
                if !shape.in_order {
                    bad.push(format!(
                        "{dir}: not of the questions' shape {shape:?}\n{thought}"
                    ));
                }
                let program = einaf::model::first_fenced_block(after).unwrap_or_default();
                if let Some(c) = excluded_outside(&program, &sentences) {
                    bad.push(format!("{dir}: {c:?} in the program\n{program}"));
                }
                if !program.trim().is_empty() && kernel::shapes(&program, "<sample>").is_err() {
                    bad.push(format!("{dir}: the program does not parse\n{program}"));
                }
            }
        }
    }
    println!("{n} texts sampled from the joined grammars");
    assert!(
        bad.is_empty(),
        "{}",
        bad.iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n---\n")
    );
}

/// A runtime that records each request and answers with one text, its
/// thinking first.
struct Echo {
    requests: Vec<Request>,
    thinking: String,
    answer: String,
}

impl Runtime for Echo {
    fn generate(&mut self, request: &Request) -> Result<Generation, Failure> {
        self.requests.push(request.clone());
        let line = r#"{"thinking":"","answer":"","logprobs":null,"envelope":{"schema":"einaf-generation/1","model":{"sha256":"","architecture":"","size_label":"","parameters":0,"quantization":"","trained_context":0,"layers":0,"vocabulary":0},"runtime":{"binding":"","binding_version":"","llama_cpp":"","backend":"","device":"","gpu_layers":0},"context":{"n_ctx":0,"n_batch":0,"n_ubatch":0,"flash_attention":"","device_free_mib_at_load":null,"device_free_mib_loaded":null,"device_total_mib":null},"template":null,"prompt":{"text_sha256":"","tokens_sha256":"","tokens":0,"reused":0},"sampler":{"chain":[],"seed":1},"grammar":null,"generation":{"tokens":[],"thinking":7,"answer":3,"stop":"end-of-turn","prompt_ms":0.0,"generation_ms":0.0}}}"#;
        let mut g: Generation = serde_json::from_str(line).expect("a generation");
        g.thinking = self.thinking.clone();
        g.answer = self.answer.clone();
        Ok(g)
    }
}

#[test]
fn a_guided_request_ends_with_the_guide_and_is_begun_with_the_scaffold() {
    let text = read("contract/youngest/text.txt");
    let input = Input {
        id: "youngest".to_string(),
        text: text.clone(),
        answer_line: prompts::answer_line("generic").expect("a line"),
    };
    let step1 = read("contract/youngest/step1.ein");
    let mut by_mode: BTreeMap<&str, Request> = BTreeMap::new();
    for mode in [
        RequestMode::ThinkingOff,
        RequestMode::ThinkingAlone,
        RequestMode::ThinkingInstructed,
        RequestMode::ThinkingScaffolded,
        RequestMode::ThinkingHeld,
    ] {
        let mut rt = Echo {
            requests: Vec::new(),
            thinking: "## Things\nAnn: \"Ann\"\n</think>".to_string(),
            answer: format!("```ein\n{}\n```", step1.trim()),
        };
        let options = Options {
            request: mode,
            through: Some(1),
            think_budget: Some(512),
            ..Options::default()
        };
        let mut calls: Vec<Recorded> = Vec::new();
        let run = formalize::run(&mut rt, &input, options, &mut calls);
        let r = rt.requests.pop().expect("one request");
        assert_eq!(r.thinking, mode.thinking(), "{mode:?}");
        assert_eq!(r.think_budget.is_some(), mode.thinking(), "{mode:?}");
        let s1 = &run.steps[0];
        assert_eq!(s1.thinking.is_some(), mode.thinking(), "{mode:?}");
        if mode.guided() {
            assert!(run.quoted.iter().any(|q| q.ends_with("thinking1.txt")));
        }
        by_mode.insert(mode.word(), r);
    }
    let user = |m: &str| match &by_mode[m].prompt {
        einaf::model::Prompt::Chat { messages, .. } => messages[1].content.clone(),
        _ => unreachable!(),
    };
    // Off and alone ask the same; instructed asks it and then the guide.
    assert_eq!(user("thinking-off"), user("thinking-alone"));
    assert_eq!(
        user("thinking-instructed"),
        format!(
            "{}\n{}",
            user("thinking-off").trim_end(),
            thinking::guide(Of::Step1)
        )
    );
    assert_eq!(user("thinking-instructed"), user("thinking-scaffolded"));
    assert_eq!(by_mode["thinking-instructed"].prefill, None);
    assert_eq!(
        by_mode["thinking-scaffolded"].prefill,
        Some(thinking::scaffold(Of::Step1))
    );
    assert_eq!(
        by_mode["thinking-held"].prefill,
        Some(thinking::scaffold(Of::Step1))
    );
    // Off: the fence from the first token; alone to scaffolded: begun at the
    // closing tag; held: the thinking's grammar from the first token.
    let start = |m: &str| by_mode[m].grammar.as_ref().map(|g| g.root.clone());
    assert_eq!(start("thinking-off").as_deref(), Some("fenced"));
    assert_eq!(start("thinking-alone").as_deref(), Some("after-thinking"));
    assert_eq!(
        start("thinking-scaffolded").as_deref(),
        Some("after-thinking")
    );
    assert_eq!(start("thinking-held").as_deref(), Some(gthinking::GUIDED));
    // A request with thinking off and no budget is the request it was before
    // the two fields: neither is written.
    let json = serde_json::to_string(&by_mode["thinking-off"]).expect("JSON");
    assert!(!json.contains("prefill") && !json.contains("think_budget"));
}
