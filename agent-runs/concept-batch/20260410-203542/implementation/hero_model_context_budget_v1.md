# hero_model_context_budget_v1

Progress:

- implemented a self-contained prototype in `src/ui/prototypes/hero_model_context_budget_v1.rs`
- used the shared `hero.json` eval snapshot for proof
- kept the page to five panes: `header`, `claim`, `compare`, `proof`, `footer`
- built a context-budget comparison between raw file stuffing and graph-selected context

Notes:

- the claim and proof remain readable without depending on heavy animation
- the moving budget marker is intentionally light-weight and only affects the comparison/proof lines
- the prototype is not registered in `src/ui/prototypes/mod.rs` yet, per instruction

