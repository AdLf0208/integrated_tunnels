# Integrated Tunnels — jar inventory and upstream behaviour (slice 1)

**Mod:** Integrated Tunnels `integratedtunnels` — class `content`, tier **`deep`**,
add-on (parent: `integrateddynamics`), priority P0.
**Licence:** **MIT**, read from the pack jar's `META-INF/neoforge.mods.toml`
(`license="MIT"`, `modId="integratedtunnels"`, `version="1.13.0"`,
`authors="rubensworks (aka kroeser)"`) → **rank 0**.

**Pack jar (the artefact this file describes):**
`ports/_shared/licence-cache/integratedtunnels-1.21.1-neoforge-1.13.0.jar`
`747,565 B`, SHA-256 `9b5bed5e69d071bf9266c0d9186bfaa952970493e93defda0cce35edb978e19e`,
**808 entries**, kept as the licence evidence.

Every number below is measured from that jar (`unzip -l` / `unzip -p`) or read
from the upstream source at the matching tag, never inferred from the mod's
name.

## 1. Jar inventory (measured)

| Count | Entries |
|---:|---|
| 808 | all entries |
| 22 | `assets/integratedtunnels/blockstates/part_*.json` |
| 23 | `assets/integratedtunnels/models/item/*.json` |
| 58 | `assets/integratedtunnels/textures/part/*.png` |
| 30 | `assets/integratedtunnels/lang/*.json` |
| 22 | `data/integratedtunnels/recipe/crafting/*.json` |
| 9 | `data/integratedtunnels/advancement/**` |
| 71 | `data/integratedtunnels/**` entries in total |

The jar's part families (blockstates + item models):

- `part_importer_item`, `part_importer_fluid`, `part_importer_energy`,
  `part_importer_world_item`, `part_importer_world_fluid`,
  `part_importer_world_energy`, `part_importer_world_block`
- `part_exporter_item`, `part_exporter_fluid`, `part_exporter_energy`,
  `part_exporter_world_item`, `part_exporter_world_fluid`,
  `part_exporter_world_energy`, `part_exporter_world_block`
- `part_interface_item`, `part_interface_fluid`, `part_interface_energy`,
  `part_interface_filter_item`, `part_interface_filter_fluid`,
  `part_interface_filter_energy`
- `part_player_simulator`
- `dummy_pickaxe` (an item model only; the world-block importer's stand-in
  pickaxe)

Shapes the jar carries for every part (`unzip -p`):

- `blockstates/part_importer_item.json`: 18 variants, `facing` ×
  `status=active|inactive|error`, each applying the part model with the rotation
  `north → y:180`, `east → y:270`, `south → none`, `west → y:90`, `up → x:90`,
  `down → x:270`.
- `models/block/connector.json`: one 6×6×4 box `from [5,5,12] to [11,11,16]`,
  all six faces textured `#texture` (uv 4..10 × 4..10), parent
  `integrateddynamics:block/part`.
- `models/block/part_importer_item_<status>.json`: that connector model with
  `texture = integratedtunnels:part/importer_item_<status>`.
- `models/item/part_importer_item.json`: parent
  `integratedtunnels:block/connector`, texture
  `integratedtunnels:part/importer_item_active` (the item is the active model).
- `textures/part/importer_item_{active,inactive,error}.png` (263/264/262 B) and
  the exporter equivalents.

Recipes (`crafting_shapeless`): `part_importer_item` = `part_interface_item` +
`integrateddynamics:variable_transformer_input`; `part_exporter_item` =
`part_interface_item` + `integrateddynamics:variable_transformer_output`. Both
ingredients are Integrated Dynamics content (the parent port does not carry the
variable transformer), so neither recipe is carried in this slice.

`assets/minecraft/atlases/blocks.json` lists every part texture as a
`minecraft:single` sprite (a directory-less atlas in 1.21.1). 26.3 resolves
`textures/part/<name>.png` by path, so the atlas file is not carried.

## 2. Upstream source read (analysis aid, not a code source)

- Repo: <https://github.com/CyclopsMC/IntegratedTunnels>, tag
  **`1.21.1-1.13.0`**, commit `dd9ade64e31b0f56c2dc672541d0e9583119670f`
  (2026-10-03, "Bump mod version") — the tag that matches the pack jar's
  `version="1.13.0"`.
- Clone: `ports/_shared/upstream/integratedtunnels/` (gitignored; deleted after
  this file was written).
- Files read:
  - `part/PartTypeImporterItem.java`, `part/PartTypeExporterItem.java` — the two
    part types, their write aspects and their consumption rates.
  - `part/aspect/TunnelAspects.java` — the aspect registrations for the item
    importer/exporter.
  - `part/aspect/TunnelAspectWriteBuilders.java` — `PROP_IMPORT` / `PROP_EXPORT`,
    the property defaults (`PROPERTIES_RATESLOT`), and the matcher each builds.
  - `core/TunnelHelpers.java` — `moveSingle` / `moveSingleStateOptimized`, the
    "nothing moved → sleep" counter.
  - `part/aspect/PartStateItem.java`, `PartStateWorld.java` — part state.
  - `GeneralConfig.java` — the configurable numbers.
  - `core/TunnelItemHelpers.java` — `matchAll(amount, exactAmount)`.

### Behaviour extracted

1. **The part is a face-mounted part on an Integrated Dynamics network.** A
   cable's block entity holds one part per face; a part's target is the block
   on its own face (`PartTarget`/`PartPos`). The part item is placed on a cable
   face (`ItemPart.useOn` → `PartHelpers.addPart`).
2. **An Item Importer pulls from its target into the network.** Its default
   aspect is `item.boolean.import`
   (`TunnelAspects.Write.Item.BOOLEAN_IMPORT`), whose propagator is
   `PROP_IMPORT`: `TunnelHelpers.moveSingleStateOptimized(network, …, source =
   the part's storage [the inventory behind its face], destination = the
   network's item channel, matcher, …)`.
