#![allow(dead_code)]

use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};
use serde::{de::Error as _, Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::ui::chrome::colors;

const LOCAL_RAW_RUN_PATH: &str = "data/evals/raw/ripgrep-2209-agent-turn-summary.json";
const FALLBACK_RAW_RUN_JSON: &str = r#"
{
  "task_id": "BurntSushi__ripgrep-2209",
  "selected_model": "qwen/qwen3.6-plus",
  "issue_prompt": "Solve the following benchmark issue.\nTitle: printer: fix duplicative replacement in multiline mode\nUse the repository tools to inspect the code, make the minimal fix, and finish by producing the patch output.",
  "user_message_id": "user-1",
  "events": [
    {
      "DebugCommand": "AddUserMessage { content: \"Solve the benchmark issue\" }"
    },
    {
      "LlmEvent": "ChatCompletion(Request { request_msg_id: assistant-1 })"
    },
    {
      "MessageUpdated": {
        "id": "assistant-1",
        "kind": "assistant",
        "status": "Generating",
        "tool_call_id": null,
        "content_len": 10,
        "content_preview": "Pending..."
      }
    },
    {
      "ToolRequested": {
        "request_id": "req-1",
        "parent_id": "assistant-1",
        "call_id": "call_1234567890abcdef",
        "tool": "read_file"
      }
    },
    {
      "ToolCompleted": {
        "request_id": "req-1",
        "parent_id": "assistant-1",
        "call_id": "call_1234567890abcdef",
        "tool": "read_file"
      }
    },
    {
      "MessageUpdated": {
        "id": "assistant-1",
        "kind": "assistant",
        "status": "Completed",
        "tool_call_id": null,
        "content_len": 89,
        "content_preview": "I found the multiline replacement path and can patch the extra range check next."
      }
    },
    {
      "ToolRequested": {
        "request_id": "req-2",
        "parent_id": "assistant-1",
        "call_id": "call_abcdef1234567890",
        "tool": "apply_patch"
      }
    },
    {
      "ToolCompleted": {
        "request_id": "req-2",
        "parent_id": "assistant-1",
        "call_id": "call_abcdef1234567890",
        "tool": "apply_patch"
      }
    },
    {
      "ToolRequested": {
        "request_id": "req-3",
        "parent_id": "assistant-1",
        "call_id": "call_4242424242424242",
        "tool": "cargo_test"
      }
    },
    {
      "ToolCompleted": {
        "request_id": "req-3",
        "parent_id": "assistant-1",
        "call_id": "call_4242424242424242",
        "tool": "cargo_test"
      }
    },
    {
      "TurnFinished": {
        "turn_number": 1
      }
    }
  ]
}
"#;

#[derive(Debug, Clone, Deserialize)]
pub struct EvalPlaybackSource {
    pub task_id: String,
    pub selected_model: String,
    pub issue_prompt: String,
    pub user_message_id: String,
    #[serde(default)]
    pub events: Vec<RawEvalEvent>,
}

impl EvalPlaybackSource {
    pub fn from_json_str(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    pub fn import(&self) -> EvalPlaybackRun {
        EvalPlaybackRun {
            meta: EvalPlaybackMeta {
                task_id: self.task_id.clone(),
                selected_model: self.selected_model.clone(),
                issue_title: issue_title(&self.issue_prompt),
                user_message_id: self.user_message_id.clone(),
            },
            events: self
                .events
                .iter()
                .enumerate()
                .map(|(index, event)| ImportedEvalEvent::from_raw(index, event))
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EvalPlaybackRun {
    pub meta: EvalPlaybackMeta,
    pub events: Vec<ImportedEvalEvent>,
}

impl EvalPlaybackRun {
    pub fn event_counts(&self) -> Vec<(ImportedEventKind, usize)> {
        let mut counts = Vec::<(ImportedEventKind, usize)>::new();
        for event in &self.events {
            if let Some((_, count)) = counts.iter_mut().find(|(kind, _)| *kind == event.kind) {
                *count += 1;
            } else {
                counts.push((event.kind, 1));
            }
        }
        counts
    }

    pub fn filtered<'a>(&'a self, filter: &EvalPlaybackFilter) -> Vec<&'a ImportedEvalEvent> {
        self.events
            .iter()
            .filter(|event| filter.matches(event))
            .collect()
    }

    pub fn active_window<'a>(
        &'a self,
        filter: &EvalPlaybackFilter,
        elapsed: Duration,
        rows: usize,
    ) -> EvalPlaybackWindow<'a> {
        let filtered = self.filtered(filter);
        let total = filtered.len();
        if total == 0 {
            return EvalPlaybackWindow {
                total: 0,
                active_index: 0,
                events: Vec::new(),
            };
        }

        let ticks = (elapsed.as_millis() / 850) as usize;
        let active_index = ticks % total;
        let mut start = active_index.saturating_add(1).saturating_sub(rows);
        let mut end = (start + rows).min(total);
        if active_index >= end {
            start = active_index;
            end = (active_index + 1).min(total);
        }
        if end - start < rows {
            start = end.saturating_sub(rows);
        }
        let events = filtered[start..end].to_vec();

        EvalPlaybackWindow {
            total,
            active_index,
            events,
        }
    }

    pub fn demo_run() -> Self {
        load_local_source()
            .or_else(|| EvalPlaybackSource::from_json_str(FALLBACK_RAW_RUN_JSON).ok())
            .map(|source| source.import())
            .unwrap_or_else(Self::fallback_run)
    }

    fn fallback_run() -> Self {
        EvalPlaybackSource::from_json_str(FALLBACK_RAW_RUN_JSON)
            .expect("embedded eval playback JSON is valid")
            .import()
    }

    pub fn render_demo(&self, buffer: &mut Buffer, area: Rect, elapsed: Duration) {
        if area.width < 42 || area.height < 14 {
            return;
        }

        let outer = Block::new()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(colors::BORDER))
            .title(" eval playback ")
            .title_style(
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            );
        let inner = outer.inner(area);
        outer.render(area, buffer);

        let window = self.active_window(&EvalPlaybackFilter::curated(), elapsed, 5);
        let counts = self.event_counts();
        let tool_count = count_for(&counts, ImportedEventKind::ToolRequested);
        let message_count = count_for(&counts, ImportedEventKind::MessageUpdated);

        let mut lines = vec![
            Line::from(vec![
                Span::styled(
                    "task  ",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    self.meta.task_id.as_str(),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "model ",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    self.meta.selected_model.as_str(),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "issue ",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    self.meta
                        .issue_title
                        .as_deref()
                        .unwrap_or("unknown issue title"),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("events ", Style::default().fg(colors::MUTED)),
                Span::styled(
                    format!("{}/{}", window.active_index.saturating_add(1), window.total),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw("   "),
                Span::styled("tools ", Style::default().fg(colors::MUTED)),
                Span::styled(tool_count.to_string(), Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                Span::styled("msgs ", Style::default().fg(colors::MUTED)),
                Span::styled(message_count.to_string(), Style::default().fg(colors::TEXT)),
            ]),
            Line::raw(""),
        ];

        if window.events.is_empty() {
            lines.push(Line::from(Span::styled(
                "No playback events available.",
                Style::default().fg(colors::MUTED),
            )));
        } else {
            for (offset, event) in window.events.iter().enumerate() {
                let active = offset + 1 == window.events.len();
                lines.push(Line::from(vec![
                    Span::styled(
                        if active { "> " } else { "  " },
                        Style::default().fg(if active {
                            colors::ACCENT
                        } else {
                            colors::MUTED
                        }),
                    ),
                    Span::styled(
                        kind_label(event.kind),
                        Style::default()
                            .fg(if active { colors::TEXT } else { colors::MUTED })
                            .add_modifier(if active {
                                Modifier::BOLD
                            } else {
                                Modifier::empty()
                            }),
                    ),
                    Span::raw("  "),
                    Span::styled(
                        event.summary.as_str(),
                        Style::default().fg(if active { colors::TEXT } else { colors::MUTED }),
                    ),
                ]));
            }
        }

        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: true })
            .render(inner, buffer);
    }
}

#[derive(Debug, Clone)]
pub struct EvalPlaybackMeta {
    pub task_id: String,
    pub selected_model: String,
    pub issue_title: Option<String>,
    pub user_message_id: String,
}

#[derive(Debug, Clone)]
pub struct ImportedEvalEvent {
    pub index: usize,
    pub kind: ImportedEventKind,
    pub summary: String,
    pub raw_kind: String,
    pub raw_payload: Value,
}

impl ImportedEvalEvent {
    fn from_raw(index: usize, event: &RawEvalEvent) -> Self {
        let kind = ImportedEventKind::from_raw(event);
        let summary = summarize_event(event, kind);
        Self {
            index,
            kind,
            summary,
            raw_kind: event.kind.clone(),
            raw_payload: event.payload.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EvalPlaybackWindow<'a> {
    pub total: usize,
    pub active_index: usize,
    pub events: Vec<&'a ImportedEvalEvent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImportedEventKind {
    DebugCommand,
    LlmRequest,
    LlmPromptConstructed,
    LlmResponse,
    MessageUpdated,
    ToolRequested,
    ToolCompleted,
    ToolFailed,
    TurnFinished,
    Unknown,
}

impl ImportedEventKind {
    fn from_raw(event: &RawEvalEvent) -> Self {
        match event.kind.as_str() {
            "DebugCommand" => Self::DebugCommand,
            "LlmEvent" => match event.payload.as_str() {
                Some(payload) if payload.contains("PromptConstructed") => {
                    Self::LlmPromptConstructed
                }
                Some(payload) if payload.contains("Request") => Self::LlmRequest,
                Some(payload) if payload.contains("Response") => Self::LlmResponse,
                _ => Self::Unknown,
            },
            "MessageUpdated" => Self::MessageUpdated,
            "ToolRequested" => Self::ToolRequested,
            "ToolCompleted" => Self::ToolCompleted,
            "ToolFailed" => Self::ToolFailed,
            "TurnFinished" => Self::TurnFinished,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EvalPlaybackFilter {
    pub include_debug_commands: bool,
    pub include_message_updates: bool,
    pub include_prompt_construction: bool,
    pub include_unknown: bool,
}

impl EvalPlaybackFilter {
    pub fn curated() -> Self {
        Self {
            include_debug_commands: false,
            include_message_updates: true,
            include_prompt_construction: false,
            include_unknown: false,
        }
    }

    fn matches(&self, event: &ImportedEvalEvent) -> bool {
        match event.kind {
            ImportedEventKind::DebugCommand => self.include_debug_commands,
            ImportedEventKind::MessageUpdated => {
                self.include_message_updates && is_curated_message_event(event)
            }
            ImportedEventKind::LlmPromptConstructed => self.include_prompt_construction,
            ImportedEventKind::Unknown => self.include_unknown,
            _ => true,
        }
    }
}

impl Default for EvalPlaybackFilter {
    fn default() -> Self {
        Self {
            include_debug_commands: true,
            include_message_updates: true,
            include_prompt_construction: true,
            include_unknown: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RawEvalEvent {
    pub kind: String,
    pub payload: Value,
}

impl<'de> Deserialize<'de> for RawEvalEvent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let envelope = Map::<String, Value>::deserialize(deserializer)?;
        let mut entries = envelope.into_iter();
        let Some((kind, payload)) = entries.next() else {
            return Err(D::Error::custom("eval event object must contain one entry"));
        };
        if entries.next().is_some() {
            return Err(D::Error::custom(
                "eval event object must not contain multiple event kinds",
            ));
        }
        Ok(Self { kind, payload })
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_local_source() -> Option<EvalPlaybackSource> {
    std::fs::read_to_string(LOCAL_RAW_RUN_PATH)
        .ok()
        .and_then(|json| EvalPlaybackSource::from_json_str(&json).ok())
}

#[cfg(target_arch = "wasm32")]
fn load_local_source() -> Option<EvalPlaybackSource> {
    None
}

fn summarize_event(event: &RawEvalEvent, kind: ImportedEventKind) -> String {
    match kind {
        ImportedEventKind::DebugCommand => event
            .payload
            .as_str()
            .map(leading_token)
            .unwrap_or_else(|| "Debug command".to_owned()),
        ImportedEventKind::LlmRequest => "LLM request started".to_owned(),
        ImportedEventKind::LlmPromptConstructed => "LLM prompt constructed".to_owned(),
        ImportedEventKind::LlmResponse => "LLM response received".to_owned(),
        ImportedEventKind::MessageUpdated => summarize_message_updated(&event.payload),
        ImportedEventKind::ToolRequested => summarize_tool_event(&event.payload, "requested"),
        ImportedEventKind::ToolCompleted => summarize_tool_event(&event.payload, "completed"),
        ImportedEventKind::ToolFailed => summarize_tool_event(&event.payload, "failed"),
        ImportedEventKind::TurnFinished => "Turn finished".to_owned(),
        ImportedEventKind::Unknown => event.kind.clone(),
    }
}

fn summarize_message_updated(payload: &Value) -> String {
    let kind = payload
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("message");
    let status = payload
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let preview = payload
        .get("content_preview")
        .and_then(Value::as_str)
        .map(trim_preview)
        .unwrap_or_else(|| "content unavailable".to_owned());
    format!("{kind} {status}: {preview}")
}

fn is_curated_message_event(event: &ImportedEvalEvent) -> bool {
    event
        .raw_payload
        .get("kind")
        .and_then(Value::as_str)
        .is_some_and(|kind| kind == "assistant")
}

fn summarize_tool_event(payload: &Value, verb: &str) -> String {
    let tool = payload
        .get("tool")
        .and_then(Value::as_str)
        .unwrap_or("tool");
    let call_id = payload
        .get("call_id")
        .and_then(Value::as_str)
        .map(short_id)
        .unwrap_or_else(|| "unknown".to_owned());
    format!("{tool} {verb} ({call_id})")
}

fn issue_title(prompt: &str) -> Option<String> {
    prompt
        .lines()
        .find_map(|line| line.strip_prefix("Title: "))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
}

fn count_for(counts: &[(ImportedEventKind, usize)], kind: ImportedEventKind) -> usize {
    counts
        .iter()
        .find_map(|(candidate, count)| (*candidate == kind).then_some(*count))
        .unwrap_or(0)
}

fn kind_label(kind: ImportedEventKind) -> &'static str {
    match kind {
        ImportedEventKind::DebugCommand => "debug",
        ImportedEventKind::LlmRequest => "llm",
        ImportedEventKind::LlmPromptConstructed => "prompt",
        ImportedEventKind::LlmResponse => "response",
        ImportedEventKind::MessageUpdated => "message",
        ImportedEventKind::ToolRequested => "tool req",
        ImportedEventKind::ToolCompleted => "tool ok",
        ImportedEventKind::ToolFailed => "tool err",
        ImportedEventKind::TurnFinished => "turn",
        ImportedEventKind::Unknown => "unknown",
    }
}

fn leading_token(value: &str) -> String {
    let head = value.split_once(' ').map_or(value, |(head, _)| head);
    head.trim_matches(|c: char| matches!(c, '{' | '('))
        .to_owned()
}

fn trim_preview(value: &str) -> String {
    let single_line = value.replace('\n', " ");
    let trimmed = single_line.trim();
    let char_count = trimmed.chars().count();
    if char_count <= 72 {
        trimmed.to_owned()
    } else {
        let prefix: String = trimmed.chars().take(69).collect();
        format!("{prefix}...")
    }
}

fn short_id(value: &str) -> String {
    const KEEP: usize = 10;
    let prefix: String = value.chars().take(KEEP).collect();
    if value.chars().count() <= KEEP {
        prefix
    } else {
        prefix
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{EvalPlaybackFilter, EvalPlaybackSource, ImportedEventKind, RawEvalEvent};

    #[test]
    fn parses_single_key_event_envelopes() {
        let event: RawEvalEvent =
            serde_json::from_str(r#"{"ToolCompleted":{"tool":"read_file","call_id":"call_123"}}"#)
                .expect("valid event");
        assert_eq!(event.kind, "ToolCompleted");
        assert_eq!(event.payload["tool"], "read_file");
    }

    #[test]
    fn imports_raw_json_into_filterable_timeline() {
        let source = EvalPlaybackSource::from_json_str(SAMPLE_RUN).expect("valid run");
        let run = source.import();

        assert_eq!(run.meta.task_id, "BurntSushi__ripgrep-2209");
        assert_eq!(
            run.meta.issue_title.as_deref(),
            Some("printer: fix duplicative replacement in multiline mode")
        );
        assert_eq!(run.events.len(), 5);
        assert_eq!(run.events[0].kind, ImportedEventKind::DebugCommand);
        assert_eq!(run.events[1].kind, ImportedEventKind::LlmRequest);
        assert_eq!(run.events[2].kind, ImportedEventKind::MessageUpdated);
        assert_eq!(run.events[3].kind, ImportedEventKind::ToolRequested);
        assert_eq!(run.events[4].kind, ImportedEventKind::ToolCompleted);
    }

    #[test]
    fn curated_filter_keeps_meaningful_runtime_events() {
        let source = EvalPlaybackSource::from_json_str(SAMPLE_RUN).expect("valid run");
        let run = source.import();

        let filtered = run.filtered(&EvalPlaybackFilter::curated());

        assert_eq!(filtered.len(), 4);
        assert_eq!(filtered[0].kind, ImportedEventKind::LlmRequest);
        assert_eq!(filtered[1].kind, ImportedEventKind::MessageUpdated);
        assert_eq!(filtered[2].kind, ImportedEventKind::ToolRequested);
        assert_eq!(filtered[3].kind, ImportedEventKind::ToolCompleted);
    }

    #[test]
    fn playback_window_advances_over_time() {
        let source = EvalPlaybackSource::from_json_str(SAMPLE_RUN).expect("valid run");
        let run = source.import();

        let early = run.active_window(&EvalPlaybackFilter::curated(), Duration::ZERO, 3);
        let later = run.active_window(
            &EvalPlaybackFilter::curated(),
            Duration::from_millis(2500),
            3,
        );

        assert_ne!(early.active_index, later.active_index);
    }

    const SAMPLE_RUN: &str = r#"
{
  "task_id": "BurntSushi__ripgrep-2209",
  "selected_model": "qwen/qwen3.6-plus",
  "issue_prompt": "Solve the following benchmark issue.\nTitle: printer: fix duplicative replacement in multiline mode\nUse the repository tools.",
  "user_message_id": "user-1",
  "events": [
    {
      "DebugCommand": "AddUserMessage { content: \"Solve\" }"
    },
    {
      "LlmEvent": "ChatCompletion(Request { request_msg_id: assistant-1 })"
    },
    {
      "MessageUpdated": {
        "id": "assistant-1",
        "kind": "assistant",
        "status": "Generating",
        "tool_call_id": null,
        "content_len": 10,
        "content_preview": "Pending..."
      }
    },
    {
      "ToolRequested": {
        "request_id": "req-1",
        "parent_id": "assistant-1",
        "call_id": "call_1234567890abcdef",
        "tool": "read_file"
      }
    },
    {
      "ToolCompleted": {
        "request_id": "req-1",
        "parent_id": "assistant-1",
        "call_id": "call_1234567890abcdef",
        "tool": "read_file"
      }
    }
  ]
}
"#;
}
