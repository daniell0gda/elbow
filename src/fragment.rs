//! Combined fragments of a sequence: `alt`, `opt`, `loop` and `par` frames around a run of messages. The
//! operator sits in a tab at the top left, the guard under it, and a dashed divider opens a second region.
//! Each frame adds rows of room above its first message, above its split and below its last message, so
//! no message label meets a tab, a guard or a divider.

use crate::figure::{Anchor, Figure, Paint, Text, Tone};
use crate::geom::{Point, Rect};
use crate::label::LABEL_SIZE;
use crate::scene::{EdgeInput, SceneEdge};
use crate::spec::{FrameKind, FrameSpec};
use crate::text::mono_width;

const HEAD_ROOM: f64 = 40.0;
const SPLIT_ROOM: f64 = 28.0;
const FOOT_ROOM: f64 = 36.0;
const HEAD: f64 = 56.0;
const SPLIT_HEAD: f64 = 40.0;
const FOOT: f64 = 28.0;
const PAD: f64 = 16.0;
const NEST_PAD: f64 = 8.0;
const TAB_HEIGHT: f64 = 16.0;
const TAB_BASELINE: f64 = 11.0;
const TAB_TRACKING: f64 = 0.12;
const GUARD_INSET: f64 = 12.0;
const GUARD_DROP: f64 = 12.0;
const GUARD_TRACKING: f64 = 0.04;
const GUARD_MASK: f64 = 2.0;
const DIVIDER_INSET: f64 = 8.0;
const FRAME_FILL: Tone = Tone::Wash(0.02);
const FRAME_STROKE: Tone = Tone::Wash(0.22);
const DIVIDER_STROKE: Tone = Tone::Wash(0.20);

/// A frame resolved to message rows: `first` to `last`, and the first row and guard of a second region.
pub struct Fragment {
    kind: FrameKind,
    guard: String,
    first: usize,
    last: usize,
    split: Option<(usize, String)>,
}

impl Fragment {
    fn rows(&self) -> usize {
        self.last - self.first
    }

    fn splits_at(&self, row: usize) -> bool {
        self.split.as_ref().is_some_and(|(at, _)| *at == row)
    }

    fn room_before(&self, row: usize) -> f64 {
        let opens = if self.first == row { HEAD_ROOM } else { 0.0 };
        let splits = if self.splits_at(row) { SPLIT_ROOM } else { 0.0 };
        let closed = if self.last + 1 == row { FOOT_ROOM } else { 0.0 };
        opens + splits + closed
    }

    fn tab_width(&self) -> f64 {
        mono_width(self.kind.name(), LABEL_SIZE, TAB_TRACKING) + 2.0 * DIVIDER_INSET
    }

    fn heading_width(&self) -> f64 {
        let split_guard = self.split.as_ref().map_or(0.0, |(_, guard)| guard_width(guard));
        self.tab_width().max(guard_width(&self.guard)).max(split_guard) + 2.0 * GUARD_INSET
    }
}

/// The frames of `specs` whose messages exist, by row. A frame names its messages by edge id; an unknown id
/// drops the frame, and a split outside the frame drops the split.
pub fn resolve(specs: &[FrameSpec], messages: &[EdgeInput]) -> Vec<Fragment> {
    let row = |id: &str| messages.iter().position(|message| message.id == id);
    specs
        .iter()
        .filter_map(|spec| {
            let start = row(&spec.first)?;
            let end = if spec.last.is_empty() { start } else { row(&spec.last)? };
            let (first, last) = (start.min(end), start.max(end));
            let split = row(&spec.split).filter(|at| (first + 1..=last).contains(at)).map(|at| (at, split_guard(spec)));
            Some(Fragment { kind: spec.kind, guard: spec.label.clone(), first, last, split })
        })
        .collect()
}

fn split_guard(spec: &FrameSpec) -> String {
    if spec.split_label.is_empty() && spec.kind == FrameKind::Alt {
        "else".to_string()
    } else {
        spec.split_label.clone()
    }
}

/// The y of each of `count` message rows: `step` apart from `first_y`, plus the room the frames need.
pub fn row_positions(fragments: &[Fragment], count: usize, first_y: f64, step: f64) -> Vec<f64> {
    let mut rows = Vec::with_capacity(count);
    let mut y = first_y - step;
    for row in 0..count {
        y += step + fragments.iter().map(|fragment| fragment.room_before(row)).sum::<f64>();
        rows.push(y);
    }
    rows
}

/// The figures of the frames: the areas go under the activation bars, the tabs and guards over them.
#[derive(Default)]
pub struct Frames {
    pub under: Vec<Figure>,
    pub over: Vec<Figure>,
}

/// The figures of every frame, outer frames first.
pub fn draw(fragments: &[Fragment], rows: &[f64], edges: &[SceneEdge]) -> Frames {
    let mut order: Vec<usize> = (0..fragments.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(fragments[index].rows()));
    let mut frames = Frames::default();
    for index in order {
        add_frame(&mut frames, fragments, index, rows, edges);
    }
    frames
}