3. **An Item Exporter pushes from the network into its target**, the mirror
   image (`PROP_EXPORT`: source = the network channel, destination = the
   inventory behind the face).
4. **The rate is 64 items per write.** `TunnelAspectWriteBuilders.Item.
   PROPERTIES_RATESLOT` defaults `PROP_RATE` to **64**, `PROP_CHANNEL` to
   `IPositionedAddonsNetworkIngredients.DEFAULT_CHANNEL` (0), `PROP_ROUNDROBIN`
   to `false`, `PROP_SLOT` to `-1` (any slot), `PROP_PASSIVE_IO` to `true`.
   `PROP_BOOLEAN_ITEMPREDICATE` turns that into
   `TunnelItemHelpers.matchAll(rate, exact=false)`, and `moveSingle` moves at
   most that many items per call. A part's write aspect is evaluated once per
   part tick, so the importer moves **at most 64 items per tick**.
5. **The network store is slotless.** `IPositionedAddonsNetworkIngredients<
   ItemStack, Integer>` is a channel-keyed ingredient store shared by every part
   on the network: an importer adds to it, an exporter takes from it. It holds
   full `ItemStack`s (NBT included) and is not limited to 64 per type.
6. **A transfer that moves nothing puts the connection to sleep** for
   `inventoryUnchangedTickCount` ticks (`TunnelHelpers.CACHE_INV_CHECKS`), an
   optimisation only; this slice re-checks every tick.
7. **The part's status** (`active|inactive|error`) drives which part model is
   drawn; `PartStateItem` starts inactive and becomes active while it has a
   valid target.
8. **Every part consumes network energy** (`getConsumptionRate` =
   `importerItemBaseConsumption` / `exporterItemBaseConsumption`, default **1**
   per tick). This slice has no energy system (the parent port's slice has none
   either), so the consumption is a recorded gap.

## 3. What slice 1 carries, and why

The smallest honest `deep` behaviour for this jar is **one part type on a
cable's face doing its real work**: `part_importer_item` pulling from the
inventory behind its face into the network store at the jar's rate, plus
`part_exporter_item` because without a sink the store is unobservable in game
(an exporter is the differential that proves the loop is the network's, not a
block-to-block hop).

Carried from the jar, byte-for-byte or re-spelled for 26.3:

- `part_importer_item` and `part_exporter_item` **item models** and their
  **textures** (`importer_item_active|inactive`, `exporter_item_active|
  inactive`; `error` is not carried — the slice has no error state).
