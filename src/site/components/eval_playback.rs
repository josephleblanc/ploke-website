#![allow(dead_code)]

use serde::{de::Error as _, Deserialize, Deserializer};
use serde_json::{Map, Value};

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
            ImportedEventKind::MessageUpdated => self.include_message_updates,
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

fn leading_token(value: &str) -> String {
    let head = value.split_once(' ').map_or(value, |(head, _)| head);
    head.trim_matches(|c: char| matches!(c, '{' | '('))
        .to_owned()
}

fn trim_preview(value: &str) -> String {
    let single_line = value.replace('\n', " ");
    let trimmed = single_line.trim();
    if trimmed.len() <= 72 {
        trimmed.to_owned()
    } else {
        format!("{}...", &trimmed[..69])
    }
}

fn short_id(value: &str) -> String {
    const KEEP: usize = 10;
    if value.len() <= KEEP {
        value.to_owned()
    } else {
        value[..KEEP].to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{EvalPlaybackFilter, EvalPlaybackSource, ImportedEventKind, RawEvalEvent};

    #[test]
    fn parses_single_key_event_envelopes() {
        let event: RawEvalEvent =
            serde_json::from_str(r#"{"ToolCompleted":{"tool":"read_file","call_id":"call_123"}} "#)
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
