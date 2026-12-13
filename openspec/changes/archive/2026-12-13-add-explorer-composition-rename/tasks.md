# Tasks

## 1. Composition context menu

- [x] 1.1 In the composition-row `context_menu` in
      `crates/field-assist/src/components/explorer.rs`, add a
      `Rename...` item after `Reveal Parent` (when that item is present)
      and before `Close`. Label it `Rename...`. Attach
      `.action(Box::new(RenameSelected))` so the hint is the existing
      `shift-enter` binding. On click, set `selected` to that row's
      document id and call `begin_rename(RenameTarget::Document(id))`.
      Leave the group-header menu unchanged. Verify
      `cargo build -p FieldAssist` completes with no errors and no
      warnings. If the painted hint is empty, set the menu action
      context to the explorer focus handle and rebuild.

## 2. Explorer documentation

- [x] 2.1 Update the Explorer section of `docs/spec/SPEC-application.md`
      so composition rename is described as Shift+Enter, the composition
      context menu lists `Rename...` before `Close` (and `Reveal Parent`
      when that item already appears), and the in-memory title that
      dirties until save is unchanged. Leave the group-header menu
      description as it is. Verify the section names `Rename...` on the
      composition menu and Shift+Enter, and still says the title is
      in-memory until save.

## 3. Workspace check

- [x] 3.1 Run `cargo fmt`, then `cargo build` and `cargo test`, and
      verify all three complete with no errors and no warnings. No new
      explorer test is required: the menu item calls the existing
      `begin_rename` path, and `field-assist` has no explorer menu
      harness.
