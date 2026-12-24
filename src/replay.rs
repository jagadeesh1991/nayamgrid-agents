//! Reads replays made by `publish-trace` in ai-harness, and renders them.
//!
//! The format is described in `docs/TRACES.md` there.

use maud::{Html, html};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Replay {
    format: String,
    version: u32,
    pub title: String,
    pub scripted: bool,
    pub task: String,
    pub steps: Vec<Step>,
    pub stop: Option<Value>,
    pub usage: Usage,
}

#[derive(Deserialize)]
pub struct Usage {
    input: u64,
    cache_write: u64,
    cache_read: u64,
    output: u64,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Reply {
        turn: u32,
        text: String,
        calls: Vec<Call>,
    },
    Tool {
        call_id: String,
        name: String,
        effect: Option<String>,
        is_error: bool,
        output: String,
    },
}

#[derive(Deserialize)]
pub struct Call {
    id: String,
    input: Value,
}

impl Replay {
    pub fn parse(json: &str) -> Result<Self, String> {
        let replay: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if (replay.format.as_str(), replay.version) != ("ai-harness-replay", 1) {
            return Err(format!(
                "can't read {} version {}",
                replay.format, replay.version
            ));
        }
        Ok(replay)
    }

    fn call(&self, id: &str) -> Option<&Call> {
        let calls = self.steps.iter().filter_map(|step| match step {
            Step::Reply { calls, .. } => Some(calls),
            Step::Tool { .. } => None,
        });
        calls.flatten().find(|call| call.id == id)
    }

    fn tokens(&self) -> String {
        let Usage {
            input,
            cache_write,
            cache_read,
            output,
        } = self.usage;
        match input + cache_write + cache_read + output {
            0 => "not measured".into(),
            total => total.to_string(),
        }
    }

    fn ending(&self) -> String {
        match self.stop.as_ref().map(|stop| &stop["kind"]) {
            Some(Value::String(kind)) => kind.replace('_', " "),
            _ => "interrupted".into(),
        }
    }

    /// Renders all steps. `notes` are comments on single tool calls, by call id.
    pub fn render(&self, notes: &[(&str, &str)]) -> Html {
        let turns = self
            .steps
            .iter()
            .filter(|step| matches!(step, Step::Reply { .. }));
        html! {
            section.replay aria-labelledby="replay-title" data-replay {
                h2 #replay-title { (self.title) }
                dl.facts {
                    div { dt { "Task" } dd { (self.task) } }
                    div { dt { "Turns" } dd { (turns.count()) } }
                    div { dt { "Tokens" } dd { (self.tokens()) } }
                    div { dt { "Ended" } dd { (self.ending()) } }
                }
                // Shown by replay.js, because it does nothing without it.
                div.controls hidden {
                    button.main type="button" data-go="start" { "Step through" }
                    button type="button" data-go="back" { "Back" }
                    button type="button" data-go="next" { "Next" }
                    button type="button" data-go="all" { "Show all" }
                    p role="status" {}
                }
                ol.steps {
                    @for step in &self.steps { (self.step(step, notes)) }
                }
            }
        }
    }

    fn step(&self, step: &Step, notes: &[(&str, &str)]) -> Html {
        match step {
            Step::Reply { turn, text, calls } => html! {
                li.step.model {
                    h3 { "Turn " (turn) ": the model replies" }
                    p { (text) }
                    @if !calls.is_empty() {
                        p.quiet {
                            "It asks for " (calls.len())
                            @if calls.len() == 1 { " tool call." } @else { " tool calls." }
                        }
                    }
                }
            },
            Step::Tool {
                call_id,
                name,
                effect,
                is_error,
                output,
            } => {
                let (class, label) = match (is_error, effect) {
                    (false, _) => ("ok", "Ran"),
                    (true, Some(_)) => ("failed", "Error"),
                    (true, None) => ("denied", "Not run"),
                };
                let input = self.call(call_id).map(|call| &call.input);
                let note = notes.iter().find(|(id, _)| id == call_id);
                html! {
                    li.step.tool.(class) {
                        h3 {
                            code { (name) }
                            @if let Some(path) = input.and_then(|i| i["path"].as_str()) {
                                " " span.path { (path) }
                            }
                            span.badge { (label) }
                        }
                        @if let Some(contents) = input.and_then(|i| i["contents"].as_str()) {
                            p.quiet { "Contents to write" }
                            pre tabindex="0" { code { (contents.trim_end()) } }
                        }
                        p.quiet { "Result sent to the model" }
                        pre tabindex="0" { code { (output.trim_end()) } }
                        @if let Some((_, note)) = note { p.note { (note) } }
                    }
                }
            }
        }
    }

    /// The ids of all calls, to check that notes refer to real ones.
    #[cfg(test)]
    pub fn has_call(&self, id: &str) -> bool {
        self.call(id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(version: u32) -> String {
        format!(
            r#"{{"format": "ai-harness-replay", "version": {version}, "title": "<b>T</b>",
            "scripted": false, "model": "m", "task": "x", "tools": [], "stop": null,
            "usage": {{"input": 1, "cache_write": 2, "cache_read": 3, "output": 4}},
            "steps": [
              {{"type": "reply", "at_ms": 0, "turn": 1, "text": "<script>alert(1)</script>",
                "calls": [{{"id": "c", "name": "read_file", "input": {{"path": "<i>"}}}}]}},
              {{"type": "tool", "call_id": "c", "name": "read_file", "effect": null,
                "is_error": true, "output": "<img src=x>"}}
            ], "redactions": 0}}"#
        )
    }

    #[test]
    fn text_from_a_run_is_never_markup() {
        let html = Replay::parse(&replay(1)).unwrap().render(&[("c", "<u>")]);
        let html = html.into_string();
        for tag in ["<script>", "<img", "<b>", "<i>", "<u>"] {
            assert!(!html.contains(tag), "{tag}");
        }
        assert!(html.contains("Not run"));
        assert!(html.contains("interrupted"));
        assert!(html.contains("<dd>10</dd>"));
    }

    #[test]
    fn other_versions_are_rejected() {
        assert!(Replay::parse(&replay(2)).is_err());
    }
}
