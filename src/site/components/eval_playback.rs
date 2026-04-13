#![allow(dead_code)]

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};
use serde::{de::Error as _, Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::ui::chrome::colors;

const LOCAL_RAW_RUN_PATH: &str = "data/evals/raw/ripgrep-2209-agent-turn-summary.json";
const FALLBACK_RAW_RUN_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/data/evals/raw/ripgrep-2209-agent-turn-summary.json"
));
const PLAYBACK_WINDOW_ROWS: usize = 20;
const DEBUG_COLOR: Color = Color::Rgb(126, 156, 196);
const MESSAGE_COLOR: Color = colors::TEXT;
const TOOL_COLOR: Color = Color::Rgb(106, 227, 153);
const TOOL_DONE_COLOR: Color = Color::Rgb(91, 214, 129);
const TOOL_FAIL_COLOR: Color = Color::Rgb(255, 111, 97);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoAnchor {
    Prompt,
    Graph,
    Verify,
}

#[derive(Debug, Clone)]
pub struct DemoRenderInfo {
    pub total: usize,
    pub revealed: usize,
    pub anchors: Vec<(DemoAnchor, u16, u16)>,
}

impl DemoRenderInfo {
    pub fn is_active(&self, anchor: DemoAnchor) -> bool {
        self.anchors
            .iter()
            .any(|(candidate, _, _)| *candidate == anchor)
    }