- The part **geometry** (the connector's 6×6×4 box) and the jar's per-face
  rotations, in our own model files.
- The **lang** lines for the two parts and the part-type descriptions.
- The two **items** (`data/integratedtunnels/horizon/item/…`, template
  `minecraft:paper` as upstream's item is a plain item).

Written here because the jar does not contain them:

- A **carrier block** `integratedtunnels:tunnel_cable` with the six
  `part_<face>` properties and a `status`, mirroring the parent port's
  `integrateddynamics:cable`. There is no cross-mod API at this pin
  (ARCHITECTURE.md §3), two packs cannot share a namespace, and the parent
  port's cable enumerates only `none|reader|writer`, so an Integrated Tunnels
  part cannot live on that block's state. The carrier is the port's own
  stand-in for the Integrated Dynamics cable; a cable recipe is not carried.

Not carried (gaps, recorded in `notes.md`): energy/world parts, the interface
parts, the player simulator, filters, the variable-card/aspect layer, the part
screens, network energy, item NBT fidelity in the store, the multipart BE
renderer, the part recipes (their ingredients are content the parent port does
not carry), advancements, and the `tunnels_tutorials`/`tunnels_info` info book.

## 4. Slice 2: the fluid parts (measured 2026-11-21)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone
was re-made for this slice and deleted after these facts were recorded):

- **Items and shapes.** `part_importer_fluid`/`part_exporter_fluid` exist as
  item models and six `facing × status=active|inactive|error` blockstate
  variants each, exactly like the item parts: the connector's 6×6×4 box with
  the jar's rotations. The four textures are `part/importer_fluid_active|
  inactive` and `part/exporter_fluid_active|inactive` (260/260/233/226 B).
- **Rate.** `TunnelAspectWriteBuilders.Fluid.PROPERTIES_RATE` defaults
  `PROP_RATE` to **1000** (mB), channel 0, round-robin off, passive IO true,
  `PROP_CHECK_AMOUNT` false; the default aspects are `Write.Fluid.
  BOOLEAN_IMPORT`/`BOOLEAN_EXPORT`, each moving through
  `TunnelHelpers.moveSingleStateOptimized` once per part tick.
- **Channel.** Upstream's fluid channel is the same slotless
  `IPositionedAddonsNetworkIngredients` store as the item channel, keyed by
  fluid; the part's target is the block on its face
  (`TunnelFluidHelpers.matchAll(rate, exact)`).
- **Energy.** `GeneralConfig.importerFluidBaseConsumption` /
  `exporterFluidBaseConsumption` default **1** per tick — a gap, as for the item
  parts.
- **Recipes.** `part_importer_fluid` = `part_interface_fluid` +
  `integrateddynamics:variable_transformer_input`; the exporter uses
  `…_output`. Neither ingredient is content this pack carries, so the recipes
  stay a gap (the same reason as the item parts).
- **The test tank.** At `0a875da` the game's fluid capability answers for a
  cauldron as one tank holding whole levels (333/667/1000 mB for water), which
  is what makes the fluid family provable in game without another mod.

## 5. Slice 3: the Item Interface (measured 2026-12-16)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone
was re-made for this slice and deleted after these facts were recorded):

- **Item and shapes.** `assets/integratedtunnels/models/item/part_interface_item.json`
  is the connector model with `textures.texture = integratedtunnels:part/interface_item`;
  `assets/integratedtunnels/blockstates/part_interface_item.json` has six
  `facing=<dir>` variants with the same rotations as the other parts; the texture
  is `textures/part/interface_item.png`, 220 B.
- **What it is.** `parttype.integratedtunnels.interface_item.info` in the jar's
  `en_us.json`: **"Attaches an item inventory to the network"**. Upstream
  `PartTypeInterfaceItem` extends `PartTypeInterfacePositionedAddon`; its
  `State.getCapability` answers `Capabilities.ItemHandler.PART` with an
  `ItemHandler` that forwards to the network channel's external handler
  (`getChannelExternal(Capabilities.ItemHandler.BLOCK, channel)`), and
  `IPartTypeInterfacePositionedAddon.addTargetToNetwork` adds the **target
  position** (the block on the part's face) to the positioned addons network.
  So the inventory behind the face is a position of the channel *and* sees the
  channel as an inventory. It is not the player's inventory: the target is a
  block position.
- **Rates/energy.** `GeneralConfig.interfaceItemBaseConsumption` = 1 energy per
  tick (a gap, as for the other parts). The channel itself moves whole stacks.
- **Recipe.** `part_interface_item` is a shaped recipe (`"CTC"/"CCC"`): `C` =
  `integrateddynamics:crystalized_menril_chunk` (5), `T` = tag
  `c:chests/wooden`, result 4. Not carried, as with the other part recipes:
  `crystalized_menril_chunk` is Integrated Dynamics content the parent port does
  not carry.
- **The settings GUI** (`ContainerInterfaceSettings`) only edits the interface
  channel and the target offsets; it carries no item slots of its own
  (`new SimpleContainer(0)`), so it is not part of an item-transfer path.
- **The port's shape.** The channel is the root cable's saved store, so the
  interface's target inventory is offered to the network's exporters as an
  additional channel position (`move_resources` from the interface's container),
  and the cable answers the `ITEMS` capability on an interface face with a
  store-backed handler (insert, extract, size, resource, amount, capacity) so
  the inventory on that face can push into and pull from the store.

## 6. Slice 4: the World Item Importer/Exporter (measured 2026-12-17)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone
was re-made for this slice and deleted after these facts were recorded):

- **Items and shapes.** `assets/integratedtunnels/models/item/part_importer_world_item.json`
  and `part_exporter_world_item.json` are 145 B each, parenting
  `integratedtunnels:block/world_interface` with
  `textures.texture = integratedtunnels:part/{importer,exporter}_world_item_active`.
  `world_interface` is a 10×10×3 box from `[3,3,13]` to `[13,13,16]` (bigger than the
  connector's 6×6×4). The active textures are 432 B (importer) and 365 B
  (exporter); the inactive (480/417 B) and error (409/421 B) variants are not
  carried. Both blockstates carry the six `facing` variants (not carried: see
  the state cap below).
- **What they are.** `parttype.integratedtunnels.importer_world_item` =
  **"World Item Importer"** / `.info` "Pick up items from the world";
  `exporter_world_item` = "World Item Exporter" / "Place items into the world".
  `PartTypeImporterWorldItem`/`PartTypeExporterWorldItem` extend
  `PartTypeTunnelAspectsWorld`; their first registered aspects are
  `TunnelAspects.Write.World.ENTITYITEM_BOOLEAN_IMPORT`/`ENTITYITEM_BOOLEAN_EXPORT`,
  so those are the defaults a part without a variable card runs.
- **Import properties** (`TunnelAspectWriteBuilders.World.Item.PROPERTIES_ENTITYITEM_PICK_UP_NOCHECKS`):
  channel 0, round-robin false, **ignore pickup delay true**, **rate 64**.
- **Export properties** (`…PROPERTIES_ENTITYITEM_PLACE_NOCHECKS`, cloned from
  `PROPERTIES_ENTITYITEM_PLACE_NORATE_NOCHECKS`): **offsets 0.5/0.5/0.5**,
  **lifespan 6000**, **delay before pickup 10**, **velocity 0.1**, yaw 0,
  pitch 0, dispense false, rate 64.
- **The import wrapper** (`core/ItemHandlerWorldEntityImportWrapper.java`):
  lists `ItemEntity`s of `new AABB(pos)` (the block on the part's face),
  filtered by `(ignorePickupDelay || !hasPickUpDelay) && isAlive`, with maximum
  quantity `64 * entities.size()`. Its `extract(maxQuantity)` takes the first
  entity, splits up to that many, and `postExtract` **removes the entity when the
  stack is empty, otherwise sets the remainder** (`entity.setItem`).
- **The export wrapper** (`core/ItemHandlerWorldEntityExportWrapper.java`):
  `insert` spawns `new ItemEntity(world, pos + offsets, stack.copy())`, sets its
  lifespan, heading from the part's facing at `velocity`, and
  `setPickUpDelay(delayBeforePickup)`, then adds it to the level and answers
  `ItemStack.EMPTY` (the channel loses what was handed over). It extracts
  nothing.
- **Energy.** `GeneralConfig.importerWorldItemBaseConsumption{Enabled,Disabled}` /
  `exporterWorldItemBaseConsumption{Enabled,Disabled}` are 1 energy per tick
  (a gap, as for every part in this port).
- **The port's shape.** The two parts are saved in the cable's block entity
  (`world_<face>`), overlaid on faces the block state leaves `none`: a seventh
  value on six enums would be 7^6 = 117,649 states, over the pin's 65,536 `u16`
  cap (six enums of six values are 46,656). The importer lists the item entities
  of the face block's box, takes the first stack up to 64 and removes/sets the
  entity; the exporter spawns the store's first stack at the face block's
  centre with the same 0.1 velocity and 10-tick pickup delay, and the store
  gives it up only when the entity exists.

## 7. Slice 6: the World Block Importer/Exporter (measured 2026-12-17)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone
was re-made for this slice and deleted after these facts were recorded):

- **Items and shapes.** `assets/integratedtunnels/models/item/part_importer_world_block.json`
  and `part_exporter_world_block.json` are 146 B each, parenting
  `integratedtunnels:block/world_interface` with
  `textures.texture = integratedtunnels:part/{importer,exporter}_world_block_active`.
  `world_interface` is the same 10×10×3 box from `[3,3,13]` to `[13,13,16]` the world
  item parts use. The active textures are 311 B (importer) and 295 B (exporter); the
  inactive (351/351 B) and error (273/353 B) variants are not carried, as for the
  world item parts.
- **What they are.** `parttype.integratedtunnels.importer_world_block` =
  **"World Block Importer"** / `.info` "Pick up blocks from the world";
  `exporter_world_block` = "World Block Exporter" / "Place blocks into the world".
  `PartTypeImporterWorldBlock`/`PartTypeExporterWorldBlock` extend
  `PartTypeTunnelAspectsWorld`; their first registered aspects are
  `TunnelAspects.Write.World.BLOCK_BOOLEAN_IMPORT`/`BLOCK_BOOLEAN_EXPORT`, so those
  are the defaults a part without a variable card runs.
- **Import properties** (`TunnelAspectWriteBuilders.World.Block.PROPERTIES_ITEM_PICK_UP_NOCHECKS`):
  channel 0, round-robin false, **block update false**, hand right true,
  **silk touch false**, **ignore replaceable false**, **break on no drops true**,
  **match block false**.
- **Export properties** (`…PROPERTIES_ITEM_PLACE_NOCHECKS`): channel 0,
  round-robin false, **block update false**, hand right true, **ignore replaceable
  false**.
- **The storage wrapper** (`core/ItemStorageBlockWrapper.java`): the import path
  skips an empty or liquid face block, computes the block's drops with
  `Block.getDrops(state, level, pos, blockEntity, null, ItemDummyPickAxe.getItemStack(silkTouch, fortune))`
  (fortune 0, silk touch false by default), removes the block once the drops are
  extracted (or immediately when it dropped nothing and `breakOnNoDrops`), and the
  drops go into the network channel through a matcher capped at the part's rate
  (64). The export path accepts only a single item that is a `BlockItem`, asks the
  item's block for `getStateForPlacement(context)` and runs `BlockItem.placeBlock`
  as the fake player; it refuses when the face block is not replaceable.
- **The dummy pickaxe** (`item/ItemDummyPickAxe.java`): a diamond-tier `DiggerItem`
  over `BlockTags.MINEABLE_WITH_PICKAXE` whose `isCorrectToolForDrops` is **always
  true**; its item model is `item/generated` with `layer0 = minecraft:item/barrier`.
  It is enchanted with silk touch/fortune only when those properties ask.
- **The fake player** (`core/PlayerHelpers.java`, `core/ExtendedFakePlayer.java`):
  one `FakePlayer` per level with the profile
  `41C82C87-7AfB-4024-BB57-13D2C99CAE77` named `[IntegratedTunnels]`, in survival
  game mode, positioned at the target block looking at the part's side.
- **Energy.** `GeneralConfig.importerWorldBlockBaseConsumption{Enabled,Disabled}` /
  `exporterWorldBlockBaseConsumption{Enabled,Disabled}` are 1 energy per tick (a
  gap, as for every part in this port).
- **Recipes.** `part_importer_world_block` = `part_importer_item` +
  `integrateddynamics:logic_director` + `minecraft:diamond_pickaxe` (the exporter
  the same with `part_exporter_item`). The Integrated Dynamics ingredients are
  content the parent port does not carry, so the recipes stay a gap.
- **The port's shape.** The two parts are saved in the cable's block entity
  (`world_<face>`, the same overlay the world item parts use). The importer breaks
  the face block through `LevelRef::destroy_block` with the carried
  `integratedtunnels:dummy_pickaxe` as the tool and takes the collected drops into
  the store; the exporter places the store's first stack on the face through
  `PlayersServerHost::fake_player` + `PlayerRef::place_block`, one block per
  tick, and the store gives the block up only when it was placed.

## 8. Slice 7: the Player Simulator (measured 2026-12-17)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone
was re-made for this slice and deleted after these facts were recorded):

- **Item and shapes.** `assets/integratedtunnels/models/item/part_player_simulator.json`
  (152 B) parents `integratedtunnels:block/world_interface` with
  `textures.texture = integratedtunnels:part/player_simulator_active`; the
  texture is 339 B (inactive 346 B, error 340 B, not carried). The blockstate
  has the six `facing × status` variants like every part (not carried: no
  blockstate value, see the state cap below).
- **What it is.** `parttype.integratedtunnels.player_simulator` = "Player
  Simulator" / `.info` "Simulates player actions". `PartTypePlayerSimulator`
  extends `PartTypeTunnelAspectsWorld` and registers seven write aspects,
  the first being the default: `CLICK_EMPTY_BOOLEAN` (right-click the face block
  with an empty hand), then `CLICK_ITEM_{BOOLEAN,INTEGER,ITEMSTACK,LISTITEMSTACK,
  PREDICATEITEMSTACK,NBT}` (the same click with an item taken from the part's
  item channel). `PartStatePlayerSimulator` keeps one `ExtendedFakePlayer` per
  target level and an update interval of 10 ticks.
- **Click properties** (`TunnelAspectWriteBuilders.Player.PROPERTIES_CLICK_EMPTY`):
  channel 0, round-robin false, **right click true**, **hand right (main hand)
  true**, **continuous click true**, **sneak false**, right-click duration 0,
  **network inventory false**, entity index −1, **offsets 0.5/0.5/0.5**. The
  item variants add `PROP_RATE` (1 for the simple ones, 64 for the list) and the
  stack/NBT match flags.
- **The click path** (`core/ItemStoragePlayerWrapper`): sets the fake player's
  held item, optionally attaches the network's items to the player's inventory
  (`NetworkPlayerInventory`, only when `network inventory` is true), runs the
  click against the block on the part's face (right-click use, or left-click
  destroy progress), and then `returnPlayerInventory`: every item left in the
  player's inventory is inserted into the network channel and the rest is
  dropped at the part.
- **`NetworkPlayerInventory`** exposes the network channel as **extra slots of
  the player inventory** while the click runs: reading them iterates the
  channel, taking from them really extracts from the channel, and writing into
  them consumes channel items. `returnNetworkStorage` collects what was borrowed
  but not consumed and gives it back to the channel.
- **The fake player** (`core/ExtendedFakePlayer`, `core/PlayerHelpers`): one
  `FakePlayer` per level, profile `41C82C87-7AfB-4024-BB57-13D2C99CAE77` named
  `[IntegratedTunnels]`, in survival mode, positioned at the target block
  looking at the part's side. `cancelDestroyingBlock` resets its break state
  before each click unless `continuous click` is set.
- **Energy.** `GeneralConfig.playerSimulatorBaseConsumption{Enabled,Disabled}` is
  1 energy per tick (a gap, as for every part in this port).
- **Recipe.** `part_player_simulator` is a shaped recipe of the four world parts
  (`part_exporter_world_item`, `part_importer_world_block`,
  `part_importer_world_item`, `part_exporter_world_block`) and
  `c:gems/emerald`. Not carried: those parent ingredients are not crafted here
  either (their own recipes need Integrated Dynamics content), recorded as a gap.
- **The port's shape.** The click itself is **blocked at the pin**: no API makes
  a player right-click or attack a block (only advancement triggers such as
  `player_trigger_block_use`, which fire criteria but run no use), and the
  playable half is the inventory attachment both directions. A Player Simulator
  part resolves the fake player (`PlayersServerHost::fake_player`, the same
  profile and name the world block exporter places as) and makes its inventory a
  position of the item channel: after the importers, the store's first stack
  goes into the player's first free main-inventory slot (`PlayerRef::
  set_inventory_slot`); an exporter with an empty store is fed from the player's
  slots (`PlayerRef::inventory_slots`) and puts only what the destination took
  back into the slot. The part is saved in the cable's block entity
  (`world_<face>`): a seventh value on six state enums is 7^6 = 117,649, over the
  pin's 65,536-state cap. The readout prints the simulated player's inventory.

## 9. Slice 8: the World Fluid Importer/Exporter (measured 2026-12-17)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone
was re-made for this slice and deleted after these facts were recorded):

- **Items and shapes.** `assets/integratedtunnels/models/item/part_importer_world_fluid.json`
  and `part_exporter_world_fluid.json` are 146 B each, parenting
  `integratedtunnels:block/world_interface` with
  `textures.texture = integratedtunnels:part/{importer,exporter}_world_fluid_active`.
  `world_interface` is the same 10×10×3 box from `[3,3,13]` to `[13,13,16]` the
  world item and block parts use. The active textures are 438 B (importer) and
  361 B (exporter); the inactive (480/414 B) and error (406/417 B) variants are
  not carried. Both blockstates carry the six `facing × status` variants (not
  carried: see the state cap below).
- **What they are.** `parttype.integratedtunnels.importer_world_fluid` =
  **"World Fluid Importer"** / `.info` "Pick up fluids from the world";
  `exporter_world_fluid` = "World Fluid Exporter" / "Place fluids into the
  world". `PartTypeImporterWorldFluid`/`PartTypeExporterWorldFluid` extend
  `PartTypeTunnelAspectsWorld`; their first registered aspects are
  `TunnelAspects.Write.World.FLUID_BOOLEAN_IMPORT`/`FLUID_BOOLEAN_EXPORT`, so
  those are the defaults a part without a variable card runs.
- **Rate.** `PROP_BOOLEAN_FLUIDTARGET` builds `TunnelFluidHelpers.matchAll(
  FluidHelpers.BUCKET_VOLUME, false)`; `FluidHelpers.BUCKET_VOLUME` is 1000
  and `exact` is false, so the boolean aspect moves **at most 1000 mB per part
  per tick** (the port's `FLUID_RATE`), channel 0.
- **The storage wrapper** (`core/FluidStorageBlockWrapper.java`): the block on
  the face as an `IIngredientComponentStorage<FluidStack, Integer>` of
  `getMaxQuantity()` **1000 mB**, wrapping `FluidHandlerBlock` with NeoForge's
  `Capabilities.FluidHandler.BLOCK` storage wrapper. After a move it plays the
  bucket sound and, when `blockUpdate` is set, tells the neighbour;
  `FluidHandlerBlock` drains a **source liquid block** as one bucket (setting it
  to air) and fills a fluid block through NeoForge's `BlockWrapper`.
- **The two paths** (`core/TunnelFluidHelpers.java`): `pickUpFluids` acts **only
  when the face block is a `LiquidBlock`** (a source fluid block); `placeFluids`
  refuses unless the position is air or the block is replaceable and
  `ignoreReplacable` is set (the boolean aspect's default is false), then wraps
  the block and moves the channel into it.
- **Energy.** `GeneralConfig.importerWorldFluidBaseConsumption{Enabled,Disabled}`
  / `exporterWorldFluidBaseConsumption{Enabled,Disabled}` are 1 energy per tick
  (a gap, as for every part in this port).
- **Recipes.** `part_importer_world_fluid` = `part_importer_fluid` +
  `integrateddynamics:logic_director` (the exporter the same with
  `part_exporter_fluid`). The Integrated Dynamics ingredient is content the
  parent port does not carry, so the recipes stay a gap.
- **Upstream's own proof** (`gametest/GameTestsWorldFluid.java`): it drains a
  `Blocks.WATER` block through a world importer and places water back through a
  world exporter, with an interface in between.
- **The port's shape.** The two parts are saved in the cable's block entity
  (`world_<face>`, the same overlay the other world parts use). The target is
  the block on the face read through the pin's `FLUIDS` capability (the doc of
  `horizon-mod-vocab/src/block/fluid_capability.rs:236`: a mod block's tanks,
  and a cauldron as one tank filled and drained by whole levels), so the
  importer is `import_fluid_once` on that face and the exporter
  `export_fluid_once`; the cauldron is the pin's fail-capable world tank. The
  liquid-block path (a water source block), the exporter's replaceability
  refusal and the bucket sounds are upstream behaviours the pin's capability
  surface does not express; they are recorded as deviations, and a mod tank
  registered with `Registrar::block_fluids` is reached the same way.


## 10. Slice 9: the Fluid Interface (measured 2026-12-17)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade64e31b`; the clone was
re-made for this slice and deleted after these facts were recorded):

