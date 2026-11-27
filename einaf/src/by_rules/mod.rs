//! **Step 1's facts read off a parse by Ein rules, with no model**: a
//! text's recorded analysis, AMR's graphs or spaCy's dependency parse, as Ein
//! facts; rules over those facts that name **only the parse's closed
//! vocabulary**, held to it by a check ([`vocabulary_check`]); and EinAf's
//! pass, which makes the relations and the names the rules ask for and
//! writes the step-1 program they come to.
//!
//! **The rules** are files of EinAf's under `einaf/rules/`, no module of
//! Ein's library: [`AMR`] over the analysis's facts
//! ([`crate::analysis::VOCABULARY`]), [`SPACY`] over the dependency parse's
//! ([`crate::analysis::DEPENDENCIES`]); both conclude the facts of one
//! reading's vocabulary, [`READING`]: a sentence's `statement`, `denial` and
//! `question`, each under a key and of things in order; what a thing is
//! `called` and its `kind`; and the requests `defrel` (a key is a relation
//! to make), `defname` (a phrase is a name to make) and `defnum` (a value is
//! a number). **A rule names no word**: a concept, a word, a lemma and a
//! position are data the rules carry from the parse's facts into the
//! reading's. **The closed vocabularies** are lists,
//! `einaf/rules/vocabulary/amr.txt` (AMR's roles and special concepts, from
//! the AMR guidelines) and `spacy.txt` (the label sets the parser's model
//! declares); a rule file names nothing else but the names EinAf declares
//! and the words of Ein's language.
//!
//! **The program** ([`program`]) is the parse's facts, the reading's
//! vocabulary and the parse's rules, with `(solve :no-search)`; root's
//! fixpoint holds the reading, which [`kernel::derived`] reads off
//! ([`read`]). **The pass** ([`write`]) spells what the requests ask for by
//! EinAf's spelling ([`crate::analysis::name`]): a key's parts joined
//! (`(phrase be drunk in)` is `be_drunk_in`), a phrase a thing is called by
//! the same way, a number of digits as the calculator's numeral (`12` is
//! `(n (n z 1) 2)`). It writes two texts. **The step-1 program**: the
//! statements and the denials as facts under the new relations, each with
//! its sentence as its `:source`, the questions as one answer query, the
//! relations' declarations, and the things' kinds as `instance` facts, each
//! quoting the first sentence that names the thing. **The pass's part of the
//! program again**: the declarations, a `named` fact a thing and a number
//! giving its name, and an activator a relation, `(make-statement-2 R K)`,
//! by which the reading's rules write each statement under its relation at
//! root. A rule cannot write a fact whose relation a `:match` bound, only one
//! an activator's parameter binds, so the relation the pass makes needs the
//! activator the pass writes. The program loaded again derives, under the
//! new relations, exactly the facts the step-1 program writes.

pub mod sexpr;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::analysis::{self, Given, name};
use crate::kernel;
use crate::prompts::Template;
use sexpr::Sx;

macro_rules! rules_file {
    ($path:literal) => {
        Template {
            file: $path,
            text: include_str!(concat!("../../rules/", $path)),
        }
    };
}

/// **The reading's vocabulary**, which every parse's rules conclude, with
/// the requests' rules and the activated rules the pass's part reads.
pub const READING: Template = rules_file!("reading.v1.ein");
/// **The rules over AMR's graphs.**
pub const AMR: Template = rules_file!("amr.v1.ein");
/// **The rules over spaCy's dependency parse.**
pub const SPACY: Template = rules_file!("spacy.v1.ein");
/// **AMR's closed vocabulary**, a category and an item a line.
pub const AMR_LIST: Template = rules_file!("vocabulary/amr.txt");
/// **spaCy's closed vocabulary**, a category and an item a line.
pub const SPACY_LIST: Template = rules_file!("vocabulary/spacy.txt");

/// **The words of Ein's language a rule writes**: the connectives, the
/// position words and the guards.
pub const EIN_WORDS: [&str; 8] = ["and", "or", "absent", "not", "neq", "eq", "open", "false"];

/// **EinAf's own constants a rule writes**, beside the names its
/// vocabularies declare: the thing a question asks.
pub const EINAF_CONSTANTS: [&str; 1] = ["unknown"];

/// **Which parse the rules read**: an AMR parser's graphs, or the dependency
/// parse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Parse {
    /// An AMR parser's graphs: `spring`, `xfm` or `ibm`.
    Amr(String),
    /// spaCy's dependency parse.
    Spacy,
}

