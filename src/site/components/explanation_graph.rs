use std::{cmp::Ordering, collections::HashMap, sync::OnceLock};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Widget, Wrap},
};
use serde::Deserialize;

use crate::ui::chrome::colors;

const GENERIC_STRUCT_ARTIFACT_JSON: &str =
    include_str!("../../../data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json");

pub fn render_explanation_graph_section(buffer: &mut Buffer, area: Rect) {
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

    let Some(layout) = build_cathedral_layout(&artifact.presentation_graph, inner) else {
        Paragraph::new("unable to fit graph")
            .style(Style::default().fg(colors::MUTED))
            .render(inner, buffer);
        return;
    };

    paint_background(buffer, inner);
    paint_edges(buffer, &layout);
    paint_nodes(buffer, &artifact.presentation_graph, &layout);
    paint_measurement_footer(buffer, inner, artifact, &layout);
}

pub fn render_explanation_summary(buffer: &mut Buffer, area: Rect) {
    if area.width < 24 || area.height < 8 {
        return;
    }

    let artifact = graph_artifact();
    let (root_label, anchor_label, leaf_label) = summary_labels(&artifact.presentation_graph);
    let lines = vec![
        Line::from(vec![
            Span::styled("artifact ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                artifact.seed.label.as_str(),
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            "Same bounded DAG input, but rendered as a cathedral-like silhouette instead of a debug diagram.",
            Style::default().fg(colors::TEXT),
        )),
        Line::raw(""),
        Line::from(vec![
            Span::styled("spine ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                format!("{root_label} -> {anchor_label} -> {leaf_label}"),
                Style::default().fg(colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("shape ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                format!(
                    "{} nodes  {} edges  depth {}  width {}",
                    artifact.metrics.node_count,
                    artifact.metrics.edge_count,
                    artifact.metrics.measured_depth,
                    artifact.metrics.estimated_width
                ),
                Style::default().fg(colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("contract ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                "fixed frame in, measured footprint out",
                Style::default().fg(colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("renderer ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                "broken diagonals, central nave, grouped side branches",
                Style::default().fg(colors::MUTED),
            ),
        ]),
    ];

    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .render(area, buffer);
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
    positions: Vec<PositionedNode>,
    edges: Vec<RoutedEdge>,
    used_width: u16,
    used_height: u16,
}

struct RoutedEdge {
    points: Vec<(u16, u16)>,
    bright: bool,
}

fn graph_artifact() -> &'static GraphArtifact {
    static ARTIFACT: OnceLock<GraphArtifact> = OnceLock::new();
    ARTIFACT.get_or_init(|| {
        serde_json::from_str(GENERIC_STRUCT_ARTIFACT_JSON).expect("valid explanation graph artifact")
    })
}

fn build_cathedral_layout(graph: &PresentationGraph, area: Rect) -> Option<GraphLayout> {
    if graph.nodes.is_empty() || area.width < 20 || area.height < 10 {
        return None;
    }

    let index_by_id = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect::<HashMap<_, _>>();
    let mut children = vec![Vec::<usize>::new(); graph.nodes.len()];
    let mut indegree = vec![0usize; graph.nodes.len()];
    for edge in &graph.edges {
        let Some(&source) = index_by_id.get(edge.source.as_str()) else {
            continue;
        };
        let Some(&target) = index_by_id.get(edge.target.as_str()) else {
            continue;
        };
        children[source].push(target);
        indegree[target] = indegree[target].saturating_add(1);
    }

    for branch in &mut children {
        branch.sort_by(|&left, &right| compare_nodes(graph, left, right));
    }

    let root = indegree
        .iter()
        .enumerate()
        .filter(|(_, degree)| **degree == 0)
        .max_by_key(|(index, _)| children[*index].len())
        .map(|(index, _)| index)
        .unwrap_or(0);
    let anchor = graph
        .nodes
        .iter()
        .position(|node| node.role == "anchor")
        .unwrap_or(root);
    let spine = build_spine(root, anchor, &children);

    let mut positions = vec![PositionedNode { x: 0, y: 0 }; graph.nodes.len()];
    let center_x = area.x.saturating_add(area.width / 2);
    let top_y = area.y.saturating_add(2);
    let vertical_gap = (area.height / (spine.len() as u16 + 3)).clamp(3, 6);
    for (depth, &node) in spine.iter().enumerate() {
        positions[node] = PositionedNode {
            x: center_x,
            y: top_y.saturating_add(depth as u16 * vertical_gap),
        };
    }

    for (depth, &node) in spine.iter().enumerate() {
        let side_children = children[node]
            .iter()
            .copied()
            .filter(|child| !spine.contains(child))
            .collect::<Vec<_>>();
        if side_children.is_empty() {
            continue;
        }

        let spread = match depth {
            0 => 10,
            1 => 16,
            _ => 12,
        };
        let branch_y = positions[node]
            .y
            .saturating_add(if depth == 0 { 4 } else { 1 });
        let pattern = symmetric_offsets(side_children.len(), spread);
        for (index, child) in side_children.into_iter().enumerate() {
            let offset = pattern[index];
            positions[child] = PositionedNode {
                x: (center_x as i16 + offset)
                    .clamp(area.x.saturating_add(2) as i16, area.x.saturating_add(area.width.saturating_sub(3)) as i16)
                    as u16,
                y: (branch_y as i16 + ((index as i16 % 3) - 1))
                    .clamp(area.y.saturating_add(2) as i16, area.y.saturating_add(area.height.saturating_sub(3)) as i16)
                    as u16,
            };
            assign_subtree_fanout(
                child,
                positions[child],
                offset,
                1,
                &children,
                &spine,
                area,
                &mut positions,
            );
        }
    }

    let mut min_x = u16::MAX;
    let mut max_x = area.x;
    let mut min_y = u16::MAX;
    let mut max_y = area.y;
    for position in &positions {
        min_x = min_x.min(position.x);
        max_x = max_x.max(position.x);
        min_y = min_y.min(position.y);
        max_y = max_y.max(position.y);
    }

    let mut edges = Vec::new();
    for edge in &graph.edges {
        let Some(&source) = index_by_id.get(edge.source.as_str()) else {
            continue;
        };
        let Some(&target) = index_by_id.get(edge.target.as_str()) else {
            continue;
        };
        let points = raster_line(positions[source], positions[target]);
        for &(x, y) in &points {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let bright = source == anchor || target == anchor || spine.windows(2).any(|w| w == [source, target]);
        edges.push(RoutedEdge { points, bright });
    }

    Some(GraphLayout {
        positions,
        edges,
        used_width: max_x.saturating_sub(min_x).saturating_add(1),
        used_height: max_y.saturating_sub(min_y).saturating_add(1),
    })
}

fn build_spine(root: usize, anchor: usize, children: &[Vec<usize>]) -> Vec<usize> {
    let mut path = vec![root];
    if root == anchor {
        append_best_descent(anchor, children, &mut path);
        return path;
    }
    if find_path(root, anchor, children, &mut path) {
        append_best_descent(anchor, children, &mut path);
    }
    path
}

fn find_path(node: usize, target: usize, children: &[Vec<usize>], path: &mut Vec<usize>) -> bool {
    if node == target {
        return true;
    }
    for &child in &children[node] {
        path.push(child);
        if find_path(child, target, children, path) {
            return true;
        }
        path.pop();
    }
    false
}

fn append_best_descent(node: usize, children: &[Vec<usize>], path: &mut Vec<usize>) {
    let mut current = node;
    while let Some(&next) = children[current].iter().max_by_key(|child| children[**child].len()) {
        if path.last().copied() != Some(next) {
            path.push(next);
        }
        current = next;
    }
}

fn assign_subtree_fanout(
    node: usize,
    origin: PositionedNode,
    parent_offset: i16,
    depth: u16,
    children: &[Vec<usize>],
    spine: &[usize],
    area: Rect,
    positions: &mut [PositionedNode],
) {
    let side_children = children[node]
        .iter()
        .copied()
        .filter(|child| !spine.contains(child))
        .collect::<Vec<_>>();
    if side_children.is_empty() {
        return;
    }

    let spread = (8_i16 - depth as i16 * 2).max(4);
    let direction = if parent_offset < 0 { -1 } else { 1 };
    let offsets = symmetric_offsets(side_children.len(), spread as u16);
    for (index, child) in side_children.into_iter().enumerate() {
        let local = offsets[index] / 2;
        positions[child] = PositionedNode {
            x: (origin.x as i16 + direction * spread + local)
                .clamp(area.x.saturating_add(2) as i16, area.x.saturating_add(area.width.saturating_sub(3)) as i16)
                as u16,
            y: (origin.y as i16 + 3 + index as i16)
                .clamp(area.y.saturating_add(2) as i16, area.y.saturating_add(area.height.saturating_sub(3)) as i16)
                as u16,
        };
        assign_subtree_fanout(
            child,
            positions[child],
            parent_offset,
            depth.saturating_add(1),
            children,
            spine,
            area,
            positions,
        );
    }
}

fn symmetric_offsets(count: usize, spread: u16) -> Vec<i16> {
    let mut offsets = Vec::with_capacity(count);
    let pairs = [0_i16, -1, 1, -2, 2, -3, 3, -4, 4];
    for slot in pairs.into_iter().take(count) {
        offsets.push(slot * spread as i16 / 2);
    }
    offsets.sort_unstable();
    offsets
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
        "Field" => 1,
        "Module" => 2,
        _ => 3,
    }
}

fn raster_line(start: PositionedNode, end: PositionedNode) -> Vec<(u16, u16)> {
    let mut points = Vec::new();
    let dx = end.x.abs_diff(start.x);
    let dy = end.y.abs_diff(start.y);
    let sx = if start.x < end.x { 1_i32 } else { -1_i32 };
    let sy = if start.y < end.y { 1_i32 } else { -1_i32 };
    let mut cx = i32::from(start.x);
    let mut cy = i32::from(start.y);
    let mut err = i32::from(dx) - i32::from(dy);

    loop {
        points.push((cx as u16, cy as u16));
        if cx == i32::from(end.x) && cy == i32::from(end.y) {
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

    points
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

fn paint_edges(buffer: &mut Buffer, layout: &GraphLayout) {
    for edge in &layout.edges {
        for pair in edge.points.windows(3) {
            let prev = pair[0];
            let point = pair[1];
            let next = pair[2];
            let ch = edge_glyph(prev, point, next);
            if let Some(cell) = buffer.cell_mut((point.0, point.1)) {
                cell.set_char(ch);
                cell.set_style(Style::default().fg(if edge.bright {
                    Color::Rgb(78, 141, 121)
                } else {
                    Color::Rgb(44, 63, 72)
                }));
            }
        }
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

fn paint_nodes(buffer: &mut Buffer, graph: &PresentationGraph, layout: &GraphLayout) {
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
        if let Some(cell) = buffer.cell_mut((position.x, position.y)) {
            cell.set_char(ch);
            cell.set_style(style);
        }
    }
}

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
        Span::styled(" nave ", Style::default().fg(colors::BG).bg(Color::Rgb(67, 110, 94))),
        Span::styled(
            format!(" {}  ", artifact.seed.label),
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

fn summary_labels(graph: &PresentationGraph) -> (&str, &str, &str) {
    let root = graph
        .nodes
        .iter()
        .find(|node| node.kind == "Module")
        .map(|node| compact_name(&node.label))
        .unwrap_or("root");
    let anchor = graph
        .nodes
        .iter()
        .find(|node| node.role == "anchor")
        .map(|node| compact_name(&node.label))
        .unwrap_or("anchor");
    let leaf = graph
        .nodes
        .iter()
        .find(|node| node.kind == "Field")
        .map(|node| compact_name(&node.label))
        .unwrap_or("leaf");
    (root, anchor, leaf)
}

fn compact_name(label: &str) -> &str {
    label.split(':').next_back().unwrap_or(label)
}