/// True when `outer` holds `inner`: a longer run around it, or the same run listed earlier.
fn holds(fragments: &[Fragment], outer: usize, inner: usize) -> bool {
    let (a, b) = (&fragments[outer], &fragments[inner]);
    let around = a.first <= b.first && b.last <= a.last;
    around && (a.rows() > b.rows() || (a.rows() == b.rows() && outer < inner))
}

fn frame_rect(fragments: &[Fragment], index: usize, rows: &[f64], edges: &[SceneEdge]) -> Rect {
    let fragment = &fragments[index];
    let inner: Vec<&Fragment> = (0..fragments.len()).filter(|&other| holds(fragments, index, other)).map(|other| &fragments[other]).collect();
    let pad = PAD + inner.iter().map(|_| NEST_PAD).sum::<f64>();
    let head = HEAD + inner.iter().filter(|other| other.first == fragment.first).map(|_| HEAD_ROOM).sum::<f64>();
    let foot = FOOT + inner.iter().filter(|other| other.last == fragment.last).map(|_| FOOT_ROOM).sum::<f64>();
    let (low, high) = horizontal_span(&edges[fragment.first..=fragment.last]);
    let left = low - pad;
    let right = (high + pad).max(left + fragment.heading_width());
    let top = rows[fragment.first] - head;
    Rect::new(left, top, right - left, rows[fragment.last] + foot - top)
}

fn horizontal_span(edges: &[SceneEdge]) -> (f64, f64) {
    let points = edges.iter().flat_map(|edge| edge.points.iter().map(|point| (point.x, point.x)));
    let labels = edges.iter().flat_map(SceneEdge::texts).map(|text| (text.rect.x, text.rect.right()));
    points.chain(labels).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), (left, right)| (low.min(left), high.max(right)))
}

fn add_frame(frames: &mut Frames, fragments: &[Fragment], index: usize, rows: &[f64], edges: &[SceneEdge]) {
    let fragment = &fragments[index];
    let rect = frame_rect(fragments, index, rows, edges);
    let tab = Rect::new(rect.x, rect.y, fragment.tab_width(), TAB_HEIGHT);
    let operator = Text::mono(Point::new(tab.cx(), tab.y + TAB_BASELINE), fragment.kind.name(), LABEL_SIZE).tracking(TAB_TRACKING);
    frames.under.push(Figure::rect(rect, 4.0, Paint::shape(FRAME_FILL, FRAME_STROKE, 1.0)));
    frames.over.push(Figure::rect(tab, 2.0, Paint::shape(Tone::Paper, FRAME_STROKE, 1.0)));
    frames.over.push(Figure::Text(operator));
    frames.over.extend(guard(&fragment.guard, rect.x, tab.bottom() + GUARD_DROP));
    if let Some((at, split_guard)) = &fragment.split {
        let y = rows[*at] - SPLIT_HEAD;
        let paint = Paint::line(DIVIDER_STROKE, 1.0).dashed("4,3");
        frames.under.push(Figure::line(Point::new(rect.x + DIVIDER_INSET, y), Point::new(rect.right() - DIVIDER_INSET, y), paint));
        frames.over.extend(guard(split_guard, rect.x, y + GUARD_DROP + 2.0));
    }
}

fn guard_text(guard: &str) -> String {
    format!("[{}]", guard.trim_start_matches('[').trim_end_matches(']'))
}

fn guard_width(guard: &str) -> f64 {
    if guard.is_empty() {
        0.0
    } else {
        mono_width(&guard_text(guard), LABEL_SIZE, GUARD_TRACKING)
    }
}

