# Ploke Website Prototype Brief

## Product framing

Ploke is a Rust-focused TUI for LLM-human collaboration that gives the model a structural representation of the codebase by parsing it into a code graph.

The site should make three things obvious very quickly:

- This is built for serious Rust developers who live in the terminal.
- The product has measurable performance claims backed by eval results.
- There are clear next steps: GitHub, blog, and commercial-license contact.

## Audience

- Primary: Rust developers, terminal-heavy engineers, OSS-native technical evaluators.
- Secondary: technical founders, engineering leaders, and investors looking for signals of real technical differentiation.

## Experience bar

- The site should feel unmistakably terminal-native, not merely dark with monospace text.
- Interaction should create curiosity and credibility, not delay comprehension.
- Motion should reward attention in short bursts and then get out of the way.
- The landing page should communicate proof before polish by surfacing recent eval data early.

## Likely stack direction

- Rust-first frontend compiled to WebAssembly.
- Strong candidates for experimentation:
  - `ratzilla` if we want a true terminal-rendered web surface.
  - A conventional Rust web UI stack plus terminal-inspired rendering for cases where DOM ergonomics matter more than purity.
- Static content pipeline for blog and docs can be decided later; for the prototype, content can be hard-coded or file-backed.
- Eval charts may need either:
  - terminal-styled custom rendering in canvas/WebGL, or
  - DOM/SVG charts skinned to match the terminal system.

## Design principles

- Terminal aesthetic should come from layout logic, motion, and interaction patterns, not only color choices.
- The page should have a clear information hierarchy despite the terminal styling.
- Every visual effect should help one of these:
  - establish technical credibility,
  - reinforce the code-graph story,
  - direct attention to proof or action.

## Candidate landing page ideas

- Hero section as a full-screen terminal pane with a code-graph or eval dashboard rather than a static slogan.
- Split-flap or tab-like transitions between proof points instead of standard carousel behavior.
- Theme tokens that let us tune between “serious operator console” and “startup demo terminal” without rewriting components.
- Small interactive moments that imply system depth:
  - graph traversal highlights,
  - parsing or indexing animations,
  - terminal panes reacting to user focus,
  - typed commands that reveal real product facts instead of fake shell jokes.

## Guardrails

- Avoid gimmicks that block reading or make the site feel like a game.
- Avoid dense terminal noise that hides the product message from non-experts.
- Avoid effects that suggest unreliability or benchmark theater around eval claims.

## Open questions for later

- How literal the terminal should be: full terminal renderer versus selective terminal motifs.
- Whether the homepage graph should be live data, a recent snapshot, or a hybrid.
- How much of the blog should share the same terminal-native pane system versus shifting into a more reading-optimized layout.
