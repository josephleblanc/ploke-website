# Review Covering UI and visual design of pages:

## Files
- src/ui/prototypes/hero_code_graph_cathedral_v1.rs
- src/ui/prototypes/hero_noise_to_signal_v1.rs
- src/ui/prototypes/hero_minimal_black_box_v1.rs
- src/ui/prototypes/hero_cellular_automata_v1.rs
- src/ui/prototypes/hero_parse_pipeline_v1.rs
- src/ui/prototypes/hero_repo_dissection_v1.rs
- src/ui/prototypes/hero_human_model_v1.rs
- src/ui/prototypes/hero_llm_session_playback_v1.rs

## Access via trunk

- http://localhost:8080/?prototype=hero_code_graph_cathedral_v1
- http://localhost:8080/?prototype=hero_noise_to_signal_v1
- http://localhost:8080/?prototype=hero_minimal_black_box_v1
- http://localhost:8080/?prototype=hero_cellular_automata_v1
- http://localhost:8080/?prototype=hero_parse_pipeline_v1
- http://localhost:8080/?prototype=hero_repo_dissection_v1
- http://localhost:8080/?prototype=hero_human_model_v1
- http://localhost:8080/?prototype=hero_llm_session_playback_v1

4. Code Graph Cathedral
> Center hero is a living graph silhouette with nodes/edges slowly pulsing.
> Side rails contain copy and proof.
> More atmospheric, more technical.

- src/ui/prototypes/hero_code_graph_cathedral_v1.rs
- http://localhost:8080/?prototype=hero_code_graph_cathedral_v1

The ascii art in the "Code Graph Cathedral" center pane is immediately compelling, surprisingly so given the minimalist style. It does a good job of utilizing a combination of `/` and `\` with non-standard characters for nodes lighting up to present a clear tree, and the color scheme makes the changing colors subtle enough to work well.

If we can use this approach with real data somehow, doing a replay of actual runs (at a readable speed since in practice it would be impossible to view thousands of nodes processing in less than one second), then the solved/failed rate can tick up as it goes through each case, displaying a different graph for each.

The box name "Code Graph Cathedral", is a bit too, idk, gauche maybe? I'd go with something more professional. Similarly with most of the other titles and copy.

I'm not sure how the actual graph would map onto this limited space - depending on the repo being parsed even a map of the files could be huge, let along within each file. But we could make this a point to develop further, adding some navigation affordances like zoom, panning via click-drag or keyboard, stuff like that.

Overall I'd say its promising as a visually compelling way to communicate the core abstraction. Not sure if it makes it into the "this is the initial impression" but I definitely like it.

One final note is that the background noise on the graph is overall good, but it would be even better if we could make it somewhat more meaningful or a little less organized. There are vaguely perceptible lines that don't really help and are a little distracting. 

There may also be a typo in "nave parser" here, and some of the text cuts off even in the wider 140-150 width view.



7. Noise-to-Signal Reveal
> Hero starts as noise/static, then resolves into a clean Ploke interface as if structure emerged
> from chaos.
> Could symbolize moving from raw repo text to code graph understanding.

link via trunk: http://localhost:8080/?prototype=hero_noise_to_signal_v1

The "Noise -> Signal" section here would be great for a second/third impression as the user scrolls down, doesn't quite fit as a landing hero since its more informative but hasn't necessarily earned the user interest yet.

The "graph emergence" section feels stale/uninspired. Good to have evidence, but very flat, and the visuals with just lines between items is boxy and unclear.

The animation that has the noise filling out into text is good, but the before/after is kind of hard to parse through. It makes me think, "What am I look at? Do these lines correspond so the first line of before is turned into the first line of after? Did the noise animation thing just stop part-way through?"

Better would be a before/after side-by-side that shows how an LLM uses ls/grep/read_file (most apps) vs. a one-liner with automatic context injection of relevant start + realistic single or sequence of commands the LLM uses to traverse (our app). Can use placeholder tool calls for now.


14. Minimal Black Box
> Almost empty screen with one crisp graph, one sentence, and three links.
> Very confident, very sparse.
> Could be beautiful if the metric is strong enough.

- http://localhost:8080/?prototype=hero_minimal_black_box_v1

Not a lot here, so quickly:

Good:
- text reveal animation has good pacing + styling
- stats are targeted and nicely separated with `//`
- Copy is a nice line but doesn't deserve the focus/space

Bad:
- Just not enough, doesn't really work
- Graph too minimal, not clearly meaningful, reads as vacuous.
- text reveal animation doesn't finish. Ends on "Dual-lic~=[#?}"

17. Cellular Automata Background
> Background runs a subdued cellular automata field.
> Foreground panes sit above it with proof and copy.
> Can be excellent if contrast and motion restraint are tight.

