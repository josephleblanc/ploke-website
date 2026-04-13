# Ploke tool surface summary

Source surface in `ploke-tui/src/tools` exposes 9 tools:
- `request_code_context`
- `code_item_lookup`
- `code_item_edges`
- `read_file`
- `list_dir`
- `create_file`
- `non_semantic_patch` (`ns_patch`)
- `apply_code_edit`
- `cargo`

## Graph / retrieval / context

- `request_code_context`
- `code_item_lookup`
- `code_item_edges`

Value: these are the “understand the codebase” tools. They find relevant context, resolve code items, and expose graph neighbors so the agent can orient itself before editing.

## File / edit / build

- `read_file`
- `list_dir`
- `create_file`
- `non_semantic_patch`
- `apply_code_edit`
- `cargo`

Value: these are the “act on the workspace” tools. They read files, inspect directories, stage or apply changes, and run `cargo check` / `cargo test` for verification. There is no general shell tool here.

## What not to surface directly

- Avoid raw tool names in demo copy where possible. Use plain labels like “ask for context”, “inspect code graph”, “read file”, “stage edit”, “run checks”.
- `non_semantic_patch` / `ns_patch` and `read_file` / `ns_read` are internal names; the aliasing is implementation detail.
- `ToolUiPayload`, `ToolVerbosity`, `ToolErrorWire`, and `ToolErrorCode` are transport/detail types, not demo concepts.
- `node_kind` values like `function` / `method` are schema details; only surface them if the annotated demo needs the distinction.
- `cargo` is constrained to `check` / `test` with fixed flags, so it should read as verification, not arbitrary command execution.
- `create_file` stages work for approval first; it should not be presented as an immediate write primitive.

## Schema notes

- `ToolName` is the canonical enum in `ploke-core`; several tools have aliases (`ns_read`, `ns_patch`).
- Each tool module owns a strict JSON schema (`additionalProperties: false` in most cases) plus owned/borrowed params and a typed result.
- The useful split for the website is semantic context vs workspace action, not the internal `Tool` trait machinery.
