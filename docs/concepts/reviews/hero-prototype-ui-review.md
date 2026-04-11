# Hero Prototype UI Review

Review date: 2026-04-10

Snapshot command used for each prototype:

```sh
target/debug/ploke-dev --prototype <prototype> snapshot full 140 60
```

This review is based on static 140x60 console snapshots. Several concepts are animation-first, so frame-zero legibility is treated as a first-impression risk rather than a complete judgment of the browser experience.

Target-audience lens:

- Rust / terminal-native developers: Does it feel credible, technically specific, and worth inspecting on GitHub?
- Non-technical investors / operators: Can they understand what is being claimed and why the proof matters?
- Commercial evaluators: Does it surface licensing, reliability, and a path to contact without burying the product?

## hero_code_graph_cathedral_v1

General review:

This is the strongest complete hero composition in the set. The three-region layout gives the page a clear hierarchy: intent on the left, visual graph in the center, proof on the right. At 140x60 it finally has enough horizontal room to feel intentional, and the central graph reads as a product-specific artifact rather than a generic terminal gimmick. The nav label `Graph Cathedral` is distinctive, and the footer gives useful exit paths.

The main weakness is density. The side rails are doing a lot of copy work, and the center graph footer clips slightly (`silho`), which undermines polish. The graph is visually compelling but still abstract; it needs either a clearer local legend or tighter relationship to the eval proof so it does not become decorative.

Per audience:

- Rust / terminal-native developers: Likely positive. It feels like a terminal-native artifact and has enough code-graph vocabulary to seem real. The visual graph could make them pause and inspect.
- Non-technical investors / operators: Medium. They will see sophistication and the `57.1% / 8 pass / 6 fail` proof, but may not immediately understand why the graph is valuable.
- Commercial evaluators: Medium-high. GPL-3.0 and business-license paths are visible, and proof remains on screen. Contact is present but not emphasized.

Recommended direction:

Keep this as a serious candidate. Reduce side-rail copy by 20-30%, fix center clipping, and make the graph/proof relationship more explicit.

## hero_noise_to_signal_v1

General review:

The concept is strong: raw repository noise resolving into structure is exactly the right metaphor for Ploke. In the static frame-zero snapshot, though, the page is too illegible. Most foreground text is unresolved symbolic noise, including the action links in the `Next Step` panel. The right-side `Graph Emergence` pane is promising because it has a visible progress bracket and spatial structure, but the left pane currently overwhelms the page.

This may work well in animation if the first second resolves quickly. As a landing-page first frame, it is risky because the user sees corruption before value. The page needs a stable anchor that remains readable throughout the animation.

Per audience:

- Rust / terminal-native developers: Mixed. Some will appreciate the glitch/noise aesthetic, but many will read it as broken output unless the animation resolves immediately.
- Non-technical investors / operators: Low at frame zero. The claim and proof are not accessible enough.
- Commercial evaluators: Low at frame zero. Navigation and contact paths exist but are obscured by the effect.

Recommended direction:

Use this as an effect, not the whole page state. Keep the noise reveal inside one pane while product claim, proof, and nav remain stable and readable.

## hero_minimal_black_box_v1

General review:

The sparse black-box direction is visually distinct and could be powerful if it had one or two sharp anchors. In the current 140x60 snapshot it is too empty and too cryptic. The page contains scattered unresolved symbols, large blank regions, and almost no immediately readable product claim. It creates mystery, but not enough confidence.

This is the most polarizing concept. It may become interesting as a transition, interstitial, or hidden-mode prototype, but it does not currently function as a primary hero for a company/product site.

Per audience:

- Rust / terminal-native developers: Low-medium. Some terminal aesthetes may appreciate the restraint, but the absence of technical substance makes it feel unfinished.
- Non-technical investors / operators: Low. There is no clear story, metric, or reason to continue.
- Commercial evaluators: Low. Licensing is only in the footer and the contact path is not persuasive.

Recommended direction:

Either make it a deliberate “black box opens into graph proof” animation, or retire it as a landing hero. If kept, add a single high-contrast claim and one proof number that remain readable from frame zero.

## hero_cellular_automata_v1

General review:

This concept has a good balance of novelty and structure. The cellular field gives the page life while the foreground panes remain mostly readable. The earlier background bleed issue is resolved enough that the visual system now feels intentional: animated computation in the background, stable proof in the foreground.

The biggest risk is visual busyness. At 140x60, the cellular marks around the pane borders create a lively atmosphere, but also compete with the box outlines. The proof rail wraps awkwardly in places (`business path`, `contact us`) and the copy rail is still long.

Per audience:

- Rust / terminal-native developers: High. The cellular automata metaphor fits a terminal-native audience and feels more bespoke than a normal SaaS hero.
- Non-technical investors / operators: Medium. They can read the central claim and proof, but may not understand the background unless the copy explains it briefly.
- Commercial evaluators: Medium. Licensing and contact are visible, though the right rail could be tightened to make the business path more deliberate.

Recommended direction:

Keep as a strong candidate. Reduce background contrast near borders, shorten rail copy, and make the `Signal` panel more prominent as the immediate proof anchor.

## hero_parse_pipeline_v1

General review:

The pipeline concept is the clearest explanatory layout, but the static snapshot currently looks corrupted because unresolved noise overlaps the headline and card copy. Once resolved, this could be the safest option for explaining Ploke: repository input -> parse -> code graph -> grounded actions -> eval results.

