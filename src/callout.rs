//! Callouts: the `note` of a node or edge as an italic serif aside in the margin, with a dashed leader and a
//! landing dot on what it explains. Each callout takes the side of the diagram where its straight leader
//! meets the fewest nodes, edges, labels, lifelines and earlier callouts, and the canvas grows on that side.
//! Callouts are figures, not connectors, so they never take part in the connector rules.

use crate::check::too_close_parallel;
use crate::figure::{Anchor, Figure, Font, Paint, Text, Tone};
use crate::geom::{segments, Point, Rect, Segment};
use crate::scene::{Scene, MARGIN};
use crate::spec::View;

const SIZE: f64 = 14.0;
const LINE: f64 = 18.0;
const WRAP: usize = 28;
const GAP: f64 = 28.0;
const TEXT_GAP: f64 = 6.0;
const CLEARANCE: f64 = 6.0;
const DOT: f64 = 2.0;
const MAX_BOW: f64 = 10.0;
const DASH: &str = "4,3";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Right,
    Top,
    Bottom,
    Left,
}

const SIDES: [Side; 4] = [Side::Right, Side::Top, Side::Bottom, Side::Left];

/// What a note explains: a node or an edge of the scene, by index.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Node(usize),
    Edge(usize),
}

struct Note {
    owner: Owner,
    target: Rect,
    lines: Vec<String>,
    focal: bool,
}

/// A note placed on one side: the leader from the target to the text, and the text block.
struct Placement {
    side: Side,
    leader: Segment,
    block: Rect,
}

/// Adds a callout for every node and edge of `view` with a note, and grows the canvas to hold them.
pub fn add(mut scene: Scene, view: &View) -> Scene {
    let mut placed: Vec<Rect> = Vec::new();
    for note in notes(&scene, view) {
        let extent = scene.extent();
        let Some(best) = SIDES.into_iter().map(|side| place(&note, side, &extent)).min_by_key(|placement| conflicts(&scene, &note, placement, &placed))
        else {
            continue;
        };
        scene.width = scene.width.max(best.block.right() + MARGIN);
        scene.height = scene.height.max(best.block.bottom() + MARGIN);
        placed.push(best.block);
        scene.overlay.extend(figures(&note, &best));
    }
    scene
}

fn notes(scene: &Scene, view: &View) -> Vec<Note> {
    let nodes = view.nodes.iter().filter(|spec| !spec.note.trim().is_empty()).filter_map(|spec| {
        let index = scene.nodes.iter().position(|node| node.id == spec.id)?;
        Some(Note { owner: Owner::Node(index), target: scene.nodes[index].rect, lines: wrapped(&spec.note), focal: spec.focal })
    });
    let edges = view.edges.iter().filter(|spec| !spec.note.trim().is_empty()).filter_map(|spec| {
        let id = spec.drawn_id();
        let index = scene.edges.iter().position(|edge| edge.id == id)?;
        Some(Note { owner: Owner::Edge(index), target: edge_target(scene, index), lines: wrapped(&spec.note), focal: spec.focal })
    });
    nodes.chain(edges).collect()
}

/// The edge's label, or the middle of its longest run when it has none.
fn edge_target(scene: &Scene, index: usize) -> Rect {
    let edge = &scene.edges[index];
    if let Some(label) = &edge.label {
        return label.rect;
    }
    let longest = segments(&edge.points).into_iter().max_by(|a, b| a.length().total_cmp(&b.length()));
    let middle = longest.map_or(Point::new(0.0, 0.0), |segment| segment.mid());
    Rect::new(middle.x, middle.y, 0.0, 0.0)
}

