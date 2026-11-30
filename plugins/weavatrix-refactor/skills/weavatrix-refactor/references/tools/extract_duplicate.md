# `extract_duplicate`

Use to plan extraction of an exact duplicate Rust function that is still used: one copy stays and every other used copy becomes an import of it, so its callers keep resolving without call-site edits. It does not write. Apply the returned edit plan with `apply_edit_plan`.

## Boundary

Two functions match only when their declaration text, including the name, is the same bytes. Extraction is implemented for Rust module-level functions; a family in another language is listed in `kept`. The kept copy is the first by file and line that another copy can reach, and it becomes `pub(crate)` when it is private or narrower. Each replaced copy becomes `use <module path>::<name>;` with that copy's own visibility and `#[cfg]` lines, so a call, a function passed as a value, or a path-qualified use still resolves.

A copy stays in `kept`, with its reason, when it compiles into another crate or under other `cfg` attributes, its module cannot reach the kept copy, a name in its body means another item in its module, the two modules bring different traits into scope for a method call, the body expands a macro that reads where it is compiled (`file!`, `module_path!`) or one whose expansion the plan cannot see, an attribute binds it (`#[test]`), it is exported, or its body can load code dynamically. An unused copy stays for `remove_duplicates`. Identical methods stay for `share_method_body`. A `kept` row with `unproven: true` stayed because the plan could not show the swap keeps behaviour. A family whose edits do not parse is listed in `kept` as `the edit does not parse`. More than 200 replaced copies returns `BLOCKED` and plans nothing.

Pass `symbol` to limit the plan to that function's copies. Omit it to scan the repository.

## Result

- `PLANNED` — `deleted` lists each replaced copy and its `use` path, followed by `kept`, `plan`, `warnings`, and `completeness`. Every edit has provenance `EXTRACTED`. Completeness is `COMPLETE` when every edited file parses and no replaced body calls a method; a body that calls a method makes it `PARTIAL` with the warning `TRAIT_IMPORTS_MATCHED_BY_NAME`.
- `NO_EDITS` — no used exact duplicate function; `kept` says why.
- `UNPROVEN` — with `symbol`, that function's copies stayed for want of proof.
- `NOT_A_SYMBOL` — a method (use `share_method_body`), any other non-function, or a declaration whose end is not proven. `NOT_FOUND`, `SOURCE_UNAVAILABLE`, and `INVALID_ARGS` are refusals.

## Inputs

- `symbol` (string, optional) — exact symbol id of one function.
- `output_format` ("text" | "json", default "text") — text returns concise TextContent; json also returns the stable structuredContent envelope.

## Minimal call

```json
{
  "name": "extract_duplicate",
  "arguments": {}
}
```

Preview and inspect `deleted` and `kept` before any apply. Always build and run the tests after apply; use `rollback_last_apply` if they fail. The live MCP `tools/list` schema remains authoritative for this installed version.
