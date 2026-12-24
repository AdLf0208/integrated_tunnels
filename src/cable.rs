//! Game glue for the tunnel cable: its part slots, the network's item store, the
//! per-tick import/export pass and the `/integratedtunnels` readout.
//!
//! Upstream a tunnel part is a part on an Integrated Dynamics cable: the cable's
//! block entity holds one part per face, an Item Importer moves items from the
//! inventory on its face into the network's slotless item channel, and an Item
//! Exporter moves them from that channel into the inventory on its face
//! (`PartTypeImporterItem`, `TunnelAspectWriteBuilders.Item.PROP_IMPORT/EXPORT`).
//! There is no cross-mod API at this pin and two packs cannot share a namespace,
//! so this crate re-implements the cable it needs: a
//! `integratedtunnels:tunnel_cable` carrier whose six `part_<face>` state
//! properties hold the parts, whose block entity holds the network's item store,
//! and whose level-tick end runs the network's transfers.
//!
//! A cable's own tick only **queues** it: the store is read and written once per
//! network at `level_tick_post`, in one transaction, so a network of many cables
//! moves items once per tick and not once per cable. The item store lives on the
//! network's root cable (the lowest position), so every cable of one network
//! agrees without extra state.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{
    BlockChangedByEvent, BlockDropsEvent, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent,
    BlockEntityTicksEvent, BlockKey, BlockPart, BlockState, Capability, CommandArgumentValue,
    CommandInvocation, Compound, Direction, ENERGY, EnergyHandler, EntityRef, EntityUuid, FLUIDS,
    FluidIdentity, FluidResource, FluidStack, Hand, Host, HostBlockStates, HostTransaction, ITEMS,
    Identifier, ItemDrop, ItemEntityRef, ItemKey, ItemPlace, ItemResource, ItemStack, LevelHost,
    LevelRef, MenuClickedEvent, MenuClosedEvent, MenuRef, MenuReplace, MenuSlotBacking, PlayerRef,
    Registrar, RemovalReason, ResourceHandler, ServerHost, Tag, Text, Transaction, fluid_util,
    move_resources,
};

use crate::runtime::{
    BlockDrop, BlockTarget, Channel, Channels, ClickGuard, Describe, ENERGY_RATE, EnergyEnd,
    EnergyFilter, FACE_COUNT, FACE_NAMES, FLUID_RATE, FluidEnd, FluidImport, Fluids, ITEM_RATE,
    ImportMove, ItemEnd, NETWORK_ENERGY_CAPACITY, PLAYER_SLOTS, Part, PartSet, PartState,
    PlayerSlot, Removed, STORE_COUNT_LIMIT, SlotView, Store, TankView, after_take,
    broken_cable_parts, collect_network, commit_export, commit_fluid_export, commit_player_fill,
    commit_world_block_export, commit_world_block_import, commit_world_export, commit_world_import,
    credit_energy_import, credit_fluid_import, credit_item_import, describe_energy,
    describe_energy_filter, describe_fluids, describe_store, face_normal, face_of_normal,
    filter_matches, filtered_fluid, filtered_fluid_tanks, filtered_slots, filtered_stack,
    fluid_filter_matches, opposite, parse_energy_filter, part_state, plan_energy_move, plan_export,
    plan_filtered_energy_extract, plan_filtered_energy_insert, plan_filtered_energy_move,
    plan_fluid_export, plan_fluid_import, plan_import, plan_player_fill, plan_player_take,
    plan_world_block_export, plan_world_block_import, plan_world_import, player_store,
    removed_part_item, restore_player, restored_energy_filter, restored_filter, root,
    status_with_targets, with_saved_parts,
};
use crate::runtime::{CLICK_QUICK_CRAFT, CLICK_SWAP, DragStep, MenuClick, QuickCraftDrag, Stack};
use crate::runtime::{
    FILTER_MENU_SLOT, MenuBacking, OFFHAND_BUTTON, SETTINGS_MENU_ROWS, SettingsClick, SettingsSlot,
};
use crate::runtime::{plan_settings_click, settings_slot, settings_title};

/// The off hand in `ItemPlace::PlayerSlot`'s `inventory_tick` numbering: the
/// player inventory is 0..36, the armour 100..=103 and the off hand -106
/// (`horizon-mod-vocab/src/block/item_place.rs`; the menu's `ENTITY_ITEMS`
/// index 40 maps to it).
const OFFHAND_PLACE_SLOT: i32 = -106;

/// The tunnel cable carrier block (and its item).
pub(crate) const CABLE: &str = "integratedtunnels:tunnel_cable";
/// The Item Importer part item.
pub(crate) const IMPORTER: &str = "integratedtunnels:part_importer_item";
/// The Item Exporter part item.
pub(crate) const EXPORTER: &str = "integratedtunnels:part_exporter_item";
/// The Fluid Importer part item.
pub(crate) const IMPORTER_FLUID: &str = "integratedtunnels:part_importer_fluid";
/// The Fluid Exporter part item.
pub(crate) const EXPORTER_FLUID: &str = "integratedtunnels:part_exporter_fluid";
/// The Energy Importer part item.
pub(crate) const IMPORTER_ENERGY: &str = "integratedtunnels:part_importer_energy";
/// The Energy Exporter part item.
pub(crate) const EXPORTER_ENERGY: &str = "integratedtunnels:part_exporter_energy";
/// The Item Interface part item.
pub(crate) const INTERFACE: &str = "integratedtunnels:part_interface_item";
/// The Filtering Item Interface part item.
pub(crate) const INTERFACE_FILTER: &str = "integratedtunnels:part_interface_filter_item";
/// The Filtering Fluid Interface part item.
pub(crate) const INTERFACE_FILTER_FLUID: &str = "integratedtunnels:part_interface_filter_fluid";
/// The Fluid Interface part item.
pub(crate) const INTERFACE_FLUID: &str = "integratedtunnels:part_interface_fluid";
/// The Energy Interface part item.
pub(crate) const INTERFACE_ENERGY: &str = "integratedtunnels:part_interface_energy";
/// The Filtering Energy Interface part item.
pub(crate) const INTERFACE_FILTER_ENERGY: &str = "integratedtunnels:part_interface_filter_energy";
/// The World Item Importer part item.
pub(crate) const IMPORTER_WORLD: &str = "integratedtunnels:part_importer_world_item";
/// The World Item Exporter part item.
pub(crate) const EXPORTER_WORLD: &str = "integratedtunnels:part_exporter_world_item";
/// The World Block Importer part item.
pub(crate) const IMPORTER_WORLD_BLOCK: &str = "integratedtunnels:part_importer_world_block";
/// The World Block Exporter part item.
pub(crate) const EXPORTER_WORLD_BLOCK: &str = "integratedtunnels:part_exporter_world_block";
/// The World Fluid Importer part item.
pub(crate) const IMPORTER_WORLD_FLUID: &str = "integratedtunnels:part_importer_world_fluid";
/// The World Fluid Exporter part item.
pub(crate) const EXPORTER_WORLD_FLUID: &str = "integratedtunnels:part_exporter_world_fluid";
/// The World Energy Importer part item.
pub(crate) const IMPORTER_WORLD_ENERGY: &str = "integratedtunnels:part_importer_world_energy";
/// The World Energy Exporter part item.
pub(crate) const EXPORTER_WORLD_ENERGY: &str = "integratedtunnels:part_exporter_world_energy";
/// The Player Simulator part item.
pub(crate) const PLAYER_SIMULATOR: &str = "integratedtunnels:part_player_simulator";
/// Every part name the command vocabulary accepts, for its usage lines (the
/// saved parts included: they are kept in the block entity, not the state).
const PART_NAMES: &str = "none|importer_item|exporter_item|importer_fluid|exporter_fluid|importer_energy|exporter_energy|interface_item|interface_fluid|interface_filter_item|interface_filter_fluid|interface_energy|interface_filter_energy|importer_world_item|exporter_world_item|importer_world_block|exporter_world_block|importer_world_fluid|exporter_world_fluid|importer_world_energy|exporter_world_energy|player_simulator";

/// The item key of each part kind, resolved once at registration: the
/// `block_drops` hook's host is a level, and a level cannot resolve item ids.
static PART_ITEM_KEYS: OnceLock<BTreeMap<&'static str, ItemKey>> = OnceLock::new();

/// Resolve every part's item once, at registration (`Registrar: ItemsRegistrar`):
/// a part's item is what a broken cable drops.
pub(crate) fn remember_part_items(registrar: &mut dyn Registrar) {
    let mut keys = BTreeMap::new();
    for part in PART_NAMES.split('|').filter_map(Part::from_name) {
        if let Some(item) = part.item() {
            keys.insert(part.name(), registrar.item_key(&item));
        }
    }
    let _ = PART_ITEM_KEYS.set(keys);
}

/// The registered item of a part kind, when registration resolved it.
fn part_item_key(part: Part) -> Option<ItemKey> {
    PART_ITEM_KEYS.get()?.get(part.name()).copied()
}

/// A stack's component patch: everything beside its id and count that tells two
/// stacks apart (a tool's damage, a shulker's contents, an enchantment). The
/// store keeps it as the game's own item NBT, so what an importer takes is what
/// an exporter puts back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Patch(Option<Compound>);

impl Describe for Patch {
    /// The component ids, for the `/integratedtunnels info` store line.
    fn describe(&self) -> Option<String> {
        let patch = self.0.as_ref()?;
        let names = patch
            .keys()
            .map(|key| key.to_string_lossy())
            .collect::<Vec<_>>()
            .join(",");
        Some(format!("{{{names}}}"))
    }
}

/// The network item store: one entry per item id **and** component patch.
type ItemStore = Store<Patch>;

/// The component patch of a stack, as the game's item NBT holds it (`to_nbt`
/// normalises a stack's damage into the patch).
fn patch_of(host: &dyn Host, stack: &ItemStack) -> Patch {
    let Some(nbt) = stack.to_nbt(host) else {
        return Patch(None);
    };
    match nbt.get(&"components".into()) {
        Some(Tag::Compound(patch)) => Patch(Some(patch.clone())),
        _ => Patch(None),
    }
}

/// The stack a stored patch rebuilds: a fresh one-item stack, then the patch
/// applied (`set_components` normalises damage again).
fn stack_with_patch(host: &dyn Host, item: &str, patch: &Patch) -> Option<ItemStack> {
    let id = Identifier::parse(item).ok()?;
    let key = host.item_key(&id)?;
    let mut stack = ItemStack::new(key, 1)?;
    if let Some(patch) = &patch.0 {
        stack.set_components(patch.clone()).ok()?;
    }
    Some(stack)
}

/// The network item store, saved in the root cable's block entity: a list of
/// `{item, count}` compounds (plus the stack's `stack` NBT when it has a
/// component patch), in first-arrival order.
const STORE_TAG: &str = "store";
const ITEM_TAG: &str = "item";
const COUNT_TAG: &str = "count";
/// The entry's item NBT (id/count/components) when the stack carries a patch.
const STACK_TAG: &str = "stack";
/// The network fluid channel, saved beside the item stream: a list of
/// `{fluid, amount}` compounds, in first-arrival order.
const FLUIDS_TAG: &str = "fluids";
const FLUID_TAG: &str = "fluid";
const AMOUNT_TAG: &str = "amount";
/// The network energy channel, saved beside the item store and fluid channel:
/// the int FE it holds. (The cable's own energy terminal is the pin's `energy`
/// key, which the game's energy capability reads and writes.)
const NETWORK_ENERGY_TAG: &str = "network_energy";
/// The cable energy terminal's capacity: the parent Energy Battery's default
/// (`BlockEnergyBatteryConfig.capacity`, 1,000,000 FE).
pub(crate) const TERMINAL_CAPACITY: i32 = 1_000_000;
/// The most one insert moves into the terminal: the battery receives up to the
/// room left, with no per-call limit of its own.
pub(crate) const TERMINAL_MAX_INSERT: i32 = 1_000_000;
/// The most one extract takes: the battery's `getEnergyPerTick` at its default
/// capacity, `max(capacity / 2000, 2000)`.
pub(crate) const TERMINAL_MAX_EXTRACT: i32 = 2_000;
/// The simulated player's inventory, saved beside the stores for the readout
/// (the pass is the only place that may resolve the fake player: inside a
/// player's command turn `fake_player` refuses): a list of
/// `{slot, item, count}` compounds, plus the stack's `stack` NBT when it has a
/// component patch.
const PLAYER_TAG: &str = "player";
const SLOT_TAG: &str = "slot";
/// A part saved in the block entity rather than the block state, per face
/// (`world_<face>`, a part name): the world parts and the player simulator
/// cannot be state values, since six enums of seven values would exceed the
/// pin's 65,536-state cap. (`world_` is the historical key name of this
/// overlay; it holds every saved part.)
const WORLD_TAG: &str = "world";
/// The filter of a saved interface, per face (`filter_<face>`, an item id for
/// the item variant, a fluid id for the fluid one): the aspect screen that sets
/// it upstream is not ported.
const FILTER_TAG: &str = "filter";
/// A filtering energy interface's min/max range, per face (`filter_min_<face>`
/// and `filter_max_<face>`, ints): its filter is a range, not an id. A cleared
/// range is saved as a negative minimum.
const FILTER_MIN_TAG: &str = "filter_min";
const FILTER_MAX_TAG: &str = "filter_max";
/// The part's saved state on its dropped item, inside `minecraft:custom_data`
/// (the game keeps custom data as the NBT given, so a mod may park its own
/// compound there): the part it came from and the filter beside it, read back
/// when the item is placed.
const CARRY_TAG: &str = "integratedtunnels";
const PART_TAG: &str = "part";
/// A safety cap on one network's cable count (upstream has no limit; a runaway
/// build must not stall the level tick).
const MAX_NETWORK: usize = 1024;
/// The velocity a world item exporter throws its item entity with: upstream's
/// `PROP_VELOCITY` default (`TunnelAspectWriteBuilders.World.Item`, 0.1).
const WORLD_EXPORT_VELOCITY: f64 = 0.1;
/// The ticks a world exporter's item entity cannot be picked up: upstream's
/// `PROP_DELAY_BEFORE_PICKUP` default (10).
const WORLD_EXPORT_PICKUP_DELAY: u32 = 10;
/// The stand-in pickaxe a world block importer breaks blocks with: upstream's
/// `ItemDummyPickAxe` (a diamond-tier digger that harvests everything).
const DUMMY_PICKAXE: &str = "integratedtunnels:dummy_pickaxe";
/// The fake player a world block exporter places blocks as: upstream's
/// `ExtendedFakePlayer` profile (`41C82C87-7AfB-4024-BB57-13D2C99CAE77`).
const FAKE_PLAYER_UUID: u128 = 0x41c82c87_7afb_4024_bb57_13d2c99cae77;
/// The fake player's name. Upstream's profile is named `[IntegratedTunnels]`
/// (19 chars); the pin refuses a connectionless name longer than 16 printable
/// ASCII characters, so the shorter `[Integrated]` is used.
const FAKE_PLAYER_NAME: &str = "[Integrated]";

/// Cables whose block entity ticked this tick, per level, drained at the end of
/// that level's tick, plus the channel sets captured from removed cables.
#[derive(Default)]
pub(crate) struct Queue {
    pending: HashMap<LevelRef, BTreeSet<[i32; 3]>>,
    /// Channel sets captured from removed cables, waiting for the pass of the
    /// network touching them. Bounded: a set whose network never runs again is
    /// dropped oldest-first instead of growing without limit.
    removed: Vec<Removed<Patch>>,
}

/// How many removed cables' channel sets are kept at once. A break's set is
/// consumed by the next pass of the surviving network (one tick later); the
/// bound only covers a break whose whole network is gone.
const MAX_REMOVED: usize = 64;

impl Queue {
    /// Queue `pos` for the level the cable's tick ran in.
    fn push(&mut self, level: LevelRef, pos: [i32; 3]) {
        self.pending.entry(level).or_default().insert(pos);
    }

    /// Everything queued for `level`, in position order (empty afterwards).
    pub(crate) fn take(&mut self, level: LevelRef) -> BTreeSet<[i32; 3]> {
        self.pending.remove(&level).unwrap_or_default()
    }

    /// Capture a removed cable's channels for the next pass of the network
    /// touching its position: its block entity is gone, so this in-memory copy
    /// is what keeps the store from dropping with it.
    fn push_removed(&mut self, dimension: &str, pos: [i32; 3], channels: Channels<Patch>) {
        if self.removed.len() >= MAX_REMOVED {
            self.removed.remove(0);
        }
        self.removed.push(Removed {
            dimension: dimension.to_owned(),
            pos,
            channels,
        });
    }

    /// Everything captured but not adopted yet (empty afterwards).
    pub(crate) fn take_removed(&mut self) -> Vec<Removed<Patch>> {
        std::mem::take(&mut self.removed)
    }

    /// Put back the sets no network adopted; a set captured while the pass ran
    /// stays after them, and the bound holds again.
    pub(crate) fn restore_removed(&mut self, mut left: Vec<Removed<Patch>>) {
        if left.is_empty() {
            return;
        }
        left.append(&mut self.removed);
        self.removed = left;
        if self.removed.len() > MAX_REMOVED {
            let excess = self.removed.len() - MAX_REMOVED;
            self.removed.drain(..excess);
        }
    }
}

/// The part this mod attaches to every tunnel cable's block entity type: it makes
/// the cable tick, and its tick only queues the cable for the level tick's end.
pub(crate) struct Cable {
    queue: Arc<Mutex<Queue>>,
}