- **Item and shapes.** `assets/integratedtunnels/models/item/part_interface_fluid.json`
  (128 B) parents `integratedtunnels:block/connector` with
  `textures.texture = integratedtunnels:part/interface_fluid`; the block model (139 B) is
  the same connector with that texture, and the blockstate (580 B) carries the six
  `facing` variants (not carried: the state cap). The texture is
  `textures/part/interface_fluid.png`, 210 B.
- **What it is.** `parttype.integratedtunnels.interface_fluid` = **"Fluid Interface"** /
  `.info` "Attaches a fluid tank to the network". `PartTypeInterfaceFluid extends
  PartTypeInterfacePositionedAddon<IFluidNetwork, IFluidHandler, …>`; its
  `State.getTargetCapability()` is `Capabilities.FluidHandler.PART` and its
  `FluidHandler` forwards every call to
  `getChannelExternal(Capabilities.FluidHandler.BLOCK, channel)` with
  `state.disablePosition()` / `enablePosition()` around it (the tank on the face is not
  part of its own view). `addTargetToNetwork` adds the target position to the fluid
  network (`onAddingPositionToNetwork` → `networkCapability.addPosition(pos, priority,
  channelInterface)`), so the tank behind the face is a position of the channel.
- **Energy.** `GeneralConfig.interfaceFluidBaseConsumption` is **0** by default, so this
  part consumes nothing unless configured (no gap at the default).
