# Proposal

## Why

A composition in the explorer can already be renamed in place with
Shift+Enter, but the composition context menu does not offer that action.
Group headers do. The menu is the place people look for row actions, so
rename is easy to miss.

## What Changes

- Add a `Rename...` item to the explorer context menu on a composition
  row.
- Show the existing Shift+Enter binding beside that item.
- Choosing `Rename...` starts the same in-place edit that Shift+Enter
  starts.
  Committing a non-empty name emits `ExplorerEvent::Rename` for that
  composition.
- Note the menu item in `docs/spec/SPEC-application.md`, which today
  describes composition rename as Shift+Return only and lists context-menu
  actions that omit it.

## Capabilities

### New Capabilities

- `explorer`: the compositions explorer — row actions, in-place rename, and
  how a menu item and a keybinding reach the same `ExplorerEvent`.

### Modified Capabilities

<!-- None. application-menu covers the menu bar, not the explorer context
     menu. No existing spec states explorer rename behavior. -->

## Impact

- **Affected host**: FieldAssist (GPUI desktop app) only. `field-batch` and
  `field-play` have no explorer and are unaffected.
- **Affected crate**: `field-assist`, in `components/explorer.rs`. The host
  handler for `ExplorerEvent::Rename` in `app.rs` stays as it is. No new
  crate dependency and no sibling-crate edge.
- **Docs**: the Explorer section of `docs/spec/SPEC-application.md`.
- **Realtime risk**: none. The menu and the rename field run on the UI
  thread and do not touch the CPAL output callback, prefetch, or monitor
  DSP.

## Non-goals

- No change to group-header menu items (`Rename...`, `Add Group...`,
  `Delete Group`) or to `ExplorerEvent::RenameGroup`.
- No new menu-bar command, keymap entry, or Lua `app:command`. Shift+Enter
  stays the explorer-local `RenameSelected` binding.
- No change to what a committed rename does: in-memory display title,
  dirty until save. The menu is another way to start that edit.
- No rename of the composition file from the menu, and no rename while the
  inline editor is not used (the event still carries the committed name).
