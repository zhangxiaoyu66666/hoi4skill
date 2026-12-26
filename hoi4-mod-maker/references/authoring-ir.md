# Typed authoring IR

Run `hoi4skill schema` for the current JSON example. Keep `schema` set to
`hoi4skill.authoring_ir.v1`. Every document needs `tag` and `prefix`.
Omitting any of the four arrays below produces no edits for that system.

| Array | Required fields for a useful entry | Behaviour |
| --- | --- | --- |
| `dynamic_modifiers` | `id`, `name`, `scripted_effect`, `entries` | Each entry pairs an indexed `modifier` with a unique `variable` and numeric `initial` (default 0). Calling the generated helper sets each variable and attaches the modifier. Calling it again resets the variables. |
| `on_actions` | `hook`, `event` | Use an `on_…` hook verified in the target game and a namespace-qualified event ID from the effective index or this IR. One file per pair lets new hooks coexist with existing handlers. |
| `scripted_localisation` | `name`, ordered `texts` | Each text supplies `key`, `text` and optionally a `trigger` statement list. Place an unconditional fallback last. Author placeholders such as `【我国】` compile to game tokens. |
| `opinion_modifiers` | `id`, `name`, integer `value` | Optional `months`, `decay` and `trade`. Each `add_opinion_modifier` block needs a `target` and a `modifier` matching a local or indexed definition. |

Use a unique prefix and identifiers. Check that the same hook and event have
not already been registered manually in a different file. Reapplying identical
generated declarations is safe. If the generated path belongs to another layer
or contains divergent text, resolve the conflict before applying. The compiler
does not decide whether a particular hook exposes the scope your event needs.

```text
hoi4skill apply-ir --input ir.json --mod-root "<mod>" --game-root "<game>" --strict-code-index --dry-run --output preview.json
hoi4skill apply-ir --input ir.json --mod-root "<mod>" --game-root "<game>" --strict-code-index --output applied.json
hoi4skill validate "<mod>" --game-root "<game>" --strict-code-index
```

Repeat `--mod-path "<dependency>"` for each dependency in load order where
automatic discovery is insufficient. Review `preview_diff` before running
the second command. The third command checks files on disk. Test the hooks,
scope and visible strings in the game separately.
