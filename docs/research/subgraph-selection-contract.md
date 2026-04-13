# Subgraph Selection Contract

Date: `2026-04-12`

## Goal

Define a reusable contract for selecting bounded subgraphs from Ploke graph databases based on
both graph structure and rendering fit.

This contract should support two distinct steps:

1. extract candidate neighborhoods from a database
2. score and persist presentation-ready subgraph artifacts into a local registry

The main shift is to stop thinking in terms of "give me a neighborhood around this seed" and move
to "give me a neighborhood that fits a rendering frame."

## Core Design Principle

Selection should be driven by a render contract, not only by a graph seed.

That means the extraction layer should be able to answer queries like:

- find a compact graph for `140x40`
- find a narrow graph with one strong backbone
- find a medium-density graph with visible branching
- find a graph with `module -> impl -> methods` structure

This implies a score-based search over candidate neighborhoods rather than a single hardcoded
recursive query.

## Two Graph Forms

We should keep two related but distinct representations:

### 1. Extraction Graph

The truthful neighborhood returned from the database.

Properties:

- node ids remain source-traceable
- raw relation kinds are preserved
- intermediate nodes like `impl` can remain explicit
- suitable for reprocessing or future visualization changes

### 2. Presentation Graph

A normalized display-oriented graph derived from the extraction graph.

Properties:

- may collapse or group intermediate nodes
- may attach layout hints
- may remove noisy relation kinds
- optimized for stable, readable rendering

The registry should allow us to persist the presentation graph while still recording enough
metadata to regenerate or audit it against the extraction graph.

## SubgraphSpec

`SubgraphSpec` is the selection contract.

It should contain only the inputs needed to search and score candidates.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubgraphSpec {
    pub id: String,
    pub source: GraphSourceSpec,
    pub seed_strategy: SeedStrategy,
    pub expansion: ExpansionSpec,
    pub structural: StructuralConstraints,
    pub visual: VisualConstraints,
    pub scoring: ScoringWeights,
}
```

### GraphSourceSpec

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSourceSpec {
    pub fixture_id: Option<String>,
    pub db_path: Option<String>,
    pub snapshot_label: String,
}
```

Notes:

- `fixture_id` covers normal saved backup fixtures
- `db_path` covers one-off arbitrary backups
- `snapshot_label` is a stable human label for persisted artifacts

### SeedStrategy

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SeedStrategy {
    FixedId { id: String, kind: Option<String> },
    NamedSeed { relation: String, module_path: Vec<String>, item_name: String },
    SampleByKind { kind: String, limit: usize },
    SearchByMotif { motif: GraphMotif, limit: usize },
}
```

Purpose:

- support deterministic seeds for repeatability
- support motif-driven exploration when we want "good examples" rather than one known node

### GraphMotif

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GraphMotif {
    ModuleImplMethods,
    ModuleStructFields,
    ModuleTraitAssocItems,
    MixedNeighborhood,
}
```

This lets us bias the search toward shapes that are visually legible and semantically meaningful.

