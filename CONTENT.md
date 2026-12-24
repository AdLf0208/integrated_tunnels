# Integrated Tunnels — carried content

The package carries the carrier block, the part items, their models and textures, the lang
lines and the cable's self-drop loot table. Since the SDK format the package root is the mod
root:

| Path | What |
|---|---|
| `horizon-mod.toml` | the manifest and identity: id, version, api, side, capabilities, licence, `[native]` pin |
| `Cargo.toml` | one crate; its only dependency is `horizon-mod-api` from the fetched SDK |
| `src/lib.rs` | the one `impl Hooks`: registration (block entity type, cable part, `ITEMS` and `FLUIDS` capability providers, the cable's `ENERGY` terminal buffer and the energy interfaces' `ENERGY` channel handler), right-click placement, the block-change capture of a removed cable's channels, the level-tick pass and the command surface |
| `src/cable.rs` | the game glue: the cable's block entity part, the tick queue (and the bounded channel sets captured from removed cables), the per-network pass (item, fluid and energy; the adoption of removed cables' sets included), the interface handlers (the filtering one included), the part settings menus, the part removal path and the `/integratedtunnels` commands |
| `src/runtime.rs` | the pure logic (faces, network walk, the channel merge and adoption rules, item store, fluid channel, energy channel and energy filter, interface slots and tanks, world imports/exports, simulated-player slots, the part status) and its tests |
| `assets/integratedtunnels/` | the carrier's multipart blockstate and core model, one block + one item model per part (the world, player and fluid-interface parts have an item model only: their parts live in the block entity, not the blockstate), the item definitions, the part textures (the jar's) and `en_us` lang |
| `data/integratedtunnels/` | the carrier block declaration (six `part_<face>` enums), the part item declarations (paper template; the dummy pickaxe is a diamond-pickaxe template), the creative tab and the cable's loot table |
| `LICENSE`, `LICENSE-NOTICE.md` | the MIT licence and the Cyclops credit |
| `uses.json` | generated: the SDK surface the sources name |

The world parts (item, block, fluid and energy), the Player Simulator, the Fluid Interface,
the Filtering Item Interface and the Filtering Fluid Interface, the Energy Importer and
Energy Exporter, and the Energy Interface and Filtering Energy Interface are saved in the
cable's block entity (`world_<face>`), not the blockstate: six part enums are already the
engine's 65,536-state ceiling. The filtering interfaces' filters are saved beside them
(`filter_<face>`, an item or fluid id, set from the settings screen for the item variant or
with `/integratedtunnels filter`; `filter_min_<face>`/`filter_max_<face>`, the energy
variant's range, set with that command's `min:max` form).
A part's item carries the filter of the face it was dropped or removed from (the id or the
energy range) in its `minecraft:custom_data` under `integratedtunnels`, so a
filtering interface picked up after a cable break or taken off by a sneak click restores its filter
when it is placed again.
The world fluid parts target the fluid tank of the block on their face
(the `FLUIDS` capability, a cauldron included), the same surface the container fluid parts use;
the world energy parts target the `ENERGY` handler of the block on their face (upstream
targets an entity's energy storage; the pack has no energy-holding entity, a recorded
deviation).

Not carried, because their ingredients are Integrated Dynamics content the parent port does
not have: the part recipes, the advancements and the info book chapters. No worldgen, no
entities.
