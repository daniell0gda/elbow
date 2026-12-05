//! The standalone HTML page around a rendered diagram: the diagram-design header, and a viewer that pans,
//! zooms and focuses the diagram with inline script. Without script the page shows the plain diagram.

use serde::Serialize;

use crate::node::name_and_sublabel;
use crate::params::Theme;
use crate::spec::View;
use crate::svg::{escape, palette};
use crate::Rendered;

const FONTS_URL: &str = "https://fonts.googleapis.com/css2?family=Instrument+Serif&family=Geist:wght@400;500;600&family=Geist+Mono:wght@400;500;600&display=swap";
const VIEWER_STYLE: &str = include_str!("page.css");
const VIEWER_SCRIPT: &str = include_str!("page.js");

#[derive(Serialize)]
struct NodeLink<'a> {
    id: &'a str,
    label: String,
    sublabel: Option<String>,
}

#[derive(Serialize)]
struct EdgeLink<'a> {
    id: String,
    source: &'a str,
    target: &'a str,
    label: &'a str,
}

#[derive(Serialize)]
struct GroupLink<'a> {
    id: &'a str,
    label: &'a str,
    members: &'a [String],
}

/// What the viewer needs to know about the drawn elements: names for the tooltip and which edges touch
/// which nodes.
#[derive(Serialize)]
struct Links<'a> {
    nodes: Vec<NodeLink<'a>>,
    edges: Vec<EdgeLink<'a>>,
    groups: Vec<GroupLink<'a>>,
}

impl<'a> Links<'a> {
    fn of(view: &'a View) -> Links<'a> {
        let nodes = view
            .nodes
            .iter()
            .map(|node| {
                let (label, sublabel) = name_and_sublabel(&node.label);
                NodeLink { id: &node.id, label, sublabel }
            })
            .collect();
        let edges = view
            .edges
            .iter()
            .map(|edge| EdgeLink { id: edge.drawn_id(), source: &edge.source, target: &edge.target, label: &edge.label })
            .collect();
        let groups = view.groups.iter().map(|group| GroupLink { id: &group.id, label: &group.label, members: &group.members }).collect();
        Links { nodes, edges, groups }
    }

    fn script_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string()).replace("</", "<\\/")
    }
}

