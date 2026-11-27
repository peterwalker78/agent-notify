//! The working note: what a desktop that shows agents at work reads about each session.
//!
//! The note is a file named for the agent's process ID. Its first line names the trace (the agent,
//! and what it is working on); the second says `idle`, or nothing while the agent works. Each line
//! after is a subagent it has running, by its task, and then each task it has running in the
//! background (a shell or a monitor), as `task`, a tab and its label. A label is on one line with
//! no tabs, so a reader that doesn't know the prefix shows a task as one more subagent. The note
//! stays while the session is open, and the desktop cleans up the notes of processes that have
//! gone.

use std::io;
use std::path::Path;

use crate::state;

pub struct Note {
    pub name: String,
    pub idle: bool,
    pub helpers: Vec<String>,
    /// The tasks running in the background, by their label, without the prefix.
    pub tasks: Vec<String>,
}

/// What starts a line that names a background task rather than a subagent.
const TASK: &str = "task\t";

impl Note {
    pub fn render(&self) -> String {
        let mut text = format!("{}\n{}\n", self.name, if self.idle { "idle" } else { "" });
        for helper in &self.helpers {
            text.push_str(helper);
            text.push('\n');
        }
        for task in &self.tasks {
            text.push_str(TASK);
            text.push_str(task);
            text.push('\n');
        }
        text
    }

    pub fn parse(text: &str) -> Note {
        let mut lines = text.lines();
        let name = lines.next().unwrap_or_default().to_owned();
        let idle = lines.next() == Some("idle");
        let mut helpers = Vec::new();
        let mut tasks = Vec::new();
        for line in lines.filter(|line| !line.trim().is_empty()) {
            match line.strip_prefix(TASK) {
                Some(task) => tasks.push(task.to_owned()),
                None => helpers.push(line.to_owned()),
            }
        }
        Note {
            name,
            idle,
            helpers,
            tasks,
        }
    }

    /// Writes the note whole and moves it into place, so the desktop never reads half of one,
    /// and a subagent's hook running alongside writes its own whole note rather than into this.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        state::write_whole(path, self.render().as_bytes(), 0o666)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_reads_back_as_it_was_written() {
        let note = Note {
            name: "claude: fix the kiln".into(),
            idle: false,
            helpers: vec!["reading the tests".into(), "fixing the docs".into()],
            tasks: vec![],
        };
        let text = note.render();
        assert_eq!(
            text,
            "claude: fix the kiln\n\nreading the tests\nfixing the docs\n"
        );
        let back = Note::parse(&text);
        assert_eq!(
            (back.name.as_str(), back.idle, back.helpers.len()),
            ("claude: fix the kiln", false, 2)
        );
        let idle = Note {
            name: "gemini: ledger".into(),
            idle: true,
            helpers: vec![],
            tasks: vec![],
        };
        assert_eq!(idle.render(), "gemini: ledger\nidle\n");
    }

    #[test]
    fn tasks_follow_the_subagents_and_read_back_apart_from_them() {
        let note = Note {
            name: "claude: fix the kiln".into(),
            idle: true,
            helpers: vec!["reading the tests".into()],
            tasks: vec!["cargo test".into(), "watching the deploy".into()],
        };
        let text = note.render();
        assert_eq!(
            text,
            "claude: fix the kiln\nidle\nreading the tests\ntask\tcargo test\ntask\twatching the deploy\n"
        );
        let back = Note::parse(&text);
        assert!(back.idle);
        assert_eq!(back.helpers, ["reading the tests"]);
        assert_eq!(back.tasks, ["cargo test", "watching the deploy"]);
        // A subagent whose task merely starts with the word is still a subagent.
        let back = Note::parse("claude: kiln\n\ntask list tidy-up\ntask\n");
        assert_eq!(back.helpers, ["task list tidy-up", "task"]);
        assert!(back.tasks.is_empty());
    }
}
