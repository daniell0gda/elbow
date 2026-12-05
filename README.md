# elbow

Draws diagrams as editorial SVG in the `diagram-design` style: layered layout, orthogonal connectors with rounded
elbows, masked labels, bridges where lines cross, and a legend. The six connector rules are checked on every render.

A model chooses the content and a few typed parameters. elbow does all the geometry in about 1 ms.

## Previews

| Sequence | Flow |
| --- | --- |
| ![Login sequence](docs/previews/login.svg) | ![Backend flow](docs/previews/backend.svg) |
| **State** | **Tree** |
| ![Order state machine](docs/previews/order.svg) | ![Org tree](docs/previews/org.svg) |
| **Fishbone** | **Kanban** |
| ![Export incident fishbone](docs/previews/fishbone.svg) | ![Platform team board](docs/previews/kanban.svg) |
| **UML class** | **Venn** |
| ![Payments domain classes](docs/previews/uml-class.svg) | ![Data scientist Venn](docs/previews/venn.svg) |

The example inputs are in [`tests/`](tests).

## Diagram types

Set `kind` to one of these.

| `kind` | Use it for | Layout |
| --- | --- | --- |
| `flow` | Steps, services and the connections between them | Layered, left to right, with technical node tags |
| `sequence` | Messages between actors, in time order | Lifelines in node order, with activation bars and frames |
| `state` | States and the transitions between them | Layered |
| `tree` | Hierarchies, such as an org chart | Layered, top down; sync edges drawn as data |
| `er` | Entities and the relationships between them | Layered; fields from `Name (id, name, …)`, cardinality from `1:N` labels |
| `swimlane` | Steps grouped by owner or team | One lane per group |
| `nested` | Groups inside groups | Rings in rings |
| `layers` | A stack of layers, such as an architecture stack | Full-width bands, numbered from the bottom |
| `dependency` | What depends on what | Top down, with fan-in badges; a cycle is the accent |
| `timeline` | Events, releases or milestones in time | Dots on a baseline, `Name (date)`; groups are periods |
| `process` | A business process by role, with handoffs | Role lanes, steps numbered per rank |
| `loop` | A cycle or flywheel | Stations clockwise on a ring; the first store is the hub |
| `pyramid`, `funnel` | Ranked levels, or stages that narrow | Layers, top first |
| `venn` | Overlapping sets and what they share | Two or three circles; groups are the sets |
| `fishbone` | The causes of one problem | Effect, categories and sub-causes as bones |
| `kanban` | Work items by status | Columns `Name (WIP limit)`, cards `Title (ticket · owner)` |
| `journey` | One person's stages and feelings | A sentiment curve, `Stage (feeling, touchpoint)` |
| `story-map` | User activities and stories, by release | Activity backbone over release slices |
| `uml-class` | Classes and their relationships | Class boxes `Name (+ attr: T, + op(): R)` |
| `deployment` | Where software runs | Hosts `Name (POD, image v1, x3)` in dashed zones |
| `medallion` | Data tiers a dataset is promoted through | Tier cards `Tier (bucket; tool; format; writer)` |
| `org-chart` | Who owns what and who reports to whom | Owners over reports on bus connectors |
| `db-schema` | Tables, typed columns and foreign keys | Tables `schema.table (col type PK, …)`, keys row to row |
| `quadrant` | Items sorted by two criteria | A two-by-two grid; axis words from an `A vs B` title |
| `wardley` | A value chain by evolution | Components `Name (stage)` on the evolution axis |

`--best` can choose another direction when it scores better.

## Usage

```powershell
cargo build --release
target\release\elbow.exe view.json --best --out diagram.html --report
target\release\elbow.exe view.json --variants            # every candidate with its score
target\release\elbow.exe view.json --params '{"direction": "down", "theme": "dark"}' --out diagram.svg
target\release\elbow.exe view.json --size slide-16x9 --out slide.svg
```

`--best` renders a grid of parameter sets and keeps the best score. `--report` prints the rule violations and the
measures (crossings, bends, unclear labels, area) to stderr.

### Output size

`--size` puts the diagram on a fixed canvas from the diagram-design output spec. The diagram is centred on the
canvas.

| `--size` | Canvas | Type size | Use |
| --- | --- | --- | --- |
| `fit` (default) | the diagram | standard | Vector hand-off, no fixed frame |
| `doc-inline` | 960 × 600 | standard | A diagram in a post or a README |
| `doc-wide` | 1280 × 720 | standard | Full-width docs and wiki pages |
| `slide-16x9` | 1280 × 720 | presentation | A deck slide |
| `slide-4x3` | 1024 × 768 | presentation | An older deck template |
| `social-og` | 1200 × 632 | presentation | A link preview card; the outer 64 px stay clear |
| `social-square` | 1080 × 1080 | presentation | A feed post |
| `print-a4-landscape` | 1120 × 792 | standard | A printed A4 page |

