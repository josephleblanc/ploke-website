use std::{cmp::Ordering, sync::OnceLock};

use arrayvec::ArrayVec;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Widget, Wrap},
    Frame,
};
use ratzilla::event::KeyCode;
use serde::Deserialize;

use crate::{
    site::{
        graph::{DynamicPrototypeNodeKind, PrototypeNodeId},
        inspector::{self, InspectorHeader, InspectorPropertyRow},
    },
    ui::{
        chrome::colors,
        input::{ElementId, InteractiveRegion},
    },
};

pub const EXPLANATION_GRAPH_COMPRESSION: f32 = 0.42;
pub const EXPLANATION_GRAPH_WIDTH_FILL: f32 = 0.88;
pub const EXPLANATION_GRAPH_HEIGHT_FILL: f32 = 0.84;

const GENERIC_STRUCT_ARTIFACT_JSON: &str = include_str!(
    "../../../data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json"
);
const MAX_GRAPH_NODES: usize = 32;
const MAX_ROUTE_POINTS: usize = 256;
const DEFAULT_HORIZONTAL_GAP: u16 = 1;
const DEFAULT_VERTICAL_GAP: u16 = 2;
const MAX_HORIZONTAL_GAP: u16 = 18;
const MAX_VERTICAL_GAP: u16 = 16;

#[derive(Clone, Copy, Debug)]
pub struct ExplanationGraphParams {
    pub compression: f32,
    pub width_fill: f32,
    pub height_fill: f32,
}

