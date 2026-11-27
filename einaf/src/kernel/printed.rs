//! **What `ein solve` prints of a program**, as text: the read-out on
//! stdout and the lines it says on stderr, taken from the run the bounded
//! call made and nothing run again. A reader that hands a model what the
//! kernel said, as a terminal would show it, reads this; the feedback object
//! is the same run read as values.

use ein_core::Diagnostic;
use ein_infer::explore::Stopped;
use serde::{Deserialize, Serialize};

use super::program::{Answered, Run};
use super::{Bounds, Question};

/// **What `ein solve` prints**: its stdout, and each line of its stderr, in
/// the order the binary prints them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Printed {
    pub stdout: String,
    pub stderr: Vec<String>,
}

impl Printed {
    /// **As a terminal shows the run**: stdout, then the stderr lines, each
    /// ended by a new line.
    pub fn text(&self) -> String {
        let mut s = self.stdout.clone();
        if !s.is_empty() && !s.ends_with('\n') {
            s.push('\n');
        }
        for l in &self.stderr {
            s.push_str(l);
            s.push('\n');
        }
        s
    }
}

/// The clock's abort, the line `ein solve -T S` says when its clock runs
/// out: the binary's, which the library does not hand over.
fn aborted(bounds: Bounds) -> String {
    let secs = bounds.clock.map_or(0.0, |c| c.as_secs_f64());
    Diagnostic::error(
        ein_core::Kind::Deadline,
        format!("--max-time {secs} s reached before the question was decided"),
    )
    .line()
}

/// **What `ein solve` prints of `run`**, the program named `name` and
/// loaded with `notes`: a refusal's line; the clock's abort; or the read-out,
/// the in-flight warning said before it, its own stderr lines after it, and
/// the load's notes last. A question that needs the cube, asked of a program
/// that is not monotone, ran under a limit of 0 ([`super::Question::needs_the_cube`]):
/// its read-out is the one `ein solve --region-limit 0` prints.
pub(crate) fn of(run: &Run, name: &str, bounds: Bounds, notes: &[Diagnostic]) -> Printed {
    let notes = notes.iter().map(Diagnostic::line);
    match &run.answered {
        Answered::Refused(refusal) => Printed {
            stdout: String::new(),
            stderr: refusal.message.lines().map(str::to_string).collect(),
        },
        Answered::Clock => Printed {
            stdout: String::new(),
            stderr: std::iter::once(aborted(bounds)).chain(notes).collect(),
        },
        Answered::Read(r) if r.answer.stopped == Some(Stopped::Deadline) => Printed {
            stdout: String::new(),
            stderr: std::iter::once(aborted(bounds)).chain(notes).collect(),
        },
        Answered::Read(r) => {
            let a = &r.answer;
            let mut stderr = Vec::new();
            if a.monotonicity.sites.is_empty() && a.monotonicity.in_flight.is_some() {
                stderr.push(ein_infer::detector::warning(name).line());
            }
            let argv = match run.question {
                Question::Describe => name.to_string(),
                q => format!("{name} {}", q.flags()),
            };
            let text = ein_render::read_out::render(
                r,
                &ein_render::read_out::Options {
                    command: "solve",
                    argv: &argv,
                    file: name,
                    budget: bounds.budget,
                    uncut: false,
                },
            );
            stderr.extend(text.stderr());
            stderr.extend(notes);
            Printed {
                stdout: text.stdout,
                stderr,
            }
        }
    }
}
