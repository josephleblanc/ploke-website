# Site Role Framing

## Goal

Keep future Ploke website prototypes clear about which job they are doing.

The homepage should not be treated as one undifferentiated terminal screen. Different scroll positions and sections can serve different purposes:

- earn attention
- explain the product
- prove the claim
- demonstrate behavior
- route visitors to GitHub, blog, contact, or licensing

This matters because several effects that are risky as the first hero can still be valuable later, after the visitor has already understood what Ploke is.

## Page Roles

### 1. Landing hero

The hero is the first impression.

It must answer quickly:

- what Ploke is
- why a code graph matters
- whether there is credible proof
- where to go next

Requirements:

- keep nav, primary claim, proof, and primary actions readable at every animation frame
- use one dominant visual idea, not several competing dashboards
- show real or realistic eval data, not a generic marketing illustration
- avoid effects that make the page look broken, slow, or computationally wasteful
- make GitHub, Blog, License, and Contact reachable without interpretation

Strong candidates from current prototypes:

- `hero_code_graph_cathedral_v1`, especially the central graph animation
- a rebuilt `hero_human_model_v1`, if both panes show correlated views of the same repo

Partial candidates:

- `hero_llm_session_playback_v1`, only if rebuilt as a readable sequential session instead of a noisy reveal

Poor current fits:

- `hero_minimal_black_box_v1`, too sparse for the first impression
- `hero_noise_to_signal_v1`, too illegible at frame zero
- `hero_cellular_automata_v1`, too expensive and too detached from proof in current form
- `hero_parse_pipeline_v1`, too explanatory and section-like for the first screen

### 2. Product explanation section

This section teaches the visitor what Ploke does after the hero has earned attention.

Good jobs for this section:

- compare raw file navigation with graph-aware context
- show repository input becoming a structural code graph
- explain why an LLM gets better context from relationships than from grep/read-file loops

Requirements:

- prioritize clarity over spectacle
- allow more words than the hero, but keep each pane scannable
- make each animation reinforce the explanation
- keep the payoff visible; do not hide stage titles or proof behind noise

Strong candidate directions:

- a redesigned `hero_parse_pipeline_v1` as a scroll-driven pipeline or staircase
- a redesigned `hero_human_model_v1` as synchronized human view vs model view
- a before/after section comparing common agent tool use with Ploke context injection

### 3. Proof section

This section makes the eval claim credible.

Good jobs for this section:

- show pass/fail counts from the eval snapshot
- show selected instances
- show model, batch, and task context
- make failures visible enough to feel honest

Requirements:

- use real data or clearly marked snapshot data
- avoid decorative charts that do not add understanding
- keep the metric readable without waiting for animation
- make the relationship between graph context and eval outcome explicit

Strong candidate directions:

- success/failure bars and compact charts from `hero.json`
- a graph replay where solved/failed counts tick as cases are processed
- a case-board style panel, but only if it is filled with real evidence and not empty chrome

### 4. Demo section

This section shows Ploke in motion.

Good jobs for this section:

- replay an eval-like LLM session
- show USER / ASSISTANT / TOOL messages appearing in sequence
- show graph context being injected or selected
- update proof state as the session progresses

Requirements:

- transcript text must be readable as it appears
- animation should look like terminal playback, not corrupted output
- restart/pause interactions must work if advertised
- tool calls should be visually distinct from natural-language messages

Strong candidate direction:

- rebuild `hero_llm_session_playback_v1` as a reusable session playback widget

### 5. Atmosphere or transition section

This section can be more experimental because the visitor already has context.

Good jobs for this section:

- provide a memorable terminal-native transition
- show noise resolving into structure
- create a sense of computational depth
- separate major sections without adding more marketing copy

Requirements:

- never hide navigation, contact, licensing, or the only proof number
- keep CPU usage low enough that the effect feels intentional, not wasteful
- bound dense effects to a pane or background layer
- prefer meaningful motion tied to product state over random texture

Candidate effects:

- noise-to-signal reveal inside one bounded pane
- a sparse automata field, only if throttled and connected to proof or graph state
- black-box reveal using the line `code graph instead of the fog`

### 6. Routing and conversion surfaces

These surfaces help visitors choose the next step.

Good jobs:

- send developers to GitHub
- send readers to the blog
- explain GPL-3.0 vs commercial license
- invite commercial licensing or investor contact

Requirements:

- action labels must never be corrupted or hidden by animation
- license language should be visible without sounding defensive
- contact should be direct and unambiguous
- footer actions should not be the only way to reach important routes

## Lessons From Current Reviews

### Keep

- Animated code graph as a central artifact.
- Real eval proof as a first-class visual element.
- Human-facing files vs model-facing graph as an explanatory metaphor.
- Sequential terminal playback as a demo format.
- Pipeline explanation as a later scroll section.

### Rework

- Make prototype titles and copy more professional.
- Correlate visuals with the actual product model, not just a terminal aesthetic.
- Use real or plausible eval/repo data in graph and proof animations.
- Tighten layouts that leave large dead regions.
- Fix clipping before judging polish.

### Avoid

- Corrupting nav, actions, proof numbers, or the primary product claim.
- Full-page noise states before the visitor understands the page.
- Random-looking background animation that is not tied to product meaning.
- Expensive effects that spike CPU or make the site feel poorly engineered.
- Empty dashboard chrome that implies evidence without showing any.

## Prototype Categorization

Current prototypes by likely future role:

- `hero_code_graph_cathedral_v1`: landing hero candidate, graph artifact candidate.
- `hero_human_model_v1`: product explanation candidate, possible hero if simplified and synchronized.
- `hero_llm_session_playback_v1`: demo section candidate, not ready as hero.
- `hero_parse_pipeline_v1`: product explanation section candidate, not landing hero.
- `hero_noise_to_signal_v1`: atmosphere/transition candidate, not first screen.
- `hero_minimal_black_box_v1`: transition or intro fragment candidate, not full hero.
- `hero_repo_dissection_v1`: proof/commercial evidence candidate only if rebuilt with denser real evidence.
- `hero_cellular_automata_v1`: background/atmosphere candidate only if performance is fixed and meaning is clearer.

## Next Concept Batch

Future concepts should either compose what worked or deliberately avoid known failures.

Recommended next prototypes:

- `hero_graph_proof_replay_v1`: landing hero with a living code graph and pass/fail count ticking through eval cases.
- `hero_human_model_correlated_v1`: human file tree and model graph view of the same repo, with synchronized highlights.
- `section_pipeline_staircase_v1`: scroll-following pipeline where offset panes and extending arrows explain repository -> graph -> eval.
- `section_session_replay_v1`: readable terminal transcript playback with sequential USER / ASSISTANT / TOOL messages.
- `hero_graph_plus_session_v1`: hero composition combining graph artifact, one hard claim, and a small live session strip.
- `section_noise_bounded_v1`: noise-to-signal inside one pane while surrounding copy and actions remain stable.
- `proof_case_board_dense_v1`: evidence board with real batch/model/task rows, compact charting, and clear license/contact routing.
- `hero_professional_terminal_v1`: a restrained, less theatrical terminal landing page using graph proof and strong copy.

These should stay as separate prototype files until at least two concepts converge on the same component shape.
