# hero_professional_terminal_v1

## Progress

- Started implementation of the restrained terminal landing page concept.
- Chosen layout: header, left claim pane, right proof pane, footer.
- Using `hero.json` for batch, model, and eval metric data.
- Pane ids planned for snapshot testing: `header`, `claim`, `proof`, `footer`.

## Final Notes

- Added `src/ui/prototypes/hero_professional_terminal_v1.rs` with a static, readable hero layout.
- The hero uses a two-column body: claim copy on the left, graph/proof on the right.
- The proof pane shows a compact graph-style visual plus eval batch, model, success, and instance counts.
- Verification: `cargo fmt --all` passed; `cargo check` passed with only existing warnings in unrelated prototypes.
