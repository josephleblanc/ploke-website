use ratatui::{buffer::Buffer, layout::Rect, style::Style};

use crate::ui::chrome::colors;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectorStyle {
    Box,
    Dotted,
    Threaded,
    Ascii,
}

impl ConnectorStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Dotted => "dotted",
            Self::Threaded => "threaded",
            Self::Ascii => "ascii",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum RouteHint {
    Auto,
    HorizontalFirst,
    VerticalFirst,
    Above,
    Below,
}

impl RouteHint {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::HorizontalFirst => "h-first",
            Self::VerticalFirst => "v-first",
            Self::Above => "above",
            Self::Below => "below",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum AnchorSide {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchor {
    pub x: u16,
    pub y: u16,
    pub side: AnchorSide,
}

impl Anchor {
    pub fn offset(self, dx: i16, dy: i16) -> Self {
        Self {
            x: self.x.saturating_add_signed(dx),
            y: self.y.saturating_add_signed(dy),
            side: self.side,
        }
    }

    pub fn rect_edge(rect: Rect, side: AnchorSide) -> Self {
        let x_max = rect.x.saturating_add(rect.width.saturating_sub(1));
        let y_max = rect.y.saturating_add(rect.height.saturating_sub(1));
        let center_x = rect.x.saturating_add(rect.width.saturating_sub(1) / 2);
        let center_y = rect.y.saturating_add(rect.height.saturating_sub(1) / 2);
        match side {
            AnchorSide::Left => Self {
                x: rect.x,
                y: center_y,
                side,
            },
            AnchorSide::Right => Self {
                x: x_max,
                y: center_y,
                side,
            },
            AnchorSide::Top => Self {
                x: center_x,
                y: rect.y,
                side,
            },
            AnchorSide::Bottom => Self {
                x: center_x,
                y: y_max,
                side,
            },
        }
    }

    fn egress_point(self) -> Self {
        match self.side {
            AnchorSide::Left => Self {
                x: self.x.saturating_sub(1),
                ..self
            },
            AnchorSide::Right => Self {
                x: self.x.saturating_add(1),
                ..self
            },
            AnchorSide::Top => Self {
                y: self.y.saturating_sub(1),
                ..self
            },
            AnchorSide::Bottom => Self {
                y: self.y.saturating_add(1),
                ..self
            },
        }
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct AnnotationItem<Id> {
    pub id: Id,
    pub rect: Rect,
}

#[derive(Clone, Debug)]
pub struct AnnotationLink<Target> {
    pub from: Target,
    pub to: Target,
    pub hint: RouteHint,
    pub style: ConnectorStyle,
    pub active: bool,
    pub priority: u16,
}

#[derive(Clone, Debug)]
pub struct AnnotationGraph<Id, Target> {
    pub items: Vec<AnnotationItem<Id>>,
    pub links: Vec<AnnotationLink<Target>>,
    pub blocked: Vec<Rect>,
}

#[derive(Clone, Debug)]
pub struct RoutedAnnotation {
    pub links: Vec<RoutedLink>,
}

#[derive(Clone, Debug)]
pub struct RoutedLink {
    pub path: Vec<Anchor>,
    pub style: ConnectorStyle,
    pub active: bool,
}

pub fn bind_graph<Id: Clone, Target: Clone>(
    graph: &AnnotationGraph<Id, Target>,
    mut resolve: impl FnMut(&Target, &[AnnotationItem<Id>]) -> Option<Anchor>,
) -> AnnotationGraph<Id, Anchor> {
    let mut links = Vec::with_capacity(graph.links.len());
    for link in &graph.links {
        let Some(from) = resolve(&link.from, &graph.items) else {
            continue;
        };
        let Some(to) = resolve(&link.to, &graph.items) else {
            continue;
        };
        links.push(AnnotationLink {
            from,
            to,
            hint: link.hint,
            style: link.style,
            active: link.active,
            priority: link.priority,
        });
    }

    AnnotationGraph {
        items: graph.items.clone(),
        links,
        blocked: graph.blocked.clone(),
    }
}

pub fn route_graph<Id>(surface: Rect, graph: &AnnotationGraph<Id, Anchor>) -> RoutedAnnotation {
    let mut links = graph.links.clone();
    links.sort_by_key(|link| (!link.active, link.priority));

    let mut used_paths: Vec<Vec<Anchor>> = Vec::with_capacity(links.len());
    let mut routed = Vec::with_capacity(links.len());
    for link in links {
        let path = best_path(surface, &graph.blocked, &used_paths, &link);
        used_paths.push(path.clone());
        routed.push(RoutedLink {
            path,
            style: link.style,
            active: link.active,
        });
    }

    RoutedAnnotation { links: routed }
}

pub fn paint_routed(buffer: &mut Buffer, routed: &RoutedAnnotation) {
    for link in &routed.links {
        paint_link(buffer, link);
    }
}

fn best_path(
    surface: Rect,
    blocked: &[Rect],
    used_paths: &[Vec<Anchor>],
    link: &AnnotationLink<Anchor>,
) -> Vec<Anchor> {
    let from_egress = clamp_to_surface(link.from.egress_point(), surface);
    let to_egress = clamp_to_surface(link.to.egress_point(), surface);
    let candidates = candidate_paths(surface, link, from_egress, to_egress);
    let mut best = stitch_paths(
        vec![link.from, from_egress],
        stitch_paths(direct_path(from_egress, to_egress), vec![link.to]),
    );
    let mut best_score = score_path(&best, blocked, used_paths);

    for candidate in candidates {
        let score = score_path(&candidate, blocked, used_paths);
        if score < best_score {
            best = candidate;
            best_score = score;
        }
    }

    best
}

fn candidate_paths(
    surface: Rect,
    link: &AnnotationLink<Anchor>,
    from_egress: Anchor,
    to_egress: Anchor,
) -> Vec<Vec<Anchor>> {
    let from = link.from;
    let to = link.to;
    let mut candidates = Vec::new();

    let wrap = |mid: Vec<Anchor>| {
        stitch_paths(
            vec![from, from_egress],
            stitch_paths(mid, vec![to_egress, to]),
        )
    };

    candidates.push(wrap(direct_path(from_egress, to_egress)));
    candidates.push(wrap(elbow_path(from_egress, to_egress, true)));
    candidates.push(wrap(elbow_path(from_egress, to_egress, false)));

    let left = surface.x.saturating_add(1);
    let right = surface.x.saturating_add(surface.width.saturating_sub(2));
    let mid_x = left.saturating_add(surface.width.saturating_sub(2) / 2);
    let lane_xs = [left, mid_x, right];
    for lane_x in lane_xs {
        candidates.push(wrap(dogleg_vertical_lane(from_egress, to_egress, lane_x)));
    }

    let top = surface.y.saturating_add(1);
    let bottom = surface.y.saturating_add(surface.height.saturating_sub(2));
    let mid_y = top.saturating_add(surface.height.saturating_sub(2) / 2);
    let lane_ys = [top, mid_y, bottom];
    for lane_y in lane_ys {
        candidates.push(wrap(dogleg_horizontal_lane(from_egress, to_egress, lane_y)));
    }

    match link.hint {
        RouteHint::Auto => {}
        RouteHint::HorizontalFirst => {
            candidates.insert(0, wrap(elbow_path(from_egress, to_egress, true)))
        }
        RouteHint::VerticalFirst => {
            candidates.insert(0, wrap(elbow_path(from_egress, to_egress, false)))
        }
        RouteHint::Above => {
            candidates.insert(0, wrap(dogleg_horizontal_lane(from_egress, to_egress, top)))
        }
        RouteHint::Below => candidates.insert(
            0,
            wrap(dogleg_horizontal_lane(from_egress, to_egress, bottom)),
        ),
    }

    candidates
}

fn direct_path(from: Anchor, to: Anchor) -> Vec<Anchor> {
    if from.x == to.x || from.y == to.y {
        line_points(from, to)
    } else {
        elbow_path(from, to, true)
    }
}

fn elbow_path(from: Anchor, to: Anchor, horizontal_first: bool) -> Vec<Anchor> {
    if horizontal_first {
        let mid = Anchor {
            x: to.x,
            y: from.y,
            side: from.side,
        };
        stitch_paths(line_points(from, mid), line_points(mid, to))
    } else {
        let mid = Anchor {
            x: from.x,
            y: to.y,
            side: from.side,
        };
        stitch_paths(line_points(from, mid), line_points(mid, to))
    }
}

fn dogleg_vertical_lane(from: Anchor, to: Anchor, lane_x: u16) -> Vec<Anchor> {
    let mid_a = Anchor {
        x: lane_x,
        y: from.y,
        side: from.side,
    };
    let mid_b = Anchor {
        x: lane_x,
        y: to.y,
        side: from.side,
    };
    stitch_paths(
        stitch_paths(line_points(from, mid_a), line_points(mid_a, mid_b)),
        line_points(mid_b, to),
    )
}

fn dogleg_horizontal_lane(from: Anchor, to: Anchor, lane_y: u16) -> Vec<Anchor> {
    let mid_a = Anchor {
        x: from.x,
        y: lane_y,
        side: from.side,
    };
    let mid_b = Anchor {
        x: to.x,
        y: lane_y,
        side: from.side,
    };
    stitch_paths(
        stitch_paths(line_points(from, mid_a), line_points(mid_a, mid_b)),
        line_points(mid_b, to),
    )
}

fn line_points(from: Anchor, to: Anchor) -> Vec<Anchor> {
    let mut points = Vec::new();
    if from.x == to.x {
        let start = from.y.min(to.y);
        let end = from.y.max(to.y);
        for y in start..=end {
            points.push(Anchor {
                x: from.x,
                y,
                side: from.side,
            });
        }
    } else if from.y == to.y {
        let start = from.x.min(to.x);
        let end = from.x.max(to.x);
        for x in start..=end {
            points.push(Anchor {
                x,
                y: from.y,
                side: from.side,
            });
        }
    } else {
        points.push(from);
        points.push(to);
    }
    points
}

fn stitch_paths(mut a: Vec<Anchor>, mut b: Vec<Anchor>) -> Vec<Anchor> {
    if a.last() == b.first() {
        b.remove(0);
    }
    a.extend(b);
    a
}

fn score_path(path: &[Anchor], blocked: &[Rect], used_paths: &[Vec<Anchor>]) -> i32 {
    let mut score = path.len() as i32;
    for point in path {
        for rect in blocked {
            if rect_contains(*rect, point.x, point.y) {
                score += 1000;
            }
        }
        for used in used_paths {
            if used
                .iter()
                .any(|used_point| used_point.x == point.x && used_point.y == point.y)
            {
                score += 20;
            }
        }
    }

    for triple in path.windows(3) {
        let a = triple[0];
        let b = triple[1];
        let c = triple[2];
        let ab_horizontal = a.y == b.y;
        let bc_horizontal = b.y == c.y;
        if ab_horizontal != bc_horizontal {
            score += 4;
        }
    }

    for segment in path_segments(path) {
        if segment.len <= 1 {
            score += 18;
            if !segment.horizontal {
                score += 14;
            }
        }
    }

    for pair in path_segments(path).windows(2) {
        let first = pair[0];
        let second = pair[1];
        if first.len <= 1 && second.len <= 1 {
            score += 40;
        }
    }

    if let Some(first_turn) = path.windows(3).next() {
        let a = first_turn[0];
        let b = first_turn[1];
        let c = first_turn[2];
        let ab_horizontal = a.y == b.y;
        let bc_horizontal = b.y == c.y;
        if ab_horizontal != bc_horizontal {
            score += 25;
        }
    }

    score
}

#[derive(Clone, Copy)]
struct PathSegment {
    horizontal: bool,
    len: u16,
}

fn path_segments(path: &[Anchor]) -> Vec<PathSegment> {
    let mut segments: Vec<PathSegment> = Vec::new();
    for pair in path.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let horizontal = a.y == b.y;
        let len = if horizontal {
            a.x.abs_diff(b.x)
        } else if a.x == b.x {
            a.y.abs_diff(b.y)
        } else {
            0
        };

        if len == 0 {
            continue;
        }

        if let Some(last) = segments.last_mut() {
            if last.horizontal == horizontal {
                last.len = last.len.saturating_add(len);
                continue;
            }
        }

        segments.push(PathSegment { horizontal, len });
    }
    segments
}

fn clamp_to_surface(anchor: Anchor, surface: Rect) -> Anchor {
    let max_x = surface.x.saturating_add(surface.width.saturating_sub(1));
    let max_y = surface.y.saturating_add(surface.height.saturating_sub(1));
    Anchor {
        x: anchor.x.clamp(surface.x, max_x),
        y: anchor.y.clamp(surface.y, max_y),
        side: anchor.side,
    }
}

fn rect_contains(rect: Rect, x: u16, y: u16) -> bool {
    x >= rect.x
        && x < rect.x.saturating_add(rect.width)
        && y >= rect.y
        && y < rect.y.saturating_add(rect.height)
}

fn paint_link(buffer: &mut Buffer, link: &RoutedLink) {
    let color = if link.active {
        colors::ACCENT
    } else {
        colors::BORDER
    };

    for (index, point) in link.path.iter().enumerate() {
        let prev = index.checked_sub(1).and_then(|i| link.path.get(i));
        let next = link.path.get(index + 1);
        let mut ch = glyph_for(link.style, prev.copied(), *point, next.copied());
        if prev.is_none()
            && buffer
                .cell((point.x, point.y))
                .is_some_and(|cell| cell.symbol() != " ")
        {
            ch = endpoint_glyph(link.style);
        }
        if let Some(cell) = buffer.cell_mut((point.x, point.y)) {
            cell.set_style(Style::default().fg(color));
            cell.set_char(ch);
        }
    }
}

fn endpoint_glyph(style: ConnectorStyle) -> char {
    match style {
        ConnectorStyle::Box => '•',
        ConnectorStyle::Dotted => '◦',
        ConnectorStyle::Threaded => '◆',
        ConnectorStyle::Ascii => '+',
    }
}

fn glyph_for(
    style: ConnectorStyle,
    prev: Option<Anchor>,
    point: Anchor,
    next: Option<Anchor>,
) -> char {
    let left = prev.is_some_and(|p| p.y == point.y && p.x < point.x)
        || next.is_some_and(|p| p.y == point.y && p.x < point.x);
    let right = prev.is_some_and(|p| p.y == point.y && p.x > point.x)
        || next.is_some_and(|p| p.y == point.y && p.x > point.x);
    let up = prev.is_some_and(|p| p.x == point.x && p.y < point.y)
        || next.is_some_and(|p| p.x == point.x && p.y < point.y);
    let down = prev.is_some_and(|p| p.x == point.x && p.y > point.y)
        || next.is_some_and(|p| p.x == point.x && p.y > point.y);

    let is_endpoint = prev.is_none() || next.is_none();
    if is_endpoint {
        return match style {
            ConnectorStyle::Box => '●',
            ConnectorStyle::Dotted => '◦',
            ConnectorStyle::Threaded => '◆',
            ConnectorStyle::Ascii => '>',
        };
    }

    match style {
        ConnectorStyle::Box => glyph_box(left, right, up, down),
        ConnectorStyle::Dotted => {
            if up || down {
                '⋮'
            } else {
                '·'
            }
        }
        ConnectorStyle::Threaded => {
            if up || down {
                '╎'
            } else {
                '╌'
            }
        }
        ConnectorStyle::Ascii => {
            if (left || right) && (up || down) {
                '+'
            } else if up || down {
                '|'
            } else {
                '-'
            }
        }
    }
}

fn glyph_box(left: bool, right: bool, up: bool, down: bool) -> char {
    match (left, right, up, down) {
        (true, true, false, false) => '─',
        (false, false, true, true) => '│',
        (false, true, false, true) => '┌',
        (true, false, false, true) => '┐',
        (false, true, true, false) => '└',
        (true, false, true, false) => '┘',
        (true, true, true, false) => '┴',
        (true, true, false, true) => '┬',
        (false, true, true, true) => '├',
        (true, false, true, true) => '┤',
        (true, true, true, true) => '┼',
        _ => '•',
    }
}