    pub fn anchor_point(&self, anchor: DemoAnchor) -> Option<(u16, u16)> {
        self.anchors
            .iter()
            .find_map(|(candidate, x, y)| (*candidate == anchor).then_some((*x, *y)))
    }
}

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
    pub fn display_len(&self) -> usize {
        self.display_items().len()
    }

    pub fn demo_len(&self) -> usize {
        self.demo_rows().len()
    }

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
        active_index: usize,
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

        let active_index = active_index.min(total.saturating_sub(1));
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

    pub fn render_demo(
        &self,
        buffer: &mut Buffer,
        area: Rect,
        active_index: usize,
    ) -> DemoRenderInfo {
        if area.width < 42 || area.height < 14 {
            return DemoRenderInfo {
                total: 0,
                revealed: 0,
                anchors: Vec::new(),
            };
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

        let rows = self.demo_rows();
        let total = rows.len();
        let revealed = if total == 0 {
            0
        } else {
            active_index.saturating_add(1).min(total)
        };
        let counts = self.event_counts();
        let tool_count = count_for(&counts, ImportedEventKind::ToolRequested);
        let message_count = count_for(&counts, ImportedEventKind::MessageUpdated);
        let debug_count = count_for(&counts, ImportedEventKind::DebugCommand);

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
                    format!("{}/{}", revealed, total),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw("   "),
                Span::styled("tools ", Style::default().fg(colors::MUTED)),
                Span::styled(tool_count.to_string(), Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                Span::styled("msgs ", Style::default().fg(colors::MUTED)),
                Span::styled(message_count.to_string(), Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                Span::styled("debug ", Style::default().fg(colors::MUTED)),
                Span::styled(debug_count.to_string(), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("controls ", Style::default().fg(colors::MUTED)),
                Span::styled(
                    "left/right or p/n steps the record",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
        ];

        let mut anchors = Vec::new();
        if rows.is_empty() {
            lines.push(Line::from(Span::styled(
                "No playback events available.",
                Style::default().fg(colors::MUTED),
            )));
        } else {
            let mut render_y = inner.y.saturating_add(lines.len() as u16);
            for (index, row) in rows.iter().take(revealed).enumerate() {
                let active = index + 1 == revealed;
                let marker = if active { "> " } else { "  " };
                lines.push(Line::from(vec![
                    Span::styled(
                        marker,
                        Style::default().fg(if active {
                            colors::ACCENT
                        } else {
                            colors::MUTED
                        }),
                    ),
                    Span::styled(
                        row.label,
                        Style::default()
                            .fg(if active { colors::TEXT } else { row.color })
                            .add_modifier(if active {
                                Modifier::BOLD
                            } else {
                                Modifier::empty()
                            }),
                    ),
                    Span::raw("  "),
                    Span::styled(
                        row.text.as_str(),
                        Style::default().fg(if active { colors::TEXT } else { row.color }),
                    ),
                ]));
                if let Some(anchor) = row.anchor {
                    let prefix_len = marker.len() + row.label.len() + 2;
                    let anchor_col = (prefix_len
                        + row.text.len().min(inner.width.saturating_sub(4) as usize))
                        as u16;
                    let anchor_x = inner
                        .x
                        .saturating_add(anchor_col.min(inner.width.saturating_sub(2)));
                    anchors.push((anchor, anchor_x, render_y));
                }
                render_y = render_y.saturating_add(wrapped_line_height(
                    inner.width,
                    marker.len() + row.label.len() + 2 + row.text.len(),
                ));
                if let Some(detail) = row.detail.as_deref() {
                    lines.push(Line::from(vec![
                        Span::raw("     "),
                        Span::styled(detail, Style::default().fg(colors::MUTED)),
                    ]));
                    render_y =
                        render_y.saturating_add(wrapped_line_height(inner.width, 5 + detail.len()));
                }
            }
        }

        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: true })
            .render(inner, buffer);
        DemoRenderInfo {
            total,
            revealed,
            anchors,
        }
    }

    fn display_items(&self) -> Vec<Item> {
        let mut items = Vec::with_capacity(self.events.len());
        for event in &self.events {
            match event.kind {
                ImportedEventKind::MessageUpdated => {
                    if let Some(message) = item_from_message_snapshot(&event.raw_payload) {
                        items.push(Item::Message(message));
                    }
                }
                ImportedEventKind::ToolRequested => {
                    items.push(Item::Tool(tool_requested_item(&event.raw_payload)));
                }
                ImportedEventKind::ToolCompleted => {
                    items.push(Item::Tool(tool_finished_item(
                        &event.raw_payload,
                        ToolState::Completed,
                    )));
                }
                ImportedEventKind::ToolFailed => {
                    items.push(Item::Tool(tool_finished_item(
                        &event.raw_payload,
                        ToolState::Failed,
                    )));
                }
                ImportedEventKind::LlmRequest => items.push(Item::Note(NoteItem {
                    label: "llm",
                    text: "request started".to_owned(),
                    color: colors::ACCENT,
                })),
                ImportedEventKind::LlmPromptConstructed => items.push(Item::Note(NoteItem {
                    label: "prompt",
                    text: "prompt constructed".to_owned(),
                    color: colors::ACCENT,
                })),
                ImportedEventKind::TurnFinished => items.push(Item::Note(NoteItem {
                    label: "turn",
                    text: "turn finished".to_owned(),
                    color: colors::SUCCESS,
                })),
                ImportedEventKind::DebugCommand => {
                    if let Some(item) = item_from_debug_command(&event.raw_payload) {
                        items.push(item);
                    } else {
                        items.push(Item::Debug(trim_preview(&event.summary)));
                    }
                }
                ImportedEventKind::LlmResponse | ImportedEventKind::Unknown => {
                    items.push(Item::Debug(trim_preview(&event.summary)));
                }
            }
        }
        compact_items(items)
    }

    fn demo_rows(&self) -> Vec<DemoRow> {
        let items = self.display_items();
        let mut rows = vec![DemoRow {
            label: "user",
            text: format!(
                "eval {}  {}",
                self.meta.task_id,
                self.meta
                    .issue_title
                    .as_deref()
                    .unwrap_or("unknown issue title")
            ),
            detail: Some("benchmark task loaded from a recorded eval run".to_owned()),
            color: MESSAGE_COLOR,
            anchor: None,
        }];

        if let Some(detail) = self.prompt_seed_detail() {
            rows.push(DemoRow {
                label: "prompt",
                text: "initial context assembled".to_owned(),
                detail: Some(detail),
                color: colors::ACCENT,
                anchor: Some(DemoAnchor::Prompt),
            });
        }

        if let Some(text) = first_assistant_line(&items, "Let me understand the issue") {
            rows.push(DemoRow {
                label: "assistant",
                text,
                detail: None,
                color: MESSAGE_COLOR,
                anchor: None,
            });
        }

        if let Some(row) = first_tool_row(&items, |text| text.starts_with("read_file requested")) {
            rows.push(row);
        }
        if let Some(row) = first_tool_row(&items, |text| text.starts_with("read_file completed")) {
            rows.push(row);
        }
        if let Some(text) = first_assistant_line(&items, "The file was truncated") {
            rows.push(DemoRow {
                label: "assistant",
                text,
                detail: None,
                color: MESSAGE_COLOR,
                anchor: None,
            });
        }
        if let Some(row) = first_tool_row(&items, |text| {
            text.starts_with("request_code_context requested")
        }) {
            rows.push(DemoRow {
                anchor: Some(DemoAnchor::Graph),
                ..row
            });
        }
        if let Some(row) = first_tool_row(&items, |text| {
            text.starts_with("request_code_context completed")
        }) {
            rows.push(row);
        }
        if let Some(row) =
            first_tool_row(&items, |text| text.starts_with("apply_code_edit requested"))
        {
            rows.push(row);
        }
        if let Some(row) = first_tool_row(&items, |text| {
            text.starts_with("non_semantic_patch completed")
        }) {
            rows.push(row);
        }
        if let Some(text) = first_assistant_line(&items, "Looking at the `replace_all` method") {
            rows.push(DemoRow {
                label: "assistant",
                text,
                detail: None,
                color: MESSAGE_COLOR,
                anchor: None,
            });
        }
        if let Some(row) = first_tool_row(&items, |text| text.starts_with("cargo requested")) {
            rows.push(DemoRow {
                anchor: Some(DemoAnchor::Verify),
                ..row
            });
        }
        if let Some(row) = first_tool_row(&items, |text| text.starts_with("cargo completed")) {
            rows.push(row);
        }

        rows
    }

    fn prompt_seed_detail(&self) -> Option<String> {
        self.events.iter().find_map(|event| {
            (event.kind == ImportedEventKind::LlmPromptConstructed)
                .then(|| prompt_seed_detail(&event.raw_payload))
                .flatten()
        })
    }
}

fn wrapped_line_height(width: u16, len: usize) -> u16 {
    let width = usize::from(width.max(1));
    len.max(1).div_ceil(width) as u16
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

#[derive(Debug, Clone)]
enum Item {
    Message(MessageItem),
    Tool(ToolItem),
    Note(NoteItem),
    Debug(String),
}

impl Item {
    fn label(&self) -> &'static str {
        match self {
            Self::Message(item) => item.role.label(),
            Self::Tool(item) => item.state.label(),
            Self::Note(item) => item.label,
            Self::Debug(_) => "debug",
        }
    }

    fn text(&self) -> &str {
        match self {
            Self::Message(item) => &item.text,
            Self::Tool(item) => &item.text,
            Self::Note(item) => &item.text,
            Self::Debug(text) => text,
        }
    }

    fn detail(&self) -> Option<&str> {
        match self {
            Self::Tool(item) => item.detail.as_deref(),
            _ => None,
        }
    }

    fn color(&self, active: bool) -> Color {
        if active {
            return colors::TEXT;
        }
        match self {
            Self::Message(item) => item.role.color(),
            Self::Tool(item) => item.state.color(),
            Self::Note(item) => item.color,
            Self::Debug(_) => DEBUG_COLOR,
        }
    }
}

#[derive(Debug, Clone)]
struct MessageItem {
    role: Role,
    text: String,
}

#[derive(Debug, Clone, Copy)]
enum Role {
    User,
    Assistant,
    Tool,
    System,
    Other,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
            Self::System => "system",
            Self::Other => "message",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Tool => TOOL_COLOR,
            _ => MESSAGE_COLOR,
        }
    }
}

