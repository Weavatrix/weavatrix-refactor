# `share_method_body`

Use to plan one shared helper for methods on different types whose bodies are identical. Each method stays as a wrapper that passes its fields to the helper. It does not write. Apply the returned edit plan with `apply_edit_plan`.

## Boundary

Two bodies match when the text between the braces is the same bytes. Sharing is implemented for Rust. Methods on the same type stay with `remove_duplicates`; identical free functions belong to `extract_duplicate`. The body must be one expression over `self` fields: field reads, literals, arithmetic and unary operators, and method calls on a field. A `let` or other local, a bare `self`, or a method called on `self` itself keeps the family.

The helper takes the fields the body reads, in the order they appear. A field whose type is known to be `Copy` is passed by value, or as `&mut self.f` when it is only a call receiver in `&mut self` methods, since the call may change it. Any other field is passed as `&self.f`, or `&mut self.f` from `&mut self` methods, when the body only calls methods on it. A non-`Copy` field read by value, methods that take `self` by value, methods that borrow `self` differently, and a `Copy` call receiver that is also read by value from `&mut self` are refused. Field and return types must resolve to the same item in every copy through each module's imports and aliases; a type a free function cannot write (`Self::Out`, the struct's lifetime, a generic parameter) is refused. A returned borrow is tied to one `'a`; with no borrowed field to tie it to, the family is refused. The methods must compile under the same `cfg` conditions, module-level ones included, and the helper carries them.

The helper is named `<method>_of`, with a numeric suffix when taken, and the name must not occur anywhere in the repository's code yet. It is appended to the first method's file and is `pub(crate)` when a wrapper in another file calls it. When the body calls a method, a wrapper file that imports a name it would no longer use is refused. A family whose edits do not parse is listed in `kept`. More than 200 methods returns `BLOCKED` and plans nothing.

Pass `symbol` to limit the plan to that method's identical bodies. Omit it to scan the repository.

## Result

- `PLANNED` — `helpers` lists each helper, its file, and the methods that now call it, followed by `kept`, `plan`, `warnings`, and `completeness`. Every edit has provenance `EXTRACTED`. Completeness is `COMPLETE` when every edited file parses and no shared body calls a method from a wrapper in another file than the helper; otherwise it is `PARTIAL` with the warning `TRAIT_IMPORTS_MATCHED_BY_NAME`.
- `NO_EDITS` — no identical method body on different types could be shared safely; `kept` says why.
- `NOT_A_SYMBOL` — the symbol is not a method, has no source range, or its declaration end is not proven. `NOT_FOUND`, `SOURCE_UNAVAILABLE`, and `INVALID_ARGS` are refusals.

## Inputs

- `symbol` (string, optional) — exact symbol id of one method.
- `output_format` ("text" | "json", default "text") — text returns concise TextContent; json also returns the stable structuredContent envelope.

## Minimal call

```json
{
  "name": "share_method_body",
  "arguments": {}
}
```

Preview and inspect `helpers` and `kept` before any apply. Always build and run the tests after apply; use `rollback_last_apply` if they fail. The live MCP `tools/list` schema remains authoritative for this installed version.