impl Parse {
    /// `spring`, `xfm`, `ibm` or `spacy`.
    pub fn from_word(s: &str) -> Option<Parse> {
        match s {
            "spacy" => Some(Parse::Spacy),
            "spring" | "xfm" | "ibm" => Some(Parse::Amr(s.to_string())),
            _ => None,
        }
    }

    /// Its word on the command line.
    pub fn word(&self) -> &str {
        match self {
            Parse::Amr(p) => p,
            Parse::Spacy => "spacy",
        }
    }

    /// The rules that read it.
    pub fn rules(&self) -> Template {
        match self {
            Parse::Amr(_) => AMR,
            Parse::Spacy => SPACY,
        }
    }

    /// Its closed vocabulary.
    pub fn list(&self) -> Template {
        match self {
            Parse::Amr(_) => AMR_LIST,
            Parse::Spacy => SPACY_LIST,
        }
    }
}

// ---- the program ------------------------------------------------------------

/// The facts of a given analysis's parse, with no `(solve …)`.
fn parse_facts(given: &Given, parse: &Parse) -> Result<String, String> {
    let text = match parse {
        Parse::Amr(_) => analysis::facts::program(given).text,
        Parse::Spacy => analysis::dependencies::program(given)?.text,
    };
    let body = text.trim_end();
    Ok(body
        .strip_suffix("(solve :no-search)")
        .unwrap_or(body)
        .trim_end()
        .to_string())
}

/// **The program the rules read a parse in**: the parse's facts, the
/// reading's vocabulary, the parse's rules, and `(solve :no-search)`; `given`
/// read with the AMR parser named where the parse is one.
pub fn program(given: &Given, parse: &Parse) -> Result<String, String> {
    Ok(format!(
        "{}\n\n{}\n{}\n(solve :no-search)\n",
        parse_facts(given, parse)?,
        READING.text.trim_end(),
        parse.rules().text.trim_end()
    ))
}

/// **The program again**: the program, the pass's part before its last
/// line.
pub fn again(program: &str, part: &str) -> String {
    let body = program.trim_end();
    let body = body
        .strip_suffix("(solve :no-search)")
        .unwrap_or(body)
        .trim_end();
    format!("{body}\n\n{}\n(solve :no-search)\n", part.trim_end())
}

// ---- the reading ------------------------------------------------------------

/// **What a sentence says**, as the rules read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Statement,
    Denial,
    Question,
}

impl Mode {
    fn of(head: &str) -> Option<Mode> {
        match head {
            "statement" => Some(Mode::Statement),
            "denial" => Some(Mode::Denial),
            "question" => Some(Mode::Question),
            _ => None,
        }
    }
}

/// **One statement, denial or question.**
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Said {
    /// The sentence's number, from 1.
    pub sentence: usize,
    pub mode: Mode,
    pub key: Sx,
    pub things: Vec<Sx>,
}

/// **The reading at root**: what the rules concluded of the reading's
/// vocabulary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub said: BTreeSet<Said>,
    /// What each thing is called; more than one is an ambiguity the rules
    /// left.
    pub called: BTreeMap<Sx, BTreeSet<Sx>>,
    /// The sentence, the thing and its kind.
    pub kinds: BTreeSet<(usize, Sx, Sx)>,
    pub defrel: BTreeSet<Sx>,
    pub defname: BTreeSet<Sx>,
    pub defnum: BTreeSet<String>,
    /// Every fact the rules derived at root, of any relation.
    pub derived: usize,
}

fn sentence_number(s: &Sx) -> Option<usize> {
    s.atom()?.strip_prefix('S')?.parse().ok()
}

