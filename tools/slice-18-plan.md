# Slice 18 plan — the settings-menu click kinds: quick-move (shift) and right-click

**Goal:** close slice 13's recorded gap row *"Quick-move, swap, throw, drag,
creative-clone clicks"* for the two kinds the pin's `ctl click-slot SLOT [right]
[shift]` can drive in game: quick-move (shift-click) and right-click. Swap, throw,
drag and creative clone have no `ctl` command and stay unexecuted (unit-pinned).

**Architecture:** the pure click rules live in `src/runtime.rs`
(`plan_settings_click`, `SettingsClick`) with unit tests; the game glue lives in
`src/cable.rs` (`click_part_menu` executes a plan, `move_between` moves stacks in
one transaction). No new jar family: the menu, its slots and the plan are already
carried and proven.

**Spec:** `var/migration/brief-slice-integratedtunnels-topup.md` and the port's
gap row from slice 13.

## Global constraints

- Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
- `MenuClickedEvent.mode` is vanilla `ClickType`'s id (the hook's doc): 0 pickup,
  1 quick-move, 2 swap, 3 clone, 4 throw, 5 quick-craft, 6 pickup-all.
- The filter slot is a display, not storage: a click sets the filter but never
  leaves items in the slot, and nothing enters the other native slots.
- Hosted pipeline only (`gh-slice.sh`); no host-side cargo.

## Review focus

- A quick-move must never lose an item: the cursor is returned through the
  player's own insert, and what it refuses stays on the cursor.
- A refused slot must leave both the slot and the cursor unchanged (the
  differential).
- The right-click half must be the vanilla pickup rule already in the plan
  (take half rounded up, place one, merge one), proven in game, not a new rule.
- The unexecuted modes stay `Nothing`, pinned by a test, so a future mode cannot
  start moving items silently.

## Tasks

### Task 1: pure rules + unit tests (RED first)

**Files:** Modify `src/runtime.rs`.

- [ ] Add `pub const CLICK_QUICK_MOVE: i32 = 1;`.
- [ ] Add `SettingsClick::SetFilterAndReturn(Option<String>)`.
- [ ] `plan_settings_click`: on `CLICK_QUICK_MOVE`, a filter slot with a cursor
      sets the filter and returns the cursor; a player slot, an other slot and
      an empty cursor move nothing. Every other mode stays `Nothing`.
- [ ] Tests: the quick-move rules above, and one test pinning modes 2-6 to
      `Nothing`.

**Verification:** the hosted red run fails to compile exactly against the new
tests (`E0425`/`E0599`: no `CLICK_QUICK_MOVE`, no `SetFilterAndReturn`).

### Task 2: glue (GREEN)

**Files:** Modify `src/cable.rs`, `tools/e2e.sh`, `horizon-mod.toml`,
`Cargo.toml`, docs.

- [ ] `cable.rs`: execute `SetFilterAndReturn` (save the filter, refresh the
      slot, then return the cursor stack to the player through the first free
      main-inventory slot, reusing the removal path's place search).
- [ ] e2e: a right-click takes half a stack and the next click places it; a
      shift-click on the filter sets it and returns the cursor (the empty-cursor
      click then clears it); the differential is a shift-click on an inert
      native slot that changes neither the slot nor the cursor.
- [ ] `horizon-mod.toml` + `Cargo.toml`: 0.2.18 (main is at 0.2.17, no open PR).
- [ ] Docs: README, notes.md (coverage table, Skills/Visual/CI lines), RECEIPT,
      CONTENT, VALIDATION.

**Verification:** hosted green run: fmt/clippy/test, package x2 identical,
check/fits, e2e PASS + `EXIT:0`, inverted SELFTEST `EXIT:1`; then
`gh-slice.sh mirror` and the final gates.

## Interfaces

- `runtime::CLICK_QUICK_MOVE`, `runtime::SettingsClick::SetFilterAndReturn`.
- `cable::click_part_menu` handles the new variant.