- **Recipe.** `part_interface_fluid` is the interface recipe with a fluid handler: its
  ingredients are Integrated Dynamics content the parent port does not carry, so it
  stays a gap like the other part recipes.
- **The port's shape.** The part is saved in the cable's block entity (`world_<face>`):
  a seventh value on six state enums is 7^6 = 117,649, over the pin's 65,536-state cap.
  The face tank is an extra source the fluid exporters draw from (`move_resources`),
  and the cable answers the `FLUIDS` capability on that face with a handler over the
  channel. The handler's insert is proven in game; its drain into a player's bucket is
  refused because the pin does not keep that held-stack write (the measured NBT is in
  `notes.md`).

## 11. Slice 10: the Filtering Item Interface (measured 2026-12-17)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade6`; the clone was re-made for this
slice and deleted after these facts were recorded):

- **Item and shapes.** `assets/integratedtunnels/models/item/part_interface_filter_item.json`
  (143 B) parents `integratedtunnels:block/connector` with
  `textures.texture = integratedtunnels:part/interface_filter_item_inactive`; the blockstate
  (2,190 B) carries the six `facing × status` variants like every part (not carried: see the
  state cap below). The three textures are `interface_filter_item_{active,inactive,error}.png`
  (433/426/433 B); the inactive one (426 B) is what the item model names and what the port
  carries.
