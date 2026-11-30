# `extract_window`

Use to plan extraction of a repeated straight-line statement window inside Rust functions or methods into one new helper; each copy becomes a call to it. It does not write. Apply the returned edit plan with `apply_edit_plan`.

## Boundary

A window is four or more lines of statements, never a whole body or the tail expression, repeated byte for byte in one crate under one `cfg`. Straight-line means simple `let` bindings, assignments to its own bindings, operators, casts, field and index reads, tuples, arrays, and method calls on a binding; control flow, blocks, closures, `?`, `.await`, free-function calls, and macro statements keep it.

Outside bindings it reads need written types and are passed by value, `&`, or `&mut`; a value later code may read is returned. It also stays when it touches `self`, `Self`, `self::` or `super::` paths, or the function's generics, lifetimes, or inner items, writes an outside binding, moves a field out of a binding read later, would return a borrow, or its copies disagree on a binding.

The helper, `<name>_block` after the first returned binding or `shared_block`, carries the function's `cfg`, goes in the first copy's file that every other copy can reach, and is `pub(crate)` when another file calls it. More than 200 windows returns `BLOCKED`.

Pass `symbol` to limit the plan to windows inside that function or method; omit it to scan the repository.

## Result

- `PLANNED` — `extracted` (each helper, its file, its call-site count) and `plan`; edits have provenance `EXTRACTED`. `COMPLETE` when every edited file parses and no window calls a method from another module than the helper's; such a call makes it `PARTIAL` with `TRAIT_IMPORTS_MATCHED_BY_NAME`.
- Kept windows are all in `kept` with `symbol`; otherwise `keptCount`, `keptByReason`, and the first 20 rows. `unproven: true` marks a lack of proof; edits that do not parse are kept too.
- `NO_EDITS` — no repeated straight-line window that every copy can share unchanged.
- `UNPROVEN` — with `symbol`, its window stayed for want of proof.
- `NOT_A_SYMBOL` — not a function or method, or no source range.
- Refusals: `NOT_FOUND`, `INVALID_ARGS`, `STALE_GRAPH` (a recorded range no longer matches its file; rebuild the graph).

## Inputs

- `symbol` (string, optional) — exact symbol id of one function or method.
- `output_format` ("text" | "json", default "text").

## Minimal call

```json
{
  "name": "extract_window",
  "arguments": {
    "symbol": "<exact symbol id>"
  }
}
```

Preview and inspect `extracted`, the helper signature in `plan`, and `kept` before any apply. Always build and run the tests after apply; use `rollback_last_apply` if they fail. The live MCP `tools/list` schema remains authoritative for this installed version.