impl Cable {
    pub(crate) fn new(queue: Arc<Mutex<Queue>>) -> Cable {
        Cable { queue }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Cable {}

#[mod_api::horizon_part]
impl BlockEntityPart for Cable {
    /// Every tunnel cable ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One cable tick: queue it for the level tick's end. The tick itself writes
    /// no block entity data; the network's pass at the end of the tick does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        // Only this expression runs under the lock: one insert on the port's own
        // state, which cannot panic and so cannot poison it.
        self.queue
            .lock()
            .expect("the tunnel queue lock is held for one insert")
            .push(level, event.pos);
    }
}

/// The level the server is ticking now: the one a block-entity tick runs in.
fn level_in_place(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|&level| level.in_place(host))
}

/// The block state property of `face` (`part_down` … `part_east`).
fn face_property(face: usize) -> String {
    format!("part_{}", FACE_NAMES[face])
}

/// The cable's block key, resolved once per pass (`BlockKey` is the engine's own
/// identity: comparing it costs no string).
fn cable_key(host: &dyn Host) -> Option<BlockKey> {
    host.block_key(CABLE)
}

/// Whether `pos` holds the tunnel cable.
fn is_cable(host: &dyn Host, cable: BlockKey, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block(host, pos) == Some(cable)
}

/// The parts a cable carries, or `None` for another block.
fn parts_at(host: &dyn Host, cable: BlockKey, level: LevelRef, pos: [i32; 3]) -> Option<PartSet> {
    if !is_cable(host, cable, level, pos) {
        return None;
    }
    let mut parts = PartSet::new();
    for face in 0..FACE_COUNT {
        let value = level.block_property(host, pos, &face_property(face))?;
        parts = parts.with(face, Part::from_name(&value)?);
    }
    Some(parts)
}

/// The block-entity key of the part saved on `face`.
fn saved_tag(face: usize) -> String {
    format!("{WORLD_TAG}_{}", FACE_NAMES[face])
}

/// The parts saved in a cable's block entity (`world_<face>`, a part name;
/// `none` or a missing key is an empty face).
fn saved_parts(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> PartSet {
    let Some(entity) = host.block_entity(level, pos) else {
        return PartSet::new();
    };
    let Some(data) = entity.data(host) else {
        return PartSet::new();
    };
    saved_parts_of(&data)
}

/// The saved parts in a cable block entity's compound (`world_<face>`, a part
/// name; a missing key or `none` is an empty face).
fn saved_parts_of(data: &Compound) -> PartSet {
    let mut saved = PartSet::new();
    for face in 0..FACE_COUNT {
        let Some(Tag::String(name)) = data.get(&saved_tag(face).as_str().into()) else {
            continue;
        };
        let Some(part) = Part::from_name(&name.to_string_lossy()) else {
            continue;
        };
        if part.is_saved() {
            saved = saved.with(face, part);
        }
    }
    saved
}

/// Saves (or clears, with `None`) the saved part on one face of a cable.
fn set_saved_part(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    face: usize,
    part: Option<Part>,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Compound::new();
    let name = part.map(Part::name).unwrap_or(Part::None.name());
    data.insert(saved_tag(face).as_str().into(), Tag::String(name.into()));
    entity.merge_data(host, data).is_ok()
}

/// The id a filtering interface's filter passes on one face (an item id for
/// the item variant, a fluid id for the fluid one), or `None` for no filter:
/// saved beside the saved part as `filter_<face>` in the cable's block entity
/// (the filter the aspect screen would set upstream).
fn filter_at(host: &dyn Host, level: LevelRef, pos: [i32; 3], face: usize) -> Option<String> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    filter_of(&data, face)
}

/// The filter id a cable compound saves on `face`: shared by the block entity
/// read and the broken cable's drop, which holds the compound in its event.
fn filter_of(data: &Compound, face: usize) -> Option<String> {
    match data.get(&filter_tag(face).as_str().into()) {
        Some(Tag::String(item)) if item.to_string_lossy() != Part::None.name() => {
            Some(item.to_string_lossy())
        }
        _ => None,
    }
}

/// The block-entity key of the filter saved on `face`.
fn filter_tag(face: usize) -> String {
    format!("{FILTER_TAG}_{}", FACE_NAMES[face])
}

/// Saves (or clears, with `None`) the filter on one face of a cable.
fn save_filter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    face: usize,
    filter: Option<&str>,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Compound::new();
    data.insert(
        filter_tag(face).as_str().into(),
        Tag::String(filter.unwrap_or(Part::None.name()).into()),
    );
    entity.merge_data(host, data).is_ok()
}

/// The min/max range a filtering energy interface saved on one face, or `None`
/// for no filter (absent, or cleared to a negative minimum).
fn saved_energy_filter(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    face: usize,
) -> Option<EnergyFilter> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    energy_filter_of(&data, face)
}

/// The min/max range a cable compound saves on `face`: shared by the block
/// entity read and the broken cable's drop.
fn energy_filter_of(data: &Compound, face: usize) -> Option<EnergyFilter> {
    let read = |key: String| match data.get(&key.as_str().into()) {
        Some(Tag::Int(value)) => u32::try_from(*value).ok(),
        _ => None,
    };
    let min = read(format!("{FILTER_MIN_TAG}_{}", FACE_NAMES[face]))?;
    let max = read(format!("{FILTER_MAX_TAG}_{}", FACE_NAMES[face]))?;
    Some(EnergyFilter::new(min, max))
}

/// The part state a removal hands back: the part that was on `face` and the
/// filter saved beside it (an id or a range). Read before the face is cleared,
/// so the item carries what the face loses.
fn removal_state(data: &Compound, part: Part, face: usize) -> PartState {
    part_state(
        part,
        filter_of(data, face).as_deref(),
        energy_filter_of(data, face),
    )
}

/// The filter of a filtering energy interface on one face: the saved range, or
/// a range that admits everything.
fn energy_filter_at(host: &dyn Host, level: LevelRef, pos: [i32; 3], face: usize) -> EnergyFilter {
    saved_energy_filter(host, level, pos, face).unwrap_or(EnergyFilter::ANY)
}

/// Saves (or clears, with `None`) the min/max range of a filtering energy
/// interface on one face of a cable, beside the saved part.
fn save_energy_filter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    face: usize,
    filter: Option<EnergyFilter>,
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    // A cleared range is a negative minimum, which [`saved_energy_filter`]
    // reads as no filter at all.
    let (min, max) = match filter {
        Some(filter) => (
            i32::try_from(filter.min).unwrap_or(i32::MAX),
            i32::try_from(filter.max).unwrap_or(i32::MAX),
        ),
        None => (-1, -1),
    };
    let mut data = Compound::new();
    let min_tag = format!("{FILTER_MIN_TAG}_{}", FACE_NAMES[face]);
    let max_tag = format!("{FILTER_MAX_TAG}_{}", FACE_NAMES[face]);
    data.insert(min_tag.as_str().into(), Tag::Int(min));
    data.insert(max_tag.as_str().into(), Tag::Int(max));
    entity.merge_data(host, data).is_ok()
}

/// The engine identity of an item id, when this build knows it.
fn item_key(host: &dyn Host, item: &str) -> Option<ItemKey> {
    let id = Identifier::parse(item).ok()?;
    host.item_key(&id)
}

/// The parts the pass and the readout see: the block state's, plus the world
/// parts saved in the block entity on the faces the state leaves `none`.
fn effective_parts_at(
    host: &dyn Host,
    cable: BlockKey,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<PartSet> {
    let parts = parts_at(host, cable, level, pos)?;
    Some(with_saved_parts(parts, saved_parts(host, level, pos)))
}

/// The network's item store, as saved in the root cable's block entity.
fn store_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> ItemStore {
    let Some(entity) = host.block_entity(level, pos) else {
        return ItemStore::new();
    };
    let Some(data) = entity.data(host) else {
        return ItemStore::new();
    };
    let Some(tag) = data.get(&STORE_TAG.into()) else {
        return ItemStore::new();
    };
    store_from_tag(tag)
}

/// The store a saved `store` list reads back as (the shape [`store_tag`]
/// writes): an entry missing its item or count, or holding none, is skipped;
/// a `stack` that is not a compound reads back unpatched, as a 0.2.3 entry does.
fn store_from_tag(tag: &Tag) -> ItemStore {
    let mut store = ItemStore::new();
    let Tag::List(entries) = tag else {
        return store;
    };
    for entry in entries {
        let Some(Tag::String(item)) = entry.get(ITEM_TAG) else {
            continue;
        };
        let Some(Tag::Int(count)) = entry.get(COUNT_TAG) else {
            continue;
        };
        if *count > 0 {
            let Ok(count) = u32::try_from(*count) else {
                continue;
            };
            let patch = match entry.get(STACK_TAG) {
                Some(Tag::Compound(patch)) => Patch(Some(patch.clone())),
                _ => Patch(None),
            };
            store.add(&item.to_string_lossy(), patch, count);
        }
    }
    store
}

/// The network's fluid channel, as saved in the root cable's block entity.
fn fluid_store_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Fluids {
    let Some(entity) = host.block_entity(level, pos) else {
        return Fluids::new();
    };
    let Some(data) = entity.data(host) else {
        return Fluids::new();
    };
    match data.get(&FLUIDS_TAG.into()) {
        Some(tag) => fluids_from_tag(tag),
        None => Fluids::new(),
    }
}

/// The fluid channel a saved `fluids` list reads back as (the shape
/// [`fluids_tag`] writes): an entry missing its fluid or amount, or holding
/// none, is skipped.
fn fluids_from_tag(tag: &Tag) -> Fluids {
    let Tag::List(entries) = tag else {
        return Fluids::new();
    };
    let mut fluids = Fluids::new();
    for entry in entries {
        let Some(Tag::String(fluid)) = entry.get(FLUID_TAG) else {
            continue;
        };
        let Some(Tag::Int(amount)) = entry.get(AMOUNT_TAG) else {
            continue;
        };
        if *amount > 0 {
            let Ok(amount) = u32::try_from(*amount) else {
                continue;
            };
            fluids.add(&fluid.to_string_lossy(), amount);
        }
    }
    fluids
}

/// The network's energy channel, as saved in the root cable's block entity:
/// the int FE it holds (a missing key or a negative reads as empty).
fn network_energy_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> u32 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let Some(data) = entity.data(host) else {
        return 0;
    };
    energy_from_tag(data.get(&NETWORK_ENERGY_TAG.into()))
}

/// The energy channel a saved `network_energy` tag reads back as: the int FE
/// it holds (a missing key or a negative reads as empty).
fn energy_from_tag(tag: Option<&Tag>) -> u32 {
    match tag {
        Some(Tag::Int(energy)) => u32::try_from(*energy).unwrap_or(0),
        _ => 0,
    }
}

/// The network channels a cable's saved compound holds, read with the shapes
/// the pass writes ([`set_stores`]): what a removed cable's block entity is
/// worth to the surviving network.
fn channels_of(data: &Compound) -> Channels<Patch> {
    Channels {
        items: data
            .get(&STORE_TAG.into())
            .map(store_from_tag)
            .unwrap_or_default(),
        fluids: data
            .get(&FLUIDS_TAG.into())
            .map(fluids_from_tag)
            .unwrap_or_default(),
        energy: energy_from_tag(data.get(&NETWORK_ENERGY_TAG.into())),
        player: data
            .get(&PLAYER_TAG.into())
            .map(player_from_tag)
            .unwrap_or_default(),
    }
}

/// The store as NBT (the shape [`store_at`] reads back).
fn store_tag(store: &ItemStore) -> Tag {
    let entries = store
        .entries()
        .iter()
        .map(|stack| {
            let mut entry = Compound::new();
            entry.insert(ITEM_TAG.into(), Tag::String(stack.item.as_str().into()));
            entry.insert(
                COUNT_TAG.into(),
                Tag::Int(i32::try_from(stack.count).unwrap_or(i32::MAX)),
            );
            if let Some(patch) = &stack.state.0 {
                entry.insert(STACK_TAG.into(), Tag::Compound(patch.clone()));
            }
            Tag::Compound(entry)
        })
        .collect();
    Tag::List(entries)
}

/// The fluid channel as NBT (the shape [`fluid_store_at`] reads back).
fn fluids_tag(fluids: &Fluids) -> Tag {
    let entries = fluids
        .entries()
        .iter()
        .map(|entry| {
            Tag::compound([
                (FLUID_TAG, Tag::String(entry.fluid.as_str().into())),
                (
                    AMOUNT_TAG,
                    Tag::Int(i32::try_from(entry.amount).unwrap_or(i32::MAX)),
                ),
            ])
        })
        .collect();
    Tag::List(entries)
}

/// The simulated player's inventory as NBT (the shape [`saved_player`] reads
/// back): one compound per non-empty main-inventory slot.
fn player_tag(slots: &[PlayerSlot<Patch>]) -> Tag {
    let entries = slots
        .iter()
        .map(|slot| {
            let mut entry = Compound::new();
            entry.insert(
                SLOT_TAG.into(),
                Tag::Int(i32::try_from(slot.slot).unwrap_or(i32::MAX)),
            );
            entry.insert(ITEM_TAG.into(), Tag::String(slot.item.as_str().into()));
            entry.insert(
                COUNT_TAG.into(),
                Tag::Int(i32::try_from(slot.count).unwrap_or(i32::MAX)),
            );
            if let Some(patch) = &slot.state.0 {
                entry.insert(STACK_TAG.into(), Tag::Compound(patch.clone()));
            }
            Tag::Compound(entry)
        })
        .collect();
    Tag::List(entries)
}

/// The slots a saved `player` list holds.
fn player_from_tag(tag: &Tag) -> Vec<PlayerSlot<Patch>> {
    let Tag::List(entries) = tag else {
        return Vec::new();
    };
    let mut slots = Vec::new();
    for entry in entries {
        let Some(Tag::Int(slot)) = entry.get(SLOT_TAG) else {
            continue;
        };
        let Some(Tag::String(item)) = entry.get(ITEM_TAG) else {
            continue;
        };
        let Some(Tag::Int(count)) = entry.get(COUNT_TAG) else {
            continue;
        };
        let Ok(count) = u32::try_from(*count) else {
            continue;
        };
        if count == 0 {
            continue;
        }
        let patch = match entry.get(STACK_TAG) {
            Some(Tag::Compound(patch)) => Patch(Some(patch.clone())),
            _ => Patch(None),
        };
        slots.push(PlayerSlot {
            slot: u32::try_from(*slot).unwrap_or(0),
            item: item.to_string_lossy(),
            state: patch,
            count,
        });
    }
    slots
}

/// The simulated player's inventory saved on a cable, for the readout.
fn saved_player(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Vec<PlayerSlot<Patch>> {
    let Some(entity) = host.block_entity(level, pos) else {
        return Vec::new();
    };
    let Some(data) = entity.data(host) else {
        return Vec::new();
    };
    match data.get(&PLAYER_TAG.into()) {
        Some(tag) => player_from_tag(tag),
        None => Vec::new(),
    }
}

/// Save a network's item store, fluid channel, energy channel and simulated
/// player's inventory on its root cable, as `/data merge block` does: it loads
/// the merged data and tells clients, and it is part of the caller's transaction.
fn set_stores(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &ItemStore,
    fluids: &Fluids,
    energy: u32,
    player: &[PlayerSlot<Patch>],
) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Compound::new();
    data.insert(STORE_TAG.into(), store_tag(items));
    data.insert(FLUIDS_TAG.into(), fluids_tag(fluids));
    data.insert(
        NETWORK_ENERGY_TAG.into(),
        Tag::Int(i32::try_from(energy).unwrap_or(i32::MAX)),
    );
    data.insert(PLAYER_TAG.into(), player_tag(player));
    // A refused merge aborts the pass's transaction, so nothing leaves or enters a
    // container without the network recording it. `Ok(false)` is "no change" here:
    // both compounds are depth 3 and every entry is a string and an int, so the
    // other two causes it names (too deep, cannot load) cannot apply to them.
    entity.merge_data(host, data).is_ok()
}

/// Gives up a cable's own copies of the network's channels: the pass keeps the
/// one channel set on the network's root, so a copy that was merged into it must
/// not be read twice (an item store read twice doubles its items, a fluid
/// channel its millibuckets, an energy channel its FE, and a player record that
/// mirrors the same fake player would be restored twice). Runs in the caller's
/// transaction; answers whether the write joined it (a cable whose block entity
/// is gone has no copy left).
fn clear_channels(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return true;
    };
    let mut data = Compound::new();
    data.insert(STORE_TAG.into(), Tag::List(Vec::new()));
    data.insert(FLUIDS_TAG.into(), Tag::List(Vec::new()));
    data.insert(NETWORK_ENERGY_TAG.into(), Tag::Int(0));
    data.insert(PLAYER_TAG.into(), Tag::List(Vec::new()));
    entity.merge_data(host, data).is_ok()
}

/// The side of the neighbouring block that touches the part on `face`.
fn touching_side(face: usize) -> Direction {
    Direction::ALL[opposite(face)]
}

/// The container behind `face`, as the engine's side-filtered item handler.
fn container(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
) -> Option<Capability<dyn ResourceHandler<ItemResource>>> {
    level.capability(
        host,
        &ITEMS,
        crate::runtime::neighbours(cable)[face],
        Some(touching_side(face)),
    )
}

/// The face index of a direction, in [`FACE_NAMES`] order.
fn face_of_direction(direction: Direction) -> Option<usize> {
    Direction::ALL.iter().position(|known| *known == direction)
}

/// The root cable of the network `cable` belongs to: the home of its stores.
fn network_root(host: &mut dyn ServerHost, level: LevelRef, cable: [i32; 3]) -> Option<[i32; 3]> {
    let key = cable_key(host)?;
    let network = collect_network(cable, |pos| is_cable(host, key, level, pos), MAX_NETWORK);
    root(&network)
}

/// The item handler an interface exposes to the inventory on its face: the
/// network's store as slots (upstream's `PartTypeInterfaceItem.ItemHandler`
/// forwards to the channel's external handler). The game, a hopper or another
/// mod's machine inserts into and extracts from the store through it, in the
/// caller's transaction. A filtering interface's handler carries its filter:
/// only matching stacks are listed, inserted or extracted.
struct InterfaceHandler {
    level: LevelRef,
    cable: [i32; 3],
    filter: Option<String>,
}