/// **Read the reading off the facts root's rules derived**, each its
/// canonical s-expression.
pub fn read(derived: &[String]) -> Result<Reading, String> {
    let mut r = Reading {
        derived: derived.len(),
        ..Reading::default()
    };
    for text in derived {
        let f = sexpr::read(text)?;
        let Some(items) = f.items() else { continue };
        let Some(head) = f.head() else { continue };
        let args = &items[1..];
        if let Some(mode) = Mode::of(head) {
            if args.len() < 3 {
                return Err(format!("{text}: a {head} of no thing"));
            }
            let sentence =
                sentence_number(&args[0]).ok_or_else(|| format!("{text}: no sentence"))?;
            r.said.insert(Said {
                sentence,
                mode,
                key: args[1].clone(),
                things: args[2..].to_vec(),
            });
            continue;
        }
        match (head, args) {
            ("called", [t, n]) => {
                r.called.entry(t.clone()).or_default().insert(n.clone());
            }
            ("kind", [s, t, k]) => {
                let n = sentence_number(s).ok_or_else(|| format!("{text}: no sentence"))?;
                r.kinds.insert((n, t.clone(), k.clone()));
            }
            ("defrel", [k]) => {
                r.defrel.insert(k.clone());
            }
            ("defname", [p]) => {
                r.defname.insert(p.clone());
            }
            ("defnum", [Sx::Atom(v)]) => {
                r.defnum.insert(v.clone());
            }
            _ => {}
        }
    }
    Ok(r)
}

// ---- the pass ---------------------------------------------------------------

/// **A key or a phrase spelled as a name**: its parts, at any depth, but the
/// reading's own heads (`phrase`, `via`), joined by `_`, by EinAf's spelling.
pub fn spell(term: &Sx) -> String {
    fn parts<'a>(t: &'a Sx, out: &mut Vec<&'a str>) {
        match t {
            Sx::Atom(a) => out.push(a),
            Sx::Str(_) => {}
            Sx::List(l) => {
                let ours = matches!(t.head(), Some("phrase" | "via"));
                for (i, x) in l.iter().enumerate() {
                    if !(i == 0 && ours) {
                        parts(x, out);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    parts(term, &mut out);
    name(&out.join(" "))
}

/// **A number of digits as the calculator's numeral**: `5` is `(n z 5)`,
/// `12` is `(n (n z 1) 2)`; anything else is none.
pub fn numeral(v: &str) -> Option<String> {
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(
        v.chars()
            .fold("z".to_string(), |acc, d| format!("(n {acc} {d})")),
    )
}

/// **What the pass made and wrote**, counted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    pub statements: usize,
    pub denials: usize,
    pub questions: usize,
    /// The relations the requests asked for, and their declarations, a count
    /// of places each.
    pub relations: usize,
    pub declarations: usize,
    /// The things the statements, denials and questions are of.
    pub things: usize,
    /// The names made of phrases.
    pub names: usize,
    /// The numbers written as numerals, and those that are words, which no
    /// rule makes a numeral of.
    pub numerals: usize,
    pub number_words: usize,
    /// Things no rule called anything, written as their node or token.
    pub uncalled: usize,
    /// Things the rules called more than one thing; the first is written.
    pub ambiguous: usize,
    /// The `instance` facts.
    pub memberships: usize,
}

/// **The pass's two texts**: the step-1 program; the pass's part of the
/// program again; and the facts the step-1 program states, each as the
/// kernel writes it, which the program again derives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub step1: String,
    pub part: String,
    pub facts: Vec<String>,
    pub counts: Counts,
}

/// A name the step-1 program writes for a thing.
struct Names<'a> {
    reading: &'a Reading,
}

impl Names<'_> {
    fn of(&self, thing: &Sx) -> String {
        if let Some(called) = self.reading.called.get(thing) {
            let first = called.iter().next().expect("a set of one or more");
            return match first {
                Sx::Atom(a) => a.clone(),
                p => spell(p),
            };
        }
        if let Sx::Atom(a) = thing
            && self.reading.defnum.contains(a)
        {
            return numeral(a).unwrap_or_else(|| a.clone());
        }
        thing.to_string()
    }
}

fn quoted(s: &str) -> String {
    analysis::facts::quoted(s)
}

