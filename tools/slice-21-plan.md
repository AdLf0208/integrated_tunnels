# Slice 21 plan — the offhand swap click kind (F, SWAP button 40)

**Goal:** execute the offhand swap in the part settings menu, closing slice 19's
coverage row *"Offhand swap | not executed | the plan executes hotbar swaps"*.

**Architecture:** the pure rule stays in `src/runtime.rs`
(`plan_settings_click`, `SettingsClick`, `MenuClick`); the glue in
`src/cable.rs` (`click_part_menu`) names the offhand as the pin's
`ItemPlace::PlayerSlot` and executes the plan through `exchange`, the same
transaction the number-key swap uses.

**Spec:** `var/migration/brief-slice-integratedtunnels-topup.md` (family from the
port's `## Next slice`) and the pin's own `hotbar_swap` offhand branch.

## Re-gate at the pin (measured before any code)

- `container_screen::hotbar_swap` (`crates/horizon-client/src/container_screen.rs:259`):
  the F key is `HotbarKey::Offhand` → menu button **40**, and the whole method is
  gated on `this.menu.getCarried().isEmpty() && this.hoveredSlot != null`.
- `menu/click.rs:201`: `Input::Swap && ((0..9).contains(&button) || button == 40)`
  → `swap(env, target, button)`, where `inv_slot = button` indexes the PLAYER
  container (slot 40 = the off hand) and `target_slot.container == PLAYER &&
  target_slot.index == inv_slot` returns early.
- `MenuSlotBacking::Player(usize)` is the `ENTITY_ITEMS` index (off hand 40), but
  the chest menu's slot list holds only the 36 player slots
  (`native_menu_refs.rs:menu_slot_backing`), so the offhand is **not a menu
  slot**: it is addressed directly.
- `ItemPlace::PlayerSlot` numbers slots as `inventory_tick` does: the off hand is
  **-106**, not 40 (`horizon-mod-vocab/src/block/item_place.rs:25`;
  `entity_capability.rs:298-317` maps `ENTITY_ITEMS` 40 → -106;
  `native_item_places.rs:97` maps `PlayerSlot{-106}` → `Slot::Offhand`).
- `ctl key f tap` exists (`control.rs:key_code` letters) and
  `inventory_input.rs:66` turns F into `HotbarKey::Offhand` in an open menu.

## Global constraints

- Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
- Hosted pipeline only (`gh-slice.sh`); no host-side cargo/build/test/e2e.
- MIT, local-only until publishing is approved (ARCHITECTURE.md §8).
- The filter slot is a display and the other native slots are inert.

## Review focus

- The exchange never loses an item: either side may be empty, and both items
  are journaled in one transaction.
- The offhand is not menu slot 40: the plan must never confuse `ItemPlace`'s
  -106 with the menu backing's ENTITY index 40.
- A click over an inert native slot plans nothing (the differential).
- F is only sent with an empty cursor; the e2e must not carry one.
- The offhand must be cleared afterwards so later phases are unaffected.

## Tasks

### Task 1: pure rules + unit tests (RED first)

**Files:** Modify `src/runtime.rs`.

- [ ] Add `pub const OFFHAND_BUTTON: i32 = 40;` (vanilla's `key.swapOffhand` menu
      button) and `pub const OFFHAND_INVENTORY_SLOT: usize = 40;` (the off
      hand's `ENTITY_ITEMS` index, for the self-slot guard).
- [ ] Add `MenuClick::offhand_stack: Option<&'a Stack<()>>` (the off hand's stack
      a button-40 swap names).
- [ ] Add `SettingsClick::SwapWithOffhand`.
- [ ] `plan_settings_click`: on `CLICK_SWAP` with `button == OFFHAND_BUTTON`, a
      `SettingsSlot::Player(index)` with `index != OFFHAND_INVENTORY_SLOT` and
      `slot_stack.is_some() || offhand_stack.is_some()` plans `SwapWithOffhand`;
      every other case `Nothing`. The hotbar branch is unchanged.
- [ ] Tests: `an_offhand_swap_click_exchanges_a_player_slot_with_the_off_hand`
      (both filled; both empty; inert slot; filter; the offhand slot itself;
      the number key still plans `SwapWithHotbar`), and the old
      `button: 40 → Nothing` assertion in the swap test is replaced.

### Task 2: glue

**Files:** Modify `src/cable.rs`.

- [ ] `const OFFHAND_PLACE_SLOT: i32 = -106;` with a comment naming the
      `inventory_tick` numbering.
- [ ] Build `offhand_place = ItemPlace::PlayerSlot { player, slot: OFFHAND_PLACE_SLOT }`
      and `offhand_stack` only for `CLICK_SWAP` with `button == 40`.
- [ ] Execute `SettingsClick::SwapWithOffhand =>
      exchange(host, &slot_place, &offhand_place)`.
- [ ] Pass `offhand_stack: None` in `quick_craft_click`'s `MenuClick`.

### Task 3: in-game phases (RED against the old package)

**Files:** Modify `tools/e2e.sh`.

- [ ] S14: hotbar 1 holds 3 sticks, the off hand 5 cobblestone; hover slot 1,
      `ctl key f tap`: menu slot 1 reads cobblestone, the off hand reads the
      sticks (`ctl inventory .offhand`).
- [ ] S15 (differential): the same setup, hover the inert slot 301, F: the off
      hand and hotbar 1 are unchanged and slot 301 stays empty.
- [ ] One screenshot after S14 (`offhand-swap.png`), read-opened by the agent.
- [ ] Clear the off hand afterwards.

### Task 4: ladder + record

- [ ] Hosted run via `gh-slice.sh prepare/dispatch/watch-bg/await`: RED first
      (compile errors at the new test), then GREEN.
- [ ] Bump `horizon-mod.toml`/`Cargo.toml` to 0.2.21 and refresh `README.md`.
- [ ] `gh-slice.sh mirror`; read-open the shots; append the notes section and the
      slice report; run the final gates.