impl InterfaceHandler {
    /// The network's root cable: the store's home.
    fn root(&self, host: &mut dyn ServerHost) -> Option<[i32; 3]> {
        network_root(host, self.level, self.cable)
    }

    /// Saves the store on the root cable in the caller's transaction; answers
    /// whether the write joined it. The fluid channel beside it is untouched
    /// (`merge_data` merges the keys it is given).
    fn save(&self, host: &mut dyn ServerHost, pos: [i32; 3], store: &ItemStore) -> bool {
        let Some(entity) = host.block_entity(self.level, pos) else {
            return false;
        };
        let mut data = Compound::new();
        data.insert(STORE_TAG.into(), store_tag(store));
        entity.merge_data(host, data).is_ok()
    }
}

impl ResourceHandler<ItemResource> for InterfaceHandler {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        let Some(pos) = self.root(host) else {
            return 1;
        };
        filtered_slots(&store_at(host, self.level, pos), self.filter.as_deref())
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let pos = self.root(host)?;
        let store = store_at(host, self.level, pos);
        let stack = filtered_stack(&store, index, self.filter.as_deref())?;
        let stack = stack_with_patch(host, &stack.item, &stack.state)?;
        Some(ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let Some(pos) = self.root(host) else {
            return 0;
        };
        filtered_stack(
            &store_at(host, self.level, pos),
            index,
            self.filter.as_deref(),
        )
        .map(|stack| stack.count)
        .unwrap_or(0)
    }

    fn capacity(&self, _host: &mut dyn ServerHost, _index: usize, _resource: &ItemResource) -> u32 {
        STORE_COUNT_LIMIT
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 {
            return 0;
        }
        // A filtering interface takes only what its filter passes (upstream's
        // filter applies to the position's insertions too).
        let item = resource.item().id(host);
        if !filter_matches(self.filter.as_deref(), &item) {
            return 0;
        }
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let mut store = store_at(host, self.level, pos);
        let patch = patch_of(host, resource.as_stack());
        store.add(&item, patch, amount);
        if self.save(host, pos, &store) {
            amount
        } else {
            0
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 {
            return 0;
        }
        let item = resource.item().id(host);
        if !filter_matches(self.filter.as_deref(), &item) {
            return 0;
        }
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let mut store = store_at(host, self.level, pos);
        let patch = patch_of(host, resource.as_stack());
        // The game names the slot it read: it must still hold that resource.
        match filtered_stack(&store, index, self.filter.as_deref()) {
            Some(stack) if stack.item == item && stack.state == patch => {}
            _ => return 0,
        }
        let taken = store.remove(&item, &patch, amount);
        if taken == 0 || !self.save(host, pos, &store) {
            return 0;
        }
        taken
    }
}

/// The effective parts and the saved compound on a cable face, read through the
/// read-only level view a capability discovery query gets (there is no
/// `ServerHost` there): the block state's parts with the block entity's saved
/// ones filling a `none`, and the compound itself. It reads the same keys the
/// pass reads through `Host`, so a provider's presence answer and the handler
/// it offers agree.
fn readonly_interface(
    level: &dyn LevelHost,
    side: Option<Direction>,
    state: BlockState,
    entity: Option<BlockEntityRef>,
) -> Option<(usize, PartSet, Compound)> {
    let face = face_of_direction(side?)?;
    let mut parts = PartSet::new();
    for f in 0..FACE_COUNT {
        let value = level.state_property(state, &face_property(f))?;
        parts = parts.with(f, Part::from_name(value)?);
    }
    let data = entity
        .and_then(|entity| level.block_entity_data(entity))
        .unwrap_or_default();
    Some((face, with_saved_parts(parts, saved_parts_of(&data)), data))
}

/// The item interface on `side`'s face and the filter it carries, decided from
/// the read-only view: `Some(None)` for a plain interface or a cleared filter,
/// `Some(Some(id))` for a filtering one with a filter set, and `None` when no
/// item interface sits there. The one rule behind the `ITEMS` provider's
/// presence answer and its handler.
pub(crate) fn item_interface_at(
    level: &dyn LevelHost,
    side: Option<Direction>,
    state: BlockState,
    entity: Option<BlockEntityRef>,
) -> Option<Option<String>> {
    let (face, parts, data) = readonly_interface(level, side, state, entity)?;
    match parts.get(face)? {
        Part::InterfaceItem => Some(None),
        Part::InterfaceFilterItem => Some(filter_of(&data, face)),
        _ => None,
    }
}

/// The item handler an item interface exposes on its face: the network's store
/// as slots (upstream's `PartTypeInterfaceItem.ItemHandler` forwards to the
/// channel's external handler). The game, a hopper or another mod's machine
/// inserts into and extracts from the store through it, in the caller's
/// transaction. A filtering interface's handler carries its filter: only
/// matching stacks are listed, inserted or extracted.
pub(crate) fn interface_handler(
    level: LevelRef,
    cable: [i32; 3],
    filter: Option<String>,
) -> Box<dyn ResourceHandler<ItemResource>> {
    Box::new(InterfaceHandler {
        level,
        cable,
        filter,
    })
}

/// The fluid handler a fluid interface exposes to the tank on its face: the
/// network's fluid channel as tanks (upstream's `PartTypeInterfaceFluid.
/// FluidHandler` forwards to the channel's external handler with its own
/// position disabled). The game, a bucket or another mod's tank inserts into
/// and extracts from the channel through it, in the caller's transaction. A
/// filtering interface's handler carries its filter: only matching fluids are
/// listed, inserted or extracted.
struct InterfaceFluidHandler {
    level: LevelRef,
    cable: [i32; 3],
    filter: Option<String>,
}

impl InterfaceFluidHandler {
    /// The network's root cable: the channel's home.
    fn root(&self, host: &mut dyn ServerHost) -> Option<[i32; 3]> {
        network_root(host, self.level, self.cable)
    }

    /// Saves the channel on the root cable in the caller's transaction; answers
    /// whether the write joined it (the item store beside it is untouched:
    /// `merge_data` merges the keys it is given).
    fn save(&self, host: &mut dyn ServerHost, pos: [i32; 3], fluids: &Fluids) -> bool {
        let Some(entity) = host.block_entity(self.level, pos) else {
            return false;
        };
        let mut data = Compound::new();
        data.insert(FLUIDS_TAG.into(), fluids_tag(fluids));
        entity.merge_data(host, data).is_ok()
    }
}

impl ResourceHandler<FluidResource> for InterfaceFluidHandler {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        let Some(pos) = self.root(host) else {
            return 1;
        };
        filtered_fluid_tanks(
            &fluid_store_at(host, self.level, pos),
            self.filter.as_deref(),
        )
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        let pos = self.root(host)?;
        let fluids = fluid_store_at(host, self.level, pos);
        let entry = filtered_fluid(&fluids, index, self.filter.as_deref())?;
        let key = host.fluid_key(&entry.fluid)?;
        Some(FluidResource::of(&FluidStack::new(key, 1)))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let Some(pos) = self.root(host) else {
            return 0;
        };
        filtered_fluid(
            &fluid_store_at(host, self.level, pos),
            index,
            self.filter.as_deref(),
        )
        .map(|entry| entry.amount)
        .unwrap_or(0)
    }

    fn capacity(
        &self,
        _host: &mut dyn ServerHost,
        _index: usize,
        _resource: &FluidResource,
    ) -> u32 {
        STORE_COUNT_LIMIT
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 {
            return 0;
        }
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let Some(fluid) = fluid_name(host, resource) else {
            return 0;
        };
        // A filtering interface takes only what its filter passes (upstream's
        // filter applies to the position's insertions too).
        if !fluid_filter_matches(self.filter.as_deref(), &fluid) {
            return 0;
        }
        let mut fluids = fluid_store_at(host, self.level, pos);
        fluids.add(&fluid, amount);
        if self.save(host, pos, &fluids) {
            amount
        } else {
            0
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if amount == 0 {
            return 0;
        }
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let Some(fluid) = fluid_name(host, resource) else {
            return 0;
        };
        if !fluid_filter_matches(self.filter.as_deref(), &fluid) {
            return 0;
        }
        let mut fluids = fluid_store_at(host, self.level, pos);
        // The game names the tank it read: it must still hold that fluid.
        match filtered_fluid(&fluids, index, self.filter.as_deref()) {
            Some(entry) if entry.fluid == fluid => {}
            _ => return 0,
        }
        let taken = fluids.remove(&fluid, amount);
        if taken == 0 || !self.save(host, pos, &fluids) {
            return 0;
        }
        taken
    }
}

/// The fluid interface on `side`'s face and the filter it carries, decided
/// from the read-only view (the item rule on the fluid channel): `None` when
/// no fluid interface sits there.
pub(crate) fn fluid_interface_at(
    level: &dyn LevelHost,
    side: Option<Direction>,
    state: BlockState,
    entity: Option<BlockEntityRef>,
) -> Option<Option<String>> {
    let (face, parts, data) = readonly_interface(level, side, state, entity)?;
    match parts.get(face)? {
        Part::InterfaceFluid => Some(None),
        Part::InterfaceFilterFluid => Some(filter_of(&data, face)),
        _ => None,
    }
}

/// The fluid handler a fluid interface exposes to the tank on its face: the
/// network's fluid channel as tanks (upstream's `PartTypeInterfaceFluid.
/// FluidHandler` forwards to the channel's external handler with its own
/// position disabled). The game, a bucket or another mod's tank inserts into
/// and extracts from the channel through it, in the caller's transaction. A
/// filtering interface's handler carries its filter: only matching fluids are
/// listed, inserted or extracted.
pub(crate) fn interface_fluid_handler(
    level: LevelRef,
    cable: [i32; 3],
    filter: Option<String>,
) -> Box<dyn ResourceHandler<FluidResource>> {
    Box::new(InterfaceFluidHandler {
        level,
        cable,
        filter,
    })
}

/// The energy handler an energy interface exposes to the buffer on its face:
/// the network's energy channel (upstream's `PartTypeInterfaceEnergy.
/// EnergyStorage` forwards to the channel's external handler). The buffer, a
/// machine or another mod's cable inserts into and extracts from the channel
/// through it, in the caller's transaction. A filtering interface carries its
/// min/max range: only amounts it passes are reported, inserted or extracted.
struct InterfaceEnergyHandler {
    level: LevelRef,
    cable: [i32; 3],
    filter: EnergyFilter,
}

impl InterfaceEnergyHandler {
    /// The network's root cable: the channel's home.
    fn root(&self, host: &mut dyn ServerHost) -> Option<[i32; 3]> {
        network_root(host, self.level, self.cable)
    }

    /// Saves the channel on the root cable in the caller's transaction; answers
    /// whether the write joined it (the stores beside it are untouched:
    /// `merge_data` merges the keys it is given).
    fn save(&self, host: &mut dyn ServerHost, pos: [i32; 3], energy: u32) -> bool {
        let Some(entity) = host.block_entity(self.level, pos) else {
            return false;
        };
        let mut data = Compound::new();
        data.insert(
            NETWORK_ENERGY_TAG.into(),
            Tag::Int(i32::try_from(energy).unwrap_or(i32::MAX)),
        );
        entity.merge_data(host, data).is_ok()
    }
}

impl EnergyHandler for InterfaceEnergyHandler {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let energy = network_energy_at(host, self.level, pos);
        if self.filter.passes(energy) {
            energy
        } else {
            0
        }
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        NETWORK_ENERGY_CAPACITY
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let energy = network_energy_at(host, self.level, pos);
        let accepted =
            plan_filtered_energy_insert(energy, NETWORK_ENERGY_CAPACITY, amount, self.filter);
        if accepted == 0 {
            return 0;
        }
        if self.save(host, pos, energy.saturating_add(accepted)) {
            accepted
        } else {
            0
        }
    }

    fn extract(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        let Some(pos) = self.root(host) else {
            return 0;
        };
        let energy = network_energy_at(host, self.level, pos);
        let taken = plan_filtered_energy_extract(energy, amount, self.filter);
        if taken == 0 {
            return 0;
        }
        if self.save(host, pos, energy.saturating_sub(taken)) {
            taken
        } else {
            0
        }
    }
}

/// The energy interface on `side`'s face and the range it carries, decided
/// from the read-only view: `None` when no energy interface sits there.
pub(crate) fn energy_interface_at(
    level: &dyn LevelHost,
    side: Option<Direction>,
    state: BlockState,
    entity: Option<BlockEntityRef>,
) -> Option<EnergyFilter> {
    let (face, parts, data) = readonly_interface(level, side, state, entity)?;
    match parts.get(face)? {
        Part::InterfaceEnergy => Some(EnergyFilter::ANY),
        Part::InterfaceFilterEnergy => Some(energy_filter_of(&data, face).unwrap_or_default()),
        _ => None,
    }
}

/// The energy handler an energy interface exposes to the buffer on its face:
/// the network's energy channel (upstream's `PartTypeInterfaceEnergy.
/// EnergyStorage` forwards to the channel's external handler). The buffer, a
/// machine or another mod's cable inserts into and extracts from the channel
/// through it, in the caller's transaction. A filtering interface carries its
/// min/max range: only amounts it passes are reported, inserted or extracted.
pub(crate) fn interface_energy_handler(
    level: LevelRef,
    cable: [i32; 3],
    filter: EnergyFilter,
) -> Box<dyn EnergyHandler> {
    Box::new(InterfaceEnergyHandler {
        level,
        cable,
        filter,
    })
}

/// A fluid container (bucket) clicked on a fluid interface face moves fluid
/// through the handler the cable exposes there, as a tank block's use path does
/// (`fluid_util::interact_with_fluid_handler`). Answers whether something
/// moved (the click is then the port's). A click the game delivers twice is
/// acted on once ([`ClickGuard`]).
pub(crate) fn interface_fluid_interact(
    host: &mut dyn ServerHost,
    guard: &Arc<Mutex<ClickGuard>>,
    pos: [i32; 3],
    normal: [i32; 3],
    hand: Hand,
    player: u128,
) -> bool {
    let Some(face) = face_of_normal(normal) else {
        return false;
    };
    let Some(level) = acting_level(host) else {
        return false;
    };
    let Some(now) = level.game_time(host) else {
        return false;
    };
    let allowed = {
        // Only this expression runs under the lock: one check on the port's
        // own state, which cannot panic and so cannot poison it.
        guard
            .lock()
            .expect("the click guard lock is held for one check")
            .allow(now, player, pos, face)
    };
    if !allowed {
        return false;
    }
    let Some(cable) = cable_key(host) else {
        return false;
    };
    if !is_cable(host, cable, level, pos) {
        return false;
    }
    if !matches!(
        effective_parts_at(host, cable, level, pos).and_then(|parts| parts.get(face)),
        Some(Part::InterfaceFluid | Part::InterfaceFilterFluid)
    ) {
        return false;
    }
    let Some(player) = host.player(player) else {
        return false;
    };
    // The pin does not keep a held-stack write that ADDS an item: a drain
    // would empty the channel into a bucket that comes back empty (measured,
    // quoted in notes.md). Only a container that already holds fluid is
    // emptied into the handler; the drain direction is a recorded gap.
    let place = ItemPlace::PlayerHand {
        player: player.uuid(),
        hand,
    };
    if fluid_util::first_stack_contained(host, &place).is_none() {
        return false;
    }
    fluid_util::interact_with_fluid_handler(
        host,
        player,
        hand,
        level,
        pos,
        Some(Direction::ALL[face]),
    )
}

/// The tank behind `face`, as the engine's side-filtered fluid handler (a
/// cauldron answers as one tank).
fn fluid_container(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
) -> Option<Capability<dyn ResourceHandler<FluidResource>>> {
    level.capability(
        host,
        &FLUIDS,
        crate::runtime::neighbours(cable)[face],
        Some(touching_side(face)),
    )
}

/// The energy buffer behind `face`, as the engine's side-filtered energy handler.
fn energy_container(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
) -> Option<Capability<dyn EnergyHandler>> {
    level.capability(
        host,
        &ENERGY,
        crate::runtime::neighbours(cable)[face],
        Some(touching_side(face)),
    )
}

/// Whether the cable on `face` belongs to this network and carries a part on
/// the face that touches this one for which `accepts` answers true: the
/// network's own interface handler for that part family. A move through it
/// debits and credits one channel, so the pass's copy of that channel must not
/// change again.
fn own_interface_channel(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    accepts: impl Fn(Part) -> bool,
) -> bool {
    let Some(key) = cable_key(host) else {
        return false;
    };
    let at = crate::runtime::neighbours(cable)[face];
    if !is_cable(host, key, level, at) {
        return false;
    }
    effective_parts_at(host, key, level, at)
        .and_then(|parts| parts.get(opposite(face)))
        .is_some_and(accepts)
}

/// Whether the energy handler on `face` is this network's own energy interface
/// handler (see [`own_interface_channel`]).
fn own_energy_channel(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
) -> bool {
    own_interface_channel(host, level, cable, face, |part| {
        matches!(part, Part::InterfaceEnergy | Part::InterfaceFilterEnergy)
    })
}

/// Whether the item handler on `face` is this network's own item interface
/// handler (see [`own_interface_channel`]).
fn own_item_channel(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
) -> bool {
    own_interface_channel(host, level, cable, face, |part| {
        matches!(part, Part::InterfaceItem | Part::InterfaceFilterItem)
    })
}

/// Whether the fluid handler on `face` is this network's own fluid interface
/// handler (see [`own_interface_channel`]).
fn own_fluid_channel(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
) -> bool {
    own_interface_channel(host, level, cable, face, |part| {
        matches!(part, Part::InterfaceFluid | Part::InterfaceFilterFluid)
    })
}