impl Default for ExplanationGraphParams {
    fn default() -> Self {
        Self {
            compression: EXPLANATION_GRAPH_COMPRESSION,
            width_fill: EXPLANATION_GRAPH_WIDTH_FILL,
            height_fill: EXPLANATION_GRAPH_HEIGHT_FILL,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExplanationGraphState {
    pub selected_node: Option<usize>,
    pub params: ExplanationGraphParams,
}

pub fn render_explanation_graph_section(
    buffer: &mut Buffer,
    area: Rect,
    state: &ExplanationGraphState,
) {
    if area.width < 36 || area.height < 12 {
        Paragraph::new("graph pane too small")
            .style(Style::default().fg(colors::MUTED))
            .render(area, buffer);
        return;
    }

    let artifact = graph_artifact();
    let graph_block = Block::bordered()
        .title(" graph silhouette ")
        .border_style(Style::default().fg(colors::BORDER))
        .style(Style::default().bg(colors::PANEL));
    let inner = graph_block.inner(area);
    graph_block.render(area, buffer);

    let Some(layout) = build_cathedral_layout(&artifact.presentation_graph, inner, state.params)
    else {
        Paragraph::new("unable to fit graph")
            .style(Style::default().fg(colors::MUTED))
            .render(inner, buffer);
        return;
    };

    paint_background(buffer, inner);
    paint_edges(
        buffer,
        &artifact.presentation_graph,
        &layout,
        inner,
        state.selected_node,
    );
    paint_nodes(
        buffer,
        &artifact.presentation_graph,
        &layout,
        state.selected_node,
    );
    paint_annotation_card(
        buffer,
        inner,
        &artifact.presentation_graph,
        &layout,
        state.selected_node,
    );
    #[cfg(feature = "dev-ui")]
    paint_measurement_footer(buffer, inner, artifact, &layout);
}

pub fn render_explanation_summary(
    buffer: &mut Buffer,
    area: Rect,
    _state: &ExplanationGraphState,
) {
    if area.width < 24 || area.height < 8 {
        return;
    }
    let area = inset_rect(area, 2, 0);
    if area.width < 20 || area.height < 8 {
        return;
    }
    let artifact = graph_artifact();

    let top = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(9)])
        .split(area);

    Paragraph::new(Text::from(vec![
        Line::from(vec![
            Span::styled("claim ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                "Use Rust-aware graph structure to retrieve the right local code neighborhood instead of overstuffing prompts with raw files.",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ]))
    .wrap(Wrap { trim: true })
    .render(top[0], buffer);

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Length(7),
            Constraint::Length(7),
            Constraint::Length(7),
            Constraint::Length(7),
        ])
        .split(top[1]);

    render_summary_section(
        buffer,
        sections[0],
        "Target the right neighborhood",
        "Ploke resolves code items first, then expands through nearby structure.",
        Some("fewer blind retries on large Rust codebases"),
    );
    render_summary_section(
        buffer,
        sections[1],
        "Built from Rust semantics",
        "The graph is built from Rust syntax and item identity.",
        Some("functions, structs, traits, impls, modules, visibility"),
    );
    render_summary_section(
        buffer,
        sections[2],
        "Hybrid retrieval, not one bet",
        "Ploke can mix graph structure with multiple retrieval modes.",
        Some("semantic search for intent, lexical search for exact terms"),
    );
    render_summary_section(
        buffer,
        sections[3],
        "Make edits easier to audit",
        "The same structure that improves retrieval also makes later changes easier to justify.",
        Some("neighboring items and containers stay attached to the edit path"),
    );
    render_summary_section(
        buffer,
        sections[4],
        "Build toward stronger analysis",
        "This graph substrate can support later verification and security-oriented workflows.",
        Some("formal verification, CVE review, bounded structural checks"),
    );
}

fn render_summary_section(
    buffer: &mut Buffer,
    area: Rect,
    title: &str,
    body: &str,
    bullet: Option<&str>,
) {
    if area.width < 20 || area.height < 4 {
        return;
    }

    let mut lines = vec![
        Line::from(Span::styled(
            title,
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(body, Style::default().fg(colors::TEXT))),
    ];

    if let Some(bullet) = bullet {
        lines.push(Line::from(vec![
            Span::styled("• ", Style::default().fg(colors::ACCENT)),
            Span::styled(bullet, Style::default().fg(colors::TEXT)),
        ]));
    }

    lines.push(Line::raw(""));

    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .render(area, buffer);
}

pub fn render_explanation_inspector(
    frame: &mut Frame,
    area: Rect,
    selected_property: usize,
    state: &ExplanationGraphState,
) {
    let artifact = graph_artifact();
    let selected_label = state
        .selected_node
        .and_then(|index| artifact.presentation_graph.nodes.get(index))
        .map(|node| compact_label(node.label.as_str(), 20))
        .unwrap_or_else(|| String::from("none"));
    let selected_detail = state
        .selected_node
        .map(|_| {
            format!(
                "[0..{}] +/- cycle  r clear",
                artifact.presentation_graph.nodes.len().saturating_sub(1)
            )
        })
        .unwrap_or_else(|| String::from("r clear  +/- cycle"));
    let properties = vec![
        InspectorPropertyRow {
            label: "comp",
            value: format!("{:.2}", state.params.compression),
            detail: Some(String::from("[0.00..1.00] layout compression")),
        },
        InspectorPropertyRow {
            label: "fill-w",
            value: format!("{:.2}", state.params.width_fill),
            detail: Some(String::from("[0.35..1.00] target width fill")),
        },
        InspectorPropertyRow {
            label: "fill-h",
            value: format!("{:.2}", state.params.height_fill),
            detail: Some(String::from("[0.35..1.00] target height fill")),
        },
        InspectorPropertyRow {
            label: "node",
            value: selected_label,
            detail: Some(selected_detail),
        },
    ];

    inspector::render_property_inspector(
        frame,
        area,
        InspectorHeader {
            id: ElementId::SECTION_EXPLANATION,
            element: "Explanation section",
            relation_label: Some(("artifact", graph_artifact().seed.label.as_str())),
        },
        &properties,
        selected_property,
        &[
            "click node selects it",
            "]/down next  [/up prev",
            "PgUp/PgDn move panel",
            "+/- adjust  r reset  esc close",
        ],
    );
}

pub fn explanation_property_count() -> usize {
    4
}

pub fn explanation_node_count() -> usize {
    graph_artifact().presentation_graph.nodes.len()
}

pub fn handle_explanation_inspector_key(
    state: &mut ExplanationGraphState,
    key: KeyCode,
    selected_property: usize,
) {
    match selected_property {
        0 => adjust_param(
            &mut state.params.compression,
            EXPLANATION_GRAPH_COMPRESSION,
            0.0,
            1.0,
            0.04,
            key,
        ),
        1 => adjust_param(
            &mut state.params.width_fill,
            EXPLANATION_GRAPH_WIDTH_FILL,
            0.35,
            1.0,
            0.03,
            key,
        ),
        2 => adjust_param(
            &mut state.params.height_fill,
            EXPLANATION_GRAPH_HEIGHT_FILL,
            0.35,
            1.0,
            0.03,
            key,
        ),
        3 => handle_selected_node_key(state, key),
        _ => {}
    }
}

#[derive(Debug, Deserialize)]
struct GraphArtifact {
    seed: ArtifactSeed,
    metrics: ArtifactMetrics,
    presentation_graph: PresentationGraph,
}

#[derive(Debug, Deserialize)]
struct ArtifactSeed {
    label: String,
}

#[derive(Debug, Deserialize)]
struct ArtifactMetrics {
    node_count: usize,
    edge_count: usize,
    measured_depth: usize,
    estimated_width: usize,
}

#[derive(Debug, Deserialize)]
struct PresentationGraph {
    nodes: Vec<PresentationNode>,
    edges: Vec<PresentationEdge>,
}

#[derive(Debug, Deserialize)]
struct PresentationNode {
    id: String,
    label: String,
    kind: String,
    role: String,
}

#[derive(Debug, Deserialize)]
struct PresentationEdge {
    source: String,
    target: String,
}

#[derive(Clone, Copy)]
struct PositionedNode {
    x: u16,
    y: u16,
}

struct GraphLayout {
    positions: [PositionedNode; MAX_GRAPH_NODES],
    spine: ArrayVec<usize, MAX_GRAPH_NODES>,
    on_spine: [bool; MAX_GRAPH_NODES],
    parent: [Option<usize>; MAX_GRAPH_NODES],
    root: usize,
    node_count: usize,
    used_width: u16,
    used_height: u16,
    params: ExplanationGraphParams,
}

fn graph_artifact() -> &'static GraphArtifact {
    static ARTIFACT: OnceLock<GraphArtifact> = OnceLock::new();
    ARTIFACT.get_or_init(|| {
        serde_json::from_str(GENERIC_STRUCT_ARTIFACT_JSON)
            .expect("valid explanation graph artifact")
    })
}

fn build_cathedral_layout(
    graph: &PresentationGraph,
    area: Rect,
    params: ExplanationGraphParams,
) -> Option<GraphLayout> {
    if graph.nodes.is_empty()
        || graph.nodes.len() > MAX_GRAPH_NODES
        || area.width < 20
        || area.height < 10
    {
        return None;
    }

    let params = ExplanationGraphParams {
        compression: params.compression.clamp(0.0, 1.0),
        width_fill: params.width_fill.clamp(0.35, 1.0),
        height_fill: params.height_fill.clamp(0.35, 1.0),
    };
    let node_count = graph.nodes.len();
    let mut children: [ArrayVec<usize, MAX_GRAPH_NODES>; MAX_GRAPH_NODES] =
        std::array::from_fn(|_| ArrayVec::new());
    let mut indegree = [0u16; MAX_GRAPH_NODES];
    let mut parent = [None; MAX_GRAPH_NODES];

    for edge in &graph.edges {
        let Some(source) = index_of(graph, edge.source.as_str()) else {
            continue;
        };
        let Some(target) = index_of(graph, edge.target.as_str()) else {
            continue;
        };
        if source == target {
            continue;
        }
        if !children[source].contains(&target) {
            children[source].push(target);
            indegree[target] = indegree[target].saturating_add(1);
            if parent[target].is_none() {
                parent[target] = Some(source);
            }
        }
    }

    for branch in &mut children[..node_count] {
        branch
            .as_mut_slice()
            .sort_by(|&left, &right| compare_nodes(graph, left, right));
    }

    let root = indegree
        .iter()
        .take(node_count)
        .enumerate()
        .filter(|(_, degree)| **degree == 0)
        .max_by(|(left, _), (right, _)| {
            children[*left]
                .len()
                .cmp(&children[*right].len())
                .then_with(|| compare_nodes(graph, *left, *right))
        })
        .map(|(index, _)| index)
        .unwrap_or(0);

    let anchor = graph
        .nodes
        .iter()
        .position(|node| node.role == "anchor")
        .unwrap_or(root);

    let mut depth = [u16::MAX; MAX_GRAPH_NODES];
    let mut preorder = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
    let mut stack = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
    depth[root] = 0;
    stack.push(root);
    while let Some(node) = stack.pop() {
        preorder.push(node);
        let next_depth = depth[node].saturating_add(1);
        for &child in children[node].iter().rev() {
            if depth[child] == u16::MAX {
                depth[child] = next_depth;
                parent[child] = Some(node);
                stack.push(child);
            }
        }
    }

    if preorder.len() != node_count {
        return None;
    }

    let mut max_depth = 0u16;
    let mut layer_counts = [0u16; MAX_GRAPH_NODES];
    let mut branch_slots = 0u16;
    for &node in &preorder {
        let level = depth[node] as usize;
        if level < layer_counts.len() {
            layer_counts[level] = layer_counts[level].saturating_add(1);
        }
        max_depth = max_depth.max(depth[node]);
        branch_slots = branch_slots.saturating_add(children[node].len().saturating_sub(1) as u16);
    }

    let widest_layer = layer_counts
        .iter()
        .take((max_depth as usize).saturating_add(1))
        .copied()
        .max()
        .unwrap_or(1)
        .max(1);

    let available_width = area.width.saturating_sub(4).max(1);
    let available_height = area.height.saturating_sub(4).max(1);
    let bounded_width = available_width.saturating_sub(4).max(available_width.min(24));
    let bounded_height = available_height.saturating_sub(2).max(available_height.min(12));
    let target_width = ((bounded_width as f32) * params.width_fill).round() as u16;
    let target_height = ((bounded_height as f32) * params.height_fill).round() as u16;
    let target_width = target_width.clamp(available_width.min(8), available_width);
    let target_height = target_height.clamp(available_height.min(6), available_height);
    let branch_gap_fit = if branch_slots == 0 {
        DEFAULT_HORIZONTAL_GAP
    } else {
        target_width.saturating_sub(node_count as u16).max(1) / branch_slots.max(1)
    };
    let widest_layer_gap_fit = if widest_layer <= 1 {
        DEFAULT_HORIZONTAL_GAP
    } else {
        target_width.saturating_sub(node_count as u16).max(1) / widest_layer.saturating_sub(1)
    };
    let max_horizontal_gap = branch_gap_fit
        .min(widest_layer_gap_fit)
        .clamp(DEFAULT_HORIZONTAL_GAP, MAX_HORIZONTAL_GAP);
    let max_vertical_gap = if max_depth == 0 {
        DEFAULT_VERTICAL_GAP
    } else {
        target_height
            .saturating_sub((max_depth as u16).saturating_add(1))
            .max(1)
            / max_depth.max(1)
    }
    .clamp(DEFAULT_VERTICAL_GAP, MAX_VERTICAL_GAP);

    let horizontal_gap = blend_gap(
        DEFAULT_HORIZONTAL_GAP,
        max_horizontal_gap,
        params.compression,
    );
    let vertical_gap = blend_gap(DEFAULT_VERTICAL_GAP, max_vertical_gap, params.compression);
    let node_widths = compute_subtree_widths(&children, &preorder, horizontal_gap);
    let spine = build_spine(root, anchor, &children, &node_widths, graph);
    let mut on_spine = [false; MAX_GRAPH_NODES];
    for &node in &spine {
        on_spine[node] = true;
    }

    let mut positions = [PositionedNode { x: 0, y: 0 }; MAX_GRAPH_NODES];
    let root_width = node_widths[root];
    let horizontal_slack = target_width.saturating_sub(root_width);
    let root_left = area
        .x
        .saturating_add(2)
        .saturating_add(horizontal_slack / 2);
    let drawable_top = area.y.saturating_add(1);
    let drawable_height = area.height.saturating_sub(3).max(1);
    let layout_height = max_depth
        .saturating_mul(vertical_gap)
        .saturating_add(1)
        .min(drawable_height);
    let top_y = drawable_top.saturating_add(drawable_height.saturating_sub(layout_height) / 2);
    let mut tasks = ArrayVec::<LayoutTask, MAX_GRAPH_NODES>::new();
    tasks.push(LayoutTask {
        node: root,
        left: root_left,
        sibling_rank: 0,
    });

    while let Some(task) = tasks.pop() {
        let node = task.node;
        let width = node_widths[node];
        let depth_y = top_y.saturating_add(depth[node].saturating_mul(vertical_gap));
        let drift = if on_spine[node] {
            0
        } else {
            match task.sibling_rank % 3 {
                0 => -1,
                1 => 0,
                _ => 1,
            }
        };

        positions[node] = PositionedNode {
            x: task.left.saturating_add(width / 2).clamp(
                area.x.saturating_add(1),
                area.x.saturating_add(area.width.saturating_sub(2)),
            ),
            y: clamp_i16(
                i16::try_from(depth_y).unwrap_or(i16::MAX) + drift,
                area.y.saturating_add(1) as i16,
                area.y.saturating_add(area.height.saturating_sub(2)) as i16,
            ) as u16,
        };

        let ordered_children = ordered_children(node, &children, &spine, &node_widths, graph);
        if ordered_children.is_empty() {
            continue;
        }

        let mut cursor = task.left;
        for (index, child) in ordered_children.into_iter().enumerate() {
            tasks.push(LayoutTask {
                node: child,
                left: cursor,
                sibling_rank: index as u16,
            });
            cursor = cursor
                .saturating_add(node_widths[child])
                .saturating_add(horizontal_gap);
        }
    }

    let mut min_x = area.x.saturating_add(area.width);
    let mut max_x = area.x;
    let mut min_y = area.y.saturating_add(area.height);
    let mut max_y = area.y;
    for position in positions.iter().take(node_count) {
        min_x = min_x.min(position.x);
        max_x = max_x.max(position.x);
        min_y = min_y.min(position.y);
        max_y = max_y.max(position.y);
    }

    for edge in &graph.edges {
        let Some(source) = index_of(graph, edge.source.as_str()) else {
            continue;
        };
        let Some(target) = index_of(graph, edge.target.as_str()) else {
            continue;
        };
        let bright = on_spine[source]
            && on_spine[target]
            && spine.windows(2).any(|window| window == [source, target]);
        for point in route_edge_points(
            positions[source],
            positions[target],
            bright,
            params.compression,
            area,
        ) {
            min_x = min_x.min(point.0);
            max_x = max_x.max(point.0);
            min_y = min_y.min(point.1);
            max_y = max_y.max(point.1);
        }
    }

    let centered = center_layout_positions(positions, node_count, area, min_x, max_x, min_y, max_y);

    Some(GraphLayout {
        positions: centered.positions,
        spine,
        on_spine,
        parent,
        root,
        node_count,
        used_width: centered.used_width,
        used_height: centered.used_height,
        params,
    })
}

struct CenteredLayout {
    positions: [PositionedNode; MAX_GRAPH_NODES],
    used_width: u16,
    used_height: u16,
}

fn center_layout_positions(
    mut positions: [PositionedNode; MAX_GRAPH_NODES],
    node_count: usize,
    area: Rect,
    min_x: u16,
    max_x: u16,
    min_y: u16,
    max_y: u16,
) -> CenteredLayout {
    let used_width = max_x.saturating_sub(min_x).saturating_add(1);
    let used_height = max_y.saturating_sub(min_y).saturating_add(1);
    let target_min_x = area
        .x
        .saturating_add(area.width.saturating_sub(used_width) / 2);
    let target_min_y = area
        .y
        .saturating_add(area.height.saturating_sub(used_height) / 2);
    let dx = i32::from(target_min_x) - i32::from(min_x);
    let dy = i32::from(target_min_y) - i32::from(min_y);

    for position in positions.iter_mut().take(node_count) {
        position.x = clamp_i32(
            i32::from(position.x) + dx,
            i32::from(area.x.saturating_add(1)),
            i32::from(area.x.saturating_add(area.width.saturating_sub(2))),
        ) as u16;
        position.y = clamp_i32(
            i32::from(position.y) + dy,
            i32::from(area.y.saturating_add(1)),
            i32::from(area.y.saturating_add(area.height.saturating_sub(2))),
        ) as u16;
    }

    CenteredLayout {
        positions,
        used_width,
        used_height,
    }
}

pub fn collect_explanation_graph_regions(
    area: Rect,
    state: &ExplanationGraphState,
    out: &mut Vec<InteractiveRegion>,
) {
    if area.width < 36 || area.height < 12 {
        return;
    }

    let inner = Block::bordered().inner(area);
    let artifact = graph_artifact();
    let Some(layout) = build_cathedral_layout(&artifact.presentation_graph, inner, state.params)
    else {
        return;
    };

    for index in 0..layout.node_count {
        let position = layout.positions[index];
        let rect = Rect::new(
            position.x.saturating_sub(1),
            position.y.saturating_sub(1),
            3,
            3,
        );
        out.push(
            InteractiveRegion::new(ElementId::explanation_node(index as u8), rect).focusable(),
        );
    }
}

pub fn explanation_node_index(id: ElementId) -> Option<usize> {
    match id {
        ElementId::PrototypeNode(PrototypeNodeId::Dynamic(dynamic))
            if dynamic.kind() == DynamicPrototypeNodeKind::ExplanationNode =>
        {
            Some(dynamic.slot() as usize)
        }
        _ => None,
    }
}

fn adjust_param(value: &mut f32, default: f32, min: f32, max: f32, step: f32, key: KeyCode) {
    match key {
        KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
            *value = (*value + step).clamp(min, max);
        }
        KeyCode::Char('-') | KeyCode::Left => {
            *value = (*value - step).clamp(min, max);
        }
        KeyCode::Char('r') => {
            *value = default;
        }
        _ => {}
    }
}

fn handle_selected_node_key(state: &mut ExplanationGraphState, key: KeyCode) {
    let total = graph_artifact().presentation_graph.nodes.len();
    if total == 0 {
        state.selected_node = None;
        return;
    }

    match key {
        KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
            let next = state
                .selected_node
                .map(|index| (index + 1) % total)
                .unwrap_or(0);
            state.selected_node = Some(next);
        }
        KeyCode::Char('-') | KeyCode::Left => {
            let next = state
                .selected_node
                .map(|index| if index == 0 { total - 1 } else { index - 1 })
                .unwrap_or(total - 1);
            state.selected_node = Some(next);
        }
        KeyCode::Char('r') => {
            state.selected_node = None;
        }
        _ => {}
    }
}

fn compute_subtree_widths(
    children: &[ArrayVec<usize, MAX_GRAPH_NODES>; MAX_GRAPH_NODES],
    preorder: &ArrayVec<usize, MAX_GRAPH_NODES>,
    horizontal_gap: u16,
) -> [u16; MAX_GRAPH_NODES] {
    let mut widths = [1u16; MAX_GRAPH_NODES];
    for &node in preorder.iter().rev() {
        let child_count = children[node].len();
        if child_count == 0 {
            widths[node] = 1;
            continue;
        }

        let mut total = 0u16;
        for &child in &children[node] {
            total = total.saturating_add(widths[child]);
        }
        total = total
            .saturating_add(horizontal_gap.saturating_mul((child_count.saturating_sub(1)) as u16));
        widths[node] = total.max(1);
    }
    widths
}

fn build_spine(
    root: usize,
    anchor: usize,
    children: &[ArrayVec<usize, MAX_GRAPH_NODES>; MAX_GRAPH_NODES],
    widths: &[u16; MAX_GRAPH_NODES],
    graph: &PresentationGraph,
) -> ArrayVec<usize, MAX_GRAPH_NODES> {
    let mut spine = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
    let mut path = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
    let mut parent = [None; MAX_GRAPH_NODES];
    let mut stack = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
    stack.push(root);
    parent[root] = Some(root);
    while let Some(node) = stack.pop() {
        for &child in &children[node] {
            if parent[child].is_none() {
                parent[child] = Some(node);
                stack.push(child);
            }
        }
    }

    let mut current = Some(anchor);
    while let Some(node) = current {
        path.push(node);
        if node == root {
            break;
        }
        current = parent[node];
    }

    if path.last().copied() != Some(root) {
        spine.push(root);
        append_best_descent(root, children, widths, graph, &mut spine);
        return spine;
    }

    while let Some(node) = path.pop() {
        spine.push(node);
    }

    append_best_descent(anchor, children, widths, graph, &mut spine);
    spine
}

fn append_best_descent(
    node: usize,
    children: &[ArrayVec<usize, MAX_GRAPH_NODES>; MAX_GRAPH_NODES],
    widths: &[u16; MAX_GRAPH_NODES],
    graph: &PresentationGraph,
    spine: &mut ArrayVec<usize, MAX_GRAPH_NODES>,
) {
    let mut current = node;
    while let Some(&next) = children[current].iter().max_by(|left, right| {
        widths[**left]
            .cmp(&widths[**right])
            .then_with(|| compare_nodes(graph, **left, **right))
    }) {
        if spine.last().copied() != Some(next) {
            spine.push(next);
        }
        current = next;
    }
}

fn ordered_children(
    node: usize,
    children: &[ArrayVec<usize, MAX_GRAPH_NODES>; MAX_GRAPH_NODES],
    spine: &ArrayVec<usize, MAX_GRAPH_NODES>,
    widths: &[u16; MAX_GRAPH_NODES],
    graph: &PresentationGraph,
) -> ArrayVec<usize, MAX_GRAPH_NODES> {
    let mut ordered = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
    let spine_child = spine
        .windows(2)
        .find(|window| window[0] == node)
        .map(|window| window[1]);

    if let Some(spine_child) = spine_child {
        let mut side_children = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
        for &child in &children[node] {
            if child != spine_child {
                side_children.push(child);
            }
        }

        side_children.as_mut_slice().sort_by(|&left, &right| {
            widths[right]
                .cmp(&widths[left])
                .then_with(|| compare_nodes(graph, left, right))
        });

        let mut left = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
        let mut right = ArrayVec::<usize, MAX_GRAPH_NODES>::new();
        let mut left_width = 0u16;
        let mut right_width = 0u16;
        for child in side_children {
            if left_width <= right_width {
                left.push(child);
                left_width = left_width.saturating_add(widths[child]);
            } else {
                right.push(child);
                right_width = right_width.saturating_add(widths[child]);
            }
        }

        left.as_mut_slice()
            .sort_by(|&left_child, &right_child| compare_nodes(graph, left_child, right_child));
        right
            .as_mut_slice()
            .sort_by(|&left_child, &right_child| compare_nodes(graph, left_child, right_child));

        for child in left.into_iter().rev() {
            ordered.push(child);
        }
        ordered.push(spine_child);
        for child in right {
            ordered.push(child);
        }
    } else {
        ordered.extend(children[node].iter().copied());
    }

    ordered
}

#[derive(Clone, Copy)]
struct LayoutTask {
    node: usize,
    left: u16,
    sibling_rank: u16,
}

fn index_of(graph: &PresentationGraph, id: &str) -> Option<usize> {
    graph.nodes.iter().position(|node| node.id == id)
}

fn blend_gap(min_gap: u16, max_gap: u16, compression: f32) -> u16 {
    if max_gap <= min_gap {
        return max_gap.max(min_gap);
    }

    let t = (1.0 - compression.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let value = min_gap as f32 + (max_gap - min_gap) as f32 * t;
    value.round().clamp(min_gap as f32, max_gap as f32) as u16
}

fn route_edge_points(
    start: PositionedNode,
    end: PositionedNode,
    structural_bright: bool,
    compression: f32,
    area: Rect,
) -> ArrayVec<(u16, u16), MAX_ROUTE_POINTS> {
    let mut points = ArrayVec::<(u16, u16), MAX_ROUTE_POINTS>::new();
    let area_left = area.x;
    let area_right = area.x.saturating_add(area.width.saturating_sub(1));
    let area_top = area.y;
    let area_bottom = area.y.saturating_add(area.height.saturating_sub(1));
    let compression = compression.clamp(0.0, 1.0);
    let bend = if structural_bright {
        1
    } else {
        1 + ((1.0 - compression) * 3.0).round() as i16
    };
    let dx = end.x.abs_diff(start.x);
    let dy = end.y.abs_diff(start.y);

    if dx <= 1 || dy <= 2 {
        raster_segment(&mut points, (start.x, start.y), (end.x, end.y));
        return points;
    }

    let direction = if end.x >= start.x { 1 } else { -1 };
    let bend1 = (
        clamp_i16(
            start.x as i16 + direction * bend,
            area_left.saturating_add(1) as i16,
            area_right.saturating_sub(1) as i16,
        ) as u16,
        (start.y.saturating_add(1)).min(area_bottom),
    );
    let bend2 = (
        clamp_i16(
            end.x as i16 - direction * bend,
            area_left.saturating_add(1) as i16,
            area_right.saturating_sub(1) as i16,
        ) as u16,
        (end.y.saturating_sub(1)).max(area_top),
    );

    raster_segment(&mut points, (start.x, start.y), bend1);
    raster_segment(&mut points, bend1, bend2);
    raster_segment(&mut points, bend2, (end.x, end.y));
    points
}

fn raster_segment(
    points: &mut ArrayVec<(u16, u16), MAX_ROUTE_POINTS>,
    start: (u16, u16),
    end: (u16, u16),
) {
    let dx = end.0.abs_diff(start.0);
    let dy = end.1.abs_diff(start.1);
    let sx = if start.0 < end.0 { 1_i32 } else { -1_i32 };
    let sy = if start.1 < end.1 { 1_i32 } else { -1_i32 };
    let mut cx = i32::from(start.0);
    let mut cy = i32::from(start.1);
    let mut err = i32::from(dx) - i32::from(dy);

    loop {
        let point = (cx as u16, cy as u16);
        if points.last().copied() != Some(point) {
            points.push(point);
        }
        if cx == i32::from(end.0) && cy == i32::from(end.1) {
            break;
        }
        let err2 = err * 2;
        if err2 > -i32::from(dy) {
            err -= i32::from(dy);
            cx += sx;
        }
        if err2 < i32::from(dx) {
            err += i32::from(dx);
            cy += sy;
        }
    }
}

fn paint_background(buffer: &mut Buffer, area: Rect) {
    let max_x = area.x.saturating_add(area.width.saturating_sub(1));
    let max_y = area.y.saturating_add(area.height.saturating_sub(2));
    for y in area.y..=max_y {
        for x in area.x..=max_x {
            let ch = background_char(x.saturating_sub(area.x), y.saturating_sub(area.y));
            if ch == ' ' {
                continue;
            }
            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.set_char(ch);
                cell.set_style(Style::default().fg(Color::Rgb(26, 34, 42)));
            }
        }
    }
}

fn background_char(x: u16, y: u16) -> char {
    if x % 12 == 0 {
        ':'
    } else if (x + y) % 17 == 0 {
        '.'
    } else if y % 7 == 0 && x % 5 == 0 {
        '·'
    } else {
        ' '
    }
}

fn paint_edges(
    buffer: &mut Buffer,
    graph: &PresentationGraph,
    layout: &GraphLayout,
    area: Rect,
    selected_node: Option<usize>,
) {
    let selected_path = selected_path_mask(layout, selected_node);
    for edge in &graph.edges {
        let Some(source) = index_of(graph, edge.source.as_str()) else {
            continue;
        };
        let Some(target) = index_of(graph, edge.target.as_str()) else {
            continue;
        };
        let spine_bright = layout.on_spine[source]
            && layout.on_spine[target]
            && layout
                .spine
                .windows(2)
                .any(|window| window == [source, target]);
        let selected_bright =
            selected_path[source] && selected_path[target] && layout.parent[target] == Some(source);
        let route = route_edge_points(
            layout.positions[source],
            layout.positions[target],
            spine_bright,
            layout.params.compression,
            area,
        );
        if route.len() < 3 {
            let glyph = if layout.positions[source].x == layout.positions[target].x {
                '│'
            } else if layout.positions[source].y == layout.positions[target].y {
                '─'
            } else {
                '╱'
            };
            for (x, y) in route {
                if let Some(cell) = buffer.cell_mut((x, y)) {
                    cell.set_char(glyph);
                    cell.set_style(Style::default().fg(edge_color(spine_bright, selected_bright)));
                }
            }
            continue;
        }
        for pair in route.windows(3) {
            let prev = pair[0];
            let point = pair[1];
            let next = pair[2];
            let ch = edge_glyph(prev, point, next);
            if let Some(cell) = buffer.cell_mut((point.0, point.1)) {
                cell.set_char(ch);
                cell.set_style(Style::default().fg(edge_color(spine_bright, selected_bright)));
            }
        }
    }
}

fn edge_color(spine_bright: bool, selected_bright: bool) -> Color {
    if spine_bright && selected_bright {
        Color::Rgb(110, 176, 150)
    } else if selected_bright {
        Color::Rgb(86, 132, 116)
    } else if spine_bright {
        Color::Rgb(78, 141, 121)
    } else {
        Color::Rgb(44, 63, 72)
    }
}

fn edge_glyph(prev: (u16, u16), point: (u16, u16), next: (u16, u16)) -> char {
    let dx1 = point.0 as i16 - prev.0 as i16;
    let dy1 = point.1 as i16 - prev.1 as i16;
    let dx2 = next.0 as i16 - point.0 as i16;
    let dy2 = next.1 as i16 - point.1 as i16;
    if dy1 == 0 && dy2 == 0 {
        '─'
    } else if dx1 == 0 && dx2 == 0 {
        '│'
    } else if (dx1.signum() == dy1.signum()) || (dx2.signum() == dy2.signum()) {
        '╲'
    } else {
        '╱'
    }
}

fn paint_nodes(
    buffer: &mut Buffer,
    graph: &PresentationGraph,
    layout: &GraphLayout,
    selected_node: Option<usize>,
) {
    let selected_path = selected_path_mask(layout, selected_node);
    for (index, node) in graph.nodes.iter().enumerate() {
        let position = layout.positions[index];
        let (ch, style) = match node.role.as_str() {
            "anchor" => (
                '◉',
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            _ if node.kind == "Module" => ('◉', Style::default().fg(Color::Rgb(123, 166, 150))),
            _ if node.kind == "Field" => ('○', Style::default().fg(colors::TEXT)),
            _ => ('○', Style::default().fg(Color::Rgb(123, 166, 150))),
        };
        let style = if Some(index) == selected_node {
            Style::default()
                .fg(Color::Rgb(206, 236, 215))
                .add_modifier(Modifier::BOLD)
        } else if selected_path[index] {
            style.fg(Color::Rgb(132, 194, 170))
        } else {
            style
        };
        if let Some(cell) = buffer.cell_mut((position.x, position.y)) {
            cell.set_char(ch);
            cell.set_style(style);
        }
    }
}

fn selected_path_mask(
    layout: &GraphLayout,
    selected_node: Option<usize>,
) -> [bool; MAX_GRAPH_NODES] {
    let mut selected_path = [false; MAX_GRAPH_NODES];
    let Some(mut current) = selected_node.filter(|index| *index < layout.node_count) else {
        return selected_path;
    };

    loop {
        selected_path[current] = true;
        if current == layout.root {
            break;
        }
        let Some(parent) = layout.parent[current] else {
            break;
        };
        current = parent;
    }
    selected_path
}

fn paint_annotation_card(
    buffer: &mut Buffer,
    area: Rect,
    graph: &PresentationGraph,
    layout: &GraphLayout,
    selected_node: Option<usize>,
) {
    let Some(index) = selected_node.filter(|index| *index < layout.node_count) else {
        return;
    };

    let node = &graph.nodes[index];
    let position = layout.positions[index];
    let card_width = area.width.min(28).max(18);
    let x = if position.x > area.x.saturating_add(area.width / 2) {
        area.x.saturating_add(1)
    } else {
        area.x
            .saturating_add(area.width.saturating_sub(card_width))
            .saturating_sub(1)
    };
    let card_area = Rect::new(
        x,
        area.y.saturating_add(1),
        card_width,
        6.min(area.height.saturating_sub(2)),
    );
    if card_area.width < 12 || card_area.height < 4 {
        return;
    }

    let block = Block::bordered()
        .title(" node ")
        .border_style(Style::default().fg(Color::Rgb(67, 110, 94)))
        .style(Style::default().bg(Color::Rgb(14, 20, 24)));
    let inner = block.inner(card_area);
    block.render(card_area, buffer);

    let lines = vec![
        Line::from(vec![Span::styled(
            compact_name(&node.label),
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![
            Span::styled(node_role_label(node), Style::default().fg(colors::ACCENT)),
            Span::styled(
                format!("  {}", node.kind.as_str()),
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::from(Span::styled(
            node_explanation(node),
            Style::default().fg(colors::TEXT),
        )),
    ];
    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .render(inner, buffer);
}

#[cfg(feature = "dev-ui")]
fn paint_measurement_footer(
    buffer: &mut Buffer,
    area: Rect,
    artifact: &GraphArtifact,
    layout: &GraphLayout,
) {
    if area.height < 3 {
        return;
    }

    let footer = Line::from(vec![
        Span::styled(
            " nave ",
            Style::default().fg(colors::BG).bg(Color::Rgb(67, 110, 94)),
        ),
        Span::styled(
            format!(" {}  ", artifact.seed.label),
            Style::default().fg(colors::TEXT),
        ),
        Span::styled("comp ", Style::default().fg(colors::ACCENT)),
        Span::styled(
            format!("{:.2}", layout.params.compression),
            Style::default().fg(colors::TEXT),
        ),
        Span::raw(" "),
        Span::styled("fill ", Style::default().fg(colors::ACCENT)),
        Span::styled(
            format!(
                "{:.0}%/{:.0}% ",
                layout.params.width_fill * 100.0,
                layout.params.height_fill * 100.0
            ),
            Style::default().fg(colors::TEXT),
        ),
        Span::styled("used ", Style::default().fg(colors::ACCENT)),
        Span::styled(
            format!("{}x{}", layout.used_width, layout.used_height),
            Style::default().fg(colors::TEXT),
        ),
    ]);
    Paragraph::new(footer).render(
        Rect::new(
            area.x,
            area.y.saturating_add(area.height.saturating_sub(1)),
            area.width,
            1,
        ),
        buffer,
    );
}

fn inset_rect(area: Rect, x: u16, y: u16) -> Rect {
    let horizontal = x.saturating_mul(2);
    let vertical = y.saturating_mul(2);
    Rect::new(
        area.x.saturating_add(x),
        area.y.saturating_add(y),
        area.width.saturating_sub(horizontal),
        area.height.saturating_sub(vertical),
    )
}

fn node_role_label(node: &PresentationNode) -> &'static str {
    if node.role == "anchor" {
        "anchor item"
    } else if node.kind == "Module" {
        "container"
    } else if node.kind == "Field" {
        "leaf detail"
    } else {
        "neighbor"
    }
}

fn node_explanation(node: &PresentationNode) -> &'static str {
    if node.role == "anchor" {
        "This is the item retrieval resolves around first, then expands outward through structural neighbors."
    } else if node.kind == "Module" {
        "Container nodes keep the graph tied to real code structure instead of free-floating text chunks."
    } else if node.kind == "Field" {
        "Leaf items let the model narrow in on the exact detail it needs without stuffing an entire file into context."
    } else {
        "Neighbor items widen the local code neighborhood so the model sees related structure, not just one isolated symbol."
    }
}

fn compact_name(label: &str) -> &str {
    label.split(':').next_back().unwrap_or(label)
}

fn compact_label(label: &str, max_chars: usize) -> String {
    let compact = compact_name(label);
    let mut truncated = String::new();
    for (index, ch) in compact.chars().enumerate() {
        if index >= max_chars.saturating_sub(1) {
            truncated.push('…');
            return truncated;
        }
        truncated.push(ch);
    }
    truncated
}

fn compare_nodes(graph: &PresentationGraph, left: usize, right: usize) -> Ordering {
    let left_node = &graph.nodes[left];
    let right_node = &graph.nodes[right];
    role_rank(left_node)
        .cmp(&role_rank(right_node))
        .then_with(|| kind_rank(left_node).cmp(&kind_rank(right_node)))
        .then_with(|| left_node.label.cmp(&right_node.label))
}

fn role_rank(node: &PresentationNode) -> u8 {
    match node.role.as_str() {
        "anchor" => 0,
        _ => 1,
    }
}

fn kind_rank(node: &PresentationNode) -> u8 {
    match node.kind.as_str() {
        "struct" => 0,
        "Module" => 1,
        "Primary" => 2,
        "Field" => 3,
        _ => 4,
    }
}

fn clamp_i16(value: i16, min: i16, max: i16) -> i16 {
    value.clamp(min, max)
}

fn clamp_i32(value: i32, min: i32, max: i32) -> i32 {
    value.clamp(min, max)
}