- src/ui/prototypes/hero_cellular_automata_v1.rs
- http://localhost:8080/?prototype=hero_cellular_automata_v1

Not a bad background effect in concept, but the pacing makes it jarring and distracting. Comes across as no meaning/random noise, style might work sometimes but I'd prefer more meaningful representations.

CPU immediately spikes and stays high whenever I open the cellular automata page, clearly inefficient. Enough that my PC fans spin up, meaning I have an immediate feeling that this thing is poorly executed. That means anything related to this is a hard no unless we can do it efficiently.

Yeah I don't like it. It seems like if the cellular automata is actually connected to the underlying proof being advertised, it should either have an empty pane that lets it breathe through to the foreground (lots of dead space anyways) possibly framed by other panes, or its just randonm and doesn't really need to exist.

19. Parse Pipeline
> A left-to-right pipeline: repository -> parse -> graph -> grounded model actions -> eval results.
> Each stage is a box with restrained animation.
> Clear product explanation for non-experts.

- http://localhost:8080/?prototype=hero_parse_pipeline_v1

Not a bad concept to have panes for each phase like this, but execution is boring. All of them have exactly the same `------>` visual and the animation finishes fast enough that the arrow is mostly inactive, so it just feels like a placeholder or something. I'm not sure if animations were planned here but I don't see any part from the text/noise reveal which id decent but again does finish on all items in the bottom line, e.g. "input surfac$"

Another direction might work:
- instead of identically laid out vertical panes, we could do:
  - horizontal panes, maybe 40%-60% width
  - first pane for "01 Repository" starts furthest left aligned
  - each following pane shifted a bit to the right, for a downward staircase effect
- The meaningless `--->` arrows can then be animated to extend as the user scrolls down, e.g. (supposing this is not landing since its not landing material, but a 3rd or 4th screen-height scroll down) initially when the first item "01 Repository" pane appears, the arrow is small `-->` and then as the user scrolls down, the arrow extends until it has the same width as the offset with the second pane, something like:
```text
Initial
Pane 1  |------------------|
  arrow  o->
Pane 2          |------------------|
  arrow          o
Pane 3                  |------------------|
  arrow                  o



Mid-1
Pane 1  |------------------|
  arrow  o----->
Pane 2          |------------------|
  arrow          o->
Pane 3                  |------------------|
  arrow                  o


Mid-2
Pane 1  |------------------|
  arrow  o----->
Pane 2          |------------------|
  arrow          o----->
Pane 3                  |------------------|
  arrow                  o->

More mid-n per pane, etc

Final
Pane 1  |------------------|
  arrow  o----->
Pane 2          |------------------|
  arrow          o----->
Pane 3                  |------------------|
  arrow                  o---------------->

```
- a bit experimental, but could be compelling.

20. Repo Dissection Table
> Screen looks like a forensic inspection board.
> Sections: repository anatomy, graph extraction, eval evidence, deployment/license.
> A little weird, but strong identity.

- http://localhost:8080/?prototype=hero_repo_dissection_v1

Not sure what happened here, but it feels half-baked. I think this one might have died before it got off the ground.

23. Side-by-Side Human + Model
> Left panel: human-facing repo structure.
> Right panel: model-facing graph context.
> Bottom: proof metrics.
> Explains collaboration directly.

- http://localhost:8080/?prototype=hero_human_model_v1

Some good, some bad.

Bad:
- "HUMAN" and "MODEL" in "Bridge" background colors change back and forth, but its just noisy.
- Model Graph view: unpolished, lines don't actually connect, doesn't really correlate to the other image. They are trying to communicate different things, rather than the "human" vs. "model" perspective.
- proof anchor doesn't really fit in model graph view, feels bolted on.
- proof at the bottom is an afterthought, I didn't even see it until after a couple minutes.
- too noisy in general, the text changing in "graph view centers" doesn't tell me anything, its just annoying


Good:
- The idea of using a file tree somewhere is good. Kind of works here. The tree doesn't look that good though, not sure if it is the charset or glyphs used for th elines, but they don't look that good.
- concept is good: "model" perspective vs "human" perspective, just execution sucks.



24. LLM Session Playback
> A simulated terminal conversation shows the model navigating with structural awareness.
> Proof card on side confirms the behavior is grounded in real eval data.
> This could be one of the strongest product demos.

Good: 
- concept, some of execution
- The idea of having a widget we can place somewhere with a scrolling conversation playing out is a great idea, we want it, it just needs to not suck.

Bad:
- USER/ASSISTANT/TOOL exist and all are revealed in parallel, wants to read like each message is appearing in realtime.
- "click this pane to restart" doesn't work


- http://localhost:8080/?prototype=hero_llm_session_playback_v1