- **What it is.** `parttype.integratedtunnels.interface_filter_item` = **"Filtering Item
  Interface"** / `.info` "Attaches an item inventory to the network and filters it".
  `PartTypeInterfaceFilteringItem extends PartTypeInterfacePositionedAddonFiltering`; it
  registers the five `TunnelAspects.Write.ItemFilter.{BOOLEAN,ITEMSTACK,LIST,PREDICATE,NBT}_
  SET_FILTER` aspects, its target capability is `Capabilities.ItemHandler.PART`, and
  `getConsumptionRate` is `GeneralConfig.interfaceItemBaseConsumption` (**1 energy/tick**, a
  gap as for every part).
- **The filter.** `PartTypeInterfacePositionedAddonFiltering.onAddingPositionToNetwork` adds
  the target position to the channel **only when `getTargetFilter() != null`** and applies it
  with `setPositionedStorageFilter(pos, filter)`; `onRemovingPositionFromNetwork` removes the
  position and clears the filter. The filter is built by `TunnelAspectWriteBuilders.propSetFilter`
  as `PositionedAddonsNetworkIngredientsFilter(predicate, applyToInsertions,
  applyToExtractions, allowAllIfNotApplied)`; `PROPERTIES_FILTER` defaults
  apply-to-insertions/extractions to **true**, allow-all-if-not-applied to **false**, and
  `PROPERTIES_FILTER_CHECKS` adds blacklist **false**, rate **64**, check stack size **false**
  and **check NBT false** (so the default predicate is item-id equality).
  `PositionedAddonsNetworkIngredientsFilter.testInsertion`/`testExtraction`/`testView` run the
  predicate when the direction applies.
