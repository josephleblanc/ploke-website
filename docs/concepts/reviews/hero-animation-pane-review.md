# Hero Animation Pane Review

Review date: 2026-04-10

Snapshot commands used:

```sh
target/debug/ploke-dev --prototype <prototype> snapshot anim 140 60 <pane-id> 0,250,500,1000,1500
target/debug/ploke-dev --prototype <prototype> snapshot anim 140 60 <pane-id> 2000,2500,3000
```

The pane snapshot command uses a 140x60 full-page viewport, then renders only the target pane at the size it occupies in that viewport.

## hero_code_graph_cathedral_v1

Panes reviewed:

- `cathedral` at 0ms, 250ms, 500ms, 1000ms, 1500ms

General animation review:

This is the best animation behavior in the current set. The graph moves continuously, but the content stays legible at every sampled timestamp. The animation reads as node pressure, pulse, or graph breathing rather than as a loading/decryption effect. That matters because it gives the page life without hiding the product claim.

The phase label changes cleanly (`phase 1`, `phase 2`, `phase 4`, `phase 6`) and the graph shifts enough that the motion is visible in sparse frames. It is a good match for our shell-snapshot workflow because each frame looks valid on its own.

Issues:

- The footer line still clips `silhouette` as `silho`, independent of animation.
- The graph is visually appealing but abstract; animation does not make the proof relationship more concrete.
- The top half of the pane has a lot of empty vertical space before the graph begins.

Per audience:

- Rust / terminal-native developers: Strong. It feels like a live structural graph, not generic terminal noise.
- Non-technical investors / operators: Medium. It looks sophisticated, but the animation alone does not explain why the graph matters.
- Commercial evaluators: Medium. Stable proof text is present, but licensing/contact are outside this pane.

Recommendation:

Keep this animation model. It should be the reference for “motion that does not destroy legibility.” Fix the clipped caption and consider tying node pulses to proof or eval labels.

## hero_cellular_automata_v1

Panes reviewed:

- `center-stage` at 0ms, 250ms, 500ms, 1000ms, 1500ms
- `automata-field` at 0ms, 250ms, 500ms, 1000ms, 1500ms
- `left-rail` at 0ms, 250ms, 500ms, 1000ms, 1500ms

General animation review:

The foreground panes behave correctly: `center-stage` remains readable at every timestamp, and the only visible foreground change is the `phase` label moving from `seed -> parse` to `parse -> graph` to `graph -> retrieval`. That is the right constraint for an atmospheric animation.

The full `automata-field` pane is visually dense and clearly dynamic, but as an isolated snapshot it looks like a wall of cellular texture. That is acceptable because the concept only works when the field sits behind cleared foreground panes. The isolated field is not a user-facing “box” so much as a background material.

Issues:

- The center pane animation is so subtle that sparse snapshots only show phase-label changes, not much visible field/foreground interaction.
- The isolated field is too dense to use as foreground content.
- The left rail changes only one word (`settled` to `drifting`), which is too subtle to matter.

Per audience:

- Rust / terminal-native developers: Strong if the background remains peripheral. It feels computational and terminal-native.
- Non-technical investors / operators: Medium-high. The main claim and proof stay readable, which makes the effect safe.
- Commercial evaluators: Medium. The animation does not harm trust, but also does not strengthen the license/contact story.

Recommendation:

Keep the principle: animated atmosphere behind stable proof. Do not let the automata occupy foreground text panes. Consider making the center `Signal` panel respond slightly to phase progression so the animation feels connected to the product.

## hero_noise_to_signal_v1

Panes reviewed:

- `emergence` at 0ms, 250ms, 500ms, 1000ms, 1500ms, 2000ms, 2500ms, 3000ms
- `graph` at 0ms, 250ms, 500ms, 1000ms, 1500ms, 2000ms, 2500ms, 3000ms
- `actions` at 0ms, 250ms, 500ms, 1000ms, 1500ms