/// **The pass**: the relations and names the reading asks for, spelled, and
/// the step-1 program they come to, its sentences `sentences`; `header` the
/// program's first comment, a line each.
pub fn write(reading: &Reading, sentences: &[String], header: &[String]) -> Written {
    let names = Names { reading };
    let mut c = Counts::default();
    let mut things: BTreeSet<&Sx> = BTreeSet::new();
    // A relation a key and a count of places, in the order of its first use.
    let mut relations: Vec<(String, usize, Sx)> = Vec::new();
    fn keyed(relations: &mut Vec<(String, usize, Sx)>, key: &Sx, n: usize) -> String {
        let r = spell(key);
        if !relations.iter().any(|(q, m, _)| *q == r && *m == n) {
            relations.push((r.clone(), n, key.clone()));
        }
        r
    }
    let mut statements = String::new();
    let mut facts = Vec::new();
    let mut goals: Vec<String> = Vec::new();
    let mut asked: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut activators: BTreeSet<String> = BTreeSet::new();
    for s in &reading.said {
        let sentence = sentences
            .get(s.sentence - 1)
            .map(String::as_str)
            .unwrap_or("");
        let r = keyed(&mut relations, &s.key, s.things.len());
        let mut args = Vec::new();
        for t in &s.things {
            if t.atom() == Some("unknown") && s.mode == Mode::Question {
                let vars = asked.entry(s.sentence).or_default();
                let v = if vars.is_empty() {
                    format!("?x{}", s.sentence)
                } else {
                    format!("?x{}_{}", s.sentence, vars.len() + 1)
                };
                vars.push(v.clone());
                args.push(v);
                continue;
            }
            things.insert(t);
            args.push(names.of(t));
        }
        let fact = format!("({r} {})", args.join(" "));
        let n = s.things.len();
        match s.mode {
            Mode::Statement => {
                c.statements += 1;
                statements.push_str(&format!(
                    "({r} {} :source {})\n",
                    args.join(" "),
                    quoted(sentence)
                ));
                facts.push(fact);
                activators.insert(format!("(make-statement-{n} {r} {})", s.key));
            }
            Mode::Denial => {
                c.denials += 1;
                statements.push_str(&format!("(not {fact} :source {})\n", quoted(sentence)));
                facts.push(format!("(not {fact})"));
                activators.insert(format!("(make-denial-{n} {r} {})", s.key));
            }
            Mode::Question => {
                c.questions += 1;
                goals.push(fact);
            }
        }
    }
    c.things = things
        .iter()
        .filter(|t| !t.atom().is_some_and(|a| reading.defnum.contains(a)))
        .count();
    c.relations = relations
        .iter()
        .map(|(r, _, _)| r)
        .collect::<BTreeSet<_>>()
        .len();
    c.declarations = relations.len();
    c.names = reading.defname.len();
    for v in &reading.defnum {
        if numeral(v).is_some() {
            c.numerals += 1;
        } else {
            c.number_words += 1;
        }
    }
    for t in &things {
        match reading.called.get(t).map(BTreeSet::len) {
            None if t.atom().is_some_and(|a| reading.defnum.contains(a)) => {}
            None => c.uncalled += 1,
            Some(1) => {}
            Some(_) => c.ambiguous += 1,
        }
    }
    let declarations: Vec<String> = relations
        .iter()
        .map(|(r, n, key)| {
            let words = spell(key).replace('_', " ");
            let slots: Vec<String> = (0..*n).map(|i| format!("{{?{}}}", i + 3)).collect();
            let why = match slots.split_first() {
                Some((first, [])) => format!("{first} {words}"),
                Some((first, rest)) => format!("{first} {words} {}", rest.join(" ")),
                None => words,
            };
            format!(
                "(relation {r}{} :why {})",
                " Thing".repeat(*n),
                quoted(&why)
            )
        })
        .collect();
    // The kinds: a thing's name and its kind, once, quoting the first
    // sentence that names it.
    let mut memberships = String::new();
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for (n, t, k) in &reading.kinds {
        let thing = names.of(t);
        let kind = match k {
            Sx::Atom(a) => a.clone(),
            p => spell(p),
        };
        if seen.insert((thing.clone(), kind.clone())) {
            let sentence = sentences.get(n - 1).map(String::as_str).unwrap_or("");
            memberships.push_str(&format!(
                "(instance {thing} {kind} :source {})\n",
                quoted(sentence)
            ));
            c.memberships += 1;
        }
    }
    let mut step1 = String::new();
    for h in header {
        step1.push_str(&format!(";;; {h}\n"));
    }
    step1.push_str("\n\n;; ──── The statements ───────────────────────────────────────────\n\n");
    step1.push_str(&statements);
    if !goals.is_empty() {
        let goal = if goals.len() == 1 {
            goals[0].clone()
        } else {
            format!("(and {})", goals.join(" "))
        };
        let text: Vec<String> = asked
            .iter()
            .map(|(n, vars)| {
                let q = sentences.get(n - 1).map(String::as_str).unwrap_or("");
                let refs: Vec<String> = vars.iter().map(|v| format!("{{{v}}}")).collect();
                format!("{q} {}.", refs.join(" "))
            })
            .collect();
        step1.push_str("\n;; ──── The answer query ─────────────────────────────────────────\n\n");
        step1.push_str(&format!(
            "(query\n  :goal {goal}\n  :goal-text {})\n",
            quoted(&text.join(" "))
        ));
    }
    step1.push_str("\n\n;; ──── The ontology ─────────────────────────────────────────────\n\n");
    for d in &declarations {
        step1.push_str(d);
        step1.push('\n');
    }
    step1.push_str("(relation instance Thing Kind :why \"{?3} is a {?4}\")\n\n");
    step1.push_str(&memberships);
    // The pass's part of the program again.
    let mut part = String::from(
        ";; ──── EinAf's pass: the relations the requests asked for, the names, the activators ────\n",
    );
    for d in &declarations {
        part.push_str(d);
        part.push('\n');
    }
    for a in &activators {
        part.push_str(a);
        part.push('\n');
    }
    for t in &things {
        if t.atom() == Some("unknown") {
            continue;
        }
        part.push_str(&format!("(named {t} {})\n", names.of(t)));
    }
    Written {
        step1,
        part,
        facts,
        counts: c,
    }
}

