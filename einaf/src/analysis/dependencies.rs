//! **A dependency parse as Ein facts**: the vocabulary's declarations
//! ([`super::DEPENDENCIES`]), then, a sentence after another, each of its
//! tokens as facts, each quoting the sentence as its `:source`, and last
//! `(solve :no-search)`, as the AMR facts end ([`super::facts`]).
//!
//! | the parse | the fact |
//! |---|---|
//! | sentence `n` | the name `Sn` |
//! | token `k` of sentence `n` | `(dep-token Sn sn-tk k)`, a token named by its sentence and its position |
//! | the token after it | `(dep-next sn-tk sn-tk+1)` |
//! | its word, its lemma | `(dep-word sn-tk Kools)`, `(dep-lemma sn-tk kool)` |
//! | its coarse tag, its fine tag | `(dep-pos sn-tk NOUN)`, `(dep-tag sn-tk NNS)` |
//! | a morphological feature `Number=Plur` | `(dep-feature sn-tk Number Plur)` |
//! | its head and its label | `(dep-arc sn-th nsubjpass sn-tk)`, the head first, as AMR's role is written |
//! | the root | `(dep-root Sn sn-tk)` |
//! | its entity, `B-PERSON` | `(dep-entity sn-tk PERSON B)` |
//!
//! Every word, lemma, tag, label, feature and value is written by
//! [`super::name`]; a token in no entity has no `dep-entity` fact.

use std::fmt::Write as _;

use super::facts::{Program, quoted};
use super::{DEPENDENCIES, Given, name};

/// **The dependency parse of a given analysis as facts**, or why there is
/// none.
pub fn program(given: &Given) -> Result<Program, String> {
    let deps = given.dependencies()?;
    let mut text = DEPENDENCIES
        .render(&Default::default())
        .expect("the vocabulary has no slot");
    let mut facts = 0;
    for (k, tokens) in deps.sentences.iter().enumerate() {
        let n = k + 1;
        let sentence = &given.analysis.sentences[k];
        let _ = write!(text, "\n;; {n}. {sentence}\n");
        let source = quoted(sentence);
        let mut fact = |text: &mut String, args: &[&str]| {
            let _ = writeln!(text, "({} :source {source})", args.join(" "));
            facts += 1;
        };
        let s = format!("S{n}");
        let tok = |i: usize| format!("s{n}-t{i}");
        for t in tokens {
            let me = tok(t.i);
            fact(&mut text, &["dep-token", &s, &me, &t.i.to_string()]);
            if t.i > 1 {
                fact(&mut text, &["dep-next", &tok(t.i - 1), &me]);
            }
            fact(&mut text, &["dep-word", &me, &name(&t.word)]);
            fact(&mut text, &["dep-lemma", &me, &name(&t.lemma)]);
            fact(&mut text, &["dep-pos", &me, &name(&t.pos)]);
            fact(&mut text, &["dep-tag", &me, &name(&t.tag)]);
            for fv in t.morph.split('|').filter(|x| !x.is_empty()) {
                let (f, v) = fv.split_once('=').unwrap_or((fv, ""));
                fact(&mut text, &["dep-feature", &me, &name(f), &name(v)]);
            }
            if t.head == 0 || t.dep == "ROOT" {
                fact(&mut text, &["dep-root", &s, &me]);
            } else {
                fact(&mut text, &["dep-arc", &tok(t.head), &name(&t.dep), &me]);
            }
            if let Some((iob, kind)) = t.ent.split_once('-') {
                fact(&mut text, &["dep-entity", &me, &name(kind), &name(iob)]);
            }
        }
    }
    text.push_str("\n(solve :no-search)\n");
    Ok(Program { text, facts })
}
