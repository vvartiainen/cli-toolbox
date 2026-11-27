use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Error, git::Worktree, herdr};

pub(crate) mod prune;
pub(crate) mod review;
pub(crate) mod vm;

/// Kinds that take the interactive session's first prompt as an argument.
/// They run it once past a startup question such as folder trust, which
/// `herdr agent prompt` cannot get past.
const PROMPT_ARG_KINDS: [&str; 2] = ["claude", "codex"];

/// Longer prompts go through `herdr agent prompt`: macOS rejects command
/// lines over its terminal input limit of 1024 bytes.
const PROMPT_ARG_MAX: usize = 768;

/// The coding agent to start in a new worktree's Herdr workspace, and the
/// first prompt to give it.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct Launch {
    /// A `herdr agent start` kind, such as claude or codex.
    pub(crate) kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) prompt: Option<String>,
}

impl Launch {
    /// `kind`, with `prompt` unless it is blank.
    pub(crate) fn new(kind: impl Into<String>, prompt: Option<String>) -> Self {
        Self {
            kind: kind.into(),
            prompt: prompt.filter(|prompt| !prompt.trim().is_empty()),
        }
    }

    /// The prompt as the agent's own argument, when its kind takes it so.
    fn prompt_arg(&self) -> Option<&str> {
        self.prompt.as_deref().filter(|prompt| {
            PROMPT_ARG_KINDS.contains(&self.kind.as_str())
                && prompt.len() <= PROMPT_ARG_MAX
                && !prompt.contains('\n')
        })
    }

    fn text(&self) -> String {
        match self.prompt {
            Some(_) => format!("{} with the prompt", self.kind),
            None => self.kind.clone(),
        }
    }
}

/// Start `launch` in `pane` on `machine` (or the local Herdr), named after
/// the worktree `label`, and give it its prompt. Returns what runs, for
/// steps.
pub(crate) fn start_agent(
    machine: Option<&str>,
    label: &str,
    pane: &str,
    launch: &Launch,
) -> Result<String, Error> {
    // Agent names must be unique per server; one runs per worktree.
    let name = herdr::agent_name(label);
    let arg = launch.prompt_arg();
    let started = herdr::start_agent(machine, &name, &launch.kind, pane, arg.as_slice());
    match (started, arg, launch.prompt.as_deref()) {
        (Err(err), None, Some(_)) if herdr::not_ready(&err) => Err(Error::msg(format!(
            "{} waits for input, so the prompt was not sent; answer it, then paste the prompt",
            launch.kind
        ))),
        (Err(err), ..) if herdr::not_ready(&err) => {
            Ok(format!("{} (it waits for input first)", launch.text()))
        }
        (Err(err), ..) => Err(err),
        (Ok(()), None, Some(prompt)) => {
            herdr::prompt_agent(machine, &name, prompt)?;
            Ok(launch.text())
        }
        (Ok(()), ..) => Ok(launch.text()),
    }
}

/// The result of one optional step. A failed step does not undo the worktree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Step {
    Done(String),
    Skipped(String),
    Failed(String),
}

impl Step {
    pub(crate) fn failed(&self) -> bool {
        matches!(self, Self::Failed(_))
    }

    /// The step with `name: ` before its text, for steps of several projects.
    pub(crate) fn prefixed(self, name: &str) -> Self {
        match self {
            Self::Done(text) => Self::Done(format!("{name}: {text}")),
            Self::Skipped(text) => Self::Skipped(format!("{name}: {text}")),
            Self::Failed(text) => Self::Failed(format!("{name}: {text}")),
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Done(text) => write!(f, "✓ {text}"),
            Self::Skipped(text) => write!(f, "– {text}"),
            Self::Failed(text) => write!(f, "✗ {text}"),
        }
    }
}

pub(crate) struct Created {
    pub(crate) worktree: Worktree,
    pub(crate) steps: Vec<Step>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_one_line_prompts_go_to_claude_and_codex_as_an_argument() {
        let launch = |kind: &str, prompt: &str| Launch::new(kind, Some(prompt.into()));
        assert_eq!(launch("claude", "Fix #12").prompt_arg(), Some("Fix #12"));
        assert_eq!(launch("codex", "Fix #12").prompt_arg(), Some("Fix #12"));
        assert_eq!(launch("pi", "Fix #12").prompt_arg(), None);
        assert_eq!(launch("claude", "Fix\nall").prompt_arg(), None);
        assert_eq!(launch("claude", &"x".repeat(800)).prompt_arg(), None);
        assert_eq!(Launch::new("claude", Some("  ".into())).prompt, None);
        assert_eq!(launch("codex", "go").text(), "codex with the prompt");
    }
}