### ExpansionSpec

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpansionSpec {
    pub max_depth: usize,
    pub max_branching_per_node: Option<usize>,
    pub edge_kinds: Vec<String>,
    pub node_kinds: Option<Vec<String>>,
    pub direction: ExpansionDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExpansionDirection {
    OutgoingOnly,
    IncomingOnly,
    Undirected,
}
```

Notes:

- `max_branching_per_node` matters because width blowups are often more damaging than depth
- `direction` should stay configurable because some motifs are clearer when walked in reverse

### StructuralConstraints

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralConstraints {
    pub min_nodes: usize,
    pub max_nodes: usize,
    pub min_edges: usize,
    pub max_edges: usize,
    pub max_depth: usize,
    pub max_components: usize,
}
```

This is the graph-native constraint layer.

### VisualConstraints

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualConstraints {
    pub target_width_chars: usize,
    pub target_height_chars: usize,
    pub max_parallel_siblings: usize,
    pub preferred_shape: PreferredShape,
    pub density_target: DensityTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PreferredShape {
    Narrow,
    Balanced,
    Wide,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DensityTarget {
    Sparse,
    Medium,
    Dense,
}
```

This is where the "frame" lives.

These are not strict graph-theory concepts, but they are the right contract for the website.

### ScoringWeights

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringWeights {
    pub node_count: f32,
    pub edge_count: f32,
    pub width_overflow: f32,
    pub depth_overflow: f32,
    pub branching_overflow: f32,
    pub edge_kind_diversity: f32,
    pub motif_match: f32,
    pub label_quality: f32,
    pub backbone_shape: f32,
}
```

We should keep these weights explicit so we can tune them without rewriting extraction logic.

## SubgraphMetrics

`SubgraphMetrics` captures what we measured about a candidate after extraction.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubgraphMetrics {
    pub node_count: usize,
    pub edge_count: usize,
    pub measured_depth: usize,
    pub estimated_width: usize,
    pub max_branching: usize,
    pub connected_components: usize,
    pub edge_kind_counts: Vec<CountMetric>,
    pub node_kind_counts: Vec<CountMetric>,
    pub density_ratio: f32,
    pub label_quality_score: f32,
    pub motif_score: f32,
    pub final_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountMetric {
    pub key: String,
    pub count: usize,
}
```

Important note:

- `estimated_width` is intentionally a presentation metric, not a canonical graph metric
- it should reflect the breadth we expect the renderer to need, not strict graph diameter

## Width Heuristic

The simplest useful width heuristic is:

1. choose a root or seed
2. assign BFS layers
3. count nodes per layer
4. use the maximum layer width as `estimated_width`

That is good enough for a first pass.

Later we can improve this by:

- collapsing grouped intermediate nodes
- factoring edge crossings
- weighting visible label length
- accounting for horizontal padding between siblings

For now, a layer-based width estimate is enough to drive artifact ranking.

## SubgraphArtifact

This is the persisted registry payload.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubgraphArtifact {
    pub artifact_id: String,
    pub generated_at: String,
    pub spec_id: String,
    pub source: GraphSourceSpec,
    pub seed: ArtifactSeed,
    pub metrics: SubgraphMetrics,
    pub extraction_graph: ExtractionGraph,
    pub presentation_graph: PresentationGraph,
    pub tags: Vec<String>,
}
```

### ArtifactSeed

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactSeed {
    pub id: String,
    pub label: String,
    pub kind: String,
}
```

### ExtractionGraph

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionGraph {
    pub nodes: Vec<ExtractionNode>,
    pub edges: Vec<ExtractionEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionNode {
    pub id: String,
    pub label: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionEdge {
    pub source: String,
    pub target: String,
    pub relation_kind: String,
}
```

### PresentationGraph

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationGraph {
    pub nodes: Vec<PresentationNode>,
    pub edges: Vec<PresentationEdge>,
    pub layout: Option<LayoutHints>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationNode {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub role: String,
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationEdge {
    pub source: String,
    pub target: String,
    pub kind: String,
    pub weight: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutHints {
    pub preferred_root: Option<String>,
    pub preferred_columns: Option<Vec<Vec<String>>>,
    pub preferred_order: Option<Vec<String>>,
}
```

The important part is not the exact field list. The important part is that the registry captures
both measured qualities and a render-oriented normalized payload.

## Registry Shape

The registry should be file-based first.

Suggested structure:

```text
data/graphs/
  specs/
    explanation-compact-140x40.json
    explanation-balanced-140x60.json
  artifacts/
    registry.json
    primary-embeddable_nodes-compact.json
    fixture-simplestruct-balanced.json
```

### registry.json

This should be a fast lookup index, not the full payload.

It should include:

- `artifact_id`
- `spec_id`
- `source`
- `seed`
- `node_count`
- `edge_count`
- `estimated_width`
- `measured_depth`
- `density_ratio`
- `final_score`
- `tags`
- artifact file path

This lets the website or a debug tool choose artifacts without loading every full graph payload.

## First Scoring Model

The first scoring model should stay simple and interpretable.

```text
score =
  fit_score
  + motif_score
  + label_quality_score
  + edge_kind_diversity_score
  + backbone_shape_score
  - width_penalty
  - depth_penalty
  - node_count_penalty
  - edge_count_penalty
  - branching_penalty
```

### Fit Score

Reward candidates that land inside the requested ranges.

Example rule:

- full reward if inside target range
- linear penalty once outside
- harsher penalty when width exceeds target than when depth does

### Motif Score

Reward recognizable structural shapes:

- `module -> impl -> methods`
- `module -> struct -> fields`
- `module -> trait -> assoc items`

This is important because a technically valid graph can still be visually meaningless.

### Label Quality Score

Reward graphs whose nodes have readable labels:

- known labels
- low duplicate-name ambiguity
- low proportion of anonymous intermediate nodes
- stable recognizable item names

### Backbone Shape Score

Reward graphs with one readable central path and controlled side branching.

This maps well to the "cathedral" or "spine with chapels" visual style we have been circling.

### Penalties

Recommended relative severity for early tuning:

- width overflow: highest penalty
- branching overflow: second highest
- node overflow: medium
- edge overflow: medium
- depth overflow: lower than width overflow

That matches the actual rendering pain: wide fanout usually breaks the layout sooner than one extra
layer of depth.

## Candidate Search Loop

The generation loop should look like this:

1. resolve candidate seeds from `SeedStrategy`
2. extract bounded neighborhoods for each seed
3. optionally apply one or more normalization passes
4. compute `SubgraphMetrics`
5. score each candidate
6. keep the best `N`
7. persist them to the registry

In Rust terms:

```rust
pub fn generate_subgraph_candidates(
    db: &Database,
    spec: &SubgraphSpec,
) -> Result<Vec<SubgraphArtifact>> {
    todo!()
}
```

## Immediate Recommendation

Do not try to build the full general system in one pass.

Start with one narrow vertical slice:

1. persist `SubgraphSpec` as JSON
2. generate candidates from a small fixed seed set
3. compute only:
   - node count
   - edge count
   - measured depth
   - estimated width
   - max branching
4. score with a simple weighted formula
5. write one `registry.json`

That gives us the right architecture without overcommitting to a premature metric model.

## Proposed First Preset

For `03 / explanation`, a reasonable first preset is:

```json
{
  "id": "explanation-compact-140x40",
  "seed_strategy": {
    "SearchByMotif": {
      "motif": "ModuleImplMethods",
      "limit": 24
    }
  },
  "expansion": {
    "max_depth": 2,
    "max_branching_per_node": 8,
    "edge_kinds": ["Contains", "ImplAssociatedItem", "TraitAssociatedItem", "StructField"],
    "node_kinds": null,
    "direction": "Undirected"
  },
  "structural": {
    "min_nodes": 5,
    "max_nodes": 14,
    "min_edges": 4,
    "max_edges": 16,
    "max_depth": 3,
    "max_components": 1
  },
  "visual": {
    "target_width_chars": 140,
    "target_height_chars": 40,
    "max_parallel_siblings": 8,
    "preferred_shape": "Narrow",
    "density_target": "Medium"
  }
}
```

This is deliberately biased toward the compact explanation graph we already found in
the primary graph database.

## Recommendation For The Next Implementation Step

The next implementation step should be:

1. introduce `SubgraphSpec`, `SubgraphMetrics`, and `SubgraphArtifact` in the temporary extractor
2. add one metrics pass for:
   - BFS depth
   - layer width
   - max branching
3. write `registry.json` beside the artifact payloads
4. score two or three candidate seeds against one preset

That will tell us quickly whether this design is actually useful before we generalize it.