/// The FE the cable's own energy terminal holds (the pin's `ENERGY` capability
/// on the block), 0 where the block declares none.
fn terminal_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> u32 {
    match level.capability(host, &ENERGY, pos, None) {
        Some(terminal) => terminal.amount(host),
        None => 0,
    }
}

/// One importer's move this tick: up to [`ITEM_RATE`] items from the first slot
/// the face may take from, into the network's store.
fn import_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    store: &mut ItemStore,
) {
    let Some(container) = container(host, level, cable, face) else {
        return;
    };
    // Every slot this handler lists is one the side reaches, so it is takeable
    // through that side; the extract is what the engine has the last word on.
    // The stack's component patch travels with it: the store keeps the game's
    // own item NBT, so a shulker's contents or a tool's wear survive the trip.
    let views: Vec<SlotView<Patch>> = (0..container.size(host))
        .filter_map(|slot| {
            let resource = container.resource(host, slot)?;
            let stack = resource.as_stack();
            let count = container.amount(host, slot);
            Some(SlotView {
                slot,
                item: resource.item().id(host),
                state: patch_of(host, stack),
                count,
                can_take: true,
            })
        })
        .collect();
    let Some(plan) = plan_import(&views, ITEM_RATE) else {
        return;
    };
    let Some(resource) = container.resource(host, plan.slot) else {
        return;
    };
    // The far end: the network's own interface handler (the item store exposed
    // on a cable face) or an outside container. A pull from the network's own
    // handler is a round trip, because that handler already saved the store's
    // debit this pass would otherwise overwrite with its local copy.
    let end = if own_item_channel(host, level, cable, face) {
        ItemEnd::OwnChannel
    } else {
        ItemEnd::External
    };
    let taken = host
        .transaction(|host, tx| {
            Ok::<_, ()>(container.extract(host, tx, plan.slot, &resource, plan.count))
        })
        .ok()
        .unwrap_or(0);
    if taken == 0 {
        return;
    }
    // The engine is the truth about what actually left the container, and the
    // resource it named is the truth about which item (and patch) did.
    credit_item_import(
        store,
        &ImportMove {
            slot: plan.slot,
            item: resource.item().id(host),
            state: patch_of(host, resource.as_stack()),
            count: taken,
        },
        end,
    );
}

/// One exporter's move this tick: up to [`ITEM_RATE`] items from the store into
/// the inventory on its face. What the destination refuses stays in the store.
fn export_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    store: &mut ItemStore,
) {
    let Some(plan) = plan_export(store, ITEM_RATE) else {
        return;
    };
    let Some(stack) = stack_with_patch(host, &plan.item, &plan.state) else {
        return;
    };
    let resource = ItemResource::of(&stack);
    let Some(container) = container(host, level, cable, face) else {
        return;
    };
    let inserted = host
        .transaction(|host, tx| Ok::<_, ()>(container.insert_any(host, tx, &resource, plan.count)))
        .ok()
        .unwrap_or(0);
    commit_export(store, &plan, inserted);
}

/// The id of a tank's fluid, or `None` for one this build cannot name.
fn fluid_name(host: &dyn Host, resource: &FluidResource) -> Option<String> {
    match resource.fluid() {
        FluidIdentity::Resolved(key) => Some(key.id(host)),
        FluidIdentity::Unresolved(fluid) => Some(fluid.id(host)),
        // `FluidIdentity` is non-exhaustive: a future identity is not one we can store.
        _ => None,
    }
}

/// One fluid importer's move this tick: up to [`FLUID_RATE`] millibuckets from
/// the first tank holding fluid on its face into the network's fluid channel.
fn import_fluid_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    fluids: &mut Fluids,
) {
    let Some(container) = fluid_container(host, level, cable, face) else {
        return;
    };
    let tanks: Vec<TankView> = (0..container.size(host))
        .filter_map(|tank| {
            let resource = container.resource(host, tank)?;
            let fluid = fluid_name(host, &resource)?;
            Some(TankView {
                tank,
                fluid,
                amount: container.amount(host, tank),
            })
        })
        .collect();
    let Some(plan) = plan_fluid_import(&tanks, FLUID_RATE) else {
        return;
    };
    let Some(resource) = container.resource(host, plan.tank) else {
        return;
    };
    let id = fluid_name(host, &resource).unwrap_or_else(|| plan.fluid.clone());
    // The far end: the network's own interface handler (the fluid channel
    // exposed on a cable face) or an outside tank. A pull from the network's
    // own handler is a round trip, because that handler already saved the
    // channel's debit this pass would otherwise overwrite with its local copy.
    let end = if own_fluid_channel(host, level, cable, face) {
        FluidEnd::OwnChannel
    } else {
        FluidEnd::External
    };
    let taken = host
        .transaction(|host, tx| {
            Ok::<_, ()>(container.extract(host, tx, plan.tank, &resource, plan.amount))
        })
        .ok()
        .unwrap_or(0);
    if taken == 0 {
        return;
    }
    // The engine is the truth about what actually left the tank, and the fluid it
    // named is the truth about which fluid did. A pull through the network's own
    // handler leaves the channel unchanged: upstream's network fluid channel is
    // one object, so the round trip nets zero.
    credit_fluid_import(
        fluids,
        &FluidImport {
            tank: plan.tank,
            fluid: id,
            amount: taken,
        },
        end,
    );
}

/// One fluid exporter's move this tick: up to [`FLUID_RATE`] millibuckets from
/// the fluid channel into the tank on its face. What the destination refuses
/// stays in the channel (a cauldron takes whole levels).
fn export_fluid_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    fluids: &mut Fluids,
) {
    let Some(plan) = plan_fluid_export(fluids, FLUID_RATE) else {
        return;
    };
    let Some(key) = host.fluid_key(&plan.fluid) else {
        return;
    };
    let stack = FluidStack::new(key, 1);
    let resource = FluidResource::of(&stack);
    let Some(container) = fluid_container(host, level, cable, face) else {
        return;
    };
    let inserted = host
        .transaction(|host, tx| Ok::<_, ()>(container.insert_any(host, tx, &resource, plan.amount)))
        .ok()
        .unwrap_or(0);
    commit_fluid_export(fluids, &plan, inserted);
}

/// One energy importer's (or energy interface's) move this tick: up to
/// [`ENERGY_RATE`] FE from the buffer on its face into the network's energy
/// channel, when the buffer's amount passes `filter`. The move is bounded by
/// what the source holds, the channel's room and the rate; the engine has the
/// last word on what actually left the source.
fn import_energy_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    energy: &mut u32,
    filter: EnergyFilter,
) {
    let Some(source) = energy_container(host, level, cable, face) else {
        return;
    };
    // The far end: the network's own interface handler (the channel exposed on
    // a cable face) or an outside buffer. A pull from the network's own
    // handler is a round trip, because that handler already debits the channel
    // this pass holds.
    let end = if own_energy_channel(host, level, cable, face) {
        EnergyEnd::OwnChannel
    } else {
        EnergyEnd::External
    };
    let stored = source.amount(host);
    let want = plan_filtered_energy_move(
        stored,
        *energy,
        NETWORK_ENERGY_CAPACITY,
        ENERGY_RATE,
        filter,
    );
    if want == 0 {
        return;
    }
    let taken = host
        .transaction(|host, tx| Ok::<_, ()>(source.extract(host, tx, want)))
        .ok()
        .unwrap_or(0);
    // The engine is the truth about what left the buffer; the channel keeps it
    // - unless the buffer was the network's own handler, whose debit is
    // already on this channel (upstream's network energy storage is one
    // object: one pull nets zero).
    *energy = credit_energy_import(*energy, taken, end);
}

/// One energy exporter's move this tick: up to [`ENERGY_RATE`] FE from the
/// network's energy channel into the buffer on its face. What the destination
/// refuses stays in the channel.
fn export_energy_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    energy: &mut u32,
) {
    let Some(sink) = energy_container(host, level, cable, face) else {
        return;
    };
    let stored = sink.amount(host);
    let room = sink.capacity(host);
    let want = plan_energy_move(*energy, stored, room, ENERGY_RATE);
    if want == 0 {
        return;
    }
    let given = host
        .transaction(|host, tx| Ok::<_, ()>(sink.insert(host, tx, want)))
        .ok()
        .unwrap_or(0);
    *energy = energy.saturating_sub(given);
}

/// The block on a cable's `face`, as the box an entity query uses.
fn face_box(cable: [i32; 3], face: usize) -> ([f64; 3], [f64; 3]) {
    let at = crate::runtime::neighbours(cable)[face];
    (
        [f64::from(at[0]), f64::from(at[1]), f64::from(at[2])],
        [
            f64::from(at[0]) + 1.0,
            f64::from(at[1]) + 1.0,
            f64::from(at[2]) + 1.0,
        ],
    )
}

/// One world item importer's move this tick: the first dropped item entity in
/// the block on its face loses up to [`ITEM_RATE`] items to the store
/// (upstream's `ItemHandlerWorldEntityImportWrapper` splits the first
/// `ItemEntity` and removes it when emptied). A partial take is recorded in
/// `undo`, because only a removal is covered by the pass's transaction.
fn import_world_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    store: &mut ItemStore,
    undo: &mut Vec<(ItemEntityRef, ItemStack)>,
) {
    let (min, max) = face_box(cable, face);
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    // The entity handles and the stacks they showed, in the order the level
    // listed them; a view's index points into this list.
    let mut handles: Vec<(EntityRef, ItemEntityRef, ItemStack)> = Vec::new();
    let mut views = Vec::new();
    for entity in entities {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(host) else {
            continue;
        };
        if stack.count() == 0 {
            continue;
        }
        views.push(crate::runtime::EntityItemView {
            entity: handles.len(),
            item: stack.item().id(host),
            state: patch_of(host, &stack),
            count: stack.count(),
        });
        handles.push((entity, item, stack));
    }
    let Some(plan) = plan_world_import(&views, ITEM_RATE) else {
        return;
    };
    let (entity, item, stack) = &handles[plan.entity];
    if plan.count >= stack.count() {
        // A full take removes the entity: the pass's transaction puts it back
        // if the network's store cannot be written.
        if entity.remove(host, RemovalReason::Discarded) {
            commit_world_import(store, &plan);
        }
        return;
    }
    let Some(rest) = stack.clone().shrink(plan.count) else {
        return;
    };
    undo.push((*item, stack.clone()));
    if item.set_stack(host, rest).unwrap_or(false) {
        commit_world_import(store, &plan);
    } else {
        undo.pop();
    }
}

/// One world item exporter's move this tick: up to [`ITEM_RATE`] items from the
/// store become a dropped item entity at the centre of the block on its face,
/// thrown 0.1 blocks a tick along the face with a 10-tick pickup delay (the
/// jar's defaults). The store gives them up only when the entity exists.
fn export_world_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    store: &mut ItemStore,
) {
    let Some(plan) = plan_export(store, ITEM_RATE) else {
        return;
    };
    let Some(mut stack) = stack_with_patch(host, &plan.item, &plan.state) else {
        return;
    };
    if stack.set_count(plan.count).is_err() {
        return;
    }
    let at = crate::runtime::neighbours(cable)[face];
    let normal = face_normal(face);
    let motion = [
        f64::from(normal[0]) * WORLD_EXPORT_VELOCITY,
        f64::from(normal[1]) * WORLD_EXPORT_VELOCITY,
        f64::from(normal[2]) * WORLD_EXPORT_VELOCITY,
    ];
    let spawned = level
        .spawn_item_with_motion(
            host,
            f64::from(at[0]) + 0.5,
            f64::from(at[1]) + 0.5,
            f64::from(at[2]) + 0.5,
            stack,
            motion,
            WORLD_EXPORT_PICKUP_DELAY,
        )
        .ok()
        .flatten()
        .is_some();
    commit_world_export(store, &plan, spawned);
}

/// The dummy pickaxe stack a world block importer breaks with, if the package
/// carries the item.
fn dummy_pickaxe(host: &dyn Host) -> Option<ItemStack> {
    let id = Identifier::parse(DUMMY_PICKAXE).ok()?;
    let key = host.item_key(&id)?;
    ItemStack::new(key, 1)
}

/// One world block importer's move this tick: the block on its face is broken
/// through the level's own drop path, with the dummy pickaxe as the tool, and
/// its drops enter the store. Upstream's `ItemStorageBlockWrapper` computes a
/// block's drops with `ItemDummyPickAxe` and removes the block once the drops
/// are extracted; the pin's destroy path does both in one call and hands the
/// rolled drops back (`collect`).
fn import_world_block_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    store: &mut ItemStore,
) {
    let pos = crate::runtime::neighbours(cable)[face];
    let pickaxe = dummy_pickaxe(host);
    let Ok(drops) = level.destroy_block(host, pos, true, pickaxe.as_ref(), true) else {
        return;
    };
    let Some(drops) = drops else {
        return;
    };
    let views: Vec<BlockDrop<Patch>> = drops
        .iter()
        .map(|stack| BlockDrop {
            item: stack.item().id(host),
            state: patch_of(host, stack),
            count: stack.count(),
        })
        .collect();
    let Some(plan) = plan_world_block_import(&views, ITEM_RATE) else {
        return;
    };
    commit_world_block_import(store, &plan);
}

/// One world block exporter's move this tick: the store's first stack, when it
/// is a block item, is placed on the block on its face as the fake player
/// places it (upstream's `ItemStorageBlockWrapper` places one block through
/// `ExtendedFakePlayer`). One block per tick, and the store gives it up only
/// when the engine placed it.
fn export_world_block_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    store: &mut ItemStore,
) {
    let Some(first) = store.entries().first() else {
        return;
    };
    let item = first.item.clone();
    let state = first.state.clone();
    // The block a stored item places: the pin maps block items to blocks, and a
    // block's default state is what the placement writes (the use context is
    // not modelled, a recorded deviation).
    let block = Identifier::parse(&item)
        .ok()
        .and_then(|id| host.item_key(&id))
        .and_then(|key| host.item_block(key))
        .and_then(|block| host.block_state_default(block));
    let target = BlockTarget {
        item,
        // A stack whose components the port cannot carry over is not placed:
        // it would silently lose them (a shulker's contents, a pot's sherds).
        placeable: state.0.is_none() && block.is_some(),
        state,
    };
    let Some(plan) = plan_world_block_export(std::slice::from_ref(&target)) else {
        return;
    };
    let Some(state) = block else {
        return;
    };
    let pos = crate::runtime::neighbours(cable)[face];
    // Upstream refuses to place into a block that is not replaceable; the
    // pin's place runs no such check (it writes the state as given), so the
    // check is made here.
    if let Some(current) = level.block_state(host, pos)
        && host.block_states().replaceable(current) == Some(false)
    {
        return;
    }
    let Some(player) = host.fake_player(level, FAKE_PLAYER_UUID, FAKE_PLAYER_NAME) else {
        return;
    };
    let placed = player.place_block(host, level, pos, state, false).is_ok();
    commit_world_block_export(store, &plan, placed);
}

/// One interface position offered to exporters: the container on the
/// interface's face and the filter of a filtering interface (`None` for the
/// plain one), resolved to the engine's item identity.
type InterfaceSource = (
    Capability<dyn ResourceHandler<ItemResource>>,
    Option<ItemKey>,
);

/// Hand an exporter its share of the channel from the positions an interface
/// attached: upstream's channel is the union of positions, so an exporter takes
/// from an interface's inventory as well as from the store. `move_resources` is
/// all-or-nothing per move and puts back what the destination refuses; a
/// filtering interface's position passes only the item its filter names.
fn export_from_interfaces(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    interfaces: &[InterfaceSource],
    tx: &Transaction,
) {
    let Some(destination) = container(host, level, cable, face) else {
        return;
    };
    for (source, filter) in interfaces {
        let allowed = |resource: &ItemResource| match filter {
            Some(key) => resource.item() == *key,
            None => true,
        };
        let _ = move_resources(host, source, &destination, allowed, ITEM_RATE, tx);
    }
}

/// One fluid interface position offered to exporters: the tank on the
/// interface's face and the filter of a filtering fluid interface (`None` for
/// the plain one), resolved to the engine's fluid identity.
type FluidInterfaceSource = (
    Capability<dyn ResourceHandler<FluidResource>>,
    Option<FluidIdentity>,
);

/// Hand a fluid exporter its share of the channel from the tanks the fluid
/// interfaces attached: the fluid mirror of [`export_from_interfaces`].
/// `move_resources` is all-or-nothing per move and puts back what the
/// destination refuses; a filtering fluid interface's position passes only the
/// fluid its filter names.
fn export_fluid_from_interfaces(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    interfaces: &[FluidInterfaceSource],
    tx: &Transaction,
) {
    let Some(destination) = fluid_container(host, level, cable, face) else {
        return;
    };
    for (source, filter) in interfaces {
        let allowed = |resource: &FluidResource| match filter {
            Some(wanted) => *resource.fluid() == *wanted,
            None => true,
        };
        let _ = move_resources(host, source, &destination, allowed, FLUID_RATE, tx);
    }
}

/// One simulated player's main-inventory slots as the port reads them: the
/// non-empty slots below [`PLAYER_SLOTS`] (`player_inventory_slots`' numbers;
/// the equipment slots 36 to 42 are not the network's).
fn slot_views(host: &dyn Host, raw: &[(u32, ItemStack)]) -> Vec<PlayerSlot<Patch>> {
    raw.iter()
        .filter(|(slot, _)| *slot < PLAYER_SLOTS)
        .map(|(slot, stack)| PlayerSlot {
            slot: *slot,
            item: stack.item().id(host),
            state: patch_of(host, stack),
            count: stack.count(),
        })
        .filter(|slot| slot.count > 0)
        .collect()
}

/// The simulated player's main-inventory slots.
fn player_slots(host: &mut dyn ServerHost, player: PlayerRef) -> Vec<PlayerSlot<Patch>> {
    let raw = player.inventory_slots(host).unwrap_or_default();
    slot_views(host, &raw)
}