General animation review:

The metaphor is right, but the timing is wrong for a landing hero. At 0-1500ms, most of the `emergence` pane is still unreadable. At 2500-3000ms the headline and first paragraph are mostly readable, but key proof and bullets still contain unresolved symbols. That means the page spends too long in a “broken terminal” state before becoming useful.

The `graph` pane is worse early: it is effectively static/noisy from 0ms through 1000ms, begins to resolve at 1500ms, and becomes structurally clear around 2000ms. The progress bar begins to work in later frames, but the proof line remains partially corrupted at 3000ms.

The `actions` pane appears not to animate at all across 0-1500ms. GitHub, Blog, License, and Contact remain corrupted in every sampled frame. That is a serious landing-page problem because primary exits should never be hidden by an effect.

Issues:

- The reveal is too slow for first impression; useful readability arrives after roughly 2-3 seconds.
- Primary navigation/action text is corrupted and does not resolve in the sampled window.
- The graph pane has little visible progression until late.
- Residual noise remains inside proof and bullets at 3000ms.

Per audience:

- Rust / terminal-native developers: Medium potential, currently risky. They may appreciate the metaphor but may also read it as a broken UI.
- Non-technical investors / operators: Low in current timing. The proof is obscured for too long.
- Commercial evaluators: Low in current timing. GitHub/license/contact text must not be corrupted.

Recommendation:

Use noise-to-signal as a bounded reveal inside a secondary pane, not over the product claim or action links. If this remains a full-page concept, all nav/action labels and at least one proof metric should be readable from 0ms, and the main copy should be mostly resolved by 500-750ms.

## hero_minimal_black_box_v1

Panes reviewed:

- `statement` at 0ms, 250ms, 500ms, 1000ms, 1500ms
- `graph` at 0ms, 250ms, 500ms, 1000ms, 1500ms

General animation review:

The animation improves the concept slightly because it reveals that the sparse page is intended to open into meaning. The statement pane becomes partially understandable by 1000ms and has a strong first line by 1500ms: “Ploke gives an LLM the code graph instead of the fog.” That is a good phrase.

The graph pane also begins forming a visible node/edge structure by 500-1000ms. By 1500ms the graph shape is clearer and a proof line starts to appear, but the proof is still corrupted.

Issues:

- The initial state is too empty and cryptic.
- The statement is still incomplete at 1500ms.
- The graph proof line is still corrupted at 1500ms.
- Large blank areas make the animation feel slow because there is not enough secondary motion.

Per audience:

- Rust / terminal-native developers: Medium. The core phrase is strong once it appears, but the page asks too much patience.
- Non-technical investors / operators: Low-medium. The metaphor is understandable late, but proof appears too slowly.
- Commercial evaluators: Low. The animation does not surface licensing/contact or enough trust material.

Recommendation:

Keep the line “code graph instead of the fog.” If this prototype continues, make that readable from 0ms and let the graph/proof reveal around it. The sparse approach can work only if the sparse anchor is immediately strong.

## hero_parse_pipeline_v1

Panes reviewed:

- `explainer` at 0ms, 250ms, 500ms, 1000ms, 1500ms
- `pipeline` at 0ms, 250ms, 500ms, 1000ms, 1500ms, 2000ms, 2500ms, 3000ms

General animation review:

This animation has the clearest conceptual purpose: stages progressively resolve from repository input to eval results. The `explainer` pane is mostly readable by 1500ms, though the second line still ends corrupted. The `pipeline` pane reveals left-to-right, which matches the mental model well.

The problem is that the pipeline remains partially corrupted even at 3000ms. Early stages are readable, but stage 05 and the lower labels still contain noise. That weakens the whole concept because the proof/result stage is the payoff and should not be the last thing to become trustworthy.

Issues:

