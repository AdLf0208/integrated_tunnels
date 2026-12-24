# Slice 30 plan - the broken cable drops its parts

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.27 at
the gate (registry `main` head 0.2.25; open MR carries 0.2.27). Hosted pipeline
only (`gh-slice.sh`, `test/github-actions-integratedtunnels`).

## Family

A **broken cable drops its parts**: today breaking a cable destroys the parts
on its faces (the state's `part_<face>` values and the block entity's
`world_<face>` entries) without returning their items; upstream's
`PartHelpers.removePart`/`PartContainerDefault.removePart` drops each part's
main element. The drop list and both part carriers are the deliverable.

## Re-gate first (measured before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| `block_drops` fires for a player's break | `Hooks::block_drops` (`crates/horizon-mod-vocab/src/hooks/block_drops.rs`); `spill::block_drops_ready` is called from the survival break path (`game.rs` `break_block_as_player`: `if !creative { ... player_block_dropped ... }`) | **stamped, survival only** (a creative break never drops - the harness must switch to survival) |
| the block state that broke is readable | `BlockDropsEvent.state`, `LevelHost::state_property(state, key)` | **stamped** |
| the removed block entity's saved data is readable | `BlockDropsEvent.block_entity` (`drop_event_refs` holds the removed BE's generation) + `LevelHost::block_entity_data(entity)` | **stamped** |
| a drop can be added | `BlockDropsEvent.drops: &mut Vec<ItemDrop>`, `ItemDrop::new(stack, position, velocity, pickup_delay)` | **stamped** |
| an `ItemStack` can be built from an id in this hook | the hook's host is a `LevelHost` only (no `item_key`); `ItemsRegistrar::item_key(id)` is available in `register()` | **via a registration-time static** (precedent: `actuallyadditions` `PICKAXE_ITEM.set(r.item_key(...))`) |

Nothing is `blocked(<symbol>)`.

## TDD red -> green

1. **Unit red (hosted ladder):** `runtime.rs` test
   `a_broken_cable_drops_every_part_on_it_in_face_order` against a new
   `broken_cable_part_items(parts: PartSet) -> Vec<String>`: one item per
   occupied face, face order, saved parts included, empty for a bare cable.
2. **In-game phases DB0-DB1** (`tools/e2e.sh`), harness only, no src change:
   - DB0 a survival break of a cable carrying a state part (Item Importer on
     `up`) and a saved part (World Item Importer on `north`): the break reply's
     `drops` names all three items (two parts + the cable) and `ctl entities`
     counts one entity of each part item; **expected red on 0.2.27: the parts
     are gone, only the cable drops.**
   - DB1 the differential: a cable with no part drops only the cable (part
     entity counts unchanged, cable count +1).
3. **Green:** `broken_cable_part_items` in `runtime.rs`; `saved_parts_of`
   (the block entity read, shared with `saved_parts`), `remember_part_items`
   (registration-time item keys) and `drop_cable_parts` in `cable.rs`;
   `Hooks::block_drops` in `lib.rs`. Version 0.2.28 in `horizon-mod.toml` and
   `Cargo.toml`.

## Scope

- The part items only. A filtering interface's saved filter is not carried on
  the returned item (the part items carry no state - slice 12's recorded
  deviation).
- No creative rule is added: a creative break never fires `block_drops` at this
  pin (the game's own `if !creative` gate), so there is nothing to decide.

## In-game assertion

`ctl break` (survival, 3.5 blocks off) on a cable with `up=importer_item` and a
saved `north=importer_world_item` replies with `drops` naming
`integratedtunnels:part_importer_item`,
`integratedtunnels:part_importer_world_item` and
`integratedtunnels:tunnel_cable`, and `ctl entities 32 item` counts one entity
of each part item; the differential cable (no part) adds only a cable.