/// The fake player a Player Simulator part simulates: upstream's
/// `ExtendedFakePlayer`, the same profile and name the world block exporter
/// places as (the pin creates or retrieves one connectionless player per level
/// and UUID).
fn simulator_player(host: &mut dyn ServerHost, level: LevelRef) -> Option<PlayerRef> {
    host.fake_player(level, FAKE_PLAYER_UUID, FAKE_PLAYER_NAME)
}

/// Seed a fresh simulated player (a world reload recreates it empty) from the
/// channel's saved record, one main-inventory slot at a time. A slot this
/// build cannot rebuild or write is skipped, never guessed.
fn restore_player_slots(host: &mut dyn ServerHost, player: PlayerRef, slots: &[PlayerSlot<Patch>]) {
    for slot in slots {
        let Some(mut stack) = stack_with_patch(host, &slot.item, &slot.state) else {
            continue;
        };
        if stack.set_count(slot.count).is_err() {
            continue;
        }
        let _ = player.set_inventory_slot(host, slot.slot, Some(stack));
    }
}

/// One simulator's move this tick: the store's first stack into the simulated
/// player's first free main-inventory slot (upstream's `attachNetworkInventory`
/// puts the network's items in the player's inventory while a click runs). The
/// store gives the items up only when the slot write succeeded.
fn fill_player_once(host: &mut dyn ServerHost, player: PlayerRef, store: &mut ItemStore) {
    let slots = player_slots(host, player);
    let Some(plan) = plan_player_fill(store, &slots, ITEM_RATE) else {
        return;
    };
    let Some(mut stack) = stack_with_patch(host, &plan.item, &plan.state) else {
        return;
    };
    let limit = host.max_stack_size(stack.item()).unwrap_or(ITEM_RATE);
    if stack.set_count(plan.count.min(limit)).is_err() {
        return;
    }
    let written = player
        .set_inventory_slot(host, plan.slot, Some(stack))
        .is_ok();
    commit_player_fill(store, &plan, written);
}

/// One exporter's move from the simulated player's inventory into the
/// container on its face: the mirror of [`export_once`] (upstream's
/// `returnPlayerInventory` gives the simulated player's items back to the
/// network). What the destination refuses stays in the player's slot.
fn export_player_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cable: [i32; 3],
    face: usize,
    player: PlayerRef,
) {
    let raw = player.inventory_slots(host).unwrap_or_default();
    let slots = slot_views(host, &raw);
    let Some(plan) = plan_player_take(&slots, ITEM_RATE) else {
        return;
    };
    let Some(slot) = slots.iter().find(|slot| slot.slot == plan.slot) else {
        return;
    };
    let Some((_, original)) = raw.iter().find(|(slot, _)| *slot == plan.slot) else {
        return;
    };
    let original = original.clone();
    let Some(mut stack) = stack_with_patch(host, &plan.item, &plan.state) else {
        return;
    };
    if stack.set_count(plan.count).is_err() {
        return;
    }
    let resource = ItemResource::of(&stack);
    let Some(container) = container(host, level, cable, face) else {
        return;
    };
    let inserted = host
        .transaction(|host, tx| Ok::<_, ()>(container.insert_any(host, tx, &resource, plan.count)))
        .ok()
        .unwrap_or(0);
    if inserted == 0 {
        return;
    }
    // The slot gives up only what the destination took, written on the slot's
    // own stack (its count was legal, so a smaller one is too).
    let left = after_take(slot, inserted);
    let write = left.and_then(|left| {
        let mut rest = original;
        rest.set_count(left.count).is_ok().then_some(rest)
    });
    let _ = player.set_inventory_slot(host, plan.slot, write);
}

/// Captures a removed cable's channels for the next pass of the network that
/// touches it: `block_changed_by` runs while the removed block entity's saved
/// compound is still readable (`old_block_entity`), and the pass at the level
/// tick's end adopts it on the surviving network's root, so a root's break no
/// longer drops the store, the fluid and energy channels and the player record
/// with it. A cable replaced by another state of itself keeps its block entity
/// (the event then carries none), so only an actual removal is captured.
pub(crate) fn capture_removed_channels(
    queue: &Mutex<Queue>,
    level: &dyn LevelHost,
    event: &BlockChangedByEvent<'_>,
) {
    if level.state_block(event.old) != Some(CABLE) {
        return;
    }
    let Some(data) = &event.old_block_entity else {
        return;
    };
    let channels = channels_of(data);
    if channels.items.is_empty()
        && channels.fluids.is_empty()
        && channels.energy == 0
        && channels.player.is_empty()
    {
        return;
    }
    queue
        .lock()
        .expect("the tunnel queue lock is held for one insert")
        .push_removed(
            event.dimension.key().id(),
            [event.pos.x, event.pos.y, event.pos.z],
            channels,
        );
}

/// The state a part item carries in `minecraft:custom_data`, or `None` when
/// there is nothing to restore (a plain part item keeps stacking).
fn carried_state_tag(state: &PartState) -> Option<Tag> {
    if state.is_empty() {
        return None;
    }
    let mut data = Compound::new();
    data.insert(PART_TAG.into(), Tag::String(state.part.name().into()));
    if let Some(filter) = &state.filter {
        data.insert(FILTER_TAG.into(), Tag::String(filter.as_str().into()));
    }
    if let Some(energy) = state.energy {
        data.insert(
            FILTER_MIN_TAG.into(),
            Tag::Int(i32::try_from(energy.min).unwrap_or(i32::MAX)),
        );
        data.insert(
            FILTER_MAX_TAG.into(),
            Tag::Int(i32::try_from(energy.max).unwrap_or(i32::MAX)),
        );
    }
    Some(Tag::compound([(CARRY_TAG, Tag::Compound(data))]))
}

/// The part state a `minecraft:custom_data` tag holds: a missing, foreign or
/// malformed compound reads as no state, never guessed.
fn state_from_tag(tag: Option<&Tag>) -> PartState {
    let Some(Tag::Compound(data)) = tag else {
        return PartState::default();
    };
    let Some(Tag::Compound(state)) = data.get(&CARRY_TAG.into()) else {
        return PartState::default();
    };
    let part = match state.get(&PART_TAG.into()) {
        Some(Tag::String(name)) => Part::from_name(&name.to_string_lossy()).unwrap_or(Part::None),
        _ => Part::None,
    };
    let filter = match state.get(&FILTER_TAG.into()) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    };
    let min = match state.get(&FILTER_MIN_TAG.into()) {
        Some(Tag::Int(min)) => u32::try_from(*min).ok(),
        _ => None,
    };
    let max = match state.get(&FILTER_MAX_TAG.into()) {
        Some(Tag::Int(max)) => u32::try_from(*max).ok(),
        _ => None,
    };
    let energy = min.zip(max).map(|(min, max)| EnergyFilter::new(min, max));
    part_state(part, filter.as_deref(), energy)
}

/// The part state a stack carries in its `minecraft:custom_data` component.
fn carried_state_of(stack: &ItemStack) -> PartState {
    let Some(components) = stack.components() else {
        return PartState::default();
    };
    let tag = components.as_nbt().get(&"minecraft:custom_data".into());
    state_from_tag(tag)
}

/// The stack a part drops as: its item, carrying the part's saved state when it
/// has any (a plain stack otherwise, so ordinary parts still merge).
fn part_stack(key: ItemKey, state: &PartState) -> ItemStack {
    let mut stack = ItemStack::of(key);
    let Some(tag) = carried_state_tag(state) else {
        return stack;
    };
    let mut patch = Compound::new();
    patch.insert("minecraft:custom_data".into(), tag);
    stack
        .set_components(patch)
        .expect("a custom-data-only patch is accepted");
    stack
}

/// Add every part on a broken cable to its drop list: the block state's parts
/// and the saved ones the block entity held (its data is still readable inside
/// the event), as upstream drops each part item when the cable goes. Each item
/// carries the part's saved state (its filter), as upstream's `saveState` does.
/// The cable's own loot stays the game's.
pub(crate) fn drop_cable_parts(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) != Some(CABLE) {
        return;
    }
    let mut state_parts = PartSet::new();
    for face in 0..FACE_COUNT {
        let Some(value) = level.state_property(event.state, &face_property(face)) else {
            continue;
        };
        if let Some(part) = Part::from_name(value) {
            state_parts = state_parts.with(face, part);
        }
    }
    let saved_data = event
        .block_entity
        .and_then(|entity| level.block_entity_data(entity));
    let saved = saved_data.as_ref().map(saved_parts_of).unwrap_or_default();
    let at = [
        f64::from(event.pos.x) + 0.5,
        f64::from(event.pos.y) + 0.5,
        f64::from(event.pos.z) + 0.5,
    ];
    for (face, part) in broken_cable_parts(with_saved_parts(state_parts, saved)) {
        let Some(key) = part_item_key(part) else {
            continue;
        };
        let filter = saved_data.as_ref().and_then(|data| filter_of(data, face));
        let energy = saved_data
            .as_ref()
            .and_then(|data| energy_filter_of(data, face));
        let state = part_state(part, filter.as_deref(), energy);
        event.drops.push(ItemDrop::new(
            part_stack(key, &state),
            at,
            [0.0, 0.2, 0.0],
            10,
        ));
    }
}

/// Run every queued cable network's transfers at the end of the level's tick.
/// Every importer takes from the inventory on its face into the network's store,
/// then every exporter hands the store on, so items imported this tick can leave
/// the same tick (as upstream's parts, each written once per tick). A network
/// also adopts the channel sets of removed cables touching it (`removed`, see
/// [`capture_removed_channels`]), so a broken root's contents survive.
pub(crate) fn run_networks(
    host: &mut dyn ServerHost,
    level: LevelRef,
    queued: BTreeSet<[i32; 3]>,
    removed: &mut Vec<Removed<Patch>>,
) {
    if queued.is_empty() {
        return;
    }
    let Some(cable) = cable_key(host) else {
        return;
    };
    // The level's own name: the removal hook captured sets under the same name.
    let dimension = level.dimension().id(host);
    // One shared traversal budget for the level tick, and one `seen` set: a cable is
    // walked once even when every cable of its network queued itself, so a part
    // cannot transfer twice in a tick. A component the budget cannot hold is
    // refused whole (nothing of it moves) instead of being cut into overlapping
    // pieces; the remaining queued starts are refused too, consistently.
    let mut seen: BTreeSet<[i32; 3]> = BTreeSet::new();
    let mut budget = MAX_NETWORK;
    for start in queued {
        if seen.contains(&start) || !is_cable(host, cable, level, start) {
            continue;
        }
        let Some(network) = walk_component(
            start,
            |pos| is_cable(host, cable, level, pos),
            &mut seen,
            &mut budget,
        ) else {
            break;
        };
        let Some(store_pos) = root(&network) else {
            continue;
        };
        // One transaction per network per tick: either every move of this tick
        // happens and the store records it, or none does. A refused store write
        // (an unloaded chunk, a replaced block entity) therefore moves nothing.
        // A world import that only shrank an item entity's stack is the one
        // write the transaction does not cover; its original stack is undone
        // below when the pass aborts.
        let mut undo: Vec<(ItemEntityRef, ItemStack)> = Vec::new();
        let pass = host.transaction(|host, tx| {
            // One channel set per network: every cable's saved copy is adopted
            // on the root (a cable joining below an old root re-roots the
            // network, and the old root's channels must not be stranded), and
            // once they are written the other copies are cleared.
            let mut saved: Vec<([i32; 3], Channels<Patch>)> = Vec::new();
            for &pos in &network {
                saved.push((
                    pos,
                    Channels {
                        items: store_at(host, level, pos),
                        fluids: fluid_store_at(host, level, pos),
                        energy: network_energy_at(host, level, pos),
                        player: saved_player(host, level, pos),
                    },
                ));
            }
            let (channels, adopted) = crate::runtime::adopt_network_channels(saved);
            // A removed cable's captured channels (its block entity is gone)
            // merge into the network that touches it: breaking the root must
            // not drop the store with it.
            let (channels, rescued) = crate::runtime::adopt_removed_channels(
                channels,
                &network,
                dimension.as_deref(),
                removed.as_slice(),
            );
            let mut store = channels.items;
            let mut fluids = channels.fluids;
            let mut energy = channels.energy;
            // The network's saved record of the simulated player, read before
            // this tick's moves write it again.
            let saved_simulated = channels.player;
            // The network's simulated players, resolved once: a Player
            // Simulator part attaches its fake player's inventory to the item
            // channel (upstream's `NetworkPlayerInventory`). One fake player
            // per level and UUID, so the same handle is listed once.
            let mut simulators: Vec<PlayerRef> = Vec::new();
            for &pos in &network {
                let Some(parts) = effective_parts_at(host, cable, level, pos) else {
                    continue;
                };
                if parts.faces(Part::PlayerSimulator).next().is_none() {
                    continue;
                }
                if let Some(player) = simulator_player(host, level)
                    && !simulators.contains(&player)
                {
                    simulators.push(player);
                }
            }
            for &pos in &network {
                let Some(parts) = effective_parts_at(host, cable, level, pos) else {
                    continue;
                };
                for face in parts.faces(Part::ImporterItem) {
                    import_once(host, level, pos, face, &mut store);
                }
                for face in parts.faces(Part::ImporterFluid) {
                    import_fluid_once(host, level, pos, face, &mut fluids);
                }
                for face in parts.faces(Part::ImporterEnergy) {
                    import_energy_once(host, level, pos, face, &mut energy, EnergyFilter::ANY);
                }
                // An energy interface attaches the buffer on its face to the
                // energy channel: what the buffer holds enters the channel (a
                // filtering interface only what its range passes), so an
                // energy exporter can hand it on in this same tick.
                for face in parts.faces(Part::InterfaceEnergy) {
                    import_energy_once(host, level, pos, face, &mut energy, EnergyFilter::ANY);
                }
                for face in parts.faces(Part::InterfaceFilterEnergy) {
                    let filter = energy_filter_at(host, level, pos, face);
                    import_energy_once(host, level, pos, face, &mut energy, filter);
                }
                for face in parts.faces(Part::ImporterWorldItem) {
                    import_world_once(host, level, pos, face, &mut store, &mut undo);
                }
                for face in parts.faces(Part::ImporterWorldBlock) {
                    import_world_block_once(host, level, pos, face, &mut store);
                }
                // The world fluid importer drains the tank of the block on its
                // face (a cauldron, a tank) into the fluid channel: the same
                // capability and engine calls the container fluid part uses.
                for face in parts.faces(Part::ImporterWorldFluid) {
                    import_fluid_once(host, level, pos, face, &mut fluids);
                }
                // The world energy importer drains the ENERGY handler of the
                // block on its face into the energy channel (upstream targets an
                // entity's energy storage there; no energy entity exists in this
                // pack, so the block handler is the target).
                for face in parts.faces(Part::ImporterWorldEnergy) {
                    import_energy_once(host, level, pos, face, &mut energy, EnergyFilter::ANY);
                }
            }
            // A world reload recreates the simulated player empty; the saved
            // record is what the channel held, so it seeds the player before
            // this tick's moves (once the player holds anything, the live
            // inventory is the truth).
            for &player in &simulators {
                let live = player_slots(host, player);
                if let Some(saved) = restore_player(&saved_simulated, &live) {
                    restore_player_slots(host, player, &saved);
                }
            }
            // After the importers: the simulated player's inventory is a
            // position of the channel, so what entered the store is exposed
            // to it (the attach half of upstream's click).
            for &player in &simulators {
                fill_player_once(host, player, &mut store);
            }
            for &pos in &network {
                let Some(parts) = effective_parts_at(host, cable, level, pos) else {
                    continue;
                };
                for face in parts.faces(Part::ExporterItem) {
                    export_once(host, level, pos, face, &mut store);
                    // With the store empty, an exporter is fed from the
                    // simulated player's inventory (the return half).
                    if store.is_empty()
                        && let Some(&player) = simulators.first()
                    {
                        export_player_once(host, level, pos, face, player);
                    }
                }
                for face in parts.faces(Part::ExporterFluid) {
                    export_fluid_once(host, level, pos, face, &mut fluids);
                }
                for face in parts.faces(Part::ExporterEnergy) {
                    export_energy_once(host, level, pos, face, &mut energy);
                }
                for face in parts.faces(Part::ExporterWorldItem) {
                    export_world_once(host, level, pos, face, &mut store);
                }
                for face in parts.faces(Part::ExporterWorldBlock) {
                    export_world_block_once(host, level, pos, face, &mut store);
                }
                // The world fluid exporter pours the channel into the tank of
                // the block on its face; what the destination refuses stays.
                for face in parts.faces(Part::ExporterWorldFluid) {
                    export_fluid_once(host, level, pos, face, &mut fluids);
                }
                // The world energy exporter fills the face block's ENERGY handler
                // from the channel; what it refuses stays in the channel.
                for face in parts.faces(Part::ExporterWorldEnergy) {
                    export_energy_once(host, level, pos, face, &mut energy);
                }
            }
            // An interface attaches the inventory on its face as a position of
            // the channel, so an exporter may take from it when the store has
            // nothing: one list of the network's interface positions, used by
            // every exporter of that network. A filtering interface's position
            // carries its filter (a filter naming an item this build cannot
            // resolve passes nothing).
            let mut interfaces: Vec<InterfaceSource> = Vec::new();
            for &pos in &network {
                let Some(parts) = effective_parts_at(host, cable, level, pos) else {
                    continue;
                };
                for face in parts.faces(Part::InterfaceItem) {
                    if let Some(container) = container(host, level, pos, face) {
                        interfaces.push((container, None));
                    }
                }
                for face in parts.faces(Part::InterfaceFilterItem) {
                    let Some(container) = container(host, level, pos, face) else {
                        continue;
                    };
                    let filter = match filter_at(host, level, pos, face) {
                        Some(item) => match item_key(host, &item) {
                            Some(key) => Some(key),
                            None => continue,
                        },
                        None => None,
                    };
                    interfaces.push((container, filter));
                }
            }
            if !interfaces.is_empty() {
                for &pos in &network {
                    let Some(parts) = parts_at(host, cable, level, pos) else {
                        continue;
                    };
                    for face in parts.faces(Part::ExporterItem) {
                        export_from_interfaces(host, level, pos, face, &interfaces, tx);
                    }
                }
            }
            // A fluid interface attaches the tank on its face as a position of
            // the fluid channel (the fluid mirror of the item block above),
            // so a fluid exporter may take from it when the channel has
            // nothing. The part is saved in the block entity, so the effective
            // parts are read. A filtering fluid interface's position carries
            // its filter (a filter naming a fluid this build cannot resolve
            // passes nothing).
            let mut fluid_interfaces: Vec<FluidInterfaceSource> = Vec::new();
            for &pos in &network {
                let Some(parts) = effective_parts_at(host, cable, level, pos) else {
                    continue;
                };
                for face in parts.faces(Part::InterfaceFluid) {
                    if let Some(container) = fluid_container(host, level, pos, face) {
                        fluid_interfaces.push((container, None));
                    }
                }
                for face in parts.faces(Part::InterfaceFilterFluid) {
                    let Some(container) = fluid_container(host, level, pos, face) else {
                        continue;
                    };
                    let filter = match filter_at(host, level, pos, face) {
                        Some(fluid) => match host.fluid_key(&fluid) {
                            Some(key) => Some(FluidIdentity::Resolved(key)),
                            None => continue,
                        },
                        None => None,
                    };
                    fluid_interfaces.push((container, filter));
                }
            }
            if !fluid_interfaces.is_empty() {
                for &pos in &network {
                    let Some(parts) = parts_at(host, cable, level, pos) else {
                        continue;
                    };
                    for face in parts.faces(Part::ExporterFluid) {
                        export_fluid_from_interfaces(host, level, pos, face, &fluid_interfaces, tx);
                    }
                }
            }
            // The simulated player's inventory after this tick's moves, saved
            // for the readout (a command cannot resolve the fake player: it
            // runs inside a player's turn).
            let player_state = simulators
                .first()
                .map(|&player| player_slots(host, player))
                .unwrap_or_default();
            match set_stores(
                host,
                level,
                store_pos,
                &store,
                &fluids,
                energy,
                &player_state,
            ) {
                true => {
                    for pos in adopted {
                        if !clear_channels(host, level, pos) {
                            return Err(());
                        }
                    }
                    // Only a committed pass consumes the rescued sets.
                    removed.retain(|orphan| !rescued.contains(&orphan.pos));
                    Ok((store, fluids))
                }
                false => Err(()),
            }
        });
        // The pass's outcome is the store write's: an aborted pass moved nothing
        // (the transaction puts back its container, removal and spawn writes).
        // A partial world import shrank an item entity's stack outside the
        // journal, so its original stack is put back here.
        if pass.is_err() {
            for (item, stack) in undo.drain(..) {
                let _ = item.set_stack(host, stack);
            }
        }
    }
}

