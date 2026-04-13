# ploke-dev

Prototype sandbox for the Ploke website.

## Run

Start the browser app with:

```sh
trunk serve --address 127.0.0.1 --port 8080
```

Then use these local endpoints:

- Main multi-pane site view:
  `http://127.0.0.1:8080/?multi_surface=1`
- Default site entry:
  `http://127.0.0.1:8080/`
- Prototype entry pattern:
  `http://127.0.0.1:8080/?prototype=<prototype_name>`

Most-used prototype routes:

- `http://127.0.0.1:8080/?prototype=page_sections_v1`
- `http://127.0.0.1:8080/?prototype=bar_chart_studies_v1`

Notes:

- The production-style site runtime is the default route at `/`.
- The multi-pane surface we have been iterating on most is `/?multi_surface=1`.
- Prototypes are selected with the `prototype` query parameter.

Useful optional query params on the main site:

- `hero`, for example:
  `http://127.0.0.1:8080/?multi_surface=1&hero=unicode-block`
- `demo-step`
- `demo-line`

Prototype names currently registered in the app include:

- `bar_chart_studies_v1`
- `dashboard_hero_v1`
- `hero_cellular_automata_v1`
- `hero_code_graph_cathedral_v1`
- `hero_codebase_satellite_v1`
- `hero_context_diff_v1`
- `hero_graph_neighborhood_v1`
- `hero_human_model_correlated_v1`
- `hero_human_model_v1`
- `hero_llm_session_playback_v1`
- `hero_minimal_black_box_v1`
- `hero_model_context_budget_v1`
- `hero_noise_to_signal_v1`
- `hero_parse_pipeline_v1`
- `hero_professional_terminal_v1`
- `hero_repo_dissection_v1`
- `hero_static_analysis_dashboard_v1`
- `hero_symbol_lookup_v1`
- `operator_brief_v1`
- `page_sections_v1`
- `section_black_box_opens_v1`

[Ratzilla]: https://github.com/ratatui/ratzilla
[Simple Template]: https://github.com/ratatui/ratzilla/tree/main/templates/simple

## License

Copyright (c) Joseph LeBlanc <joseph.t.leblanc@protonmail.com>

This project is licensed under the MIT license ([LICENSE] or <http://opensource.org/licenses/MIT>)

[LICENSE]: ./LICENSE

## Temporary Graph Extraction

This repo now includes a temporary native-only graph extraction workflow behind
the `graph-extract` feature.

Purpose:

- inspect real Ploke graph databases during `03 / explanation` design work
- experiment with bounded neighborhood selection and graph pruning
- export compact site-local graph snapshots once we know the representation we want

Current command:

```sh
cargo run --features graph-extract --bin extract_graph_snapshots -- primary
```

This path is intentionally temporary and should be removed after the website
has stable graph snapshot assets and no longer needs direct `ploke-db`
dependencies.