- The eval-result stage remains noisy too long.
- Lower stage labels such as `input surface`, `syntax -> meaning`, and `graph neighborhood` are still corrupted at 3000ms.
- The cards are tall with most content concentrated near the top, making the slow reveal feel sparse.
- The 5-column layout leaves little horizontal room for text, so partial corruption causes harder-to-read wrapping/clipping.

Per audience:

- Rust / terminal-native developers: Medium-high after timing fixes. The staged pipeline is credible and inspectable.
- Non-technical investors / operators: High potential. This is the easiest animation for non-experts if the payoff is readable.
- Commercial evaluators: Medium. It explains the product path, but commercial actions are outside the animated pane.

Recommendation:

Keep the left-to-right reveal but invert proof priority: stage titles and stage 05 proof should be readable from 0ms or resolve first. Use animation on connectors/progress bars rather than corrupting important words.

## hero_llm_session_playback_v1

Panes reviewed:

- `session` at 0ms, 250ms, 500ms, 1000ms, 1500ms, 2000ms, 2500ms, 3000ms
- `proof` at 0ms, 250ms, 500ms, 1000ms, 1500ms
- `trace` at 0ms, 250ms, 500ms, 1000ms, 1500ms

General animation review:

The session-playback idea is strong, but the current text reveal fights the demo. The transcript is mostly corrupted through 1000ms and still partly corrupted at 1500ms. Because this is supposed to be a believable LLM-human collaboration demo, the user needs readable dialogue almost immediately.

The `proof` pane has a better animation shape: the progress bar fills visibly at 500ms, 1000ms, and 1500ms. However, batch/model labels are corrupted until late, and the model label remains clipped/corrupted at 1500ms.

The `trace` pane advances from queued to working, but the trace text remains noisy. It communicates state progression but not enough semantic information.

One notable behavior: later `session` snapshots at 2000ms, 2500ms, and 3000ms appear to restart or loop rather than continue from 1500ms. That may be intentional playback cycling, but for review it reads like a reset before the transcript has finished resolving.

Issues:

- Transcript readability is too low for a demo pane.
- Proof bar motion is useful, but proof labels are not stable enough.
- Trace state changes are visible but too semantically noisy.
- The apparent loop/reset around 2000ms makes the animation feel incomplete.

Per audience:

- Rust / terminal-native developers: Medium potential. A real-looking session replay would be compelling, but corrupted transcript text undermines credibility.
- Non-technical investors / operators: Medium potential. A readable demo could explain the value quickly; this version hides too much.
- Commercial evaluators: Medium-low. The proof bar helps, but the labels needed for auditability are delayed/corrupted.

Recommendation:

Keep the layout and playback concept, but switch from corruption reveal to typed/scrolling transcript reveal. Dialogue, tool labels, and proof numbers should be readable as they appear. Use highlighting or cursor movement for animation instead of replacing text with noise.

## Comparative Animation Notes

Best current animation behavior:

- `hero_code_graph_cathedral_v1:cathedral`: animated, legible, distinctive.
- `hero_cellular_automata_v1:center-stage` plus background field: stable foreground over dynamic atmosphere.

Highest-potential after timing redesign:

- `hero_parse_pipeline_v1:pipeline`: strong stage metaphor, but proof must resolve earlier.
- `hero_llm_session_playback_v1:session`: strong demo concept, but should use readable playback instead of corruption.

Useful only as bounded effects in current form:

- `hero_noise_to_signal_v1:emergence` and `graph`: metaphor works, but the full-pane reveal is too slow.
- `hero_minimal_black_box_v1:statement` and `graph`: the sparse reveal has a good phrase, but too little immediate information.

Animation rules suggested by these snapshots:

- Never corrupt nav/action labels.
- Never corrupt the only visible proof number.
- Text can animate in, but it should not be unreadable for more than 500-750ms.
- Prefer moving graph nodes, progress bars, cursors, phase labels, and background fields over corrupting long copy.
- Every sampled frame should look intentional as a still image; sparse console snapshots are a good proxy for whether the browser animation will feel broken.