/// Allocates the level a click or a command acts in: the acting player's own.
fn acting_level(host: &dyn ServerHost) -> Option<LevelRef> {
    let player = host.players().acting_player()?;
    player.level(host)
}

/// What a right click with a part item did.
pub(crate) enum Placement {
    /// The click was not this mod's business.
    NotMine,
    /// The part went onto `face`, and one item left the player's hand.
    Placed { face: usize, part: Part },
    /// The face already holds a part; the (unported) screen would open.
    Taken { face: usize },
}

/// Right-clicking a cable face with a part item places that part on the face
/// (upstream's `ItemPart.useOn` + `PartHelpers.addPart`); the item is consumed
/// outside creative.
pub(crate) fn place_part_from_item(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    normal: [i32; 3],
    held: &ItemStack,
    player: u128,
) -> Placement {
    let Some(level) = acting_level(host) else {
        return Placement::NotMine;
    };
    let Some(cable) = cable_key(host) else {
        return Placement::NotMine;
    };
    if !is_cable(host, cable, level, pos) {
        return Placement::NotMine;
    }
    let Some(face) = face_of_normal(normal) else {
        return Placement::NotMine;
    };
    let part = match held.item().id(host).as_str() {
        IMPORTER => Part::ImporterItem,
        EXPORTER => Part::ExporterItem,
        IMPORTER_FLUID => Part::ImporterFluid,
        EXPORTER_FLUID => Part::ExporterFluid,
        IMPORTER_ENERGY => Part::ImporterEnergy,
        EXPORTER_ENERGY => Part::ExporterEnergy,
        INTERFACE => Part::InterfaceItem,
        INTERFACE_FILTER => Part::InterfaceFilterItem,
        INTERFACE_FILTER_FLUID => Part::InterfaceFilterFluid,
        INTERFACE_FLUID => Part::InterfaceFluid,
        INTERFACE_ENERGY => Part::InterfaceEnergy,
        INTERFACE_FILTER_ENERGY => Part::InterfaceFilterEnergy,
        IMPORTER_WORLD => Part::ImporterWorldItem,
        EXPORTER_WORLD => Part::ExporterWorldItem,
        IMPORTER_WORLD_BLOCK => Part::ImporterWorldBlock,
        EXPORTER_WORLD_BLOCK => Part::ExporterWorldBlock,
        IMPORTER_WORLD_FLUID => Part::ImporterWorldFluid,
        EXPORTER_WORLD_FLUID => Part::ExporterWorldFluid,
        IMPORTER_WORLD_ENERGY => Part::ImporterWorldEnergy,
        EXPORTER_WORLD_ENERGY => Part::ExporterWorldEnergy,
        PLAYER_SIMULATOR => Part::PlayerSimulator,
        _ => return Placement::NotMine,
    };
    let property = face_property(face);
    let state_taken = level.block_property(host, pos, &property).as_deref() != Some("none");
    let saved_taken = saved_parts(host, level, pos).get(face) != Some(Part::None);
    if state_taken || saved_taken {
        return Placement::Taken { face };
    }
    let placed = if part.is_saved() {
        set_saved_part(host, level, pos, face, Some(part))
    } else {
        host.set_block_property(pos, &property, part.name())
    };
    if !placed {
        return Placement::NotMine;
    }
    // The filter belongs to the filtering interface: the item that placed it
    // carries the filter of the part it came from (restored only on the part
    // that owned it), and another part on the face leaves none behind.
    let carried = carried_state_of(held);
    let (filter, energy) = match part {
        Part::InterfaceFilterItem | Part::InterfaceFilterFluid => {
            (restored_filter(part, &carried), None)
        }
        Part::InterfaceFilterEnergy => (None, restored_energy_filter(part, &carried)),
        _ => (None, None),
    };
    let _ = save_filter(host, level, pos, face, filter);
    let _ = save_energy_filter(host, level, pos, face, energy);
    // `ItemPlace::extract` on a creative player's hand gives without losing any,
    // which is the rule this replaces (`game_mode != 1`).
    let resource = ItemResource::of(held);
    let place = ItemPlace::PlayerHand {
        player,
        hand: Hand::Main,
    };
    let _ = host.transaction(|host, tx| Ok::<_, ()>(place.extract(host, tx, &resource, 1)));
    Placement::Placed { face, part }
}

/// An empty-hand right-click on a part's face takes the part off the cable and
/// returns its item to the player (upstream removes a part with a wrench-tagged
/// item held in a sneak click, `VoxelShapeComponentsFactoryHandlerParts` →
/// `PartHelpers.removePart`; this port carries no wrench, so the empty main hand
/// stands in for it). The returned item carries the part's saved state (its
/// filter), as upstream's `saveState = true` does, and the face is left clean.
/// `Some(face)` when a part was removed. A creative player gets nothing back, as
/// upstream's `dropMainElement = false` does.
pub(crate) fn remove_part_from_face(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    normal: [i32; 3],
    player: u128,
) -> Option<usize> {
    let level = acting_level(host)?;
    let cable = cable_key(host)?;
    if !is_cable(host, cable, level, pos) {
        return None;
    }
    let face = face_of_normal(normal)?;
    let parts = effective_parts_at(host, cable, level, pos)?;
    let part = parts.get(face)?;
    if part == Part::None {
        return None;
    }
    // What the part hands back is read before anything is cleared: the filter
    // saved beside it (an id or a range) belongs to the part and travels on its
    // item.
    let state = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .map(|data| removal_state(&data, part, face))
        .unwrap_or_default();
    // Take the part off its face: a state part clears its blockstate property,
    // a saved one its block-entity key; the filter belongs to the part.
    if part.is_saved() {
        let _ = set_saved_part(host, level, pos, face, None);
    } else {
        let _ = host.set_block_property(pos, &face_property(face), Part::None.name());
    }
    let _ = save_filter(host, level, pos, face, None);
    let _ = save_energy_filter(host, level, pos, face, None);
    let creative = host
        .player(player)
        .and_then(|player| player.is_creative(host))
        .unwrap_or(false);
    if let Some(item) = removed_part_item(part, creative) {
        return_part_to_player(host, player, &item, &state);
    }
    Some(face)
}

/// Where a returned stack goes: the first free main-inventory slot, or the
/// main hand when the inventory is full (the game's own insert then puts the
/// remainder in the inventory or drops it at the root commit).
fn player_return_place(host: &mut dyn ServerHost, player: u128) -> ItemPlace {
    let filled = host
        .player(player)
        .and_then(|player| player.inventory_slots(host))
        .unwrap_or_default()
        .into_iter()
        .filter(|(slot, stack)| *slot < PLAYER_SLOTS && stack.count() > 0)
        .map(|(slot, _)| slot)
        .collect::<Vec<_>>();
    match (0..PLAYER_SLOTS).find(|slot| !filled.contains(slot)) {
        Some(slot) => ItemPlace::PlayerSlot {
            player,
            slot: slot as i32,
        },
        None => ItemPlace::PlayerHand {
            player,
            hand: Hand::Main,
        },
    }
}

/// Gives a removed part's item back to the player, as upstream's
/// `spawnItemStackToPlayer` does: the first free main-inventory slot, and what
/// the game's own insert cannot place is dropped at the root commit. The stack
/// carries the part's saved state, so a placement can restore it.
fn return_part_to_player(host: &mut dyn ServerHost, player: u128, item: &str, state: &PartState) {
    let Some(key) = item_key(host, item) else {
        return;
    };
    let stack = part_stack(key, state);
    let resource = ItemResource::of(&stack);
    let place = player_return_place(host, player);
    let _ = host.transaction(|host, tx| Ok::<_, ()>(place.insert(host, tx, &resource, 1)));
}

