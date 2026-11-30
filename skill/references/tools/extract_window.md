# `extract_window`

Use to plan extraction of a repeated straight-line statement window inside Rust functions or methods into one new helper function; each copy becomes a call to it. It does not write. Apply the returned edit plan with `apply_edit_plan`.

## Boundary

A window is a run of statements of at least four lines, never a whole body and never the function's tail expression. Its copies match byte for byte, compile into the same crate, and sit under the same `cfg`; copies under different `cfg` attributes are planned per `cfg`, and a lone copy stays. Straight-line means `let` bindings with a simple pattern, assignments to bindings the window declares, operators, casts, field and index reads, tuples, arrays, and method calls on a binding. A free-function call, a macro statement, a branch, a loop, a block, or a closure is not straight-line; `return`, `?`, `break`, `continue`, and `.await` leave the function.

Every outside binding the window reads needs a written type. It is passed by value when it is `Copy`, or dead after the window with no observable `Drop`; otherwise by `&` or `&mut`. A value the window defines that later code may read, including in a macro argument or a format capture, is returned. A binding the window creates and does not return must have no observable `Drop`. The window stays when it reads `self`, names `Self` or a `self::` / `super::` path, names the function's generics or lifetimes or an item declared inside it, writes a binding from outside, moves a field out of a binding read later, would return a borrow, or when the copies disagree on a binding's type or on how the helper must take it.

The helper is named after the first returned binding (`<name>_block`) or `shared_block`, with a numeric suffix when that name is taken. It carries the function's `cfg`, is appended to the first copy's file that every other copy can reach, and is `pub(crate)` when another file calls it. Every name in the window must mean the same item there. A window whose edits do not parse is listed in `kept`. More than 200 windows returns `BLOCKED` and plans nothing.

Pass `symbol` to limit the plan to windows inside that function or method. Omit it to scan the repository.

## Result

- `PLANNED` — `extracted` lists each helper, its file, and how many sites call it, followed by `plan`, `warnings`, and `completeness`. Every edit has provenance `EXTRACTED`. Completeness is `COMPLETE` when every edited file parses and no window calls a method from a module other than the helper's; otherwise it is `PARTIAL` with the warning `TRAIT_IMPORTS_MATCHED_BY_NAME`.
- Kept windows: with `symbol`, `kept` lists every one; without it, `keptCount`, `keptByReason`, and the first 20 rows. A row with `unproven: true` stayed for want of proof; the other reasons (`the window is not straight-line`, `cfg-split copies stay separate`, ...) are outside this tool's shape.
- `NO_EDITS` — no repeated straight-line window that every copy can share unchanged.
- `UNPROVEN` — with `symbol`, its window stayed for want of proof.
- `NOT_A_SYMBOL` — the symbol is not a function or method, or has no source range. `NOT_FOUND` and `INVALID_ARGS` are refusals.

## Inputs

- `symbol` (string, optional) — exact symbol id of one function or method.
- `output_format` ("text" | "json", default "text") — text returns concise TextContent; json also returns the stable structuredContent envelope.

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