/// The guard text on a paper mask, so a lifeline or an activation bar does not run through it.
fn guard(guard: &str, left: f64, baseline: f64) -> Vec<Figure> {
    if guard.is_empty() {
        return Vec::new();
    }
    let text = Text::mono(Point::new(left + GUARD_INSET, baseline), guard_text(guard), LABEL_SIZE).anchor(Anchor::Start).tracking(GUARD_TRACKING);
    vec![Figure::rect(text.bounds().inflate(GUARD_MASK), 2.0, Paint::filled(Tone::Paper)), Figure::Text(text)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure::Figure;
    use crate::params::Params;
    use crate::scene::{build, Scene};
    use crate::spec::View;

    fn token_refresh() -> View {
        serde_json::from_str(include_str!("../tests/token-refresh.json")).expect("fixture parses")
    }

    fn with_frames(frames: serde_json::Value) -> View {
        View { frames: serde_json::from_value(frames).expect("frames parse"), ..token_refresh() }
    }

    fn frame_rects(scene: &Scene) -> Vec<Rect> {
        scene
            .decor
            .iter()
            .filter_map(|figure| match figure {
                Figure::Rect { rect, paint, .. } if paint.fill == FRAME_FILL => Some(*rect),
                _ => None,
            })
            .collect()
    }

    fn overlay_texts(scene: &Scene) -> Vec<String> {
        scene.overlay.iter().filter_map(|figure| if let Figure::Text(text) = figure { Some(text.text.clone()) } else { None }).collect()
    }

    fn edge<'a>(scene: &'a Scene, id: &str) -> &'a SceneEdge {
        scene.edges.iter().find(|edge| edge.id == id).expect("a drawn message")
    }

    fn inside(rect: &Rect, other: &Rect) -> bool {
        other.x > rect.x && other.right() < rect.right() && other.y > rect.y && other.bottom() < rect.bottom()
    }

    #[test]
    fn a_frame_holds_its_messages_and_their_labels_and_nothing_else() {
        let scene = build(&token_refresh(), &Params::default());
        let frame = frame_rects(&scene)[0];
        for id in ["valid", "select", "rows", "expired", "denied", "refresh", "token"] {
            let message = edge(&scene, id);
            assert!(message.points.iter().all(|point| point.y > frame.y && point.y < frame.bottom()), "{id}");
            assert!(message.texts().all(|text| inside(&frame, &text.rect)), "{id}");
        }
        for id in ["get", "check", "orders"] {
            let message = edge(&scene, id);
            assert!(message.points.iter().all(|point| point.y < frame.y || point.y > frame.bottom()), "{id}");
            assert!(message.texts().all(|text| !text.rect.overlaps(&frame)), "{id}");
        }
    }

    #[test]
    fn a_frame_spans_only_the_lifelines_of_its_messages() {
        let scene = build(&with_frames(serde_json::json!([{"kind": "opt", "first": "denied", "last": "token"}])), &Params::default());
        let frame = frame_rects(&scene)[0];
        let centre = |id: &str| scene.nodes.iter().find(|node| node.id == id).expect("a node").rect.cx();
        assert!(frame.x < centre("client") && frame.right() > centre("auth"));
        assert!(frame.right() < centre("db"));
    }

    #[test]
    fn an_alt_divides_its_regions_and_guards_the_second_with_else() {
        let scene = build(&with_frames(serde_json::json!([{"kind": "alt", "label": "ok", "first": "valid", "last": "token", "split": "expired"}])), &Params::default());
        assert!(overlay_texts(&scene).contains(&"[ok]".to_string()));
        assert!(overlay_texts(&scene).contains(&"[else]".to_string()));
        let divider = scene.decor.iter().find_map(|figure| match figure {
            Figure::Line { points, paint, .. } if paint.stroke == DIVIDER_STROKE => Some(points[0].y),
            _ => None,
        });
        let divider = divider.expect("a divider");
        assert!(divider > edge(&scene, "rows").points[0].y && divider < edge(&scene, "expired").label.as_ref().expect("a label").rect.y);
    }

    #[test]
    fn every_operator_names_its_tab() {
        for (kind, name) in [("opt", "OPT"), ("alt", "ALT"), ("loop", "LOOP"), ("par", "PAR")] {
            let scene = build(&with_frames(serde_json::json!([{"kind": kind, "first": "select", "last": "rows"}])), &Params::default());
            assert!(overlay_texts(&scene).contains(&name.to_string()), "{kind}");
        }
    }

    #[test]
    fn a_frame_with_an_unknown_message_or_split_drops_only_what_it_cannot_find() {
        let scene = build(&with_frames(serde_json::json!([{"first": "nope"}, {"kind": "alt", "first": "select", "last": "rows", "split": "token"}])), &Params::default());
        assert_eq!(frame_rects(&scene).len(), 1);
        assert!(!overlay_texts(&scene).contains(&"[else]".to_string()));
    }

    #[test]
    fn a_nested_frame_sits_inside_its_outer_frame_below_its_heading() {
        let frames = serde_json::json!([{"kind": "loop", "label": "each page", "first": "valid", "last": "token"}, {"kind": "opt", "label": "cached", "first": "valid", "last": "rows"}]);
        let scene = build(&with_frames(frames), &Params::default());
        let rects = frame_rects(&scene);
        let (outer, inner) = (rects[0], rects[1]);
        assert!(inside(&outer, &inner), "{outer:?} {inner:?}");
        assert!(inner.y - outer.y >= HEAD_ROOM);
    }

    #[test]
    fn without_frames_the_rows_are_one_step_apart() {
        assert_eq!(row_positions(&[], 3, 100.0, 40.0), vec![100.0, 140.0, 180.0]);
    }

    #[test]
    fn a_frame_opens_room_above_its_first_message_and_below_its_last() {
        let fragment = Fragment { kind: FrameKind::Opt, guard: String::new(), first: 1, last: 1, split: None };
        assert_eq!(row_positions(&[fragment], 3, 100.0, 40.0), vec![100.0, 140.0 + HEAD_ROOM, 180.0 + HEAD_ROOM + FOOT_ROOM]);
    }
}