- **Upstream's own gametest** (`GameTestsItems.testItemsImporterToFilteredInterfaceItem`): an
  importer moves only the matching `acacia_leaves` through the filtered interface; white wool
  and a diamond pickaxe stay in the source chest.
- **Recipe.** `data/integratedtunnels/recipe/crafting/part_interface_filter_item.json` (323 B)
  is shapeless: `part_interface_item` ×2 + `minecraft:hopper` → 1 `part_interface_filter_item`.
  It is not carried: the ingredient `part_interface_item` has no recipe here either (its own
  needs `integrateddynamics:crystalized_menril_chunk`), so a player could never craft it.
- **The port's shape.** The part is saved in the cable's block entity (`world_<face>`) with its
  filter beside it (`filter_<face>`, an item id): a seventh value on six state enums is
  7^6 = 117,649, over the pin's 65,536-state cap. The aspect layer that sets the filter
  upstream is gap 1, so `/integratedtunnels filter <pos> <face> <item|none>` stands in for the
  settings screen. The filter gates the two item surfaces the part has here: the position
  offered to exporters (upstream's `setPositionedStorageFilter`) and the handler the cable
  exposes on the face (both directions; upstream filters the position, not the handler).
  With no filter set the port allows everything (upstream adds no position at all then) - a
  recorded deviation, since without the aspect layer nothing could ever set one.

## 12. Slice 11: the Filtering Fluid Interface (measured 2026-12-18)

Read from the same jar and from tag `1.21.1-1.13.0` (`dd9ade6`; the clone was re-made for this
slice and deleted after these facts were recorded):

- **Item and shapes.** `assets/integratedtunnels/models/item/part_interface_filter_fluid.json`
  (144 B) parents `integratedtunnels:block/connector` with
  `textures.texture = integratedtunnels:part/interface_filter_fluid_inactive`; the blockstate
  (2,208 B) carries the six `facing × status` variants (not carried: the state cap). The three
  textures are `interface_filter_fluid_{active,inactive,error}.png` (429/421/429 B); the inactive
  one is what the item model names and what the port carries.
- **What it is.** `parttype.integratedtunnels.interface_filter_fluid` = **"Filtering Fluid
  Interface"** / `.info` "Attaches a fluid tank to the network and filters it".
  `PartTypeInterfaceFilteringFluid` extends `PartTypeInterfacePositionedAddonFiltering` over
  `IFluidNetwork`/`IFluidHandler`; it registers five write aspects
  (`TunnelAspects.Write.FluidFilter.{BOOLEAN,FLUIDSTACK,LIST,PREDICATE,NBT}_SET_FILTER`), its
  target capability is `Capabilities.FluidHandler.PART` and its block capability
  `FluidHandler.BLOCK`; `getConsumptionRate` is `GeneralConfig.interfaceFluidBaseConsumption`
  (**0** by default at this tag, as `interfaceItemBaseConsumption` is 0 - energy is a gap in
  this port either way).
- **The filter.** The same `PartTypeInterfacePositionedAddonFiltering` add/remove pair as the
  item variant: the position is added only when a filter is set and applied with
  `setPositionedStorageFilter`, and removed with the filter cleared on removal. The fluid
  filter's `PROPERTIES_FILTER_CHECKS` defaults are apply-to-insertions/extractions **true**,
  allow-all-if-not-applied **false**, blacklist **false**, rate **1000**, check amount
  **false** and **check NBT true** (unlike the item filter's false), so upstream's default
  predicate compares the whole fluid stack with its components; this port's channel stores an
  id and an amount only (no components), so it applies fluid-id equality - a recorded
  deviation.
- **Upstream's own gametests** (`GameTestsFluids`):
  `testFluidsImporterToFilteredInterfaceFluidCorrect` moves 1000 mB of water through a
  filtering interface carrying a water filter, and the `…Incorrect` variant is the
  non-matching differential.
- **Recipe.** `data/integratedtunnels/recipe/crafting/part_interface_filter_fluid.json` (326 B)
  is shapeless: `part_interface_fluid` x2 + `minecraft:hopper` -> 1
  `part_interface_filter_fluid`. Not carried: `part_interface_fluid` has no recipe here either
  (its own needs Integrated Dynamics content), so a player could never craft it.
- **The port's shape.** The part is saved in the cable's block entity (`world_<face>`) with its
  filter beside it (`filter_<face>`, a fluid id this time): a seventh state value on six state
  enums is 7^6 = 117,649, over the pin's 65,536-state cap. `/integratedtunnels filter <pos>
  <face> <id|none>` sets it (the aspect layer is gap 1, the settings screen gap 5). The filter
  gates the exporter position and the `FLUIDS` handler the cable exposes on that face, both
  directions, as the item variant's does. With no filter set the port allows everything
  (upstream adds no position at all then) - the same recorded deviation as the item variant.

## 13. Slice 12: the part removal path and the `error` state (measured 2026-12-19)

Read from `CyclopsMC/IntegratedTunnels` tag `1.21.1-1.13.0` (`dd9ade6`, shallow clone in
`/tmp/opencode/integratedtunnels-upstream/`, deleted after these facts were recorded) and from the
parent `CyclopsMC/IntegratedDynamics` checkout at tag `1.21.1-1.38.2`
(`ports/_shared/upstream/integrateddynamics/`), because the removal and the error state are the
parent's part machinery; IntegratedTunnels only supplies the part types and aspects.

- **How a part is removed.** `block/shapes/VoxelShapeComponentsFactoryHandlerParts.onBlockActivated`:
  a **wrench-tagged item** (`WrenchHelpers.isWrench`, the `c:tools/wrench` item tag) in a
  **secondary (sneak) use** calls `destroy(world, pos, player, saveState=true)` →
  `PartHelpers.removePart(world, pos, side, player, destroyIfEmpty=true, dropMainElement=true,
  saveState=true)` → `PartContainerDefault.removePart(side, player, dropMainElement, saveState)`.
  A held config-mode wrench copies the part's config instead; the fake-cable branch delegates to
  the part's own `onPartActivated`.
- **What removal does.** `PartContainerDefault.removePart` asks the part's network element for its
  drops (`networkElement.addDrops(itemStacks, dropMainElement, saveState)`), then for each stack
  `ItemStackHelpers.spawnItemStackToPlayer(level, pos, stack, player)` (or `spawnItemStack` with no
  player). **In creative `dropMainElement` is forced false** (`if(player != null &&
  player.isCreative()) dropMainElement = false;`), so a creative player gets nothing back, while
  the part is removed either way. `PartHelpers.removePart` then removes the cable block only when
  it was an unreal cable with no parts left; a real cable stays.
- **The saved state.** `saveState=true` means the part item carries its state (aspects, filters,
  priority) in NBT; `IPartType.getItemStack(…, saveState)` builds it. This port's part items carry
  no state, so a removed part comes back plain and its saved filter is cleared - a recorded
  deviation.
- **The `error` state.** `IPartStateWriter` keeps a per-aspect error list:
  `addError(IAspectWrite, MutableComponent)` / `getErrors(IAspectWrite)`
  (`core/part/write/PartStateWriterBase`); the list is persisted in the part's NBT, sent to the
  client, and cleared at every variable-content update (`onVariableContentsUpdated` →
  `addError(aspect, null)`). An aspect adds one when its evaluation throws - e.g. the item
  predicate operator catching a `PartStateException` from `IChanneledTarget.getNetworkChecked`
  (`core/predicate/IngredientPredicateItemStackOperator`) or a missing target capability. The part
  blockstate's `status` property (`active|inactive|error`, carried by every part blockstate in the
  jar inventory, §1) shows the error model while errors exist.
- **What the port can express.** The readout (`/integratedtunnels info`) derives the status; the
  carrier block's `status` property was removed by the 0.2.5 state cap. A container part
  (`Part::target_channel`) whose face has no `ITEMS`/`FLUIDS` handler is the resolvable error
  condition; world parts and the player simulator act on the level or a player and never error.
  The part return uses `ItemPlace::PlayerSlot`/`PlayerHand` through
  `ItemsBackendMut::game_insert` (the player's own inventory, else dropped at the root commit),
  the pin's equivalent of `spawnItemStackToPlayer`; `PlayerRef::is_creative` supplies the
  creative rule.

## 14. Slice 13: the part settings screen (measured 2026-12-19)

Read from `CyclopsMC/IntegratedTunnels` tag `1.21.1-1.13.0` (`dd9ade6`) and the parent
`CyclopsMC/IntegratedDynamics` checkout at tag `1.21.1-1.38.2`, because the part screen is the
parent's machinery and IntegratedTunnels only supplies the containers.

- **The upstream screen-open path.** `PartTypeBase.onPartActivated`
  (`core/part/PartTypeBase.java:138-167`): a sneaking player gets `InteractionResult.PASS`
  (the wrench's own handler removes the part), an enhancement item is applied first, a held
  wrench performs its part action, and otherwise `getContainerProvider(partPos)` opens the part's
  container: `PartHelpers.openContainerPart(ServerPlayer, PartPos, IPartType)` on the server
  (`SUCCESS` on the client). The container is the part type's own:
  `PartTypeInterfacePositionedAddon.getContainerProviderSettings` returns a `MenuProvider`
  whose menu is `ContainerInterfaceSettings` (a `ContainerPartSettings` subclass with the
  channel-interface value and a button that opens the offsets sub-GUI); `shouldTriggerClientSide
  ContainerClosingOnOpen` is false (the pin's `MenuReplace::InPlace` shape). The filtering
  interface overrides the same provider (`PartTypeInterfacePositionedAddonFiltering.java:79-99`),
  and its filter is not in that menu at all: it is the filter aspect, configured in the aspects
  GUI (`ContainerMultipartAspects`), which sets the positioned storage filter.
- **The pin's surface (re-gated first, `7ec3f5b`).** `RegisterMenusEvent` does **not** exist at
  this pin (0 hits in the SDK source and docs). What is stamped:
  `MenusServerHost::open_menu` (a chest menu of 1-6 rows, titled, with `items` by slot, written
  through `MenuRef` as `ItemPlace::MenuSlot`), `MenusServerHost::menu`/`menu_set_items`/
  `close_menu`, `Hooks::menu_clicked`/`menu_closed` (the pin's menus move nothing themselves:
  the mod answers each click, as enderstorage's pouch menu does), and the client
  `MenusClientHost::screen_menu`. A content menu type's client layout is the `menu_screen` hook,
  but it is reached only for a **content** menu type (`containers::mod_menu_type`): a blockless
  vanilla `minecraft:generic_9x1` gets no layout call, so the mod lays its screen out through
  the chest-menu coordinates the click commands already use (`ctl screen`, `ctl click-slot`,
  proven by enderstorage's pouch).
- **What the port does.** An empty-hand click on a part's face opens the part's settings menu
  (`open_menu`, three rows, titled `<Part name> (<face>)`); the filtering item interface's first
  slot shows and sets its filter (the carried item becomes the filter, an empty cursor clears
  it); a sneak empty-hand click removes the part (the wrench gesture this pack has no item for).
  Every other menu slot is inert and every other click type moves nothing, so nothing a player
  carries can enter a menu slot the mod does not read.
- **Deviations.** The aspect layer and the offsets/channel sub-GUIs are gap 1 (the variable
  system); the fluid filtering interface's filter is a fluid id with no item-stack slot form,
  so its screen shows no filter slot and `/integratedtunnels filter` stays its path; the part
  screen is a chest menu with an inert container grid rather than a custom screen.