/// The parts of a cable as `down=none,north=importer_item`.
fn parts_line(parts: PartSet) -> String {
    (0..FACE_COUNT)
        .map(|face| {
            format!(
                "{}={}",
                FACE_NAMES[face],
                parts.get(face).unwrap_or(Part::None).name()
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// `/integratedtunnels info <pos>`: the parts, the network's item store and its
/// status.
pub(crate) fn info(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = acting_level(host) else {
        feedback(host, "Integrated Tunnels: no level to read.");
        return;
    };
    let Some(pos) = command_pos(command) else {
        feedback(host, "Usage: /integratedtunnels info <x> <y> <z>");
        return;
    };
    let Some(cable) = cable_key(host) else {
        return;
    };
    let Some(parts) = effective_parts_at(host, cable, level, pos) else {
        feedback(host, "Integrated Tunnels: no tunnel cable there.");
        return;
    };
    feedback(
        host,
        &format!(
            "Tunnel Cable at {},{},{}: parts {}",
            pos[0],
            pos[1],
            pos[2],
            parts_line(parts)
        ),
    );
    let network = collect_network(
        pos,
        |other| is_cable(host, cable, level, other),
        MAX_NETWORK,
    );
    let store = root(&network)
        .map(|store_pos| store_at(host, level, store_pos))
        .unwrap_or_default();
    let fluids = root(&network)
        .map(|store_pos| fluid_store_at(host, level, store_pos))
        .unwrap_or_default();
    let energy = root(&network)
        .map(|store_pos| network_energy_at(host, level, store_pos))
        .unwrap_or(0);
    // The status each part reports: a container part whose face has no handler
    // on its channel is an error (upstream's aspect error state), whatever the
    // store holds; otherwise the channel rule decides active/inactive.
    let present: [bool; FACE_COUNT] =
        std::array::from_fn(
            |face| match parts.get(face).and_then(Part::target_channel) {
                Some(Channel::Items) => container(host, level, pos, face).is_some(),
                Some(Channel::Fluids) => fluid_container(host, level, pos, face).is_some(),
                Some(Channel::Energy) => energy_container(host, level, pos, face).is_some(),
                None => true,
            },
        );
    let status = status_with_targets(parts, &store, &fluids, energy, &present);
    feedback(
        host,
        &format!(
            "Tunnel Cable at {},{},{}: store {}; status {}",
            pos[0],
            pos[1],
            pos[2],
            describe_store(&store),
            status.name()
        ),
    );
    feedback(
        host,
        &format!(
            "Tunnel Cable at {},{},{}: fluids {}",
            pos[0],
            pos[1],
            pos[2],
            describe_fluids(&fluids)
        ),
    );
    // The energy channel the network holds, and the FE this cable's own
    // terminal holds (the buffer a part on a neighbouring cable can face).
    let terminal = terminal_at(host, level, pos);
    feedback(
        host,
        &format!(
            "Tunnel Cable at {},{},{}: energy {} (terminal {})",
            pos[0],
            pos[1],
            pos[2],
            describe_energy(energy),
            describe_energy(terminal)
        ),
    );
    // The filters the filtering interfaces on the cable carry, when any: the
    // same ids and ranges the settings screen's filter slot shows and the
    // command sets.
    let filters = (0..FACE_COUNT)
        .filter_map(|face| {
            if let Some(filter) = saved_energy_filter(host, level, pos, face) {
                let range = describe_energy_filter(filter);
                return Some(format!("{}={range}", FACE_NAMES[face]));
            }
            filter_at(host, level, pos, face).map(|id| format!("{}={id}", FACE_NAMES[face]))
        })
        .collect::<Vec<_>>();
    if !filters.is_empty() {
        feedback(
            host,
            &format!(
                "Tunnel Cable at {},{},{}: filters {}",
                pos[0],
                pos[1],
                pos[2],
                filters.join(",")
            ),
        );
    }
    // The simulated player's inventory, when a Player Simulator sits on the
    // cable: the position of the channel its parts move items through. It is
    // read from what the tick's pass saved (a command runs inside the player's
    // own turn, where the fake player cannot be resolved).
    if parts.faces(Part::PlayerSimulator).next().is_some() {
        let slots = root(&network)
            .map(|store_pos| saved_player(host, level, store_pos))
            .unwrap_or_default();
        feedback(
            host,
            &format!(
                "Tunnel Cable at {},{},{}: player {}",
                pos[0],
                pos[1],
                pos[2],
                describe_store(&player_store(&slots))
            ),
        );
    }
}

/// `/integratedtunnels part <pos> <face> <part>`: the harness path for placing or
/// removing a part, since `ctl interact` only reaches a visible face.
pub(crate) fn set_part(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = acting_level(host) else {
        feedback(host, "Integrated Tunnels: no level to write.");
        return;
    };
    let Some(pos) = command_pos(command) else {
        feedback(
            host,
            &format!("Usage: /integratedtunnels part <x> <y> <z> <face> <{PART_NAMES}>"),
        );
        return;
    };
    let Some(name) = command_word(command, "face") else {
        feedback(
            host,
            "Usage: /integratedtunnels part <x> <y> <z> <face> <part>",
        );
        return;
    };
    let Some(face) = FACE_NAMES.iter().position(|known| *known == name) else {
        feedback(
            host,
            &format!("Integrated Tunnels: unknown face '{name}' (down|up|north|south|west|east)"),
        );
        return;
    };
    let Some(wanted) = command_word(command, "part") else {
        feedback(
            host,
            "Usage: /integratedtunnels part <x> <y> <z> <face> <part>",
        );
        return;
    };
    let Some(part) = Part::from_name(wanted) else {
        feedback(
            host,
            &format!("Integrated Tunnels: unknown part '{wanted}' ({PART_NAMES})"),
        );
        return;
    };
    let Some(cable) = cable_key(host) else {
        return;
    };
    if parts_at(host, cable, level, pos).is_none() {
        feedback(host, "Integrated Tunnels: no tunnel cable there.");
        return;
    }
    let property = face_property(face);
    let placed = if part.is_saved() {
        // A part carried by the state wins over a saved one: refuse to hide it.
        if level.block_property(host, pos, &property).as_deref() != Some("none") {
            feedback(host, &taken_face_line(face));
            return;
        }
        set_saved_part(host, level, pos, face, Some(part))
    } else {
        // A state part replaces whatever the block entity saved on that face.
        let _ = set_saved_part(host, level, pos, face, None);
        // `none` on an already-empty face is the state it already has: the
        // property write answers "no change", which is not a refusal.
        host.set_block_property(pos, &property, part.name())
            || level.block_property(host, pos, &property).as_deref() == Some(part.name())
    };
    if !placed {
        feedback(host, "Integrated Tunnels: the cable refused that part.");
        return;
    }
    // The filter belongs to the filtering interface; another part on the face
    // leaves none behind.
    if !matches!(part, Part::InterfaceFilterItem | Part::InterfaceFilterFluid) {
        let _ = save_filter(host, level, pos, face, None);
    }
    if part != Part::InterfaceFilterEnergy {
        let _ = save_energy_filter(host, level, pos, face, None);
    }
    feedback(
        host,
        &format!(
            "Tunnel Cable at {},{},{}: {} on the {} side",
            pos[0],
            pos[1],
            pos[2],
            part.name(),
            FACE_NAMES[face]
        ),
    );
}

/// `/integratedtunnels filter <pos> <face> <id>`: the filter a filtering
/// interface's aspect screen would set upstream (`none` clears it), saved in
/// the cable's block entity beside the part. The id is an item id for the item
/// variant and a fluid id for the fluid one; it is a greedy `text` argument,
/// because a `word` stops at the `:` of an id.
pub(crate) fn set_filter(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = acting_level(host) else {
        feedback(host, "Integrated Tunnels: no level to write.");
        return;
    };
    let Some(pos) = command_pos(command) else {
        feedback(
            host,
            "Usage: /integratedtunnels filter <x> <y> <z> <face> <id|min:max|none>",
        );
        return;
    };
    let Some(name) = command_word(command, "face") else {
        feedback(
            host,
            "Usage: /integratedtunnels filter <x> <y> <z> <face> <id|min:max|none>",
        );
        return;
    };
    let Some(face) = FACE_NAMES.iter().position(|known| *known == name) else {
        feedback(
            host,
            &format!("Integrated Tunnels: unknown face '{name}' (down|up|north|south|west|east)"),
        );
        return;
    };
    let Some(id) = command_word(command, "id") else {
        feedback(
            host,
            "Usage: /integratedtunnels filter <x> <y> <z> <face> <id|min:max|none>",
        );
        return;
    };
    let Some(cable) = cable_key(host) else {
        return;
    };
    let Some(parts) = effective_parts_at(host, cable, level, pos) else {
        feedback(host, "Integrated Tunnels: no tunnel cable there.");
        return;
    };
    // The kind of filtering interface on the face decides what an id names:
    // an item id, a fluid id, or a `min:max` energy range.
    #[derive(Clone, Copy)]
    enum Kind {
        Item,
        Fluid,
        Energy,
    }
    let kind = match parts.get(face) {
        Some(Part::InterfaceFilterItem) => Kind::Item,
        Some(Part::InterfaceFilterFluid) => Kind::Fluid,
        Some(Part::InterfaceFilterEnergy) => Kind::Energy,
        _ => {
            feedback(
                host,
                &format!(
                    "Integrated Tunnels: no filtering interface on the {} side",
                    FACE_NAMES[face]
                ),
            );
            return;
        }
    };
    if matches!(kind, Kind::Energy) {
        let wanted = if id == Part::None.name() {
            None
        } else {
            let Some(filter) = parse_energy_filter(id) else {
                feedback(
                    host,
                    &format!("Integrated Tunnels: '{id}' is not a <min>:<max> range"),
                );
                return;
            };
            Some(filter)
        };
        // One kind of filter per face: the id filter goes when the range comes.
        let _ = save_filter(host, level, pos, face, None);
        if !save_energy_filter(host, level, pos, face, wanted) {
            feedback(host, "Integrated Tunnels: the cable refused that filter.");
            return;
        }
        feedback(
            host,
            &match wanted {
                Some(filter) => format!(
                    "Tunnel Cable at {},{},{}: filter {} on the {} side",
                    pos[0],
                    pos[1],
                    pos[2],
                    describe_energy_filter(filter),
                    FACE_NAMES[face]
                ),
                None => format!(
                    "Tunnel Cable at {},{},{}: filter cleared on the {} side",
                    pos[0], pos[1], pos[2], FACE_NAMES[face]
                ),
            },
        );
        return;
    }
    let fluid_filter = matches!(kind, Kind::Fluid);
    let wanted = if id == Part::None.name() {
        None
    } else if fluid_filter && host.fluid_key(id).is_none() {
        feedback(host, &format!("Integrated Tunnels: unknown fluid '{id}'"));
        return;
    } else if !fluid_filter && item_key(host, id).is_none() {
        feedback(host, &format!("Integrated Tunnels: unknown item '{id}'"));
        return;
    } else {
        Some(id)
    };
    let _ = save_energy_filter(host, level, pos, face, None);
    if !save_filter(host, level, pos, face, wanted) {
        feedback(host, "Integrated Tunnels: the cable refused that filter.");
        return;
    }
    feedback(
        host,
        &match wanted {
            Some(id) => format!(
                "Tunnel Cable at {},{},{}: filter {} on the {} side",
                pos[0], pos[1], pos[2], id, FACE_NAMES[face]
            ),
            None => format!(
                "Tunnel Cable at {},{},{}: filter cleared on the {} side",
                pos[0], pos[1], pos[2], FACE_NAMES[face]
            ),
        },
    );
}

/// `/integratedtunnels energy <pos> <face> <amount>`: inserts FE on one face of
/// the block at `pos` through the pin's `ENERGY` capability, as a neighbour's
/// insert would (the harness control for a pack that installs no other FE
/// block). On an Energy Interface's face it reaches the interface's exposed
/// handler (the network's energy channel) ahead of the cable's own terminal; on
/// any other face it charges that terminal. The reply is the parsed amount
/// afterwards and what went in.
pub(crate) fn set_energy(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = acting_level(host) else {
        feedback(host, "Integrated Tunnels: no level to write.");
        return;
    };
    let Some(pos) = command_pos(command) else {
        feedback(
            host,
            "Usage: /integratedtunnels energy <x> <y> <z> <face> <amount>",
        );
        return;
    };
    let Some(name) = command_word(command, "face") else {
        feedback(
            host,
            "Usage: /integratedtunnels energy <x> <y> <z> <face> <amount>",
        );
        return;
    };
    let Some(face) = FACE_NAMES.iter().position(|known| *known == name) else {
        feedback(
            host,
            &format!("Integrated Tunnels: unknown face '{name}' (down|up|north|south|west|east)"),
        );
        return;
    };
    let Some(amount) = command_int(command, "amount") else {
        feedback(
            host,
            "Usage: /integratedtunnels energy <x> <y> <z> <face> <amount>",
        );
        return;
    };
    let Ok(want) = u32::try_from(amount) else {
        feedback(
            host,
            &format!("Integrated Tunnels: {amount} is not a positive number"),
        );
        return;
    };
    // The face's capability: an interface on it answers first, the cable's own
    // terminal otherwise. The side is the cable's own face (the neighbour query
    // uses the opposite one).
    let Some(terminal) = level.capability(host, &ENERGY, pos, Some(Direction::ALL[face])) else {
        feedback(host, "Integrated Tunnels: no energy buffer there.");
        return;
    };
    let inserted = host
        .transaction(|host, tx| Ok::<_, ()>(terminal.insert(host, tx, want)))
        .ok()
        .unwrap_or(0);
    let after = terminal.amount(host);
    feedback(
        host,
        &format!(
            "Tunnel Cable at {},{},{}: energy {} (inserted {})",
            pos[0],
            pos[1],
            pos[2],
            describe_energy(after),
            inserted
        ),
    );
}

/// The part settings menus this mod has open, by player and window: the pin's
/// menus move nothing themselves (a click is only reported), so the mod answers
/// each click from here, as enderstorage's pouch menu does.
#[derive(Default)]
pub(crate) struct PartMenus {
    open: HashMap<(u128, i32), ([i32; 3], usize, Part)>,
    /// The drag in progress per open menu: vanilla's quick craft spans the
    /// start, a click per crossed slot and the release, so the menu keeps it
    /// between them.
    drags: HashMap<(u128, i32), QuickCraftDrag>,
}

impl PartMenus {
    /// Remember the menu `window` opened for `player`: the cable face it configures.
    fn record(&mut self, player: u128, window: i32, pos: [i32; 3], face: usize, part: Part) {
        self.open.insert((player, window), (pos, face, part));
    }

    /// The cable face the menu `window` of `player` configures, if it is ours.
    fn lookup(&self, player: u128, window: i32) -> Option<([i32; 3], usize, Part)> {
        self.open.get(&(player, window)).copied()
    }

    /// The drag in progress in `player`'s menu `window` (empty when none).
    fn drag_mut(&mut self, player: u128, window: i32) -> &mut QuickCraftDrag {
        self.drags.entry((player, window)).or_default()
    }

    /// A menu closed (by the player, or by another menu replacing it).
    fn forget(&mut self, player: u128, window: i32) {
        self.open.remove(&(player, window));
        self.drags.remove(&(player, window));
    }

    /// Whether `player` already has a settings menu open on this cable face. The
    /// game may hand one click to a mod twice (press and release): the second
    /// delivery keeps the open menu instead of replacing it with a new window the
    /// client may never show.
    fn is_open(&self, player: u128, pos: [i32; 3], face: usize) -> bool {
        self.open
            .iter()
            .any(|((open_player, _), (open_pos, open_face, _))| {
                *open_player == player && *open_pos == pos && *open_face == face
            })
    }
}

/// The settings-menu display stack of a filter: one item, or nothing.
fn filter_stack(host: &dyn Host, filter: Option<&str>) -> Option<ItemStack> {
    let key = item_key(host, filter?)?;
    ItemStack::new(key, 1)
}

/// A live stack's shape for the pure click plan: its item id, its component
/// patch (the same `Patch` the store keeps, so the plan compares what the game's
/// `ItemStack.isSameItemSameComponents` compares) and its count.
fn stack_shape(host: &dyn Host, stack: &Option<ItemStack>) -> Option<Stack<Patch>> {
    let stack = stack.as_ref()?;
    Some(Stack {
        item: stack.item().id(host),
        state: patch_of(host, stack),
        count: stack.count(),
    })
}

/// The shape a drag click plans from: item id and count only, without the
/// component patch (the drag keeps its id-based rule; its rule is tested in
/// `runtime.rs` and it is not driven in game).
fn drag_shape(shape: Option<Stack<Patch>>) -> Option<Stack<()>> {
    shape.map(|stack| Stack {
        item: stack.item,
        state: (),
        count: stack.count,
    })
}

/// Open the settings menu of the part on `face` of the cable at `pos`
/// (upstream's `PartTypeBase.onPartActivated` → `PartHelpers.openContainerPart`,
/// which opens the part's container screen on any non-sneaking activation).
/// One row; the filter slot shows a filtering item interface's filter. False
/// when there is no cable, no part or no player to open it for.
pub(crate) fn open_part_menu(
    host: &mut dyn ServerHost,
    menus: &Mutex<PartMenus>,
    pos: [i32; 3],
    normal: [i32; 3],
    player: u128,
) -> bool {
    let Some(level) = acting_level(host) else {
        return false;
    };
    let Some(cable) = cable_key(host) else {
        return false;
    };
    if !is_cable(host, cable, level, pos) {
        return false;
    }
    let Some(face) = face_of_normal(normal) else {
        return false;
    };
    let Some(parts) = effective_parts_at(host, cable, level, pos) else {
        return false;
    };
    let part = parts.get(face).unwrap_or(Part::None);
    if part == Part::None {
        return false;
    }
    {
        let open = menus
            .lock()
            .expect("the part menu lock is held for one read");
        if open.is_open(player, pos, face) {
            return true;
        }
    }
    let filter = if part == Part::InterfaceFilterItem {
        filter_at(host, level, pos, face)
    } else {
        None
    };
    let mut items: Vec<Option<ItemStack>> = vec![None; usize::from(SETTINGS_MENU_ROWS) * 9];
    items[FILTER_MENU_SLOT] = filter_stack(host, filter.as_deref());
    let title = Text::literal(settings_title(part, face));
    let Ok(window) = host.open_menu(
        player,
        SETTINGS_MENU_ROWS,
        title,
        items,
        MenuReplace::CloseFirst,
    ) else {
        return false;
    };
    let Some(window) = window else {
        return false;
    };
    menus
        .lock()
        .expect("the part menu lock is held for one write")
        .record(player, window, pos, face, part);
    true
}

/// Answer one click in a settings menu: the filter slot sets or clears the
/// filter, a player slot moves stacks as a chest would, a number key exchanges
/// with its hotbar slot (F with the off hand), the drop key throws, a middle
/// click copies in creative, a drag spreads the carried stack across the slots
/// it crosses, and a double click gathers matching stacks onto the cursor.
/// Everything else moves nothing.
pub(crate) fn click_part_menu(
    host: &mut dyn ServerHost,
    menus: &Mutex<PartMenus>,
    event: &MenuClickedEvent,
) {
    let Some((pos, face, part)) = menus
        .lock()
        .expect("the part menu lock is held for one read")
        .lookup(event.uuid, event.window)
    else {
        return;
    };
    let Some(menu) = host.menu(event.uuid, event.window) else {
        return;
    };
    // A drag's clicks are a sequence of their own: its start and release carry
    // no slot, the clicks over the crossed slots do.
    if event.mode == CLICK_QUICK_CRAFT {
        quick_craft_click(host, menus, event, menu, part);
        return;
    }
    // Any other click ends a drag in progress and does nothing else (vanilla's
    // `AbstractContainerMenu.clicked` resets the drag and returns).
    {
        let mut open = menus
            .lock()
            .expect("the part menu lock is held for one write");
        let drag = open.drag_mut(event.uuid, event.window);
        if drag.active() {
            drag.reset();
            return;
        }
    }
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let backing = match menu.slot_backing(host, slot) {
        Some(MenuSlotBacking::Native(index)) => MenuBacking::Native(index),
        Some(MenuSlotBacking::Player(index)) => MenuBacking::Player(index),
        _ => MenuBacking::Other,
    };
    let slot_stack = menu.slot(host, slot).flatten();
    let cursor = menu.carried(host).flatten();
    let hotbar_place = ItemPlace::PlayerSlot {
        player: event.uuid,
        slot: event.button,
    };
    let hotbar_stack = match event.mode {
        CLICK_SWAP if (0..9).contains(&event.button) => hotbar_place.stack(host),
        _ => None,
    };
    let offhand_place = ItemPlace::PlayerSlot {
        player: event.uuid,
        slot: OFFHAND_PLACE_SLOT,
    };
    let offhand_stack = match event.mode {
        CLICK_SWAP if event.button == OFFHAND_BUTTON => offhand_place.stack(host),
        _ => None,
    };
    let creative = host
        .player(event.uuid)
        .and_then(|player| player.is_creative(host))
        .unwrap_or(false);
    let slot_shape = stack_shape(host, &slot_stack);
    let cursor_shape = stack_shape(host, &cursor);
    let hotbar_shape = stack_shape(host, &hotbar_stack);
    let offhand_shape = stack_shape(host, &offhand_stack);
    let max_stack = slot_stack
        .as_ref()
        .or(cursor.as_ref())
        .and_then(|stack| host.max_stack_size(stack.item()))
        .unwrap_or(64);
    let player_slots = player_slot_stacks(host, menu);
    let click = plan_settings_click(&MenuClick {
        slot: settings_slot(part, backing),
        slot_stack: slot_shape.as_ref(),
        cursor: cursor_shape.as_ref(),
        hotbar_stack: hotbar_shape.as_ref(),
        offhand_stack: offhand_shape.as_ref(),
        creative,
        button: event.button,
        mode: event.mode,
        max_stack,
        player_slots: &player_slots,
    });
    let slot_place = ItemPlace::MenuSlot { menu, slot };
    let cursor_place = menu.cursor();
    match click {
        SettingsClick::Nothing => {}
        SettingsClick::SetFilter(filter) => {
            // A menu click swaps no player in: the level is the clicking
            // player's own, named by the event.
            let Some(player) = host.player(event.uuid) else {
                return;
            };
            let Some(level) = player.level(host) else {
                return;
            };
            if save_filter(host, level, pos, face, filter.as_deref()) {
                refresh_filter_slot(host, menu, event.uuid, event.window, filter.as_deref());
            }
        }
        SettingsClick::SetFilterAndReturn(filter) => {
            let Some(player) = host.player(event.uuid) else {
                return;
            };
            let Some(level) = player.level(host) else {
                return;
            };
            if save_filter(host, level, pos, face, filter.as_deref()) {
                refresh_filter_slot(host, menu, event.uuid, event.window, filter.as_deref());
            }
            // The filter is a display, so the shift-click consumed nothing:
            // the whole carried stack goes back to the player's inventory.
            let Some(count) = menu.carried(host).flatten().map(|stack| stack.count()) else {
                return;
            };
            let place = player_return_place(host, event.uuid);
            move_between(host, &cursor_place, &place, count);
        }
        SettingsClick::Take { amount } => move_between(host, &slot_place, &cursor_place, amount),
        SettingsClick::Place { amount } => move_between(host, &cursor_place, &slot_place, amount),
        SettingsClick::Swap => swap_between(host, &slot_place, &cursor_place),
        SettingsClick::SwapWithHotbar { .. } => exchange(host, &slot_place, &hotbar_place),
        SettingsClick::SwapWithOffhand => exchange(host, &slot_place, &offhand_place),
        SettingsClick::Clone { count } => {
            // Creative's middle click: the hovered stack at full size goes onto
            // the empty cursor; the slot keeps its own.
            let Some(stack) = &slot_stack else {
                return;
            };
            let resource = ItemResource::of(stack);
            let _ = host.transaction(|host, tx| {
                Ok::<_, ()>(cursor_place.insert(host, tx, &resource, count))
            });
        }
        SettingsClick::Throw { amount } => throw_from_slot(host, event.uuid, &slot_place, amount),
        SettingsClick::PickupAll { from } => {
            // The gather: each source slot hands the planned amount to the
            // cursor in its own transaction, so a refused write returns it.
            for (slot, amount) in from {
                let place = ItemPlace::PlayerSlot {
                    player: event.uuid,
                    slot: slot as i32,
                };
                move_between(host, &place, &cursor_place, amount);
            }
        }
    }
}

/// Every player inventory slot of the open menu, by its entity-items index:
/// the sources a pickup-all gathers from.
fn player_slot_stacks(host: &mut dyn ServerHost, menu: MenuRef) -> Vec<Option<Stack<Patch>>> {
    let mut slots: Vec<Option<Stack<Patch>>> = vec![None; 36];
    for index in 0..menu.slot_count(host).unwrap_or(0) {
        let Some(MenuSlotBacking::Player(slot)) = menu.slot_backing(host, index) else {
            continue;
        };
        if let Some(entry) = slots.get_mut(slot) {
            *entry = stack_shape(host, &menu.slot(host, index).flatten());
        }
    }
    slots
}

/// Rewrite the filter slot's display after the filter changed (the menu's slots
/// are sent as one whole-contents update: the title, cursor and screen stay).
fn refresh_filter_slot(
    host: &mut dyn ServerHost,
    menu: MenuRef,
    player: u128,
    window: i32,
    filter: Option<&str>,
) {
    let Some(count) = menu.slot_count(host) else {
        return;
    };
    let mut items: Vec<Option<ItemStack>> = (0..count)
        .map(|slot| menu.slot(host, slot).flatten())
        .collect();
    if let Some(display) = items.get_mut(FILTER_MENU_SLOT) {
        *display = filter_stack(host, filter);
    }
    let _ = host.menu_set_items(player, window, items);
}

/// A menu closed: forget the cable face it configured.
pub(crate) fn close_part_menu(menus: &Mutex<PartMenus>, event: &MenuClosedEvent) {
    menus
        .lock()
        .expect("the part menu lock is held for one write")
        .forget(event.uuid, event.window);
}

/// Move up to `amount` of `from`'s stack into `to`, in one transaction. What
/// `to` refuses goes back to `from`, so a refused move never loses items.
fn move_between(host: &mut dyn ServerHost, from: &ItemPlace, to: &ItemPlace, amount: u32) {
    if amount == 0 {
        return;
    }
    let Some(stack) = from.stack(&mut *host) else {
        return;
    };
    let resource = ItemResource::of(&stack);
    let _ = host.transaction(|host, tx| {
        let taken = from.extract(host, tx, &resource, amount);
        if taken > 0 {
            let accepted = to.insert(host, tx, &resource, taken);
            if accepted < taken {
                from.insert(host, tx, &resource, taken - accepted);
            }
        }
        Ok::<_, ()>(())
    });
}

/// Exchange the stacks of two places, in one transaction.
fn swap_between(host: &mut dyn ServerHost, a: &ItemPlace, b: &ItemPlace) {
    let Some(from_a) = a.stack(&mut *host) else {
        return;
    };
    let Some(from_b) = b.stack(&mut *host) else {
        return;
    };
    let resource_a = ItemResource::of(&from_a);
    let resource_b = ItemResource::of(&from_b);
    let count_a = from_a.count();
    let count_b = from_b.count();
    let _ = host.transaction(|host, tx| {
        a.extract(host, tx, &resource_a, count_a);
        b.extract(host, tx, &resource_b, count_b);
        a.insert(host, tx, &resource_b, count_b);
        b.insert(host, tx, &resource_a, count_a);
        Ok::<_, ()>(())
    });
}

/// Exchange the stacks of two places in one transaction, one of them empty
/// included: the number key's click between a menu slot and its hotbar slot.
fn exchange(host: &mut dyn ServerHost, a: &ItemPlace, b: &ItemPlace) {
    let a_stack = a.stack(&mut *host);
    let b_stack = b.stack(&mut *host);
    if a_stack.is_none() && b_stack.is_none() {
        return;
    }
    let _ = host.transaction(|host, tx| {
        if let Some(stack) = &a_stack {
            a.extract(host, tx, &ItemResource::of(stack), stack.count());
        }
        if let Some(stack) = &b_stack {
            b.extract(host, tx, &ItemResource::of(stack), stack.count());
        }
        if let Some(stack) = &b_stack {
            a.insert(host, tx, &ItemResource::of(stack), stack.count());
        }
        if let Some(stack) = &a_stack {
            b.insert(host, tx, &ItemResource::of(stack), stack.count());
        }
        Ok::<_, ()>(())
    });
}

/// The drop key: take `amount` from the clicked slot and spawn it at the
/// player. The take and the spawn share one transaction, so a spawn the level
/// refuses puts the items back.
fn throw_from_slot(host: &mut dyn ServerHost, player: u128, place: &ItemPlace, amount: u32) {
    let Some(stack) = place.stack(&mut *host) else {
        return;
    };
    let amount = amount.min(stack.count());
    if amount == 0 {
        return;
    }
    let resource = ItemResource::of(&stack);
    let Some(entity) = host.entity_by_uuid(EntityUuid(player)) else {
        return;
    };
    let Some(pos) = entity.position(host) else {
        return;
    };
    let Some(level) = host.player(player).and_then(|p| p.level(host)) else {
        return;
    };
    let _ = host.transaction(|host, tx| {
        let taken = place.extract(host, tx, &resource, amount);
        if taken == 0 {
            return Err(());
        }
        let mut dropped = stack.clone();
        dropped.set_count(taken).map_err(|_| ())?;
        let spawned = level
            .spawn_item_with_motion(
                host,
                pos[0],
                pos[1] + 1.0,
                pos[2],
                dropped,
                [0.0, 0.2, 0.0],
                40,
            )
            .map_err(|_| ())?;
        if spawned.is_none() {
            return Err(());
        }
        Ok(())
    });
}

/// One click of a drag in a settings menu: vanilla's quick-craft protocol,
/// collected in the menu's record so its four clicks plan one split.
fn quick_craft_click(
    host: &mut dyn ServerHost,
    menus: &Mutex<PartMenus>,
    event: &MenuClickedEvent,
    menu: MenuRef,
    part: Part,
) {
    let cursor = menu.carried(host).flatten();
    let cursor_shape = drag_shape(stack_shape(host, &cursor));
    let max_stack = cursor
        .as_ref()
        .and_then(|stack| host.max_stack_size(stack.item()))
        .unwrap_or(64);
    let creative = host
        .player(event.uuid)
        .and_then(|player| player.is_creative(host))
        .unwrap_or(false);
    let (slot, slot_stack) = match usize::try_from(event.slot) {
        Ok(index) => {
            let backing = match menu.slot_backing(host, index) {
                Some(MenuSlotBacking::Native(slot)) => MenuBacking::Native(slot),
                Some(MenuSlotBacking::Player(slot)) => MenuBacking::Player(slot),
                _ => MenuBacking::Other,
            };
            (
                settings_slot(part, backing),
                menu.slot(host, index).flatten(),
            )
        }
        Err(_) => (SettingsSlot::Other, None),
    };
    let slot_shape = drag_shape(stack_shape(host, &slot_stack));
    let click = MenuClick {
        slot,
        slot_stack: slot_shape.as_ref(),
        cursor: cursor_shape.as_ref(),
        hotbar_stack: None,
        offhand_stack: None,
        creative,
        button: event.button,
        mode: event.mode,
        max_stack,
        player_slots: &[],
    };
    let step = {
        let mut open = menus
            .lock()
            .expect("the part menu lock is held for one write");
        open.drag_mut(event.uuid, event.window).click(&click)
    };
    if let DragStep::Release(plan) = step {
        let cursor_place = menu.cursor();
        for (slot, amount) in plan {
            move_between(
                host,
                &cursor_place,
                &ItemPlace::MenuSlot { menu, slot },
                amount,
            );
        }
    }
}

/// The two usages and the level each is registered at. `part` changes a cable at
/// coordinates and consumes no part item, so it is a gamemaster tool (level 2), as
/// `/data` is; `info` is a readout.
pub(crate) fn usages() -> [(&'static str, u8); 4] {
    [
        ("integratedtunnels info <pos:block_pos>", 0),
        (
            "integratedtunnels part <pos:block_pos> <face:word> <part:word>",
            2,
        ),
        (
            "integratedtunnels filter <pos:block_pos> <face:word> <id:text>",
            2,
        ),
        (
            "integratedtunnels energy <pos:block_pos> <face:word> <amount:integer>",
            2,
        ),
    ]
}

/// Walk one connected component of cables from `start`, spending a **shared**
/// per-tick `budget` and recording every visited position in `seen`. `None` when
/// the budget runs out: the component is bigger than a level tick may walk, so it
/// is refused as a whole (the caller moves nothing of it) rather than processed in
/// overlapping pieces that would repeat its transfers.
fn walk_component(
    start: [i32; 3],
    is_cable: impl Fn([i32; 3]) -> bool,
    seen: &mut BTreeSet<[i32; 3]>,
    budget: &mut usize,
) -> Option<Vec<[i32; 3]>> {
    let mut component = Vec::new();
    let mut queue = vec![start];
    while let Some(pos) = queue.pop() {
        if !seen.insert(pos) {
            continue;
        }
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        component.push(pos);
        for next in crate::runtime::neighbours(pos) {
            if !seen.contains(&next) && is_cable(next) {
                queue.push(next);
            }
        }
    }
    Some(component)
}

/// The `pos` argument of a command as a block position.
fn command_pos(command: &CommandInvocation) -> Option<[i32; 3]> {
    match command.argument("pos")? {
        CommandArgumentValue::BlockPos(pos) => Some(*pos),
        _ => None,
    }
}

/// A `word` argument of a command.
fn command_word<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name)? {
        CommandArgumentValue::String(word) => Some(word),
        _ => None,
    }
}

/// An `integer` argument of a command.
fn command_int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

/// Answer the command's source (its silence, track-output and swapped-in player
/// rules apply, as for any command).
fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// A reply to the player who right-clicked, outside the command path.
pub(crate) fn tell(host: &mut dyn ServerHost, player: u128, line: &str) {
    let Some(player) = host.player(player) else {
        return;
    };
    let _ = player.tell(host, Text::literal(line));
}

/// What a placement or a refused placement should say.
pub(crate) fn placement_line(face: usize, part: Part) -> String {
    format!(
        "Integrated Tunnels: {} on the {} side",
        part.name(),
        FACE_NAMES[face]
    )
}

/// The line a face that already holds a part answers with.
pub(crate) fn taken_face_line(face: usize) -> String {
    format!(
        "Integrated Tunnels: this cable face already holds a part ({})",
        FACE_NAMES[face]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight line of `len` cables along +x at y=0, z=0.
    fn line(len: i32) -> impl Fn([i32; 3]) -> bool {
        move |pos| pos[1] == 0 && pos[2] == 0 && (0..len).contains(&pos[0])
    }

    #[test]
    fn the_part_command_is_operator_only_and_the_readout_is_not() {
        let usages = usages();
        assert_eq!(usages[0].1, 0, "info is a readout");
        assert_eq!(
            usages[1].1, 2,
            "part rewrites another player's cable at coordinates: it must be level 2"
        );
        assert!(usages[1].0.contains(" part "));
        assert_eq!(
            usages[2].1, 2,
            "filter rewrites another player's cable at coordinates: it must be level 2"
        );
        assert!(usages[2].0.contains(" filter "));
        assert_eq!(
            usages[3].1, 2,
            "energy writes another player's cable at coordinates: it must be level 2"
        );
        assert!(
            usages[3].0.contains("<face:word>"),
            "energy must take a face so a face's handler can be proven: {}",
            usages[3].0
        );
    }

    #[test]
    fn a_component_that_fits_is_walked_once() {
        let mut seen = BTreeSet::new();
        let mut budget = 8;
        let component = walk_component([0, 0, 0], line(5), &mut seen, &mut budget)
            .expect("five cables fit in eight");
        assert_eq!(component.len(), 5);
        assert_eq!(budget, 3);
        // The other cables of the same network were visited by that walk, so a
        // queued start inside it does not walk (or transfer) them again.
        let again = walk_component([3, 0, 0], line(5), &mut seen, &mut budget)
            .expect("an already-seen start costs nothing");
        assert!(again.is_empty(), "got {again:?}");
        assert_eq!(budget, 3);
    }

    #[test]
    fn a_component_larger_than_the_shared_budget_is_refused_whole() {
        let mut seen = BTreeSet::new();
        let mut budget = 4;
        assert_eq!(
            walk_component([0, 0, 0], line(20), &mut seen, &mut budget),
            None,
            "a component over the budget must be refused, not processed in pieces"
        );
        assert_eq!(
            budget, 0,
            "the budget is spent, so the rest of the tick stops"
        );
    }

    #[test]
    fn a_saved_player_inventory_round_trips_through_its_nbt() {
        let slots = vec![
            PlayerSlot {
                slot: 0,
                item: "minecraft:cobblestone".to_owned(),
                state: Patch(None),
                count: 8,
            },
            PlayerSlot {
                slot: 3,
                item: "minecraft:diamond_pickaxe".to_owned(),
                state: Patch(Some(Compound::new())),
                count: 1,
            },
        ];
        assert_eq!(player_from_tag(&player_tag(&slots)), slots);
        // Nothing saved, or a tag that is not a list: no slots.
        assert!(player_from_tag(&Tag::List(Vec::new())).is_empty());
        assert!(player_from_tag(&Tag::Int(3)).is_empty());
        // An entry missing its slot or count is skipped, never guessed.
        let broken = Tag::List(vec![Tag::compound([(
            "item",
            Tag::String("minecraft:stone".into()),
        )])]);
        assert!(player_from_tag(&broken).is_empty());
    }

    #[test]
    fn a_store_with_a_component_carrying_entry_round_trips_through_its_nbt() {
        let named = Compound::from([(
            "minecraft:custom_name".into(),
            Tag::String("\"carried\"".into()),
        )]);
        let mut store = ItemStore::new();
        store.add("minecraft:stick", Patch(None), 3);
        store.add("minecraft:stick", Patch(Some(named)), 1);
        assert_eq!(
            store_from_tag(&store_tag(&store)),
            store,
            "the saved store must read back with each entry's patch"
        );
        // An entry saved before the patch existed (no `stack`) reads back unpatched.
        let old = Tag::List(vec![Tag::compound([
            ("item", Tag::String("minecraft:stone".into())),
            ("count", Tag::Int(2)),
        ])]);
        let read = store_from_tag(&old);
        assert_eq!(read.entries().len(), 1);
        assert_eq!(read.entries()[0].state, Patch(None));
        // A zero count and a missing item are skipped; a `stack` that is not a
        // compound reads back unpatched, never guessed.
        let broken = Tag::List(vec![
            Tag::compound([
                ("item", Tag::String("minecraft:stone".into())),
                ("count", Tag::Int(0)),
            ]),
            Tag::compound([("count", Tag::Int(4))]),
            Tag::compound([
                ("item", Tag::String("minecraft:dirt".into())),
                ("count", Tag::Int(1)),
                ("stack", Tag::String("not a patch".into())),
            ]),
        ]);
        let read = store_from_tag(&broken);
        assert_eq!(read.entries().len(), 1, "only the dirt entry is readable");
        assert_eq!(read.entries()[0].state, Patch(None));
        // A tag that is not a list reads as an empty store.
        assert!(store_from_tag(&Tag::Int(3)).is_empty());
    }

    #[test]
    fn a_part_state_round_trips_through_its_custom_data() {
        let item = part_state(
            Part::InterfaceFilterItem,
            Some("minecraft:cobblestone"),
            None,
        );
        let tag = carried_state_tag(&item).expect("a filtered interface carries state");
        assert_eq!(state_from_tag(Some(&tag)), item);
        let energy = part_state(
            Part::InterfaceFilterEnergy,
            None,
            Some(EnergyFilter::new(100, 200)),
        );
        assert_eq!(state_from_tag(carried_state_tag(&energy).as_ref()), energy);
        // Nothing to carry writes no tag at all (a plain part item keeps merging).
        assert!(carried_state_tag(&PartState::default()).is_none());
        // A foreign, malformed or ownerless compound reads as none, never guessed.
        assert_eq!(state_from_tag(None), PartState::default());
        assert_eq!(
            state_from_tag(Some(&Tag::String("nope".into()))),
            PartState::default()
        );
        assert_eq!(
            state_from_tag(Some(&Tag::compound([("othermod", Tag::Int(1))]))),
            PartState::default()
        );
        let bad = Tag::compound([(
            "integratedtunnels",
            Tag::compound([
                ("part", Tag::String("not_a_part".into())),
                ("filter", Tag::Int(3)),
            ]),
        )]);
        assert_eq!(state_from_tag(Some(&bad)), PartState::default());
        // A filter without its part is not restored either: the part owns it.
        let ownerless = Tag::compound([(
            "integratedtunnels",
            Tag::compound([("filter", Tag::String("minecraft:dirt".into()))]),
        )]);
        assert_eq!(state_from_tag(Some(&ownerless)), PartState::default());
    }

    #[test]
    fn a_removed_part_carries_the_filter_saved_beside_it() {
        // One face with an id filter (west), one with a range (north), one with
        // an id beside a part that owns none (up).
        let data = Compound::from([
            (
                "filter_west".into(),
                Tag::String("minecraft:cobblestone".into()),
            ),
            ("filter_min_north".into(), Tag::Int(100)),
            ("filter_max_north".into(), Tag::Int(200)),
            ("filter_up".into(), Tag::String("minecraft:water".into())),
        ]);
        // The filtering item interface takes the id saved on its own face...
        let item = removal_state(&data, Part::InterfaceFilterItem, 4);
        assert_eq!(item.filter.as_deref(), Some("minecraft:cobblestone"));
        assert!(item.energy.is_none());
        // ... and the energy one the range, never an id.
        let energy = removal_state(&data, Part::InterfaceFilterEnergy, 2);
        assert_eq!(energy.energy, Some(EnergyFilter::new(100, 200)));
        assert!(energy.filter.is_none());
        // A part that owns no filter carries none, even with one saved beside it.
        assert!(removal_state(&data, Part::ImporterItem, 4).is_empty());
        // A cleared filter (the command writes `none`) reads as none.
        let cleared = Compound::from([("filter_west".into(), Tag::String("none".into()))]);
        assert!(removal_state(&cleared, Part::InterfaceFilterItem, 4).is_empty());
    }
}
