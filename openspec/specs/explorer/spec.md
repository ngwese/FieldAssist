# explorer Specification

## Purpose

Defines composition-row actions in the FieldAssist explorer, including
in-place rename and how the context menu and Shift+Enter reach the same
rename.

## Requirements

### Requirement: Composition context menu includes Rename

The context menu on a composition row in the explorer SHALL include a
`Rename...` item. That item SHALL show the key hint for the explorer's
existing Shift+Enter rename binding: `⇧⏎` on macOS, and `Shift+Enter` on
Windows and Linux. See the Explorer section of
`docs/spec/SPEC-application.md` for the rest of the panel.

#### Scenario: Rename is offered on a composition

- **WHEN** the user opens the context menu on a composition row
- **THEN** the menu contains a `Rename...` item
- **AND** the item shows the Shift+Enter key hint for that platform

#### Scenario: A composition with a parent keeps Reveal Parent

- **WHEN** the user opens the context menu on a composition row that
  already shows `Reveal Parent`
- **THEN** the items are `Reveal Parent`, then `Rename...`, then `Close`

#### Scenario: A composition without Reveal Parent

- **WHEN** the user opens the context menu on a composition row that does
  not show `Reveal Parent`
- **THEN** the items are `Rename...`, then `Close`

### Requirement: Rename starts in-place edit of that row

Choosing `Rename...` SHALL start the same in-place title edit that
Shift+Enter starts, for the composition whose menu was opened. The editor
SHALL be seeded with that composition's current display name. Opening the
menu item SHALL NOT change the display name before the edit is committed.

#### Scenario: Menu renames the opened row

- **GIVEN** one composition is selected
- **AND** the user opens the context menu on a different composition
- **WHEN** the user chooses `Rename...`
- **THEN** the in-place editor opens on the composition whose menu was
  opened
- **AND** the field shows that composition's current display name

#### Scenario: Choosing Rename does not commit a name

- **WHEN** the user chooses `Rename...`
- **THEN** the composition's display name is unchanged until the edit is
  committed

### Requirement: A committed menu rename matches Shift+Enter

Committing a non-empty name from a menu-started edit SHALL apply the same
in-memory display title as committing a Shift+Enter rename, and SHALL mark
the composition modified until it is saved. The Explorer section of
`docs/spec/SPEC-application.md` describes that in-memory title.

#### Scenario: Commit applies the new title

- **GIVEN** the user started rename from the composition context menu
- **WHEN** the user commits a non-empty name
- **THEN** that composition's display name becomes the committed name,
  with surrounding whitespace removed
- **AND** the composition is marked modified until it is saved

### Requirement: Abandoning the edit keeps the title

A blank or whitespace-only commit, and cancelling the edit, SHALL leave
the composition's display name unchanged.

#### Scenario: Blank commit keeps the title

- **GIVEN** the user started rename from the composition context menu
- **WHEN** the user commits a blank or whitespace-only name
- **THEN** the composition's display name is unchanged

#### Scenario: Cancel keeps the title

- **GIVEN** the user started rename from the composition context menu
- **WHEN** the user cancels the edit
- **THEN** the composition's display name is unchanged
