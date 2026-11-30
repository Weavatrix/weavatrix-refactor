# `extract_duplicate`

Use to plan extraction of an exact duplicate Rust function that is still used: one copy stays and every other used copy becomes a `use` of it, so callers resolve without call-site edits. It does not write. Apply the returned edit plan with `apply_edit_plan`.

## Boundary

Declaration text, including the name, must be the same bytes; only Rust module-level functions are extracted. The first copy by file and line that the others can reach stays, widened to `pub(crate)` when narrower; each other copy becomes `use <module path>::<name>;` with its own visibility and `#[cfg]` lines.

A copy stays in `kept`, with its reason, when it compiles into another crate or under other `cfg`, cannot reach the kept copy, would mean something else in the kept copy's module (a name, a trait in scope, a location macro such as `file!`, an unseen macro expansion), is bound by an attribute such as `#[test]`, is exported, or can load code dynamically. `unproven: true` marks a lack of proof; edits that do not parse are kept too. Unused copies stay for `remove_duplicates`, methods for `share_method_body`. More than 200 replaced copies returns `BLOCKED`.

Pass `symbol` to limit the plan to that function's copies; omit it to scan the repository.

## Result

- `PLANNED` — `deleted` (each replaced copy and its `use` path), `kept`, and `plan`; edits have provenance `EXTRACTED`. `COMPLETE` when every edited file parses and no replaced body calls a method; a method call makes it `PARTIAL` with `TRAIT_IMPORTS_MATCHED_BY_NAME`.
- `NO_EDITS` — no used exact duplicate function; `kept` says why.
- `UNPROVEN` — with `symbol`, its copies stayed for want of proof.
- `NOT_A_SYMBOL` — a method, another non-function, no source range, a declaration the parser does not report, or an unproven declaration end.
- Refusals: `NOT_FOUND`, `SOURCE_UNAVAILABLE`, `INVALID_ARGS`, `STALE_GRAPH` (a recorded range no longer matches its file; rebuild the graph).

## Inputs

- `symbol` (string, optional) — exact symbol id of one function.
- `output_format` ("text" | "json", default "text").

## Minimal call

```json
{
  "name": "extract_duplicate",
  "arguments": {}
}
```

Preview and inspect `deleted` and `kept` before any apply. Always build and run the tests after apply; use `rollback_last_apply` if they fail. The live MCP `tools/list` schema remains authoritative for this installed version.