#[derive(Debug, Clone)]
struct ToolItem {
    text: String,
    state: ToolState,
    detail: Option<String>,
}

#[derive(Debug, Clone)]
struct DemoRow {
    label: &'static str,
    text: String,
    detail: Option<String>,
    color: Color,
    anchor: Option<DemoAnchor>,
}

#[derive(Debug, Clone, Copy)]
enum ToolState {
    Requested,
    Completed,
    Failed,
}

impl ToolState {
    fn label(self) -> &'static str {
        match self {
            Self::Requested => "tool req",
            Self::Completed => "tool ok",
            Self::Failed => "tool err",
        }
    }

    fn verb(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Requested => TOOL_COLOR,
            Self::Completed => TOOL_DONE_COLOR,
            Self::Failed => TOOL_FAIL_COLOR,
        }
    }
}

#[derive(Debug, Clone)]
struct NoteItem {
    label: &'static str,
    text: String,
    color: Color,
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
    pub assistant_messages_only: bool,
    pub include_prompt_construction: bool,
    pub include_unknown: bool,
}

impl EvalPlaybackFilter {
    pub fn curated() -> Self {
        Self {
            include_debug_commands: false,
            include_message_updates: true,
            assistant_messages_only: true,
            include_prompt_construction: false,
            include_unknown: false,
        }
    }