fn wrapped(note: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in note.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= WRAP => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

fn line_text(line: &str) -> Text {
    Text { font: Font::Serif, italic: true, ..Text::sans(Point::new(0.0, 0.0), line, SIZE) }
}

fn block_size(note: &Note) -> (f64, f64) {
    let width = note.lines.iter().map(|line| line_text(line).width()).fold(0.0, f64::max);
    (width, block_height(note.lines.len()))
}

fn block_height(lines: usize) -> f64 {
    (1..lines).map(|_| LINE).sum::<f64>() + SIZE * 1.25
}

fn place(note: &Note, side: Side, extent: &Rect) -> Placement {
    let (width, height) = block_size(note);
    let target = note.target;
    let middle = Point::new(target.cx(), target.y + target.h / 2.0);
    let (from, to, block) = match side {
        Side::Right => {
            let x = extent.right() + GAP;
            (Point::new(target.right(), middle.y), Point::new(x - TEXT_GAP, middle.y), Rect::new(x, middle.y - height / 2.0, width, height))
        }
        Side::Left => {
            let x = extent.x - GAP;
            (Point::new(target.x, middle.y), Point::new(x + TEXT_GAP, middle.y), Rect::new(x - width, middle.y - height / 2.0, width, height))
        }
        Side::Top => {
            let y = extent.y - GAP;
            (Point::new(middle.x, target.y), Point::new(middle.x, y + TEXT_GAP), Rect::new(middle.x - width / 2.0, y - height, width, height))
        }
        Side::Bottom => {
            let y = extent.bottom() + GAP;
            (Point::new(middle.x, target.bottom()), Point::new(middle.x, y - TEXT_GAP), Rect::new(middle.x - width / 2.0, y, width, height))
        }
    };
    Placement { side, leader: Segment::new(from, to), block }
}

/// How many things the leader of `placement` would meet: the cost of putting the note on that side.
fn conflicts(scene: &Scene, note: &Note, placement: &Placement, placed: &[Rect]) -> usize {
    let leader = &placement.leader;
    let near = |rect: &Rect| rect.distance_to(leader) < CLEARANCE;
    let nodes = scene.nodes.iter().enumerate().filter(|(index, node)| note.owner != Owner::Node(*index) && near(&node.rect)).count();
    let others = scene.edges.iter().enumerate().filter(|(index, _)| note.owner != Owner::Edge(*index)).map(|(_, edge)| edge);
    let edges = others.clone().filter(|edge| segments(&edge.points).iter().any(|segment| meets(leader, segment))).count();
    let labels = others.flat_map(|edge| edge.texts()).filter(|text| near(&text.rect)).count();
    let lifelines = scene.lifelines.iter().filter(|lifeline| meets(leader, lifeline)).count();
    let decor = scene.decor.iter().filter_map(rect_of).filter(|rect| rect.crossed_by(leader)).count();
    let callouts = placed.iter().filter(|rect| near(rect) || rect.overlaps(&placement.block)).count();
    nodes + edges + labels + lifelines + decor + callouts
}

fn meets(leader: &Segment, other: &Segment) -> bool {
    leader.crossing(other).is_some() || too_close_parallel(leader, other)
}

fn rect_of(figure: &Figure) -> Option<Rect> {
    match figure {
        Figure::Rect { rect, .. } => Some(*rect),
        _ => None,
    }
}

fn figures(note: &Note, placement: &Placement) -> Vec<Figure> {
    let (ink, leader_tone) = if note.focal { (Tone::Accent, Tone::AccentWash(0.5)) } else { (Tone::Ink, Tone::Wash(0.4)) };
    let Segment { a: from, b: to } = placement.leader;
    let bow = (placement.leader.length() / 6.0).min(MAX_BOW);
    let control = if placement.leader.is_horizontal() {
        Point::new((from.x + to.x) / 2.0, from.y - bow)
    } else {
        Point::new(from.x + bow, (from.y + to.y) / 2.0)
    };
    let mut figures = vec![
        Figure::Curve { from, control, to, paint: Paint::line(leader_tone, 1.0).dashed(DASH) },
        Figure::circle(from, DOT, Paint::filled(ink)),
    ];
    figures.extend(text_lines(note, placement, ink));
    figures
}

fn text_lines(note: &Note, placement: &Placement, ink: Tone) -> Vec<Figure> {
    let block = placement.block;
    let (x, anchor) = match placement.side {
        Side::Right => (block.x, Anchor::Start),
        Side::Left => (block.right(), Anchor::End),
        Side::Top | Side::Bottom => (block.cx(), Anchor::Middle),
    };
    let mut baseline = block.y + SIZE;
    let mut figures = Vec::with_capacity(note.lines.len());
    for line in &note.lines {
        let text = line_text(line);
        figures.push(Figure::Text(Text { at: Point::new(x, baseline), anchor, tone: ink, ..text }));
        baseline += LINE;
    }
    figures
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Params;
    use crate::scene::build;
    use crate::{render, View};

    fn view(json: &str) -> View {
        serde_json::from_str(json).expect("fixture parses")
    }

    fn token_refresh() -> View {
        view(include_str!("../tests/token-refresh.json"))
    }

    fn leaders(scene: &Scene) -> Vec<(Segment, Option<&'static str>)> {
        scene
            .overlay
            .iter()
            .filter_map(|figure| match figure {
                Figure::Curve { from, to, paint, .. } => Some((Segment::new(*from, *to), paint.dash)),
                _ => None,
            })
            .collect()
    }

    fn callout_texts(scene: &Scene) -> Vec<&Text> {
        scene.overlay.iter().filter_map(|figure| if let Figure::Text(text) = figure { Some(text) } else { None }).filter(|text| text.font == Font::Serif).collect()
    }

    #[test]
    fn a_note_becomes_an_italic_serif_aside_with_a_dashed_leader() {
        let scene = build(&token_refresh(), &Params::default());
        let texts: Vec<&str> = callout_texts(&scene).iter().filter(|text| text.italic).map(|text| text.text.as_str()).collect();
        assert_eq!(texts, vec!["tokens live 15 minutes", "the client retries once"]);
        assert!(leaders(&scene).iter().all(|(_, dash)| *dash == Some(DASH)));
    }

    #[test]
    fn a_leader_runs_through_no_node_and_meets_no_edge() {
        let scene = build(&token_refresh(), &Params::default());
        assert_eq!(leaders(&scene).len(), 2);
        for (leader, _) in leaders(&scene) {
            assert!(scene.nodes.iter().all(|node| !node.rect.crossed_by(&leader)), "{leader:?}");
            assert!(scene.edges.iter().all(|edge| segments(&edge.points).iter().all(|segment| !meets(&leader, segment))), "{leader:?}");
        }
    }

    #[test]
    fn a_callout_takes_a_free_side_and_the_canvas_grows_to_hold_it() {
        let mut backend = view(include_str!("../tests/backend.json"));
        let plain = build(&backend, &Params::default());
        let last = backend.nodes.len() - 1;
        backend.nodes[last].note = "sends every receipt".to_string();
        let noted = build(&backend, &Params::default());
        let text = callout_texts(&noted)[0].bounds();
        assert!(noted.nodes.iter().all(|node| !node.rect.overlaps(&text)));
        assert!(noted.width * noted.height > plain.width * plain.height);
        assert!(text.right() <= noted.width && text.bottom() <= noted.height && text.x >= 0.0 && text.y >= 0.0);
    }

    #[test]
    fn notes_break_into_short_lines_at_spaces() {
        let lines = wrapped("the client retries the refresh once and then signs the user out");
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|line| line.chars().count() <= WRAP));
        assert_eq!(lines.join(" "), "the client retries the refresh once and then signs the user out");
    }

    #[test]
    fn callouts_on_every_reference_break_no_connector_rule() {
        let references = [
            include_str!("../tests/backend.json"),
            include_str!("../tests/login.json"),
            include_str!("../tests/order.json"),
            include_str!("../tests/er.json"),
            include_str!("../tests/nested.json"),
            include_str!("../tests/hiring.json"),
            include_str!("../tests/dependency.json"),
        ];
        for json in references {
            let mut noted = view(json);
            noted.nodes[0].note = "the first thing to read".to_string();
            noted.edges[0].note = "and the first call".to_string();
            let rendered = render(&noted, &Params::default());
            assert!(rendered.report.violations.is_empty(), "{}: {:#?}", noted.title, rendered.report.violations);
            assert!(rendered.svg.contains("font-style=\"italic\""), "{}", noted.title);
        }
    }
}
