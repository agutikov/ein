//! **EinAf**: iterative autoformalization, an application of Ein.
//!
//! A model writes an Ein program for a problem stated in natural language,
//! and the kernel judges it, in a loop. This crate is EinAf's code; its
//! documentation is [`docs/einaf/`](../../docs/einaf/README.md).
//!
//! What exists so far is [`kernel`], the one module that calls Ein's library,
//! through one door to an answer, the bounded call [`kernel::call`]: a program and the
//! questions asked of it go in, and one [`kernel::Feedback`] a question comes
//! out, with its outcome, one of seven; beside it, [`kernel::forms()`] reads a
//! program's forms and asks it nothing. And [`contract`], the formalization
//! contract's categories: each form of a program in one row, with the step
//! that writes it. Nothing but [`kernel`] names an `ein_*` item.
//!
//! [`model`] is the model's runtime: one trait, the envelope every call
//! returns, the chat template rendered, and replay from a record; the
//! binding to llama.cpp is behind the `llama` feature. [`probe`] is the
//! first measurement made with it: whether the model writes Ein with no
//! grammar, each output read through [`kernel`]. [`grammar`] is the
//! filter's mechanism: the whole grammar of Ein as GBNF, generated from
//! Ein's two grammar files, a grammar a step of the formalization, and
//! EinAf's acceptor and sampler of a grammar. [`analysis`] reads a text's
//! analysis by trained parsers from a recorded file and writes it for step
//! 1's prompt, as text or as Ein facts; [`by_rules`] reads step 1's facts off
//! a parse by Ein rules over the parse's closed vocabulary, with no model.
//! [`record`] is the experiment record: a plan registered before it runs, the
//! record a run writes once, and the tables made from records alone;
//! [`metrics`] what a record is evaluated to. [`tool_probe`] probes the tool:
//! Ein offered to the model as one function in a conversation it leads, the
//! kernel's reply as `ein solve` prints it.

pub mod analysis;
pub mod answer;
pub mod by_rules;
pub mod catalogue;
pub mod check;
pub mod contract;
pub mod formalize;
pub mod format;
pub mod from_text;
pub mod grammar;
pub mod kernel;
pub mod kernel_cost;
pub mod metrics;
pub mod model;
pub mod probe;
pub mod prompts;
pub mod readings;
pub mod record;
pub mod thinking;
pub mod tool_probe;
