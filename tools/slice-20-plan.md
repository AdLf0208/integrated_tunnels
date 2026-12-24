# Slice 20 plan — the pickup-all click kind (double click)

**Goal:** close the last executable settings-menu click kind: vanilla's `PICKUP_ALL`
(mode 6), the double click that gathers every matching stack onto the cursor. It is
slice 13's coverage row *"Quick-move, swap, throw, drag, creative-clone clicks"* minus
what slices 18/19 already proved.

**Architecture:** the pure rule stays in `src/runtime.rs` (`plan_settings_click`,
`SettingsClick`, `MenuClick`); the game glue in `src/cable.rs` (`click_part_menu`)
builds the click from the open menu and executes the plan through `ItemPlace`
transactions. No new jar family: the menu, its slots and the plan are already carried.

**Spec:** `var/migration/brief-slice-integratedtunnels-topup.md` and the port's slice-13
coverage row.

## Re-gate at the pin (measured before any code)

- `Input::PickupAll` is mode 6 (`input_ordinal`, `network/remote/mod.rs:1942`); the rule is
  `menu/click.rs:560 pickup_all`: it returns when the clicked slot holds an item that may
  be picked up, and otherwise gathers matching stacks from every slot in two passes (the
  first skips full stacks), in the direction of the button, capped at the carried stack's
  maximum.
- The double click is the same slot and button within 250 ms
  (`container_screen::double_click`), decided on the press and acted on at the **release**
  (`inventory_mouse_release` sends `PICKUP_ALL` for a non-shift double release). A press
  with a carried stack starts a quick-craft drag instead of a pickup, so the release's
  gather is the only click it can produce.
- The brief's proposed gesture (click hotbar 0, double-click hotbar 1) reaches the
  brief's expected cursor 6 through place-then-take, not through the gather: the gather
  early-returns on a filled slot. The e2e gesture is therefore a rapid pair on the same
  slot after a take, with a third matching stack as the gather's only source; recorded in
  `notes.md`.

## Global constraints

- Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
- `MenuClickedEvent.mode` is vanilla `ClickType`'s id: 6 is pickup-all.
- The filter slot is a display and the other native slots are inert: a pickup-all there
  gathers nothing (the port's rule; vanilla would gather from the whole menu).
- Hosted pipeline only (`gh-slice.sh`); no host-side cargo.

## Review focus

- The gather never duplicates or loses: the planned amounts are bounded by each slot's
  count and by the cursor's room.
- Two passes: a full stack is skipped on the first pass so partial stacks top up first.
- The clicked slot holding a stack plans nothing (the press already picked it up).
- The right button gathers from the end of the menu backwards.

## Tasks

### Task 1: pure rules + unit tests (RED first)

**Files:** Modify `src/runtime.rs`.

- [ ] Add `pub const CLICK_PICKUP_ALL: i32 = 6;`.
- [ ] Add `MenuClick::player_slots: &'a [Option<Stack<()>>]` (every player slot by index).
- [ ] Add `SettingsClick::PickupAll { from: Vec<(usize, u32)> }`.
- [ ] `plan_settings_click`: on `CLICK_PICKUP_ALL` with a carried cursor, a player slot
      that is empty, gather with `gather_plan`; every other case `Nothing`.
- [ ] `gather_plan`: vanilla's two-pass gather (cap, direction, full-stack skip).
- [ ] Tests: gather order/cap/direction, the early return, an empty cursor, the inert
      slot, and the second pass.

### Task 2: glue

**Files:** Modify `src/cable.rs`.

- [ ] Build `player_slots` from the open menu (`menu.slot_backing` + `stack_shape`).
- [ ] Execute `PickupAll` with one `move_between` per gathered slot, into the cursor.
- [ ] Pass `&[]` in the drag's `MenuClick`.

### Task 3: in-game phases (RED against the old package)

**Files:** Modify `tools/e2e.sh`.

- [ ] S12: take hotbar 1, rapid pair on the same slot, place the cursor; slot 5 reads 6
      and the sources are empty.
- [ ] S13: the differential — the same pair on an inert slot gathers nothing; slot 5
      reads 3 and the matching stack stays.
- [ ] One screenshot after S12, read-opened by the agent.

### Task 4: ladder + record

- [ ] Hosted run via `gh-slice.sh prepare/dispatch/watch-bg/await`; RED first (compile
      errors at the new tests), then GREEN.
- [ ] Bump `horizon-mod.toml`/`Cargo.toml` to 0.2.20, refresh `README.md`.
- [ ] `gh-slice.sh mirror`; read-open the shots; append the notes section and the slice
      report; run the final gates.
