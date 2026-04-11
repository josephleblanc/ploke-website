# tui-skeleton

One-sentence takeaway: best-in-class inspiration for loading and transition states on a terminal-themed site.

What it is: a Ratatui widget crate for animated skeleton placeholders, including blocks, tables, lists, bar charts, typewriter text, and braille-based charts. The core design is stateless and timestamp-driven, so animation is derived from `elapsed_ms` rather than internal state.

Why it matters for the Ploke site: a marketing page needs to feel alive without becoming noisy. This crate shows how to make data-loading states look intentional, especially if the landing page surfaces eval graphs, metrics panels, or streamed copy before the data settles.

Ideas worth borrowing: use timestamp-driven animation, not component-local timers; design loading states that look like real terminal panes instead of generic spinners; make skeletons reflect the eventual content shape, especially for charts and tabular eval results.

Risks or constraints: it is a TUI crate, not a web UI system, so the rendering model will need adaptation for WASM and DOM or canvas output. The motion vocabulary is subtle by design, which is good for credibility but not enough for a single wow moment on its own.

Recommendation for this prototype: direct inspiration. Build the site's loading and "data arriving" states around this pattern, and use it for the eval-results section and any delayed blog or metrics fetches.