// ---- the whole run -------------------------------------------------------------

/// **One run of the rules on one text's parse**: the programs, what root
/// derived, the reading, what the pass wrote, and what the program loaded
/// again derived under the relations the pass made.
#[derive(Clone, Debug)]
pub struct Run {
    pub text: String,
    pub parse: Parse,
    /// The parse's facts, counted.
    pub parse_facts: usize,
    /// The program the rules read the parse in.
    pub program: String,
    pub root: kernel::Root,
    pub reading: Reading,
    pub written: Written,
    /// The program again, the pass's part in it.
    pub again: String,
    pub again_root: kernel::Root,
    /// What the program again derived of the relations the pass made, a
    /// fact or a stored negation each, as the kernel writes it.
    pub made: Vec<String>,
    /// The time each of the two programs took to load and saturate at root.
    pub micros: (u128, u128),
}

impl Run {
    /// Whether the program again derives exactly the facts the step-1
    /// program states.
    pub fn agrees(&self) -> bool {
        let a: BTreeSet<&String> = self.made.iter().collect();
        let b: BTreeSet<&String> = self.written.facts.iter().collect();
        a == b
    }
}

/// **Run the rules on a given analysis's parse**, under `bounds`: the program,
/// root, the reading, the pass, and the program again. A program the kernel
/// refuses is an error, with its first finding.
pub fn run(given: &Given, parse: &Parse, bounds: kernel::Bounds) -> Result<Run, String> {
    use crate::kernel::Source;
    let parse_facts = match parse {
        Parse::Amr(_) => analysis::facts::program(given).facts,
        Parse::Spacy => analysis::dependencies::program(given)?.facts,
    };
    let program = program(given, parse)?;
    let t0 = std::time::Instant::now();
    let first = kernel::derived(
        Source::Text {
            text: &program,
            name: "reading.ein",
            base_dir: None,
        },
        bounds,
    );
    let micros0 = t0.elapsed().as_micros();
    refused(&first.root, "the program")?;
    let reading = read(&first.facts)?;
    let header = vec![
        format!(
            "Step 1 of the text `{}`, read off {}'s parse by EinAf's rules ({}), with no model:",
            given.analysis.text,
            parse.word(),
            parse.rules().file
        ),
        "the statements, the answer query, the relations the rules asked for and the kinds of the things,"
            .to_string(),
        "each name spelled by EinAf's pass. Every statement quotes its sentence.".to_string(),
    ];
    let written = write(&reading, &given.analysis.sentences, &header);
    let again = again(&program, &written.part);
    let t1 = std::time::Instant::now();
    let second = kernel::derived(
        Source::Text {
            text: &again,
            name: "again.ein",
            base_dir: None,
        },
        bounds,
    );
    let micros1 = t1.elapsed().as_micros();
    refused(&second.root, "the program again")?;
    let ours: BTreeSet<String> = written
        .facts
        .iter()
        .filter_map(|f| {
            let sx = sexpr::read(f).ok()?;
            let inner = if sx.head() == Some("not") {
                sx.items()?.get(1)?.head()?.to_string()
            } else {
                sx.head()?.to_string()
            };
            Some(inner)
        })
        .collect();
    let made = second
        .facts
        .iter()
        .filter(|f| {
            sexpr::read(f).ok().is_some_and(|sx| {
                let head = if sx.head() == Some("not") {
                    sx.items()
                        .and_then(|i| i.get(1))
                        .and_then(|x| x.head())
                        .map(str::to_string)
                } else {
                    sx.head().map(str::to_string)
                };
                head.is_some_and(|h| ours.contains(&h))
            })
        })
        .cloned()
        .collect();
    Ok(Run {
        text: given.analysis.text.clone(),
        parse: parse.clone(),
        parse_facts,
        program,
        root: first.root,
        reading,
        written,
        again,
        again_root: second.root,
        made,
        micros: (micros0, micros1),
    })
}

