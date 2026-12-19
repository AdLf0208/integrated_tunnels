# Integrated Tunnels → Horizon

A Horizon port of **Integrated Tunnels 1.13.0** (`CyclopsMC/IntegratedTunnels`,
**MIT**), Minecraft 1.21.1 NeoForge, from the exact ATM10 pack jar.

**The item tunnel:** an **Item Importer** part on a tunnel cable face pulls items
out of the inventory behind that face into the cable network's item store at
the jar's rate (64 items per tick), an **Item Exporter** part on another cable
face pushes them out again, an **Item Interface** part attaches the
inventory on its face to the network channel and exposes that channel to it as
an item handler, a **Filtering Item Interface** does the same through an item
filter (set with `/integratedtunnels filter`) so only matching stacks pass, the
**World Item Importer/Exporter** parts pick dropped
item entities off their face into the store and drop the store's items back into
the world, the **World Block Importer/Exporter** parts break the block on
their face into the store (with the carried `dummy_pickaxe`) and place the
store's block item back as the fake player, and the **Player Simulator** part
attaches the inventory of the player it simulates to the channel (the network
fills its free slots and an exporter can take from it). The cable's
`/integratedtunnels info` readout shows the parts, the store and the status: a
part whose container target is missing reports `error` instead of looking
inactive. An empty-hand click on a part's face opens the part's settings menu
(a filtering item interface's filter slot, where the item you carry becomes the
filter and an empty hand clears it, over the player's own inventory slots), and
a **sneak** empty-hand click removes the part and returns its item to the
player (upstream removes a part with a wrench).

**The fluid tunnel:** a **Fluid Importer** part drains the tank behind its face
(a cauldron answers as one tank) into the network's slotless **fluid channel**
at the jar's 1000 mB per tick, and a **Fluid Exporter** fills the tank behind
its face from that channel. The **World Fluid Importer/Exporter** parts do the
same against the fluid tank of the block on their face (a cauldron included),
saved in the cable's block entity like the other world parts. A **Fluid
Interface** part attaches the tank on its face to the fluid channel as a
source the exporters can draw from, and exposes the channel to that face as a
fluid handler (a bucket moves fluid in and out of the channel through it); a
**Filtering Fluid Interface** does the same through a fluid filter (set with
`/integratedtunnels filter`) so only matching fluids pass.

**The energy tunnel:** an **Energy Importer** part drains the FE buffer behind
its face into the network's **energy channel** (1000 FE per tick), and an
**Energy Exporter** fills the buffer behind its face from that channel. The
channel is saved on the cable network beside the item store and fluid channel;
the cable itself carries a 1,000,000 FE **energy terminal** (the pin's ENERGY
capability) that a part can face and `/integratedtunnels energy <pos> <face>`
charges, and `/integratedtunnels info` prints both the channel and the queried
cable's terminal. A **World Energy Importer** part drains the energy handler of
the block on its face into the channel (saved in the cable's block entity like
the other world parts), and a **World Energy Exporter** fills that handler from
the channel. An **Energy Interface** part attaches the energy buffer on its face
to the channel and exposes the channel back to that face as an energy handler;
a **Filtering Energy Interface** does the same through a `min:max` range filter
(set with `/integratedtunnels filter`) so only amounts in the range pass.

What is not here: part energy
consumption (upstream's `energyConsumptionMultiplier` default is 0, no
consumption), the
variable-card/aspect layer, the multipart
block-entity renderer and the part recipes (their ingredients are Integrated
Dynamics content the parent port does not carry). The Player Simulator's click
itself is not simulated (the pin has no player-interaction API); its inventory
attachment is. A filtering item interface's filter is set from the settings
screen or by `/integratedtunnels filter`, a filtering fluid interface's by the
command only (a fluid id has no item-stack slot form), and a part is removed by
a sneak click rather than the parent mod's wrench item. The world and player
parts carry no blockstate value or
multipart model (six part enums are already the engine's 65,536-state ceiling):
they are saved in the cable's block entity and their items render in hand and
inventory. See `notes.md`
for the full slice boundary, the coverage table and the gaps, `VALIDATION.md`
for every measured number, and `FINDINGS.md` for the jar inventory the slices
were chosen from.

## The package (SDK layout, 2026-11-18)

One flat `.hmod` carries **both halves** — content and code — so a single file
installs the carrier block, the part items and the network behaviour:

```text
integratedtunnels.hmod
  horizon-mod.toml    id, version, api = "0.2", side, capabilities, [native] pins
  Cargo.toml          one crate; the only dependency is horizon-mod-api (.horizon/sdk/)
  src/lib.rs          the one #[mod_api::horizon_mod] impl Hooks
  src/cable.rs        the game glue: block entity part, tick queue, network pass, interface handler, part menus, commands
  src/runtime.rs      the pure logic and its tests (item, fluid, energy, interface, world and player rules)
  assets/ data/       the carrier block, the part items, models, textures, lang, loot
  LICENSE, LICENSE-NOTICE.md
  uses.json           the surface the package uses (written by the build)
```

## Building and checking

The SDK tool runs in the port, compiled against the pinned SDK
(`.horizon/sdk`, fetched by the first `cargo horizon-mod` command). The slice
pipeline runs hosted via `ports/tools/gh-slice.sh` on
`test/github-actions-integratedtunnels` (fmt / test / clippy / package /
native-build / e2e), per `ports/_shared/github-actions-pipeline.md`.

The in-game scenario is `tools/e2e.sh`, which needs a **launcher-built** game
(compiled against this port) because native code is compiled into the client;
`GAME`, `CTL` and `RES` come from the workflow environment.

The jar is evidence at
`ports/_shared/licence-cache/integratedtunnels-1.21.1-neoforge-1.13.0.jar`.

**Local-only** until the maintainer approves publishing (ARCHITECTURE.md §8).
