//! **A call made again**: a recorded request asked again under a
//! [`Condition`], a stop on a loop, a bound on its step grammar's comment
//! lines or another sampler chain, its prompt as it was.
//!
//! A step's call is made of its prompt, which holds the steps before it, and
//! of its decoding. To ask what a call that looped writes under another
//! decoding, the request the record keeps is made again with the condition's
//! fields in place (`einaf generate --under CONDITION.json`); the step's
//! program it gives is judged by replaying the run's record in order with
//! the call's generation in its place ([`super::replay::InOrder`]).

use serde::{Deserialize, Serialize};

use super::{Failure, LoopStop, Request, Sampler};

/// **How a call is made again**: each field, where given, replaces the
/// request's; a call is otherwise as it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    /// The stop on a loop ([`Request::loop_stop`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_stop: Option<LoopStop>,
    /// The bound on comment lines of a step's grammar
    /// ([`crate::grammar::steps::bound_comment_lines`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment_lines: Option<u32>,
    /// The sampler chain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Vec<Sampler>>,
}

impl Condition {
    /// **The request made again**: the request with the condition's fields
    /// in place. A bound on comment lines asked of a request with no grammar
    /// of a step is refused, as the failure `engine`.
    pub fn apply(&self, request: &Request) -> Result<Request, Failure> {
        let mut r = request.clone();
        if let Some(rule) = self.loop_stop {
            r.loop_stop = Some(rule);
        }
        if let Some(n) = self.comment_lines {
            let g = r.grammar.as_mut().ok_or_else(|| Failure::Engine {
                message: "a bound on comment lines asked of a request with no grammar".to_string(),
            })?;
            g.text = crate::grammar::steps::bound_comment_lines(&g.text, n)
                .map_err(|message| Failure::Engine { message })?;
        }
        if let Some(chain) = &self.sampler {
            r.sampler = chain.clone();
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Message;

    #[test]
    fn a_condition_replaces_only_what_it_names() {
        let r = Request::chat(vec![Message::new("user", "hi")], false, 8);
        assert_eq!(Condition::default().apply(&r).unwrap(), r);
        let c = Condition {
            loop_stop: Some(LoopStop::STAGE),
            sampler: Some(Sampler::dry_greedy()),
            comment_lines: None,
        };
        let again = c.apply(&r).unwrap();
        assert_eq!(again.loop_stop, Some(LoopStop::STAGE));
        assert_eq!(again.sampler, Sampler::dry_greedy());
        assert_eq!(
            (again.prompt.clone(), again.max_tokens),
            (r.prompt.clone(), r.max_tokens)
        );
        let bound = Condition {
            comment_lines: Some(3),
            ..Condition::default()
        };
        assert!(matches!(bound.apply(&r), Err(Failure::Engine { .. })));
    }
}
