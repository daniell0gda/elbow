//! The diagram to draw: the JSON view that a model or a program writes.

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    #[default]
    Flow,
    Sequence,
    State,
    Tree,
    Er,
    Swimlane,
    Nested,
    Layers,
    Dependency,
    Timeline,
    Process,
    Loop,
    Pyramid,
    Funnel,
    Venn,
    Fishbone,
    Kanban,
    Journey,
    StoryMap,
    UmlClass,
    Deployment,
    Medallion,
    OrgChart,
    DbSchema,
    Quadrant,
    Wardley,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Flow => "flow",
            Kind::Sequence => "sequence",
            Kind::State => "state",
            Kind::Tree => "tree",
            Kind::Er => "er",
            Kind::Swimlane => "swimlane",
            Kind::Nested => "nested",
            Kind::Layers => "layers",
            Kind::Dependency => "dependency",
            Kind::Timeline => "timeline",
            Kind::Process => "process",
            Kind::Loop => "loop",
            Kind::Pyramid => "pyramid",
            Kind::Funnel => "funnel",
            Kind::Venn => "venn",
            Kind::Fishbone => "fishbone",
            Kind::Kanban => "kanban",
            Kind::Journey => "journey",
            Kind::StoryMap => "story-map",
            Kind::UmlClass => "uml-class",
            Kind::Deployment => "deployment",
            Kind::Medallion => "medallion",
            Kind::OrgChart => "org-chart",
            Kind::DbSchema => "db-schema",
            Kind::Quadrant => "quadrant",
            Kind::Wardley => "wardley",
        }
    }

    /// True for the kinds a module of their own lays out, outside the layered layout.
    pub fn is_figurative(self) -> bool {
        matches!(
            self,
            Kind::Timeline
                | Kind::Loop
                | Kind::Pyramid
                | Kind::Funnel
                | Kind::Venn
                | Kind::Fishbone
                | Kind::Kanban
                | Kind::Journey
                | Kind::StoryMap
                | Kind::Quadrant
                | Kind::Wardley
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Service,
    Database,
    Queue,
    Cache,
    Actor,
    External,
    Client,
    State,
    Decision,
    Note,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeStyle {
    #[default]
    Sync,
    Async,
    Data,
    Transition,
    Dependency,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NodeSpec {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub focal: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EdgeSpec {
    #[serde(default)]
    pub id: String,
    pub source: String,
    pub target: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub style: EdgeStyle,
    #[serde(default)]
    pub focal: bool,
    #[serde(default)]
    pub note: String,
}

impl EdgeSpec {
    /// The id the edge is drawn with: its own, or `source->target` when it has none.
    pub fn drawn_id(&self) -> String {
        if self.id.is_empty() {
            format!("{}->{}", self.source, self.target)
        } else {
            self.id.clone()
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct GroupSpec {
    pub id: String,
    #[serde(default)]
    pub label: String,
    pub members: Vec<String>,
}

/// The operator of a sequence frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameKind {
    #[default]
    Opt,
    Alt,
    Loop,
    Par,
}

impl FrameKind {
    pub fn name(self) -> &'static str {
        match self {
            FrameKind::Opt => "OPT",
            FrameKind::Alt => "ALT",
            FrameKind::Loop => "LOOP",
            FrameKind::Par => "PAR",
        }
    }
}

/// A combined fragment around the messages from `first` to `last` (edge ids) of a sequence. `split` is the
/// first message of a second region (for `alt` and `par`), headed by `split_label`.
#[derive(Clone, Debug, Deserialize)]
pub struct FrameSpec {
    #[serde(default)]
    pub kind: FrameKind,
    #[serde(default)]
    pub label: String,
    pub first: String,
    #[serde(default)]
    pub last: String,
    #[serde(default)]
    pub split: String,
    #[serde(default)]
    pub split_label: String,
}

/// One diagram: what the speaker described, with the shapes and edge styles already chosen.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct View {
    #[serde(default)]
    pub number: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub nodes: Vec<NodeSpec>,
    #[serde(default)]
    pub edges: Vec<EdgeSpec>,
    #[serde(default)]
    pub groups: Vec<GroupSpec>,
    #[serde(default)]
    pub selected: Vec<String>,
    #[serde(default)]
    pub pointed: Option<String>,
    #[serde(default)]
    pub frames: Vec<FrameSpec>,
}