The presentation size draws the diagram 4/3 larger: 16 px node names instead of 12 px. When the diagram is too
large for the canvas, elbow draws it smaller and prints a warning; `--report` shows the `scale`. Drop detail or
split the view until the warning goes away.

elbow does not write PNG, because a PNG renderer is a large dependency. To get a PNG, open the SVG or the HTML
page in a browser and take a screenshot, or convert the SVG with a tool such as `rsvg-convert -z 2`. The fonts
must be installed for the tool to draw them.

### Interactive page

`--out` with an `.html` file writes a standalone page. Its script and styles are inline.

- Scroll to zoom, and drag to pan. The `+`, `−` and `Fit` buttons do the same.
- Point at a node to show its name and sublabel and to highlight its edges.
- Click a node, edge or section to focus it with its neighbours. Click the background or press `Esc` to clear.
- Press `Tab` to move between elements, and `Enter` to focus one. `+`, `-` and `0` zoom.

Without JavaScript, the page shows the plain diagram. The SVG output is the same with or without the page.

## Input

```json
{
  "number": 1,
  "title": "Login with Google",
  "kind": "sequence",
  "nodes": [{"id": "browser", "label": "Browser (web app)", "shape": "client", "focal": false}],
  "edges": [{"source": "browser", "target": "google", "label": "redirect", "style": "sync", "focal": false}],
  "groups": [{"id": "team", "label": "Team", "members": ["browser"]}]
}
```

- `kind`: one of the [diagram types](#diagram-types).
- `shape`: `service`, `database`, `queue`, `cache`, `actor`, `external`, `client`, `state`, `decision`, `note`.
- `style`: `sync`, `async`, `data`, `transition`, `dependency`.
- A trailing `(…)` in a node label becomes its sublabel. In a swimlane, groups become lanes.
- `focal` marks the 1–2 elements the reader should look at first; a node or an edge.
- `note` on a node or edge draws a callout: an italic serif aside in the margin, with a dashed leader to the
  element. The callout goes on the side where its leader meets the fewest other elements.
- `frames` on a `sequence` draws combined fragments around a run of messages:
  `{"kind": "alt", "label": "token valid", "first": "valid", "last": "token", "split": "expired", "split_label": "token expired"}`.
  `kind` is `alt`, `opt`, `loop` or `par`. `first`, `last` and `split` are message ids; a message without an `id`
  is `source->target`. `split` starts the second region of an `alt` or `par`.
- `selected` (ids) and `pointed` (one id) mark nodes, edges or sections. Every node, edge and section is a
  `[data-id]` group, so a page can select and point at it.

## Parameters

`direction` (`right`, `down`), `node_gap`, `min_channel`, `track_gap`, `uniform_rank_size`, `ordering_sweeps`,
`theme` (`light`, `dark`), `legend`, `size` (the same values as `--size`).

## Benchmark

Against an agent that draws the same diagram by hand with diagram-design ([details](docs/benchmark.md)):

| | Hand-drawn | elbow |
| --- | ---: | ---: |
| Agent tokens, 4 diagrams | 318,079 | 197,033 (38% fewer) |
| Agent time, 4 diagrams | 439 s | 91 s (4.8x faster) |
| Model output, 14 diagrams | 53,880 tokens of SVG | 7,102 tokens of JSON (7.6x less) |
| Render time | — | 16–41 ms per diagram with `--best` |

Sequence and flow diagrams come out as clean as the hand-drawn ones; nested and swimlane layouts still have more
crossings than a careful hand drawing.

## Use with an AI agent

[`skills/elbow-diagram`](skills/elbow-diagram/SKILL.md) is an Agent Skill that teaches an agent to draw with
elbow: which kind to pick, how to write the view and its label conventions, how to read the report, and a script
that puts several diagrams on one page. Copy the folder into your agent's skills folder, or point the agent at
its `SKILL.md`. Agents working in this repo start from [AGENTS.md](AGENTS.md).

## Tests

```powershell
cargo test --release
cargo run --release --example stress 500 --best
```

## Credits

The editorial look follows the [diagram-design](https://github.com/cathrynlavery/diagram-design) skill by Cathryn Lavery. Credit for the visual style goes to that project.