/// A standalone HTML page around a rendered diagram, with the diagram-design header. Its inline script
/// adds pan and zoom, hover and click focus, keyboard focus and a tooltip; it loads nothing else.
pub fn page(view: &View, rendered: &Rendered, theme: Theme) -> String {
    let colours = palette(theme);
    let title = if view.title.is_empty() { format!("Diagram {}", view.number) } else { view.title.clone() };
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<link href="{FONTS_URL}" rel="stylesheet">
<style>
:root {{ --paper: {paper}; --ink: {ink}; --muted: {muted}; --link: {link}; --point: {point}; --box: {box_fill}; --rule: rgba({wash},0.18); }}
*, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
body {{ background: var(--paper); color: var(--ink); font-family: 'Geist', system-ui, sans-serif; padding: 3rem 2rem; }}
.frame {{ max-width: 1400px; margin: 0 auto; }}
.eyebrow {{ font-family: 'Geist Mono', ui-monospace, monospace; font-size: 0.66rem; font-weight: 500; letter-spacing: 0.18em; text-transform: uppercase; color: var(--muted); margin-bottom: 0.5rem; }}
h1 {{ font-family: 'Instrument Serif', serif; font-size: 2rem; font-weight: 400; letter-spacing: -0.02em; line-height: 1.15; margin-bottom: 1.5rem; }}
svg {{ display: block; max-width: 100%; height: auto; }}
{VIEWER_STYLE}</style>
</head>
<body>
<div class="frame">
<p class="eyebrow">Diagram {number} · {kind}</p>
<h1>{escaped}</h1>
<div class="viewer">
<div class="viewer-tools" role="toolbar" aria-label="Diagram view" hidden>
<button type="button" data-zoom="in" aria-label="Zoom in" title="Zoom in (+)">+</button>
<button type="button" data-zoom="out" aria-label="Zoom out" title="Zoom out (-)">&#8722;</button>
<button type="button" data-zoom="fit" aria-label="Fit to view" title="Fit to view (0)">Fit</button>
<span class="viewer-hint">Scroll to zoom · drag to pan · click to focus · Esc to clear</span>
</div>
<div class="viewer-stage">
{svg}
</div>
<div class="viewer-tip" role="tooltip" hidden></div>
</div>
</div>
<script type="application/json" id="elbow-links">{links}</script>
<script>
{VIEWER_SCRIPT}</script>
</body>
</html>
"#,
        title = escape(&title),
        escaped = escape(&title),
        paper = colours.paper,
        ink = colours.ink,
        muted = colours.muted,
        link = colours.link,
        point = colours.point,
        box_fill = colours.box_fill,
        wash = colours.wash,
        number = view.number,
        kind = view.kind.name(),
        svg = rendered.svg,
        links = Links::of(view).script_json(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{render, Params};

    fn view(json: &str) -> View {
        serde_json::from_str(json).expect("fixture parses")
    }

    fn links_json(html: &str) -> serde_json::Value {
        let start = html.find(r#"id="elbow-links">"#).expect("the links script") + r#"id="elbow-links">"#.len();
        let end = start + html[start..].find("</script>").expect("its end");
        serde_json::from_str(&html[start..end]).expect("valid JSON")
    }

    #[test]
    fn the_page_holds_the_unchanged_svg() {
        let backend = view(include_str!("../tests/backend.json"));
        let rendered = render(&backend, &Params::default());
        assert!(page(&backend, &rendered, Theme::Light).contains(&rendered.svg));
    }

    #[test]
    fn the_page_loads_no_script_or_style_from_elsewhere() {
        let backend = view(include_str!("../tests/backend.json"));
        let html = page(&backend, &render(&backend, &Params::default()), Theme::Light);
        assert!(!html.contains("<script src"));
        assert_eq!(html.matches("<link ").count(), 1, "only the font stylesheet");
        assert!(!VIEWER_SCRIPT.contains("http"));
        assert!(!VIEWER_STYLE.contains("url("));
    }

    #[test]
    fn the_viewer_knows_which_edges_touch_each_node() {
        let backend = view(include_str!("../tests/backend.json"));
        let links = links_json(&page(&backend, &render(&backend, &Params::default()), Theme::Light));
        assert_eq!(links["nodes"].as_array().map(Vec::len), Some(backend.nodes.len()));
        assert_eq!(links["edges"].as_array().map(Vec::len), Some(backend.edges.len()));
        let first = &backend.edges[0];
        assert_eq!(links["edges"][0]["id"], first.drawn_id());
        assert_eq!(links["edges"][0]["source"], first.source.as_str());
    }

    #[test]
    fn the_tooltip_shows_the_name_and_the_sublabel_apart() {
        let login = view(include_str!("../tests/login.json"));
        let links = links_json(&page(&login, &render(&login, &Params::default()), Theme::Light));
        let (name, sublabel) = name_and_sublabel(&login.nodes[0].label);
        assert_eq!(links["nodes"][0]["label"], name.as_str());
        assert_eq!(links["nodes"][0]["sublabel"].as_str(), sublabel.as_deref());
    }

    #[test]
    fn a_label_cannot_close_the_links_script() {
        let mut backend = view(include_str!("../tests/backend.json"));
        backend.edges[0].label = "</script><script>alert(1)".to_string();
        let html = page(&backend, &render(&backend, &Params::default()), Theme::Light);
        assert_eq!(links_json(&html)["edges"][0]["label"], "</script><script>alert(1)");
        assert!(!html.contains("</script><script>alert"));
    }

    #[test]
    fn the_page_takes_the_colours_of_its_theme() {
        let backend = view(include_str!("../tests/backend.json"));
        let rendered = render(&backend, &Params { theme: Theme::Dark, ..Params::default() });
        let html = page(&backend, &rendered, Theme::Dark);
        assert!(html.contains("--paper: #2d3142; --ink: #f5f5f5;"));
        assert!(html.contains("--link: #6a95d8;"));
    }
}