/// **A step-1 program judged as a step's program is**: at root
/// (`--no-search`) and under `--single`, the writer of H and its
/// candidates, and the contract's check at step 1, a finding a kind and a
/// message each.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judged {
    pub no_search: String,
    pub single: String,
    pub writer: Option<String>,
    pub candidates: usize,
    pub monotone: bool,
    pub findings: Vec<(String, String)>,
    /// The kernel's refusal, where it refused the program.
    pub refused: Option<String>,
}

/// **Judge a step-1 program** of `text`, under `bounds`.
pub fn judge(step1: &str, text: &str, bounds: kernel::Bounds) -> Judged {
    use crate::kernel::{Question, Source};
    let src = || Source::Text {
        text: step1,
        name: "step1.ein",
        base_dir: None,
    };
    let word = |f: &kernel::Feedback| {
        f.outcome
            .iter()
            .flatten()
            .next()
            .map(|r| r.outcome.word().to_string())
            .unwrap_or_else(|| "none".to_string())
    };
    let fb = kernel::call(
        src(),
        &[Question::NoSearch, Question::Single(kernel::Part::All)],
        bounds,
    );
    let refused = fb
        .first()
        .filter(|f| {
            f.outcome
                .iter()
                .flatten()
                .any(|r| r.outcome == kernel::Outcome::Invalid)
        })
        .and_then(|f| f.diagnostics.first().map(|d| d.message.clone()));
    let root = kernel::root(src(), bounds);
    let catalogue = crate::catalogue::Catalogue::new(crate::catalogue::Size::Whole);
    let generated = crate::catalogue::generated();
    let checked = crate::check::check(&crate::check::Input {
        program: step1,
        name: "step1.ein",
        step: 1,
        text,
        catalogue: &catalogue,
        generated: &generated,
        step1: None,
        root: &root,
    });
    Judged {
        no_search: fb.first().map(word).unwrap_or_default(),
        single: fb.get(1).map(word).unwrap_or_default(),
        writer: root.writer.clone(),
        candidates: root.candidates,
        monotone: root.monotone,
        findings: checked
            .findings
            .iter()
            .map(|f| (f.kind.name().to_string(), f.message.clone()))
            .collect(),
        refused,
    }
}

fn refused(root: &kernel::Root, what: &str) -> Result<(), String> {
    if let Some(f) = root.refused.first() {
        return Err(format!("{what} was refused: {}", f.message));
    }
    if let Some(s) = &root.stopped {
        return Err(format!("{what} was stopped: {s}"));
    }
    if root.root_dead {
        return Err(format!("{what}'s root is dead"));
    }
    Ok(())
}

// ---- the closed vocabulary's check -------------------------------------------

/// **A name a rule file writes that it may not**: none of its parse's closed
/// vocabulary, of the names EinAf declares, or of Ein's words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offence {
    pub file: String,
    pub name: String,
    /// The form it is in, its head and name.
    pub form: String,
}

/// **The closed vocabulary as names**: each item of a list, spelled as the
/// parse's facts spell it.
pub fn list_names(list: &Template) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in list.text.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let Some((cat, item)) = line.split_once('\t') else {
            continue;
        };
        match cat {
            "role" => {
                out.insert(name(item.trim_start_matches(':')));
            }
            "morph" => {
                let (f, v) = item.split_once('=').unwrap_or((item, ""));
                out.insert(name(f));
                out.insert(name(v));
            }
            _ => {
                out.insert(name(item));
            }
        }
    }
    out
}

/// The relations, rules and macros a file of forms declares.
fn declared(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for f in sexpr::read_all(text).unwrap_or_default() {
        if let (Some("relation" | "rule" | "macro"), Some(items)) = (f.head(), f.items())
            && let Some(Sx::Atom(n)) = items.get(1)
        {
            out.insert(n.clone());
        }
    }
    out
}