The five equal-width cards are legible structurally but text-constrained. The page reads like a technical diagram, which is useful, but it needs a stronger focal point. At 140x60 there is a lot of vertical blank space inside the cards after the first few lines.

Per audience:

- Rust / terminal-native developers: Medium-high after cleanup. The pipeline maps well to how developers think about tooling, but the animation must not obscure the nouns.
- Non-technical investors / operators: High potential. This is the easiest concept to explain if the copy is readable: input becomes structure, structure improves model work, eval proves output.
- Commercial evaluators: Medium. It explains the system, but the licensing/contact call-to-action is only in the footer and not tied to the proof.

Recommended direction:

This should become the “clear explanation” candidate. Keep the pipeline, but ensure every stage title and headline are readable at all animation frames. Consider making stage 05 larger or giving the eval result a stronger visual treatment.

## hero_repo_dissection_v1

General review:

This is a credible, grounded terminal dashboard. The `Case Board` framing works: repository anatomy, extraction stats, graph silhouette, signal, and instance evidence all feel like parts of one investigation. It is less visually surprising than Cathedral or Cellular, but more immediately understandable.

The major weakness is uneven space usage. `Evidence Summary` is nearly empty, `Instance Evidence` has a lot of blank space, and the left `Evidence Index` card is oversized for its content. The footer is useful but heavy. This concept would benefit from denser evidence, not more decoration.

Per audience:

- Rust / terminal-native developers: High. It looks like an inspectable diagnostic interface and includes concrete batch/model/task evidence.
- Non-technical investors / operators: Medium-high. The case-board metaphor can communicate “evidence-backed” if the signal panel is made more prominent.
- Commercial evaluators: High. It feels practical and audit-oriented, and the deployment/license footer is direct.

Recommended direction:

Keep as a practical candidate. Fill `Evidence Summary` with 2-3 real proof bullets, compress footer height, and use the freed space to show more instance distribution or a better success/failure visual.

## hero_human_model_v1

General review:

This is the most conceptually direct explanation of Ploke: humans see files, models need graph relationships. The side-by-side file view and graph view communicate the product distinction clearly. The bridge banner at the top is a strong setup, and the proof snapshot at the bottom grounds it.

The main issue is polish in the proof band. The model name clips (`alibaba/qwen/qwen3.6-p`), the bar line visually runs into the count (`8`), and the phrase `success / 6 failed` reads like it lost the pass count label. The top two-column area also has too much empty vertical space at 140x60.

Per audience:

- Rust / terminal-native developers: High. The file-tree vs graph-view comparison is instantly understandable and relevant.
- Non-technical investors / operators: High. The core idea is explainable without deep compiler knowledge.
- Commercial evaluators: Medium. The proof is present, but license/contact is less prominent than in the case-board concepts.

Recommended direction:

Keep as a strong explanatory candidate. Tighten the proof band, show a complete model label or omit it, and use the empty center height for one more concrete “why graph beats raw files” example.

## hero_llm_session_playback_v1

General review:

The session-playback idea is compelling because it can show the product in motion instead of describing it. In the static frame-zero snapshot, however, it suffers the same unresolved-noise problem as the noise concept. The conversation, evidence, and route panels all look like corrupted terminal output before the user has a reason to trust the page.

The layout itself is good: large transcript on the left, proof and route on the right. This could become one of the best demos if it uses readable staged text and only applies noise as a transition between states.

Per audience:

- Rust / terminal-native developers: Medium. A real eval/session replay would be interesting, but garbled transcript text weakens credibility.
- Non-technical investors / operators: Medium potential, low at frame zero. A readable mock eval run could be very persuasive; the current snapshot is too opaque.
- Commercial evaluators: Medium. Footer contact/license is visible, but the proof numbers are hidden by unresolved text.

Recommended direction:

Keep the layout and interaction idea, but make transcript lines readable from the start. Use scrolling text, highlighted tool calls, and a small deterministic route trace rather than full-line symbolic corruption.

## Comparative Notes

Most ready for continued iteration:

- `hero_code_graph_cathedral_v1`: strongest visual identity and product-specific feel.
- `hero_cellular_automata_v1`: best blend of terminal novelty and readable foreground.
- `hero_human_model_v1`: clearest product explanation across technical and non-technical audiences.
- `hero_repo_dissection_v1`: most credible commercial/evidence-board direction.

Highest-potential but currently blocked by frame-zero legibility:

- `hero_parse_pipeline_v1`: best explanatory structure once noise stops obscuring text.
- `hero_llm_session_playback_v1`: best demo concept if transcript is readable and time-aware.
- `hero_noise_to_signal_v1`: useful as an effect or reveal, risky as a full-page initial state.

Weakest landing-page candidate in current form:

- `hero_minimal_black_box_v1`: distinctive, but too sparse and cryptic to carry the product message.

Cross-cutting recommendations:

- Keep nav, primary claim, proof number, and contact/license paths readable at every animation frame.
- Use unresolved/noise effects inside bounded regions, not over the only product explanation.
- Prefer one dominant proof visual per hero; several prototypes currently spread evidence across too many small labels.
- Fix clipping before visual judgment: clipped labels make otherwise strong prototypes feel less credible.
- Add time-aware full-page snapshots so animation-first concepts can be reviewed at `0ms`, `250ms`, `500ms`, `1000ms`, and `1500ms`.
