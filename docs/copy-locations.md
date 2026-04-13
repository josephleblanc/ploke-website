# Copy Locations

Quick index for website copy that is likely to need direct editing.

- [`src/site/components/section.rs`](/home/brasides/code/ploke-dev/src/site/components/section.rs)
  Section-level copy for the production site, including `HOME_SECTIONS`, the demo copy variants, the top framing text for `03 / explanation`, and the dedicated `05 / call to action` route copy.
- [`src/site/components/explanation_graph.rs`](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
  Product-facing copy for the explanation section body: the left-column explanation cards and the selected-node annotation card text.
- [`src/site/components/header_nav.rs`](/home/brasides/code/ploke-dev/src/site/components/header_nav.rs)
  Header/nav labels and section naming that show up across the site shell.
- [`src/site/components/footer.rs`](/home/brasides/code/ploke-dev/src/site/components/footer.rs)
  Footer labels and progress copy in the production site shell.

Notes:

- The current explanation-section tone is grounded in the main Ploke repo README and tool/parser code, not placeholder marketing copy.
- If new durable copy docs are added under `docs/`, update [`docs/README.md`](/home/brasides/code/ploke-dev/docs/README.md) so this index stays easy to find.
- If section-specific copy starts accumulating variants, prefer adding them near the owning component file or in `docs/site/<section>/` rather than scattering ad hoc notes.
