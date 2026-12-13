# Design

## Context

See proposal.md — Why. The requirements are in
`specs/explorer/spec.md`.

Today the composition-row context menu in
`crates/field-assist/src/components/explorer.rs` offers `Reveal Parent`
when the row has a parent, then `Close`. Group headers already offer
`Rename...`, which calls `begin_rename`. Shift+Enter is bound to the
explorer-local action `RenameSelected` in the `Compositions` key context.
That action calls `begin_rename` for `selected_or_active()`. Committing the
field trims the text, ignores an empty name, and dispatches
`ExplorerEvent::Rename { id, name }`. `app.rs` applies that as an in-memory
display title and refreshes the explorer. This change does not touch
prefetch or the CPAL callback.

`PopupMenuItem::action` is how gpui-component paints a key hint: it
resolves the action against the context-menu trigger's focus handle.
When the item also has `on_click`, the click runs the handler and does
not dispatch the action. The hint widget formats `shift-enter` as `⇧⏎`
on macOS and `Shift+Enter` on Windows and Linux.

## Goals / Non-Goals

**Goals:**

- Add `Rename...` on the composition row by calling the existing
  `begin_rename` path for that row's document id.
- Paint the real `shift-enter` binding as the item's hint.

**Non-Goals:**

- No new action, command id, or change to `commit_rename` or the host
  handler. See proposal.md — Non-goals.
- No GPUI render harness. `field-assist` has no explorer menu test, and
  this item is a few lines inside `Render`.

## Decisions

### 1. The click renames the opened row

**Choice:** The item's `on_click` calls
`begin_rename(RenameTarget::Document(id))` with the row captured by the
menu closure, and sets `selected` to that id so the highlight matches
the editor.

**Alternatives:** Dispatching `RenameSelected` would rename
`selected_or_active()`, which can be a different composition than the
one whose menu was opened. A new event emitted on click would skip the
inline editor and has no name to carry.

### 2. The hint comes from `RenameSelected`, and the click does not

**Choice:** Attach `.action(Box::new(RenameSelected))` so the menu looks
up `shift-enter` on the row's trigger, which sits under the panel's
`Compositions` key context. Keep `on_click` so the action is hint-only.

**Alternatives:** A hardcoded `"Shift+Enter"` label would be wrong on
macOS (`⇧⏎`) and would drift if the binding changed. Omitting `on_click`
and relying on action dispatch hits the wrong row (decision 1).

### 3. Place `Rename...` before `Close`

**Choice:** Build the menu as `Reveal Parent` (when the row already
shows it), then `Rename...`, then `Close`. The label matches the
group-header rename item.

**Alternatives:** Putting `Rename...` after `Close` splits the existing
items.

### 4. Stay inside `field-assist`

**Choice:** No new crate and no sibling-crate edge. The menu, the
binding, and `ExplorerEvent::Rename` already live in the application.
`docs/ARCHITECTURE.md` does not call for a leaf-crate change here.
Playback and monitor paths are unchanged: nothing runs on prefetch or
the CPAL callback.

## Risks / Trade-offs

- [Key hint resolves empty because the trigger's key context is not
  `Compositions`] → The row is painted inside the panel that sets that
  context, and the context menu registers its trigger focus handle on
  that element for this lookup. If the hint is still blank, set the
  menu's action context to the explorer focus handle.
- [Keyboard rename and the menu disagree about which row] → The menu
  closure holds the row id; it does not call `selected_or_active()`.

## Migration Plan

No persisted data, keymap file, or command id changes. Removing the
menu item restores the previous context menu; Shift+Enter keeps working.
