# Slice 22 plan — component fidelity in the settings menu's click stacks

**Goal:** close slice 20's deviation row *"the gather matches the full stack (`quick_replace`, NBT
included) | item-id equality | the menu's stack shape is `Stack<()>`"*: the menu's stacks carry the
component patch the item store already keeps, so the pickup merge and the pickup-all gather compare
what vanilla's `ItemStack.isSameItemSameComponents` compares.

**Architecture:** the pure rule stays in `src/runtime.rs`. `MenuClick` becomes generic over its
stack state (`MenuClick<'a, D = ()>`), `plan_settings_click` and `gather_plan` gain `D: PartialEq`,
and both the merge arm and the gather match on item **and** state. The glue in `src/cable.rs`
fills the state with the store's own `Patch` (via `patch_of`, which reads `ItemStack::to_nbt`'s
normalised components), so the menu and the store agree on what "the same stack" means. The drag
plan keeps its id-based `MenuClick<()>` shape (it is `blocked` in game and out of this slice's
family).

**Spec:** `var/migration/brief-slice-integratedtunnels-topup.md` (family from the port's
`## Next slice`) and the pin's `menu/click.rs`.

## Re-gate at the pin (measured 2026-12-20, before any code)

- `menu/click.rs:5 quick_replace`: a slot matches when `have.same_item_same_components(stack)` and
  `have.count <= max_stack`; `pickup_all` (`:560`) calls it per source slot.
- `horizon-items/src/item_data.rs:1148 same_item_same_components`:
  `self.item == other.item && self.damage == other.damage && self.data() == other.data()`.
- `menu/click.rs:330 pickup_inner` merge arm: `clicked.same_item_same_components(&carried)` before
  `safe_insert`; different components fall through to the swap.
- `MenuRef::slot` reports a full `ItemStack` (`.horizon/sdk/api/crates/horizon-mod-vocab/src/item/menu.rs`),
  and this port's `patch_of` already reads its normalised component NBT for the store
  (`stack.to_nbt` puts damage into the patch), so the menu's stacks can carry the same `Patch`.
- `ctl screen` prints each slot's `damage` and its `components` SNBT (`agent/mod.rs stack_value`),
  so the e2e can read a component back.
- **The brief's pickaxe assertion is not measurable as written:** a diamond pickaxe's max stack is
  **1**, and `pickup_all` only gathers while `carried.count < carried_max`; a carried pickaxe
  (count 1) can never gather a second one. The in-game proof therefore uses a stackable item with
  a component (a stick with `minecraft:custom_data`), the same rule on a stack that can gather.
  Recorded, not silently dropped.

## Global constraints

- Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`, Rust 1.99.1.
- Hosted pipeline only (`gh-slice.sh` on `test/github-actions-integratedtunnels`); no host-side
  cargo/build/test/e2e.
- MIT, local-only until publishing is approved (ARCHITECTURE.md §8).
- The filter slot is a display and the other native slots are inert.

## Review focus

- `Patch` equality is the pin's `same_item_same_components`: item + damage + component data, with
  damage normalised into the patch by `to_nbt`.
- A merge of equal stacks still merges; different components must plan `Swap`, never `Place`.
- The gather never takes from a source with a different patch, in either button direction.
- The drag plan is unchanged (it keeps the id-based shape).
- The e2e reads the component back, not only the count, and its differential (equal components)
  gathers both.

## Tasks

### Task 1: pure rules + unit tests (RED first)

**Files:** Modify `src/runtime.rs`.

- [ ] `MenuClick<'a, D = ()>`: every stack field becomes `Option<&'a Stack<D>>` and
      `player_slots: &'a [Option<Stack<D>>]`.
- [ ] `plan_settings_click<D: PartialEq>(click: &MenuClick<'_, D>) -> SettingsClick`: the merge arm
      requires `held.state == carried.state` as well as the item id.
- [ ] `gather_plan<D: PartialEq>`: a source matches only when its item **and** its state equal the
      carried stack's.
- [ ] Test `a_gather_and_a_merge_compare_the_whole_stack_not_only_its_item` with
      `fn patched(item, damage, count) -> Stack<u32>`: the gather takes both damage-10 sources and
      not the fresh one when damage 10 is carried, only the fresh one when 0 is carried; the merge
      plans `Place` for equal damage and `Swap` for different.
- [ ] The existing pickup-all test stays green (D = `()` makes every state equal).

### Task 2: glue

**Files:** Modify `src/cable.rs`.

- [ ] `stack_shape` fills `state: patch_of(host, stack)` and returns `Option<Stack<Patch>>`.
- [ ] `player_slot_stacks` returns `Vec<Option<Stack<Patch>>>`.
- [ ] `quick_craft_click` converts the shapes to `Stack<()>` (a `plain_shape` helper) so the drag
      plan keeps its id-based contract.

### Task 3: in-game phases (RED against the old package)

**Files:** Modify `tools/e2e.sh` (and its header comment).

- [ ] S16: hotbar 0 holds 3 sticks with `minecraft:custom_data={mark:1b}`, hotbar 1 3 plain sticks;
      carry slot 0, double-click empty slot 2, place the cursor into slot 5: slot 5 reads count 3
      with the `custom_data` component, hotbar 1 still reads 3.
- [ ] S17 (differential): both stacks marked; the same gesture: slot 5 reads 6 and hotbar 1 is
      empty.
- [ ] One screenshot after S16 (`pickup-all-components.png`), read-opened by the agent.

### Task 4: ladder + record

- [ ] Hosted run via `gh-slice.sh prepare/dispatch/watch-bg/await`: RED first (the new test fails),
      then GREEN.
- [ ] Bump `horizon-mod.toml`/`Cargo.toml` to 0.2.22 and refresh README/RECEIPT/CONTENT as needed.
- [ ] `gh-slice.sh mirror`; read-open the shots; append the notes section and the slice report; run
      the final gates.
