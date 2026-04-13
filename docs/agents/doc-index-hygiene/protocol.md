# Protocol

Use this pattern for durable planning or restart doc areas such as `docs/site/`, `docs/agents/`, and similar grouped doc sets.

Rules:

1. Give each logically grouped durable doc area its own directory.
2. Add a `README.md` in that directory, even if the directory is small.
3. Use the `README.md` as a table of contents for the directory.
4. List each durable doc or subdirectory with a short description of its purpose.
5. If a file exists in the directory but is missing from the `README.md`, stop and update the `README.md`.
6. If the `README.md` lists a file or subdirectory that no longer exists, stop and update the `README.md`.
7. If a listed description is stale enough to mislead retrieval, stop and update the `README.md`.
8. Prefer updating an existing indexed directory over creating a new one.
9. Do not create new docs solely to satisfy this protocol.

Intent:

- Keep later agents from opening every file in a directory just to find one note.
- Preserve lightweight restart context without turning the repo into a planning-wiki.
