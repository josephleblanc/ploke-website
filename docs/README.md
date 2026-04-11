# Ploke Website Prototype Docs

This crate is a research and prototyping sandbox for a Rust-first website for Ploke.

The initial direction for this prototype:

- Build the site in Rust with WebAssembly.
- Lean hard into a terminal aesthetic without losing clarity around the product story.
- Front-load proof via eval stats and graph-driven messaging on the landing page.
- Keep strong calls to action for GitHub, blog, and commercial-license contact.
- Explore interaction patterns that impress terminal-native Rust developers while still reading as credible to non-technical visitors.

Research notes for inspiration crates live in [`docs/research`](/home/brasides/code/ploke-dev/docs/research/README.md).

Additional working areas:

- [`docs/decisions/`](/home/brasides/code/ploke-dev/docs/decisions) for durable design and architecture decisions.
- [`prototypes/`](/home/brasides/code/ploke-dev/prototypes/README.md) for parallel design tracks.
- [`data/evals/`](/home/brasides/code/ploke-dev/data/evals/README.md) for staged eval artifacts and derived website-facing data.

Workflow note:

- [`docs/decisions/prototype-workflow.md`](/home/brasides/code/ploke-dev/docs/decisions/prototype-workflow.md) defines how prototype files, shared render contracts, and shell snapshots should be used during design iteration.
