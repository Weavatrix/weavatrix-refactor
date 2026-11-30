# `share_method_body`

Use to plan one shared helper for methods on different types whose bodies are identical; each method stays as a wrapper that passes its fields to the helper. It does not write. Apply the returned edit plan with `apply_edit_plan`.

## Boundary

The text between the braces must be the same bytes; sharing is implemented for Rust. Same-type copies stay with `remove_duplicates`, free functions with `extract_duplicate`. The body must be one expression over `self` fields (field reads, literals, arithmetic and unary operators, method calls on a field); a local, a bare `self`, or a method called on `self` keeps the family.

Each field the body reads is passed by value, `&`, or `&mut`, as its use and the receiver require. Refused: a non-`Copy` field read by value, a `Copy` receiver also read by value from `&mut self`, `self` taken by value or borrowed differently, field or return types that resolve to different items or that a free function cannot write (`Self::Out`, the struct's lifetime, a generic), a returned borrow with no borrowed field, and methods under different `cfg`.

The helper, `<method>_of` suffixed until the name is new to the repository's code, carries the methods' `cfg`, goes in the first method's file, and is `pub(crate)` when a wrapper in another file calls it. When the body calls a method, a wrapper file left importing a name it no longer uses is refused. More than 200 methods returns `BLOCKED`.

Pass `symbol` to limit the plan to that method's identical bodies; omit it to scan the repository.

## Result

- `PLANNED` — `helpers` (each helper, its file, the methods that call it), `kept`, and `plan`; edits have provenance `EXTRACTED`. `COMPLETE` when every edited file parses and no shared body calls a method from a wrapper outside the helper's file; such a call makes it `PARTIAL` with `TRAIT_IMPORTS_MATCHED_BY_NAME`. A family whose edits do not parse stays in `kept`.
- `NO_EDITS` — no identical method body on different types could be shared safely; `kept` says why.
- `NOT_A_SYMBOL` — not a method, no source range, a declaration the parser does not report, or an unproven declaration end.
- Refusals: `NOT_FOUND`, `SOURCE_UNAVAILABLE`, `INVALID_ARGS`, `STALE_GRAPH` (a recorded range no longer matches its file; rebuild the graph).

## Inputs

- `symbol` (string, optional) — exact symbol id of one method.
- `output_format` ("text" | "json", default "text").

## Minimal call

```json
{
  "name": "share_method_body",
  "arguments": {}
}
```

Preview and inspect `helpers` and `kept` before any apply. Always build and run the tests after apply; use `rollback_last_apply` if they fail. The live MCP `tools/list` schema remains authoritative for this installed version.