    fn matches(&self, event: &ImportedEvalEvent) -> bool {
        match event.kind {
            ImportedEventKind::DebugCommand => self.include_debug_commands,
            ImportedEventKind::MessageUpdated => {
                self.include_message_updates
                    && (!self.assistant_messages_only || is_curated_message_event(event))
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
            assistant_messages_only: false,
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

fn item_from_message_snapshot(payload: &Value) -> Option<MessageItem> {
    let kind = field_str(payload, "kind")?;
    if matches!(kind, "user" | "tool" | "sysInfo") {
        return None;
    }
    let role = role_from_str(kind);
    let status = field_str(payload, "status").unwrap_or("Unknown");
    let preview = field_str(payload, "content_preview").unwrap_or("content unavailable");
    Some(MessageItem {
        role,
        text: format!("{status}: {}", summarize_message_content(role, preview)),
    })
}

fn item_from_debug_command(payload: &Value) -> Option<Item> {
    let text = payload.as_str()?;
    if text.starts_with("AddUserMessage {") {
        let content = quoted_field(text, "content: ")?;
        return Some(Item::Message(MessageItem {
            role: Role::User,
            text: trim_preview(&content),
        }));
    }
    if text.starts_with("UpdateMessage {") {
        let content = quoted_field(text, "content: Some(")?;
        let status = bare_field(text, "status: Some(").unwrap_or("Completed");
        return Some(Item::Message(MessageItem {
            role: Role::Assistant,
            text: format!("{status}: {}", trim_preview(&content)),
        }));
    }
    if text.starts_with("AddMessageImmediate {") {
        let content = quoted_field(text, "msg: ")?;
        let kind = bare_field(text, "kind: ").unwrap_or("Assistant");
        return Some(Item::Message(MessageItem {
            role: role_from_str(kind),
            text: trim_preview(&content),
        }));
    }
    if text.starts_with("AddMessageTool {") {
        let content = quoted_field(text, "msg: ")?;
        return Some(Item::Message(MessageItem {
            role: Role::Tool,
            text: summarize_message_content(Role::Tool, &content),
        }));
    }
    if text.starts_with("UpdateContextTokens {") {
        return None;
    }
    Some(Item::Debug(leading_token(text)))
}

fn role_from_str(value: &str) -> Role {
    match value {
        "user" | "User" => Role::User,
        "assistant" | "Assistant" => Role::Assistant,
        "tool" | "Tool" => Role::Tool,
        "system" | "System" => Role::System,
        _ => Role::Other,
    }
}

fn summarize_message_content(role: Role, content: &str) -> String {
    match role {
        Role::Tool => summarize_tool_content(content),
        _ => trim_preview(content),
    }
}

fn summarize_tool_content(content: &str) -> String {
    let Ok(value) = serde_json::from_str::<Value>(content) else {
        return trim_preview(content);
    };
    if let Some(tool) = value.get("tool").and_then(Value::as_str) {
        if let Some(message) = value.get("message").and_then(Value::as_str) {
            return format!("{tool}: {}", trim_preview(message));
        }
    }
    if let Some(summary) = value.get("summary").and_then(Value::as_str) {
        return trim_preview(summary);
    }
    if let Some(search_term) = value.get("search_term").and_then(Value::as_str) {
        let returned = value
            .get("context")
            .and_then(Value::as_array)
            .map(|items| items.len())
            .unwrap_or(0);
        return format!(
            "context: {} snippets for {}",
            returned,
            trim_preview(search_term)
        );
    }
    if let Some(command) = value.get("command").and_then(Value::as_str) {
        let ok = value.get("ok").and_then(Value::as_bool).unwrap_or(true);
        return if ok {
            format!("cargo {command}: ok")
        } else {
            format!("cargo {command}: failed")
        };
    }
    if let Some(staged) = value.get("staged").and_then(Value::as_u64) {
        let files = value
            .get("files")
            .and_then(Value::as_array)
            .map(|items| items.len())
            .unwrap_or(1);
        return format!("edit staged: {staged} across {files} file(s)");
    }
    if let Some(applied) = value.get("applied").and_then(Value::as_u64) {
        let files = value
            .get("results")
            .and_then(Value::as_array)
            .map(|items| items.len())
            .unwrap_or(1);
        return format!("edit applied: {applied} across {files} file(s)");
    }
    if let Some(path) = value.get("file_path").and_then(Value::as_str) {
        let file = path.rsplit('/').next().unwrap_or(path);
        let truncated = value
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let ok = value.get("ok").and_then(Value::as_bool).unwrap_or(true);
        if ok {
            if truncated {
                return format!("result: {file} (truncated)");
            }
            return format!("result: {file}");
        }
    }
    if let Some(error) = value.get("error").and_then(Value::as_str) {
        return format!("error: {}", trim_preview(error));
    }
    trim_preview(content)
}

fn field_str<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload.get(key).and_then(Value::as_str)
}

fn bare_field<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let start = text.find(prefix)? + prefix.len();
    let rest = &text[start..];
    let end = rest
        .find(')')
        .or_else(|| rest.find(','))
        .unwrap_or(rest.len());
    Some(rest[..end].trim())
}

fn quoted_field(text: &str, prefix: &str) -> Option<String> {
    let start = text.find(prefix)? + prefix.len();
    let rest = &text[start..];
    let mut chars = rest.char_indices();
    let (_, first) = chars.next()?;
    if first != '"' {
        return None;
    }
    let mut escaped = false;
    let mut end_idx = None;
    for (idx, ch) in chars {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => {
                end_idx = Some(idx);
                break;
            }
            _ => {}
        }
    }
    let end = end_idx?;
    let encoded = &rest[1..end];
    serde_json::from_str::<String>(&format!("\"{encoded}\"")).ok()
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

fn event_color(kind: ImportedEventKind, active: bool) -> Color {
    if active {
        return colors::TEXT;
    }
    match kind {
        ImportedEventKind::DebugCommand => DEBUG_COLOR,
        ImportedEventKind::MessageUpdated => MESSAGE_COLOR,
        ImportedEventKind::ToolRequested => TOOL_COLOR,
        ImportedEventKind::ToolCompleted => TOOL_DONE_COLOR,
        ImportedEventKind::ToolFailed => TOOL_FAIL_COLOR,
        ImportedEventKind::LlmRequest
        | ImportedEventKind::LlmPromptConstructed
        | ImportedEventKind::LlmResponse => colors::ACCENT,
        ImportedEventKind::TurnFinished => colors::SUCCESS,
        ImportedEventKind::Unknown => colors::MUTED,
    }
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

fn compact_items(items: Vec<Item>) -> Vec<Item> {
    let mut compact = Vec::with_capacity(items.len());
    for item in items {
        let is_duplicate = compact
            .last()
            .is_some_and(|previous| same_visible_item(previous, &item))
            || is_recent_message_repeat(&compact, &item);
        if !is_duplicate {
            compact.push(item);
        }
    }
    compact
}

fn same_visible_item(left: &Item, right: &Item) -> bool {
    left.label() == right.label() && left.text() == right.text() && left.detail() == right.detail()
}

fn is_recent_message_repeat(existing: &[Item], candidate: &Item) -> bool {
    let Item::Message(message) = candidate else {
        return false;
    };
    existing.iter().rev().take(4).any(|prior| match prior {
        Item::Message(previous) => {
            previous.role.label() == message.role.label()
                && message_body(&previous.text) == message_body(&message.text)
        }
        _ => false,
    })
}

fn message_body(value: &str) -> &str {
    value
        .split_once(": ")
        .map(|(_, body)| body)
        .unwrap_or(value)
}

fn first_assistant_line(items: &[Item], needle: &str) -> Option<String> {
    items.iter().find_map(|item| match item {
        Item::Message(message)
            if matches!(message.role, Role::Assistant) && message.text.contains(needle) =>
        {
            Some(message_body(&message.text).to_owned())
        }
        _ => None,
    })
}

fn first_tool_row(items: &[Item], predicate: impl Fn(&str) -> bool) -> Option<DemoRow> {
    items.iter().find_map(|item| match item {
        Item::Tool(tool) if predicate(&tool.text) => Some(DemoRow {
            label: tool.state.label(),
            text: tool.text.clone(),
            detail: tool.detail.clone(),
            color: tool.state.color(),
            anchor: None,
        }),
        _ => None,
    })
}

fn prompt_seed_detail(payload: &Value) -> Option<String> {
    let text = payload.as_str()?;
    let stats = context_stats_segment(text);
    let files = stats.and_then(|stats| bare_field(stats, "files: "));
    let parts = stats.and_then(|stats| bare_field(stats, "parts: "));
    let tokens = stats
        .and_then(|stats| bare_field(stats, "total_tokens: "))
        .or_else(|| bare_field(text, "estimated_total_tokens: "));
    let truncated = stats.and_then(|stats| bare_field(stats, "truncated_parts: "));
    let top_files = top_prompt_seed_files(text);

    let mut summary = match (parts, files, tokens) {
        (Some(parts), Some(files), Some(tokens)) => {
            format!("dense+sparse seed: {parts} code parts from {files} files, ~{tokens} tok")
        }
        (Some(parts), Some(files), None) => {
            format!("dense+sparse seed: {parts} code parts from {files} files")
        }
        _ => "dense+sparse seed assembled initial code context".to_owned(),
    };

    if let Some(truncated) = truncated {
        if truncated != "0" {
            summary.push_str(&format!(" ({truncated} truncated)"));
        }
    }

    if !top_files.is_empty() {
        summary.push_str(" | top hits: ");
        summary.push_str(&top_files.join(", "));
    }

    Some(summary)
}

fn top_prompt_seed_files(text: &str) -> Vec<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("file_path: \"") {
        let after = &rest[start + "file_path: \"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        let path = &after[..end];
        let label = path.rsplit('/').next().unwrap_or(path).to_owned();
        if let Some((_, count)) = counts.iter_mut().find(|(candidate, _)| *candidate == label) {
            *count += 1;
        } else {
            counts.push((label, 1));
        }
        rest = &after[end + 1..];
    }

    counts.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    counts
        .into_iter()
        .take(2)
        .map(|(label, count)| format!("{label} x{count}"))
        .collect()
}

fn context_stats_segment(text: &str) -> Option<&str> {
    let start = text.find("rag_stats: Some(ContextStats {")?;
    let rest = &text[start..];
    let end = rest.find("})").unwrap_or(rest.len());
    Some(&rest[..end])
}

fn tool_requested_item(payload: &Value) -> ToolItem {
    let tool = field_str(payload, "tool").unwrap_or("tool");
    let call_id = field_str(payload, "call_id")
        .map(short_id)
        .unwrap_or_else(|| "unknown".to_owned());
    ToolItem {
        text: format!("{tool} requested ({call_id})"),
        state: ToolState::Requested,
        detail: summarize_tool_request_detail(tool, payload),
    }
}

fn tool_finished_item(payload: &Value, state: ToolState) -> ToolItem {
    let tool = field_str(payload, "tool").unwrap_or("tool");
    let call_id = field_str(payload, "call_id")
        .map(short_id)
        .unwrap_or_else(|| "unknown".to_owned());
    let detail = payload
        .get("ui_payload")
        .and_then(summarize_tool_ui_payload)
        .or_else(|| {
            payload
                .get(if matches!(state, ToolState::Failed) {
                    "error"
                } else {
                    "content"
                })
                .and_then(Value::as_str)
                .map(summarize_tool_content)
        });
    ToolItem {
        text: format!("{tool} {} ({call_id})", state.verb()),
        state,
        detail,
    }
}

fn summarize_tool_request_detail(tool: &str, payload: &Value) -> Option<String> {
    let args = payload.get("arguments")?.as_str()?;
    let value = serde_json::from_str::<Value>(args).ok()?;
    match tool {
        "request_code_context" => {
            let search = value.get("search_term").and_then(Value::as_str)?;
            let budget = value.get("token_budget").and_then(Value::as_u64);
            Some(match budget {
                Some(tokens) => format!("query: {} | budget: {} tok", trim_preview(search), tokens),
                None => format!("query: {}", trim_preview(search)),
            })
        }
        "code_item_lookup" => {
            let item = value
                .get("item_name")
                .and_then(Value::as_str)
                .unwrap_or("item");
            let module = value.get("module_path").and_then(Value::as_str);
            let file = value
                .get("file_path")
                .and_then(Value::as_str)
                .map(short_path);
            Some(match (module, file) {
                (Some(module), Some(file)) => format!("{module}::{item} in {file}"),
                (Some(module), None) => format!("{module}::{item}"),
                (None, Some(file)) => format!("{item} in {file}"),
                (None, None) => item.to_owned(),
            })
        }
        "apply_code_edit" => {
            let edits = value.get("edits")?.as_array()?;
            let first = edits.first()?;
            let canon = first.get("canon").and_then(Value::as_str);
            let file = first.get("file").and_then(Value::as_str).map(short_path);
            Some(match (canon, file) {
                (Some(canon), Some(file)) => format!("target: {canon} in {file}"),
                (Some(canon), None) => format!("target: {canon}"),
                (None, Some(file)) => format!("target: {file}"),
                (None, None) => "target: code item".to_owned(),
            })
        }
        "non_semantic_patch" => {
            let patches = value.get("patches")?.as_array()?;
            let first = patches.first()?;
            let file = first.get("file").and_then(Value::as_str).map(short_path)?;
            Some(format!("patch: {file}"))
        }
        "read_file" => {
            let file = value
                .get("file_path")
                .or_else(|| value.get("path"))
                .and_then(Value::as_str)
                .map(short_path)?;
            let start = value.get("start_line").and_then(Value::as_u64);
            let end = value.get("end_line").and_then(Value::as_u64);
            Some(match (start, end) {
                (Some(start), Some(end)) => format!("{file} lines {start}-{end}"),
                _ => file,
            })
        }
        "cargo" => {
            let command = value
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or("check");
            let package = value.get("package").and_then(Value::as_str);
            Some(match package {
                Some(package) => format!("cargo {command} -p {package}"),
                None => format!("cargo {command}"),
            })
        }
        _ => None,
    }
}

fn summarize_tool_ui_payload(payload: &Value) -> Option<String> {
    if let Some(tool) = payload.get("tool").and_then(Value::as_str) {
        match tool {
            "read_file" => {
                let summary = payload
                    .get("summary")
                    .and_then(Value::as_str)
                    .and_then(|value| value.strip_prefix("Read "))
                    .map(short_path);
                let lines = field_value(payload, "lines").filter(|value| value != "full");
                let truncated = field_value(payload, "truncated")
                    .as_deref()
                    .is_some_and(|value| value == "true");
                return summary.map(|file| match (lines, truncated) {
                    (Some(lines), true) => format!("read {file} lines {lines} (truncated)"),
                    (Some(lines), false) => format!("read {file} lines {lines}"),
                    (None, true) => format!("read {file} (truncated)"),
                    (None, false) => format!("read {file}"),
                });
            }
            "request_code_context" => {
                let search = field_value(payload, "search_term")?;
                let returned =
                    field_value(payload, "returned").or_else(|| field_value(payload, "top_k"));
                return Some(match returned {
                    Some(count) => {
                        format!("resolved {count} snippets for {}", trim_preview(&search))
                    }
                    None => format!("resolved context for {}", trim_preview(&search)),
                });
            }
            "code_item_lookup" => {
                return payload
                    .get("error")
                    .and_then(|value| value.get("user"))
                    .and_then(Value::as_str)
                    .map(trim_preview);
            }
            "cargo" => {
                let command = field_value(payload, "command").unwrap_or_else(|| "check".to_owned());
                let errors = field_value(payload, "errors").unwrap_or_else(|| "0".to_owned());
                let warnings = field_value(payload, "warnings").unwrap_or_else(|| "0".to_owned());
                return Some(format!(
                    "cargo {command}: {errors} errors, {warnings} warnings"
                ));
            }
            "apply_code_edit" => {
                let files = field_value(payload, "files").unwrap_or_else(|| "1".to_owned());
                return Some(format!("edit prepared across {files} file(s)"));
            }
            "non_semantic_patch" => {
                let files = field_value(payload, "files").unwrap_or_else(|| "1".to_owned());
                return Some(format!("patch normalized across {files} file(s)"));
            }
            _ => {}
        }
    }
    payload
        .get("summary")
        .and_then(Value::as_str)
        .map(trim_preview)
}

fn field_value(payload: &Value, key: &str) -> Option<String> {
    let fields = payload.get("fields")?.as_array()?;
    fields.iter().find_map(|field| {
        let name = field.get("name").and_then(Value::as_str)?;
        if name == key {
            field
                .get("value")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        } else {
            None
        }
    })
}

fn short_path(value: &str) -> String {
    let marker = "/repos/";
    if let Some((_, tail)) = value.split_once(marker) {
        let mut parts = tail.splitn(2, '/');
        let _repo = parts.next();
        if let Some(rest) = parts.next() {
            return rest.to_owned();
        }
    }
    value
        .strip_prefix("/home/brasides/.ploke-eval/repos/BurntSushi/ripgrep/")
        .or_else(|| value.strip_prefix("/home/brasides/code/ploke-dev/"))
        .unwrap_or(value)
        .to_owned()
}

#[cfg(test)]
mod tests {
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

        let early = run.active_window(&EvalPlaybackFilter::curated(), 0, 3);
        let later = run.active_window(&EvalPlaybackFilter::curated(), 2, 3);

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
