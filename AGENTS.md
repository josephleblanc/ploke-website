# AGENTS

This repository is a prototype sandbox for the Ploke website.

Primary workflow references:

- [`docs/decisions/prototype-design-guidelines.md`](/home/brasides/code/ploke-dev/docs/decisions/prototype-design-guidelines.md)
- [`docs/decisions/prototype-workflow.md`](/home/brasides/code/ploke-dev/docs/decisions/prototype-workflow.md)
- [`docs/decisions/site-role-framing.md`](/home/brasides/code/ploke-dev/docs/decisions/site-role-framing.md)
- [`docs/site/README.md`](/home/brasides/code/ploke-dev/docs/site/README.md)

Working rules:

- Treat major design directions as self-contained prototype files.
- Keep shared render traits and snapshot tooling stable across prototypes.
- Prefer copying a prototype file to start a new experiment instead of abstracting too early.
- Promote UI pieces into shared code only after they survive across multiple prototypes.
- Use shell snapshots to inspect full pages, individual panes, and sparse animation frames before making aesthetic judgments.
- When asked to review UI snapshots, capture the snapshot output with `tee` into the relevant review/run directory before writing conclusions. The review should cite the saved snapshot file paths so later agents can confirm which terminal frames were evaluated.
- When the user asks for a handoff doc, create or update a concise restart-focused state file in the relevant run directory. It should include current objective, immediate next step, active files/directories, prototype names or commands, verification status, known warnings/blockers, and any workflow rules needed after compaction.
- Keep shared infrastructure performance-aware by default: prefer borrowed data, stack values, and static ids over cloning or allocating in hot paths; avoid per-event heap work in shared input/render code unless there is a clear reason.

Current snapshot commands:

- `cargo run -- snapshot full <width> <height>`
- `cargo run -- snapshot inspect <width> <height> <target> [property-index]`
- `cargo run -- snapshot pane <width> <height> <pane-id>`
- `cargo run -- snapshot surface <header|body|footer> <width> <height>`
- `cargo run -- snapshot anim <width> <height> <pane-id> <ms,ms,ms>`
