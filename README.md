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
filter - a shift-click sets it and gives the carried stack back - and an empty
hand clears it, over the player's own inventory slots, which answer clicks as a
chest does: pickup (merging only stacks of the same item and components), the
number keys (swap with that hotbar slot), F (swap with
the off hand), the drop key
(throw), a drag (spread the carried stack across the crossed slots), the
middle click in creative (clone the hovered stack onto the cursor) and a
double click (gather every matching stack - same item and components - onto the
cursor)), and a
**sneak** empty-hand click removes the part
and returns its item to the
player (upstream removes a part with a wrench), carrying the part's saved filter
so a placement restores it. Breaking the cable drops every
part on it as its item - the parts in its block state and the ones saved in its
block entity alike - beside the cable's own drop (a creative break drops
nothing, as the game's own rule does), and a dropped or removed filtering
interface's item
carries its saved filter (the id, or the energy range) in its custom data, so
placing it again restores the filter on its new face. A part that pulls items
through the network's own exposed handler touches the store it is filling: the
handler's debit and the pull's credit are the same items, so the store is left
unchanged (upstream's network item store is one object and nets zero), never
doubled.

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
(set with `/integratedtunnels filter`) so only amounts in the range pass. A part
that pulls energy through the network's own exposed handler touches the channel
it is filling: the handler's debit and the pull's credit are the same energy, so
the channel is left unchanged (upstream's network energy storage is one object
and nets zero), never doubled.

The network's channels are saved on the network's root cable (the item store
keeps each stack's component patch), so they survive a world reload: an entry
imported with a name or a damage component still reads back with it after the
world is saved, quit and reopened. The fluid channel, the energy channel and
the simulated player's inventory are saved in the same compound; the fake
player a relaunch recreates empty is seeded from the saved player record, so
its inventory reads back too. A network of many cables shares that one store:
the readout on any of its cables names the same store, items imported on one
cable leave through an exporter on another, and a cable joining below the
current root adopts the store (the pass merges every cable's saved copy onto
the root and clears the others) instead of stranding it. The fluid channel, the
energy channel and the simulated player's record are adopted the same way: the
fluids and the energy add up, and the player record - a mirror of one fake
player shared by the level - is taken once, never added. When the link breaks,
each piece keeps its own store, and a rejoin merges them. Breaking the cable
that holds the channels (the network's root) no longer loses them: the block's
removal is captured before its block entity goes, and the surviving network
touching it adopts the store, the fluid and energy channels and the player
record on its next pass.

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