/// **Every name EinAf declares that a rule may write**: the relations of the
/// analysis's two vocabularies and of the reading's, and the rules and
/// macros of the reading.
pub fn einaf_names() -> BTreeSet<String> {
    let mut out = declared(analysis::VOCABULARY.text);
    out.extend(declared(analysis::DEPENDENCIES.text));
    out.extend(declared(READING.text));
    out.extend(EINAF_CONSTANTS.iter().map(|s| s.to_string()));
    out
}

/// The names a form writes, but a variable, a keyword, a string, a
/// declaration's labels and a `:why`.
fn written_names(form: &Sx, out: &mut Vec<String>) {
    let push = |x: &Sx, out: &mut Vec<String>| {
        for a in x.atoms() {
            if !a.starts_with('?') && !a.starts_with(':') {
                out.push(a.to_string());
            }
        }
    };
    let Some(items) = form.items() else { return };
    match form.head() {
        Some("relation") => {}
        Some("rule") | Some("macro") => {
            // (rule NAME (params) :k v …) or (macro NAME (params) body :why S)
            let mut i = 3;
            while i < items.len() {
                match items[i].atom() {
                    Some(":why") => i += 2,
                    Some(k) if k.starts_with(':') => {
                        if let Some(v) = items.get(i + 1) {
                            push(v, out);
                        }
                        i += 2;
                    }
                    _ => {
                        push(&items[i], out);
                        i += 1;
                    }
                }
            }
        }
        _ => {
            for x in items {
                if let Sx::Atom(a) = x
                    && a.starts_with(':')
                {
                    break;
                }
                push(x, out);
            }
        }
    }
}

/// **Hold a rule file to its parse's closed vocabulary** (`list`; none for a
/// file of no parse, the reading's): every name it writes is in the list, is
/// a name EinAf declares or the file declares, or is a word of Ein's. The
/// offences, none where the file keeps to it.
pub fn vocabulary_check(file: &Template, list: Option<&Template>) -> Result<Vec<Offence>, String> {
    let mut allowed = einaf_names();
    allowed.extend(declared(file.text));
    allowed.extend(EIN_WORDS.iter().map(|s| s.to_string()));
    if let Some(l) = list {
        allowed.extend(list_names(l));
    }
    let mut out = Vec::new();
    for form in sexpr::read_all(file.text).map_err(|e| format!("{}: {e}", file.file))? {
        let mut names = Vec::new();
        written_names(&form, &mut names);
        let label = match form.items().and_then(|i| i.get(1)) {
            Some(n) if matches!(form.head(), Some("rule" | "macro")) => {
                format!("({} {n} …)", form.head().unwrap_or(""))
            }
            _ => {
                let s = form.to_string();
                s.chars().take(60).collect()
            }
        };
        for n in names {
            if !allowed.contains(&n) {
                out.push(Offence {
                    file: file.file.to_string(),
                    name: n,
                    form: label.clone(),
                });
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_a_phrase_and_a_number_are_spelled() {
        let k = sexpr::read("(phrase drink-01 ARG1 location)").unwrap();
        assert_eq!(spell(&k), "drink-01_ARG1_location");
        let k = sexpr::read("(phrase live-01 ARG0 (via location next-to))").unwrap();
        assert_eq!(spell(&k), "live-01_ARG0_location_next-to");
        let k = sexpr::read("(phrase be drunk in)").unwrap();
        assert_eq!(spell(&k), "be_drunk_in");
        let k = sexpr::read("(phrase and)").unwrap();
        assert_eq!(spell(&k), "and_");
        assert_eq!(numeral("5").as_deref(), Some("(n z 5)"));
        assert_eq!(numeral("12").as_deref(), Some("(n (n z 1) 2)"));
        assert_eq!(numeral("five"), None);
    }

    #[test]
    fn a_name_outside_the_vocabulary_is_an_offence() {
        let file = Template {
            file: "bad.ein",
            text: "(rule r () :match (and (amr-node ?s ?n drink-01) (amr-role ?n ARG0 ?x)) \
                   :assert (called ?x person) :why \"{?x}\")",
        };
        let found = vocabulary_check(&file, Some(&AMR_LIST)).unwrap();
        let names: Vec<&str> = found.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["drink-01", "person"]);
    }
}
