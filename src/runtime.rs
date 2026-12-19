// Pure logic for Integrated Tunnels slice 1: the tunnel cable's six part slots,
// the connected network, and the item store an Item Importer fills and an Item
// Exporter empties.
//
// This module has no world access: `support.rs` reads the cable's state and
// block entity, reads the container behind a part's face through the pin's
// container helpers, and calls these rules. The face order is Horizon's
// `Direction` order (`down, up, north, south, west, east`), so a face index maps
// straight onto the engine's direction.
//
// Upstream (`PartTypeImporterItem`, `PartTypeExporterItem`,
// `TunnelAspectWriteBuilders.Item.PROP_IMPORT/PROP_EXPORT`) has an importer move
// up to `PROP_RATE` items from the inventory on its face into the network's
// slotless item channel, and an exporter move up to `PROP_RATE` items from that
// channel into the inventory on its face. `PROPERTIES_RATESLOT` defaults the rate
// to 64, the channel to 0, the slot to -1 (any) and round-robin to off.

/// The six faces of a tunnel cable, in `Direction` order.
pub const FACE_COUNT: usize = 6;

/// Face names, in `Direction` order (the blockstate property names).
pub const FACE_NAMES: [&str; FACE_COUNT] = ["down", "up", "north", "south", "west", "east"];

/// The items one part moves in one tick: upstream's `PROPERTIES_RATESLOT`
/// default for `PROP_RATE` (`TunnelAspectWriteBuilders.java`, "64").
pub const ITEM_RATE: u32 = 64;

/// The millibuckets one fluid part moves in one tick: upstream's fluid
/// `PROPERTIES_RATE` default for `PROP_RATE`
/// (`TunnelAspectWriteBuilders.java`, "1000").
pub const FLUID_RATE: u32 = 1000;

/// The FE one energy part moves in one tick: upstream's energy aspect rate
/// default (`TunnelAspectWriteBuilders.Energy.PROPERTIES_RATE`, `PROP_RATE`
/// "1000").
pub const ENERGY_RATE: u32 = 1000;

/// The network energy channel's capacity. Upstream's energy network has no cap
/// of its own (`GeneralConfig.energyRateLimit` is `Integer.MAX_VALUE`), so the
/// saved int's own range is the cap here.
pub const NETWORK_ENERGY_CAPACITY: u32 = i32::MAX as u32;

/// How many stacks [`describe_store`] names before it stops listing with `…`.
const NAMED_STACKS: usize = 8;

/// The network channel a part's face target belongs to: the item channel
/// (`ITEMS`) or the fluid channel (`FLUIDS`). Only a part with a target can
/// report an error when that target is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// The item channel: the face target is an item inventory.
    Items,
    /// The fluid channel: the face target is a fluid tank.
    Fluids,
    /// The energy channel: the face target is an energy buffer.
    Energy,
}

/// A part installed on one face of a tunnel cable, by the value its blockstate
/// property holds. Upstream's cable block entity holds one part per face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    /// No part on this face.
    #[default]
    None,
    /// An Item Importer: pulls from the inventory behind its face into the store.
    ImporterItem,
    /// An Item Exporter: pushes the store into the inventory behind its face.
    ExporterItem,
    /// A Fluid Importer: pulls from the tank behind its face into the fluid channel.
    ImporterFluid,
    /// A Fluid Exporter: pushes the fluid channel into the tank behind its face.
    ExporterFluid,
    /// An Energy Importer: pulls FE from the energy buffer behind its face into
    /// the network's energy channel. Saved in the cable's block entity, not the
    /// block state (the state cap).
    ImporterEnergy,
    /// An Energy Exporter: pushes the network's energy channel into the energy
    /// buffer behind its face. Saved in the cable's block entity, not the block
    /// state (the state cap).
    ExporterEnergy,
    /// An Item Interface: attaches the item inventory behind its face to the
    /// network's item channel and exposes that channel to it.
    InterfaceItem,
    /// A Fluid Interface: attaches the fluid tank behind its face to the
    /// network's fluid channel and exposes that channel to it. Saved in the
    /// cable's block entity, not the block state (the state cap).
    InterfaceFluid,
    /// A Filtering Item Interface: attaches the inventory behind its face to
    /// the item channel through a filter, and exposes that channel to it
    /// filtered. Saved in the cable's block entity, not the block state (the
    /// state cap).
    InterfaceFilterItem,
    /// A Filtering Fluid Interface: attaches the tank behind its face to the
    /// fluid channel through a filter, and exposes that channel to it
    /// filtered. Saved in the cable's block entity, not the block state (the
    /// state cap).
    InterfaceFilterFluid,
    /// An Energy Interface: attaches the energy buffer behind its face to the
    /// network's energy channel and exposes that channel to it. Saved in the
    /// cable's block entity, not the block state (the state cap).
    InterfaceEnergy,
    /// A Filtering Energy Interface: attaches the energy buffer behind its
    /// face to the energy channel through a min/max range filter, and exposes
    /// that channel to it filtered. Saved in the cable's block entity, not the
    /// block state (the state cap).
    InterfaceFilterEnergy,
    /// A World Item Importer: picks dropped item entities off its face into the
    /// store. Saved in the cable's block entity, not the block state (a seventh
    /// state value on six faces would exceed the pin's 65,536-state cap).
    ImporterWorldItem,
    /// A World Item Exporter: drops the store's items into the world on its face.
    ExporterWorldItem,
    /// A World Block Importer: breaks the block on its face (with the dummy
    /// pickaxe) and takes its drops into the store. Saved in the cable's block
    /// entity, not the block state (the state cap).
    ImporterWorldBlock,
    /// A World Block Exporter: places the store's first block item on its face.
    /// Saved in the cable's block entity, not the block state (the state cap).
    ExporterWorldBlock,
    /// A World Fluid Importer: drains the fluid tank of the block on its face
    /// into the fluid channel. Saved in the cable's block entity, not the block
    /// state (the state cap).
    ImporterWorldFluid,
    /// A World Fluid Exporter: pours the fluid channel into the tank of the
    /// block on its face. Saved in the cable's block entity, not the block state
    /// (the state cap).
    ExporterWorldFluid,
    /// A World Energy Importer: drains the energy handler of the block on its
    /// face into the network's energy channel. Saved in the cable's block
    /// entity, not the block state (the state cap).
    ImporterWorldEnergy,
    /// A World Energy Exporter: fills the energy handler of the block on its
    /// face from the network's energy channel. Saved in the cable's block
    /// entity, not the block state (the state cap).
    ExporterWorldEnergy,
    /// A Player Simulator: attaches the inventory of the player it simulates
    /// to the network's item channel. Saved in the cable's block entity, not
    /// the block state (the state cap).
    PlayerSimulator,
}

impl Part {
    /// The part a blockstate property value names; `None` for an unknown value.
    pub fn from_name(name: &str) -> Option<Part> {
        match name {
            "none" => Some(Part::None),
            "importer_item" => Some(Part::ImporterItem),
            "exporter_item" => Some(Part::ExporterItem),
            "importer_fluid" => Some(Part::ImporterFluid),
            "exporter_fluid" => Some(Part::ExporterFluid),
            "importer_energy" => Some(Part::ImporterEnergy),
            "exporter_energy" => Some(Part::ExporterEnergy),
            "interface_item" => Some(Part::InterfaceItem),
            "interface_fluid" => Some(Part::InterfaceFluid),
            "interface_filter_item" => Some(Part::InterfaceFilterItem),
            "interface_filter_fluid" => Some(Part::InterfaceFilterFluid),
            "interface_energy" => Some(Part::InterfaceEnergy),
            "interface_filter_energy" => Some(Part::InterfaceFilterEnergy),
            "importer_world_item" => Some(Part::ImporterWorldItem),
            "exporter_world_item" => Some(Part::ExporterWorldItem),
            "importer_world_block" => Some(Part::ImporterWorldBlock),
            "exporter_world_block" => Some(Part::ExporterWorldBlock),
            "importer_world_fluid" => Some(Part::ImporterWorldFluid),
            "exporter_world_fluid" => Some(Part::ExporterWorldFluid),
            "importer_world_energy" => Some(Part::ImporterWorldEnergy),
            "exporter_world_energy" => Some(Part::ExporterWorldEnergy),
            "player_simulator" => Some(Part::PlayerSimulator),
            _ => None,
        }
    }

    /// The blockstate property value for this part.
    pub fn name(self) -> &'static str {
        match self {
            Part::None => "none",
            Part::ImporterItem => "importer_item",
            Part::ExporterItem => "exporter_item",
            Part::ImporterFluid => "importer_fluid",
            Part::ExporterFluid => "exporter_fluid",
            Part::ImporterEnergy => "importer_energy",
            Part::ExporterEnergy => "exporter_energy",
            Part::InterfaceItem => "interface_item",
            Part::InterfaceFluid => "interface_fluid",
            Part::InterfaceFilterItem => "interface_filter_item",
            Part::InterfaceFilterFluid => "interface_filter_fluid",
            Part::InterfaceEnergy => "interface_energy",
            Part::InterfaceFilterEnergy => "interface_filter_energy",
            Part::ImporterWorldItem => "importer_world_item",
            Part::ExporterWorldItem => "exporter_world_item",
            Part::ImporterWorldBlock => "importer_world_block",
            Part::ExporterWorldBlock => "exporter_world_block",
            Part::ImporterWorldFluid => "importer_world_fluid",
            Part::ExporterWorldFluid => "exporter_world_fluid",
            Part::ImporterWorldEnergy => "importer_world_energy",
            Part::ExporterWorldEnergy => "exporter_world_energy",
            Part::PlayerSimulator => "player_simulator",
        }
    }

    /// Whether this part moves items (as opposed to fluids).
    pub fn is_item(self) -> bool {
        matches!(
            self,
            Part::ImporterItem
                | Part::ExporterItem
                | Part::InterfaceItem
                | Part::InterfaceFilterItem
                | Part::ImporterWorldItem
                | Part::ExporterWorldItem
                | Part::ImporterWorldBlock
                | Part::ExporterWorldBlock
                | Part::PlayerSimulator
        )
    }

    /// Whether this part is one of the world parts, which the cable saves
    /// in its block entity instead of its block state (the state cap).
    pub fn is_world(self) -> bool {
        matches!(
            self,
            Part::ImporterWorldItem
                | Part::ExporterWorldItem
                | Part::ImporterWorldBlock
                | Part::ExporterWorldBlock
                | Part::ImporterWorldFluid
                | Part::ExporterWorldFluid
                | Part::ImporterWorldEnergy
                | Part::ExporterWorldEnergy
        )
    }

    /// Whether this part is saved in the cable's block entity rather than its
    /// block state: the world parts, the player simulator, the fluid interfaces,
    /// the energy parts and the energy interfaces (a seventh state value on six
    /// faces would exceed the pin's 65,536-state cap).
    pub fn is_saved(self) -> bool {
        self.is_world()
            || matches!(
                self,
                Part::PlayerSimulator
                    | Part::InterfaceFluid
                    | Part::InterfaceFilterItem
                    | Part::InterfaceFilterFluid
                    | Part::InterfaceEnergy
                    | Part::InterfaceFilterEnergy
                    | Part::ImporterEnergy
                    | Part::ExporterEnergy
            )
    }

    /// Whether this part moves fluids.
    pub fn is_fluid(self) -> bool {
        matches!(
            self,
            Part::ImporterFluid
                | Part::ExporterFluid
                | Part::ImporterWorldFluid
                | Part::ExporterWorldFluid
                | Part::InterfaceFluid
                | Part::InterfaceFilterFluid
        )
    }

    /// Whether this part is one of the filtering interfaces: the ones whose
    /// saved filter belongs to the part on the face.
    pub fn is_filtering_interface(self) -> bool {
        matches!(
            self,
            Part::InterfaceFilterItem | Part::InterfaceFilterFluid | Part::InterfaceFilterEnergy
        )
    }

    /// The channel of the container this part acts on through its face, or
    /// `None` for a part that does not need one (the world parts act on the
    /// level, the simulator on a player, `none` has no part).
    ///
    /// Upstream's write aspects add an error to their part state when the
    /// target cannot be resolved (`IPartStateWriter::addError`), which the
    /// part's `error` model shows; at this pin that maps to a container part
    /// whose face has no handler on its channel.
    pub fn target_channel(self) -> Option<Channel> {
        match self {
            Part::ImporterItem
            | Part::ExporterItem
            | Part::InterfaceItem
            | Part::InterfaceFilterItem => Some(Channel::Items),
            Part::ImporterFluid
            | Part::ExporterFluid
            | Part::InterfaceFluid
            | Part::InterfaceFilterFluid => Some(Channel::Fluids),
            Part::ImporterEnergy | Part::ExporterEnergy => Some(Channel::Energy),
            Part::InterfaceEnergy | Part::InterfaceFilterEnergy => Some(Channel::Energy),
            Part::ImporterWorldEnergy | Part::ExporterWorldEnergy => Some(Channel::Energy),
            _ => None,
        }
    }

    /// The item that places this part (upstream's `IPartType::getItem`), or
    /// `None` for `none` (an empty face).
    pub fn item(self) -> Option<String> {
        if self == Part::None {
            return None;
        }
        Some(format!("integratedtunnels:part_{}", self.name()))
    }

    /// The part an item id places, or `None` for another item (the dummy
    /// pickaxe and other mods' items included).
    pub fn from_item(item: &str) -> Option<Part> {
        let name = item.strip_prefix("integratedtunnels:part_")?;
        let part = Part::from_name(name)?;
        (part != Part::None).then_some(part)
    }
}

/// The six part slots of one cable, in [`FACE_NAMES`] order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartSet([Part; FACE_COUNT]);

impl PartSet {
    /// No parts on any face.
    pub fn new() -> PartSet {
        PartSet::default()
    }

    /// The part on `face`, or `None` for an out-of-range face.
    pub fn get(self, face: usize) -> Option<Part> {
        self.0.get(face).copied()
    }

    /// The same cable with `part` on `face` (out-of-range faces are ignored).
    pub fn with(self, face: usize, part: Part) -> PartSet {
        let mut slots = self.0;
        if let Some(slot) = slots.get_mut(face) {
            *slot = part;
        }
        PartSet(slots)
    }

    /// Whether any face carries any part.
    pub fn has_part(self) -> bool {
        self.0.iter().any(|part| *part != Part::None)
    }

    /// The faces carrying `part`, in face order.
    pub fn faces(self, part: Part) -> impl Iterator<Item = usize> {
        self.0
            .into_iter()
            .enumerate()
            .filter(move |(_, slot)| *slot == part)
            .map(|(face, _)| face)
    }
}

/// The cable's parts with the block entity's saved parts on the faces the
/// block state leaves `none`: a part carried by the state wins over a saved
/// one (the world parts are saved in the block entity, not the state).
pub fn with_saved_parts(parts: PartSet, saved: PartSet) -> PartSet {
    let mut effective = parts;
    for face in 0..FACE_COUNT {
        if effective.get(face) == Some(Part::None)
            && let Some(part) = saved.get(face)
        {
            effective = effective.with(face, part);
        }
    }
    effective
}

/// A part's status, as upstream's `PartStateWriterBase` reports it: active while
/// the part has work on the network, error while its target cannot be resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Inactive,
    Active,
    Error,
}

impl Status {
    /// The blockstate property value.
    pub fn name(self) -> &'static str {
        match self {
            Status::Inactive => "inactive",
            Status::Active => "active",
            Status::Error => "error",
        }
    }
}

/// A block position in the level.
pub type Pos = [i32; 3];

/// The direction offset of `face` in [`FACE_NAMES`] order.
pub fn face_normal(face: usize) -> [i32; 3] {
    match face {
        0 => [0, -1, 0],
        1 => [0, 1, 0],
        2 => [0, 0, -1],
        3 => [0, 0, 1],
        4 => [-1, 0, 0],
        _ => [1, 0, 0],
    }
}

/// The face whose normal is `normal`, or `None` for a zero/unknown normal.
pub fn face_of_normal(normal: [i32; 3]) -> Option<usize> {
    (0..FACE_COUNT).find(|&face| face_normal(face) == normal)
}

/// The face opposite `face` (the side of the neighbouring block that faces back).
pub fn opposite(face: usize) -> usize {
    match face {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 2,
        4 => 5,
        _ => 4,
    }
}

/// The six positions touching `pos`, in [`FACE_NAMES`] order.
pub fn neighbours(pos: Pos) -> [Pos; FACE_COUNT] {
    std::array::from_fn(|face| {
        let [dx, dy, dz] = face_normal(face);
        [pos[0] + dx, pos[1] + dy, pos[2] + dz]
    })
}

/// The connected cable set starting at `start`: `is_cable` decides whether a
/// position joins it, and at most `limit` positions are collected (upstream's
/// network has no size limit; a runaway build must not stall the level tick).
pub fn collect_network(
    start: Pos,
    mut is_cable: impl FnMut(Pos) -> bool,
    limit: usize,
) -> Vec<Pos> {
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::new();
    seen.insert(start);
    queue.push_back(start);
    let mut out = Vec::new();
    while let Some(pos) = queue.pop_front() {
        if out.len() >= limit {
            break;
        }
        out.push(pos);
        for next in neighbours(pos) {
            if seen.len() >= limit {
                break;
            }
            if seen.insert(next) && is_cable(next) {
                queue.push_back(next);
            }
        }
    }
    out
}

/// The cable a network's item store lives on: the lowest position, so every
/// cable of one network agrees on it without extra state.
pub fn root(network: &[Pos]) -> Option<Pos> {
    network.iter().min().copied()
}

/// One stored stack: an item id, the state that tells two stacks of the same
/// item apart (the glue's item-data payload; `()` when the port stores none),
/// and how many of it the network holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack<D = ()> {
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// A network's slotless item store (upstream's
/// `IPositionedAddonsNetworkIngredients` channel): one entry per item id **and
/// state**, in the order the items first arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store<D = ()> {
    entries: Vec<Stack<D>>,
}

impl<D> Default for Store<D> {
    fn default() -> Store<D> {
        Store {
            entries: Vec::new(),
        }
    }
}

impl<D> Store<D> {
    /// An empty store.
    pub fn new() -> Store<D> {
        Store::default()
    }

    /// The stored stacks, in the order the items first arrived.
    pub fn entries(&self) -> &[Stack<D>] {
        &self.entries
    }

    /// How many items the store holds in total.
    pub fn total(&self) -> u32 {
        self.entries.iter().map(|stack| stack.count).sum()
    }

    /// Whether the store holds nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<D: Clone + PartialEq> Store<D> {
    /// Adds `count` of `item` in state `state`, merging into the entry that
    /// item and state already have (its place in the order stays); answers the
    /// entry's new total.
    pub fn add(&mut self, item: &str, state: D, count: u32) -> u32 {
        if let Some(stack) = self
            .entries
            .iter_mut()
            .find(|stack| stack.item == item && stack.state == state)
        {
            stack.count = stack.count.saturating_add(count);
            return stack.count;
        }
        self.entries.push(Stack {
            item: item.to_owned(),
            state,
            count,
        });
        count
    }

    /// Removes up to `count` of `item` in state `state`; answers how many were
    /// removed. An entry that reaches zero is dropped.
    pub fn remove(&mut self, item: &str, state: &D, count: u32) -> u32 {
        let Some(index) = self
            .entries
            .iter()
            .position(|stack| stack.item == item && stack.state == *state)
        else {
            return 0;
        };
        let taken = count.min(self.entries[index].count);
        self.entries[index].count -= taken;
        if self.entries[index].count == 0 {
            self.entries.remove(index);
        }
        taken
    }
}

/// A slot of the container behind a part's face, as the engine reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotView<D = ()> {
    /// The slot's number, for the engine's extract helper.
    pub slot: usize,
    /// The item in it.
    pub item: String,
    /// The state of the stack in it (the glue's item-data payload).
    pub state: D,
    /// How many.
    pub count: u32,
    /// Whether this side may take from it.
    pub can_take: bool,
}

/// The move one importer makes this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportMove<D = ()> {
    pub slot: usize,
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// The move one exporter makes this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportMove<D = ()> {
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// What an importer takes this tick: the first slot the side may take from, up
/// to `rate` items (upstream takes from the first matching slot, `PROP_SLOT`
/// -1, no round-robin).
pub fn plan_import<D: Clone>(slots: &[SlotView<D>], rate: u32) -> Option<ImportMove<D>> {
    if rate == 0 {
        return None;
    }
    let slot = slots.iter().find(|slot| slot.can_take && slot.count > 0)?;
    Some(ImportMove {
        slot: slot.slot,
        item: slot.item.clone(),
        state: slot.state.clone(),
        count: slot.count.min(rate),
    })
}

/// Records items the engine actually took from the source container; answers the
/// store's total for that item and state.
pub fn commit_import<D: Clone + PartialEq>(store: &mut Store<D>, moved: &ImportMove<D>) -> u32 {
    store.add(&moved.item, moved.state.clone(), moved.count)
}

/// What an exporter pushes this tick: the store's first stack, up to `rate`.
pub fn plan_export<D: Clone>(store: &Store<D>, rate: u32) -> Option<ExportMove<D>> {
    if rate == 0 {
        return None;
    }
    let stack = store.entries().first()?;
    Some(ExportMove {
        item: stack.item.clone(),
        state: stack.state.clone(),
        count: stack.count.min(rate),
    })
}

/// Records what the destination accepted; answers how many items left the store.
pub fn commit_export<D: Clone + PartialEq>(
    store: &mut Store<D>,
    moved: &ExportMove<D>,
    inserted: u32,
) -> u32 {
    store.remove(&moved.item, &moved.state, inserted.min(moved.count))
}

/// One dropped item entity inside a part face's block, as the glue reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityItemView<D = ()> {
    /// The glue's index of the entity handle.
    pub entity: usize,
    /// The item it carries.
    pub item: String,
    /// The stack's state (the glue's item-data payload).
    pub state: D,
    /// How many.
    pub count: u32,
}

/// The item entity a world item importer takes from this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldImport<D = ()> {
    /// The glue's index of the entity handle.
    pub entity: usize,
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// What a world item importer takes this tick: the first item entity on its
/// face holding items, up to `rate` (upstream splits the first `ItemEntity`).
pub fn plan_world_import<D: Clone>(
    entities: &[EntityItemView<D>],
    rate: u32,
) -> Option<WorldImport<D>> {
    if rate == 0 {
        return None;
    }
    let entity = entities.iter().find(|entity| entity.count > 0)?;
    Some(WorldImport {
        entity: entity.entity,
        item: entity.item.clone(),
        state: entity.state.clone(),
        count: entity.count.min(rate),
    })
}

/// Records items taken from the world; answers the store's total for them.
pub fn commit_world_import<D: Clone + PartialEq>(
    store: &mut Store<D>,
    moved: &WorldImport<D>,
) -> u32 {
    store.add(&moved.item, moved.state.clone(), moved.count)
}

/// Records a world export: the store gives the items up only when the item
/// entity was actually spawned.
pub fn commit_world_export<D: Clone + PartialEq>(
    store: &mut Store<D>,
    moved: &ExportMove<D>,
    spawned: bool,
) -> u32 {
    if spawned {
        store.remove(&moved.item, &moved.state, moved.count)
    } else {
        0
    }
}

/// One stack a broken block dropped, as the glue reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockDrop<D = ()> {
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// What a world block importer moves this tick: every stack the broken block
/// dropped, in the order the game rolled them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldBlockImport<D = ()> {
    pub drops: Vec<BlockDrop<D>>,
}

/// What a world block importer takes this tick: every non-empty drop stack,
/// each capped at `rate` (the part's matcher quantity). Upstream extracts the
/// whole drop list of the block it broke through a rate-bounded matcher, so a
/// block's drops are drained, not one stack per tick.
pub fn plan_world_block_import<D: Clone>(
    drops: &[BlockDrop<D>],
    rate: u32,
) -> Option<WorldBlockImport<D>> {
    if rate == 0 {
        return None;
    }
    let drops: Vec<BlockDrop<D>> = drops
        .iter()
        .filter(|drop| drop.count > 0)
        .map(|drop| BlockDrop {
            item: drop.item.clone(),
            state: drop.state.clone(),
            count: drop.count.min(rate),
        })
        .collect();
    if drops.is_empty() {
        None
    } else {
        Some(WorldBlockImport { drops })
    }
}

/// Records a broken block's drops in the store; answers how many items entered
/// it.
pub fn commit_world_block_import<D: Clone + PartialEq>(
    store: &mut Store<D>,
    moved: &WorldBlockImport<D>,
) -> u32 {
    let mut total = 0;
    for drop in &moved.drops {
        store.add(&drop.item, drop.state.clone(), drop.count);
        total += drop.count;
    }
    total
}

/// The store's first stack, as a world block exporter sees it: what it would
/// place, and whether the port can place it (a block item, and no components
/// the placement cannot carry over).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockTarget<D = ()> {
    pub item: String,
    pub state: D,
    pub placeable: bool,
}

/// The one block a world block exporter places this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockPlacement<D = ()> {
    pub item: String,
    pub state: D,
}

/// What a world block exporter places this tick: its first stack, when that is
/// a placeable block item. Upstream's block wrapper places exactly one block
/// per insertion and refuses every other stack, so this moves one item, and a
/// non-block stack at the front refuses the tick rather than being skipped.
pub fn plan_world_block_export<D: Clone>(targets: &[BlockTarget<D>]) -> Option<BlockPlacement<D>> {
    let target = targets.first()?;
    if !target.placeable {
        return None;
    }
    Some(BlockPlacement {
        item: target.item.clone(),
        state: target.state.clone(),
    })
}

/// Records a world block export: the store gives one item up only when the
/// block was placed.
pub fn commit_world_block_export<D: Clone + PartialEq>(
    store: &mut Store<D>,
    moved: &BlockPlacement<D>,
    placed: bool,
) -> u32 {
    if placed {
        store.remove(&moved.item, &moved.state, 1)
    } else {
        0
    }
}

/// The main-inventory slots of a player: vanilla's 36 (`Inventory` slots 0 to
/// 35). The pin numbers 36 to 42 for equipment (feet to saddle), which a
/// network does not move items through.
pub const PLAYER_SLOTS: u32 = 36;

/// One non-empty slot of a simulated player's inventory, as the glue reads it
/// (`player_inventory_slots`' numbers).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerSlot<D = ()> {
    /// The `Inventory` slot number.
    pub slot: u32,
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// What the network puts into the simulated player's inventory this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerFill<D = ()> {
    pub slot: u32,
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// What an exporter takes out of the simulated player's inventory this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerTake<D = ()> {
    pub slot: u32,
    pub item: String,
    pub state: D,
    pub count: u32,
}

/// What the network puts into the simulated player's inventory this tick: the
/// store's first stack into the player's first free main-inventory slot, up to
/// `rate`. Upstream exposes the network's items as extra slots of the simulated
/// player while a click runs (`NetworkPlayerInventory`); a free slot is where
/// nothing of the player's own can be overwritten.
pub fn plan_player_fill<D: Clone>(
    store: &Store<D>,
    slots: &[PlayerSlot<D>],
    rate: u32,
) -> Option<PlayerFill<D>> {
    if rate == 0 {
        return None;
    }
    let stack = store.entries().first()?;
    let slot = (0..PLAYER_SLOTS).find(|slot| slots.iter().all(|held| held.slot != *slot))?;
    Some(PlayerFill {
        slot,
        item: stack.item.clone(),
        state: stack.state.clone(),
        count: stack.count.min(rate),
    })
}

/// Records what the player's inventory accepted: the store gives the items up
/// only when the slot write succeeded.
pub fn commit_player_fill<D: Clone + PartialEq>(
    store: &mut Store<D>,
    filled: &PlayerFill<D>,
    written: bool,
) -> u32 {
    if written {
        store.remove(&filled.item, &filled.state, filled.count)
    } else {
        0
    }
}

/// What an exporter takes out of the simulated player's inventory this tick:
/// the first non-empty slot, up to `rate` (upstream returns the simulated
/// player's inventory to the network after a click).
pub fn plan_player_take<D: Clone>(slots: &[PlayerSlot<D>], rate: u32) -> Option<PlayerTake<D>> {
    if rate == 0 {
        return None;
    }
    let slot = slots.iter().find(|slot| slot.count > 0)?;
    Some(PlayerTake {
        slot: slot.slot,
        item: slot.item.clone(),
        state: slot.state.clone(),
        count: slot.count.min(rate),
    })
}

/// The slot left after `accepted` items left it: `None` when it empties.
pub fn after_take<D: Clone>(slot: &PlayerSlot<D>, accepted: u32) -> Option<PlayerSlot<D>> {
    let left = slot.count.saturating_sub(accepted);
    if left == 0 {
        return None;
    }
    Some(PlayerSlot {
        slot: slot.slot,
        item: slot.item.clone(),
        state: slot.state.clone(),
        count: left,
    })
}

/// The simulated player's inventory as a store, for the readout: one entry per
/// item and state, merged as the store merges.
pub fn player_store<D: Clone + PartialEq>(slots: &[PlayerSlot<D>]) -> Store<D> {
    let mut store = Store::new();
    for slot in slots {
        store.add(&slot.item, slot.state.clone(), slot.count);
    }
    store
}

/// A tank of the fluid handler behind a part's face, as the engine reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TankView {
    /// The tank's number, for the engine's extract helper.
    pub tank: usize,
    /// The fluid in it.
    pub fluid: String,
    /// How many millibuckets.
    pub amount: u32,
}

/// The fluid move one importer makes this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidImport {
    /// The tank's number, for the engine's extract helper.
    pub tank: usize,
    pub fluid: String,
    pub amount: u32,
}

/// The fluid move one exporter makes this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidExport {
    pub fluid: String,
    pub amount: u32,
}

/// One stored fluid: an id and how many millibuckets of it the network holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidEntry {
    pub fluid: String,
    pub amount: u32,
}

/// A network's slotless fluid channel (upstream's fluid
/// `IPositionedAddonsNetworkIngredients` channel): one entry per fluid id, in the
/// order the fluids first arrived, beside the item [`Store`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fluids {
    entries: Vec<FluidEntry>,
}

impl Fluids {
    /// An empty channel.
    pub fn new() -> Fluids {
        Fluids::default()
    }

    /// The stored fluids, in the order they first arrived.
    pub fn entries(&self) -> &[FluidEntry] {
        &self.entries
    }

    /// How many millibuckets the channel holds in total.
    pub fn total(&self) -> u32 {
        self.entries.iter().map(|entry| entry.amount).sum()
    }

    /// Whether the channel holds nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Adds `amount` millibuckets of `fluid`, merging into the entry that fluid
    /// already has (its place in the order stays); answers the fluid's new total.
    pub fn add(&mut self, fluid: &str, amount: u32) -> u32 {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.fluid == fluid) {
            entry.amount = entry.amount.saturating_add(amount);
            return entry.amount;
        }
        self.entries.push(FluidEntry {
            fluid: fluid.to_owned(),
            amount,
        });
        amount
    }

    /// Removes up to `amount` millibuckets of `fluid`; answers how many were
    /// removed. An entry that reaches zero is dropped.
    pub fn remove(&mut self, fluid: &str, amount: u32) -> u32 {
        let Some(index) = self.entries.iter().position(|entry| entry.fluid == fluid) else {
            return 0;
        };
        let taken = amount.min(self.entries[index].amount);
        self.entries[index].amount -= taken;
        if self.entries[index].amount == 0 {
            self.entries.remove(index);
        }
        taken
    }
}

/// What a fluid importer takes this tick: the first tank holding fluid, up to
/// `rate` millibuckets (upstream's `PROPERTIES_RATE` has no slot property, so the
/// first non-empty tank is the one its handler names).
pub fn plan_fluid_import(tanks: &[TankView], rate: u32) -> Option<FluidImport> {
    if rate == 0 {
        return None;
    }
    let tank = tanks.iter().find(|tank| tank.amount > 0)?;
    Some(FluidImport {
        tank: tank.tank,
        fluid: tank.fluid.clone(),
        amount: tank.amount.min(rate),
    })
}

/// Records fluid the engine actually took from the tank; answers the channel's
/// total for that fluid.
pub fn commit_fluid_import(fluids: &mut Fluids, moved: &FluidImport) -> u32 {
    fluids.add(&moved.fluid, moved.amount)
}

/// What a fluid exporter pushes this tick: the channel's first fluid, up to
/// `rate` millibuckets.
pub fn plan_fluid_export(fluids: &Fluids, rate: u32) -> Option<FluidExport> {
    if rate == 0 {
        return None;
    }
    let entry = fluids.entries().first()?;
    Some(FluidExport {
        fluid: entry.fluid.clone(),
        amount: entry.amount.min(rate),
    })
}

/// Records what the destination accepted; answers how many millibuckets left the
/// channel.
pub fn commit_fluid_export(fluids: &mut Fluids, moved: &FluidExport, inserted: u32) -> u32 {
    fluids.remove(&moved.fluid, inserted.min(moved.amount))
}

/// The FE one move may carry: what the source holds, the room the destination
/// has and the part's rate, whichever is least (upstream moves
/// `min(source, rate)` and the destination's handler clamps the rest). A
/// destination already over its capacity takes nothing, never a negative.
pub fn plan_energy_move(from: u32, to: u32, to_capacity: u32, rate: u32) -> u32 {
    from.min(to_capacity.saturating_sub(to)).min(rate)
}

/// The FE a buffer holds, as the `/integratedtunnels info` line names it.
pub fn describe_energy(energy: u32) -> String {
    format!("{energy} FE")
}

/// A filtering energy interface's filter: the min/max range an amount must fall
/// in. Upstream's energy filter is a boolean predicate over the energy value
/// (`TunnelAspects.Write.EnergyFilter.BOOLEAN_SET_FILTER`); with no variable
/// layer in this port, a range is the shape that predicate takes here, held as
/// two ints in the cable's block entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyFilter {
    /// The lowest amount it passes.
    pub min: u32,
    /// The highest amount it passes.
    pub max: u32,
}

impl EnergyFilter {
    /// No filter: every amount passes.
    pub const ANY: EnergyFilter = EnergyFilter {
        min: 0,
        max: u32::MAX,
    };

    /// A range from `min` to `max` (a reversed range passes nothing).
    pub fn new(min: u32, max: u32) -> EnergyFilter {
        EnergyFilter { min, max }
    }

    /// Whether `amount` falls in the range.
    pub fn passes(self, amount: u32) -> bool {
        (self.min..=self.max).contains(&amount)
    }
}

impl Default for EnergyFilter {
    fn default() -> EnergyFilter {
        EnergyFilter::ANY
    }
}

/// Parses a command's energy filter text, `<min>:<max>`; `None` for anything
/// else (a missing side, a non-number, an extra colon or a reversed range).
pub fn parse_energy_filter(text: &str) -> Option<EnergyFilter> {
    let (min, max) = text.split_once(':')?;
    let min: u32 = min.parse().ok()?;
    let max: u32 = max.parse().ok()?;
    (min <= max).then_some(EnergyFilter::new(min, max))
}

/// The range as the command and readout print it, e.g. `6000..7000`.
pub fn describe_energy_filter(filter: EnergyFilter) -> String {
    format!("{}..{}", filter.min, filter.max)
}

/// The FE one filtered position move may carry: like [`plan_energy_move`], but
/// nothing when the source's amount is outside the filter's range.
pub fn plan_filtered_energy_move(
    from: u32,
    to: u32,
    to_capacity: u32,
    rate: u32,
    filter: EnergyFilter,
) -> u32 {
    if !filter.passes(from) {
        return 0;
    }
    plan_energy_move(from, to, to_capacity, rate)
}

/// The FE a filtered energy handler accepts on insert: the destination's room,
/// when the amount that would move passes the filter.
pub fn plan_filtered_energy_insert(
    channel: u32,
    capacity: u32,
    want: u32,
    filter: EnergyFilter,
) -> u32 {
    let accepted = want.min(capacity.saturating_sub(channel));
    if filter.passes(accepted) { accepted } else { 0 }
}

/// The FE a filtered energy handler gives on extract: what the channel holds,
/// when the amount that would leave passes the filter.
pub fn plan_filtered_energy_extract(channel: u32, want: u32, filter: EnergyFilter) -> u32 {
    let taken = want.min(channel);
    if filter.passes(taken) { taken } else { 0 }
}

/// A cable's part status, as upstream's `PartStateWriterBase` reports it: active
/// while a part of the cable has work on its own channel — an item part while the
/// network holds items, a fluid part while it holds fluid, an energy part while
/// it holds FE.
pub fn status_for<D>(parts: PartSet, items: &Store<D>, fluids: &Fluids, energy: u32) -> Status {
    let item_part = parts.faces(Part::ImporterItem).next().is_some()
        || parts.faces(Part::ExporterItem).next().is_some()
        || parts.faces(Part::InterfaceItem).next().is_some()
        || parts.faces(Part::InterfaceFilterItem).next().is_some()
        || parts.faces(Part::ImporterWorldItem).next().is_some()
        || parts.faces(Part::ExporterWorldItem).next().is_some()
        || parts.faces(Part::ImporterWorldBlock).next().is_some()
        || parts.faces(Part::ExporterWorldBlock).next().is_some()
        || parts.faces(Part::PlayerSimulator).next().is_some();
    let fluid_part = parts.faces(Part::ImporterFluid).next().is_some()
        || parts.faces(Part::ExporterFluid).next().is_some()
        || parts.faces(Part::InterfaceFluid).next().is_some()
        || parts.faces(Part::InterfaceFilterFluid).next().is_some()
        || parts.faces(Part::ImporterWorldFluid).next().is_some()
        || parts.faces(Part::ExporterWorldFluid).next().is_some();
    let energy_part = parts.faces(Part::ImporterEnergy).next().is_some()
        || parts.faces(Part::ExporterEnergy).next().is_some()
        || parts.faces(Part::ImporterWorldEnergy).next().is_some()
        || parts.faces(Part::ExporterWorldEnergy).next().is_some()
        || parts.faces(Part::InterfaceEnergy).next().is_some()
        || parts.faces(Part::InterfaceFilterEnergy).next().is_some();
    let item_work = item_part && !items.is_empty();
    let fluid_work = fluid_part && !fluids.is_empty();
    let energy_work = energy_part && energy > 0;
    if item_work || fluid_work || energy_work {
        Status::Active
    } else {
        Status::Inactive
    }
}

/// A cable's part status with each face's target resolved: a container part
/// ([`Part::target_channel`]) whose face has no handler on its channel is an
/// error, and the error wins over the channel rule (the part cannot do its
/// work whatever the store holds). `present[face]` says whether the block behind
/// that face answers the part's channel.
pub fn status_with_targets<D>(
    parts: PartSet,
    items: &Store<D>,
    fluids: &Fluids,
    energy: u32,
    present: &[bool; FACE_COUNT],
) -> Status {
    let invalid = (0..FACE_COUNT).any(|face| {
        let part = parts.get(face).unwrap_or(Part::None);
        part.target_channel().is_some() && !present[face]
    });
    if invalid {
        return Status::Error;
    }
    status_for(parts, items, fluids, energy)
}

/// What a removed part gives back: its item, except for a creative player
/// (upstream `PartContainerDefault.removePart` drops the main element only
/// outside creative).
pub fn removed_part_item(part: Part, creative: bool) -> Option<String> {
    if creative { None } else { part.item() }
}

/// The rows of a part's settings menu: three rows of nine slots, the standard
/// chest menu `ServerPlayer.openMenu` opens (upstream's part screen is a custom
/// container; this pin's stamped menu surface is the chest menu plus
/// [`MenuRef`](mod_api::MenuRef) slots). Three rows keep the player inventory at
/// its usual place, which the click coordinates are laid out from.
pub const SETTINGS_MENU_ROWS: u8 = 3;

/// The settings-menu slot that shows a filtering interface's filter.
pub const FILTER_MENU_SLOT: usize = 0;

/// Vanilla's `ClickType.PICKUP` id, the only click the settings menu executes
/// (the pin's menus move nothing themselves: the mod does, as enderstorage's
/// pouch menu does).
pub const CLICK_PICKUP: i32 = 0;

impl Part {
    /// The name a player sees for this part (upstream's
    /// `IPartType::getTranslationKey`, the jar's English names).
    pub fn display_name(self) -> &'static str {
        match self {
            Part::None => "None",
            Part::ImporterItem => "Item Importer",
            Part::ExporterItem => "Item Exporter",
            Part::ImporterFluid => "Fluid Importer",
            Part::ExporterFluid => "Fluid Exporter",
            Part::ImporterEnergy => "Energy Importer",
            Part::ExporterEnergy => "Energy Exporter",
            Part::InterfaceItem => "Item Interface",
            Part::InterfaceFluid => "Fluid Interface",
            Part::InterfaceFilterItem => "Filtering Item Interface",
            Part::InterfaceFilterFluid => "Filtering Fluid Interface",
            Part::InterfaceEnergy => "Energy Interface",
            Part::InterfaceFilterEnergy => "Filtering Energy Interface",
            Part::ImporterWorldItem => "World Item Importer",
            Part::ExporterWorldItem => "World Item Exporter",
            Part::ImporterWorldBlock => "World Block Importer",
            Part::ExporterWorldBlock => "World Block Exporter",
            Part::ImporterWorldFluid => "World Fluid Importer",
            Part::ExporterWorldFluid => "World Fluid Exporter",
            Part::ImporterWorldEnergy => "World Energy Importer",
            Part::ExporterWorldEnergy => "World Energy Exporter",
            Part::PlayerSimulator => "Player Simulator",
        }
    }
}

/// The title of a part's settings menu: the part's name and the cable face it
/// sits on, e.g. `Item Importer (west)`.
pub fn settings_title(part: Part, face: usize) -> String {
    let side = FACE_NAMES.get(face).copied().unwrap_or("?");
    format!("{} ({side})", part.display_name())
}

/// What one slot of the settings menu shows, as the menu reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuBacking {
    /// One of the menu's own slots, by index.
    Native(usize),
    /// One of the player's inventory slots, by `ENTITY_ITEMS` index.
    Player(usize),
    /// No slot the menu can act on.
    Other,
}

/// What a settings-menu slot is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSlot {
    /// A filtering item interface's filter.
    Filter,
    /// A player inventory slot a click may move items in.
    Player,
    /// Any other slot: a click moves nothing.
    Other,
}

/// The role of one settings-menu slot. Only the item filtering interface has a
/// filter slot (a fluid filter is a fluid id, which an item-stack slot cannot
/// show: the fluid variant keeps the `/integratedtunnels filter` command), and
/// only the player's inventory slots move items.
pub fn settings_slot(part: Part, backing: MenuBacking) -> SettingsSlot {
    match backing {
        MenuBacking::Native(index)
            if index == FILTER_MENU_SLOT && part == Part::InterfaceFilterItem =>
        {
            SettingsSlot::Filter
        }
        MenuBacking::Player(_) => SettingsSlot::Player,
        _ => SettingsSlot::Other,
    }
}

/// What one click in a part's settings menu does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsClick {
    /// Nothing moves.
    Nothing,
    /// Set the filter to this item id, or clear it (`None`).
    SetFilter(Option<String>),
    /// Take `amount` of the clicked slot's stack onto the cursor.
    Take { amount: u32 },
    /// Put `amount` of the cursor into the clicked slot.
    Place { amount: u32 },
    /// Exchange the clicked slot's stack with the cursor's.
    Swap,
}

/// Decide one click in a part's settings menu. `slot` and `cursor` are the
/// clicked slot's and the carried stack's shapes; `right` is the mouse button,
/// `mode` the vanilla click type and `max_stack` the clicked item's stack size.
///
/// The rules are vanilla's for a player inventory slot (a pickup click takes,
/// places, merges or swaps) and a settings rule for the filter slot: the cursor
/// item becomes the filter, an empty cursor clears it, and nothing is moved out
/// of the slot (it shows the filter, it does not store it). Every other slot and
/// click type moves nothing, so nothing a player carries can enter a menu slot
/// this mod does not read.
pub fn plan_settings_click(
    slot: SettingsSlot,
    slot_stack: Option<&Stack<()>>,
    cursor: Option<&Stack<()>>,
    right: bool,
    mode: i32,
    max_stack: u32,
) -> SettingsClick {
    if mode != CLICK_PICKUP {
        return SettingsClick::Nothing;
    }
    match slot {
        SettingsSlot::Filter => {
            SettingsClick::SetFilter(cursor.map(|carried| carried.item.clone()))
        }
        SettingsSlot::Player => match (slot_stack, cursor) {
            (Some(held), None) => SettingsClick::Take {
                amount: if right {
                    held.count.div_ceil(2)
                } else {
                    held.count
                },
            },
            (None, Some(carried)) => SettingsClick::Place {
                amount: if right { 1 } else { carried.count },
            },
            (Some(held), Some(carried)) if held.item == carried.item => {
                let room = max_stack.saturating_sub(held.count);
                SettingsClick::Place {
                    amount: (if right { 1 } else { room }).min(carried.count),
                }
            }
            (Some(_), Some(_)) => SettingsClick::Swap,
            (None, None) => SettingsClick::Nothing,
        },
        SettingsSlot::Other => SettingsClick::Nothing,
    }
}

/// The fluid channel as the `/integratedtunnels info` readout prints it, e.g.
/// `2 stacks, 1500 mB (minecraft:water x1000 mB, minecraft:lava x500 mB)`;
/// at most eight fluids are named, then `, …`.
pub fn describe_fluids(fluids: &Fluids) -> String {
    let stacks = fluids.entries().len();
    if stacks == 0 {
        return "0 mB".to_owned();
    }
    let named = fluids
        .entries()
        .iter()
        .take(NAMED_STACKS)
        .map(|entry| format!("{} x{} mB", entry.fluid, entry.amount))
        .collect::<Vec<_>>()
        .join(", ");
    let more = if stacks > NAMED_STACKS { ", …" } else { "" };
    let stack_word = if stacks == 1 { "stack" } else { "stacks" };
    format!(
        "{stacks} {stack_word}, {} mB ({named}{more})",
        fluids.total()
    )
}

/// How the readout names a stored stack's state. The empty state names nothing;
/// a port with a payload (the component patch) prints it beside the count.
pub trait Describe {
    /// The state's readout text, or `None` when there is nothing to name.
    fn describe(&self) -> Option<String>;
}

impl Describe for () {
    fn describe(&self) -> Option<String> {
        None
    }
}

/// The largest count one store entry can be saved with: the root cable's block
/// entity keeps counts as NBT ints, and an interface offers that per slot so a
/// network never reads as full to the inventory on its face.
pub const STORE_COUNT_LIMIT: u32 = i32::MAX as u32;

/// The slot count an interface's handler shows the inventory on its face: one
/// per stored stack **the filter passes**, and one empty slot when none passes,
/// so an insert still has a slot the game can put it in (the game's hopper
/// refuses a handler whose every listed slot is full).
pub fn filtered_slots<D>(store: &Store<D>, filter: Option<&str>) -> usize {
    store
        .entries()
        .iter()
        .filter(|stack| filter_matches(filter, &stack.item))
        .count()
        .max(1)
}

/// The stored stack a filtered interface slot names, or `None` for the empty
/// slot: `slot` indexes the entries the filter passes, in store order.
pub fn filtered_stack<'a, D>(
    store: &'a Store<D>,
    slot: usize,
    filter: Option<&str>,
) -> Option<&'a Stack<D>> {
    store
        .entries()
        .iter()
        .filter(|stack| filter_matches(filter, &stack.item))
        .nth(slot)
}

/// Whether `item` passes a filter: no filter allows everything, and a filter
/// allows exactly its own item id (upstream's default item predicate checks the
/// item, not the stack's NBT: `PROP_CHECK_NBT` defaults to false).
pub fn filter_matches(filter: Option<&str>, item: &str) -> bool {
    filter.is_none_or(|wanted| wanted == item)
}

/// The tank count a fluid interface's handler shows the tank on its face: one
/// per stored fluid, and one empty tank when the channel holds nothing, so an
/// insert still has a tank the game can put it in (the fluid counterpart of
/// [`interface_slots`]).
pub fn interface_fluid_tanks(fluids: &Fluids) -> usize {
    fluids.entries().len().max(1)
}

/// The stored fluid an interface tank names, or `None` for the empty tank.
pub fn interface_fluid(fluids: &Fluids, tank: usize) -> Option<&FluidEntry> {
    fluids.entries().get(tank)
}

/// The tank count a filtering fluid interface's handler shows the tank on its
/// face: one per stored fluid **the filter passes**, and one empty tank when
/// none passes, so an insert still has a tank the game can put it in (the fluid
/// counterpart of [`filtered_slots`]).
pub fn filtered_fluid_tanks(fluids: &Fluids, filter: Option<&str>) -> usize {
    fluids
        .entries()
        .iter()
        .filter(|entry| fluid_filter_matches(filter, &entry.fluid))
        .count()
        .max(1)
}

/// The stored fluid a filtered interface tank names, or `None` for the empty
/// tank: `tank` indexes the entries the filter passes, in channel order.
pub fn filtered_fluid<'a>(
    fluids: &'a Fluids,
    tank: usize,
    filter: Option<&str>,
) -> Option<&'a FluidEntry> {
    fluids
        .entries()
        .iter()
        .filter(|entry| fluid_filter_matches(filter, &entry.fluid))
        .nth(tank)
}

/// Whether `fluid` passes a filter: no filter allows everything, and a filter
/// allows exactly its own fluid id. Upstream's default fluid predicate checks
/// the full fluid stack including its NBT (`PROP_CHECK_NBT` defaults to true
/// for fluids), but this port's channel stores an id and an amount only (no
/// components), so id equality is the closest rule it can apply.
pub fn fluid_filter_matches(filter: Option<&str>, fluid: &str) -> bool {
    filter.is_none_or(|wanted| wanted == fluid)
}

/// How long a repeated delivery of one click is ignored, in game ticks: the
/// game may hand one `ctl interact` to a mod twice (press and release), and
/// vanilla's own item-use cooldown is about four ticks.
pub const CLICK_REPEAT_TICKS: i64 = 5;

/// The last click that acted, so its repeat at the same place is ignored: a
/// bucket click that moved fluid must not immediately move it back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClickGuard {
    last: Option<(i64, u128, Pos, usize)>,
}

impl ClickGuard {
    /// Whether a click at `pos` on `face` by `player` at game time `now` may
    /// act: yes when nothing acted there in the last [`CLICK_REPEAT_TICKS`]
    /// ticks. A permitted click is recorded.
    pub fn allow(&mut self, now: i64, player: u128, pos: Pos, face: usize) -> bool {
        if let Some((last, last_player, last_pos, last_face)) = self.last
            && last_player == player
            && last_pos == pos
            && last_face == face
            && now.saturating_sub(last) < CLICK_REPEAT_TICKS
        {
            return false;
        }
        self.last = Some((now, player, pos, face));
        true
    }
}

/// The store as the `/integratedtunnels info` readout prints it, e.g.
/// `2 stacks, 128 items (minecraft:cobblestone x128, minecraft:stick x64)`;
/// at most eight stacks are named, then `, …`.
pub fn describe_store<D: Describe>(store: &Store<D>) -> String {
    let stacks = store.entries().len();
    if stacks == 0 {
        return "0 items".to_owned();
    }
    let named = store
        .entries()
        .iter()
        .take(NAMED_STACKS)
        .map(|stack| match stack.state.describe() {
            Some(state) => format!("{} x{} ({state})", stack.item, stack.count),
            None => format!("{} x{}", stack.item, stack.count),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let more = if stacks > NAMED_STACKS { ", …" } else { "" };
    let stack_word = if stacks == 1 { "stack" } else { "stacks" };
    let total = store.total();
    let item_word = if total == 1 { "item" } else { "items" };
    format!("{stacks} {stack_word}, {total} {item_word} ({named}{more})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_names_round_trip() {
        for part in [Part::None, Part::ImporterItem, Part::ExporterItem] {
            assert_eq!(Part::from_name(part.name()), Some(part));
        }
        // Another mod's part value is not ours.
        assert_eq!(Part::from_name("reader"), None);
        assert_eq!(Part::from_name(""), None);
    }

    #[test]
    fn a_part_is_placed_on_one_face_only() {
        let parts = PartSet::new()
            .with(5, Part::ImporterItem)
            .with(3, Part::ExporterItem);
        assert_eq!(parts.get(5), Some(Part::ImporterItem));
        assert_eq!(parts.get(3), Some(Part::ExporterItem));
        assert_eq!(parts.get(0), Some(Part::None));
        assert!(parts.has_part());
        assert!(!PartSet::new().has_part());
        // Replacing a face keeps the others; out-of-range faces do nothing.
        let replaced = parts.with(5, Part::None);
        assert_eq!(replaced.get(5), Some(Part::None));
        assert_eq!(replaced.get(3), Some(Part::ExporterItem));
        assert_eq!(parts.with(9, Part::ExporterItem), parts);
        assert_eq!(parts.get(9), None);
    }

    #[test]
    fn each_part_kind_lists_its_faces_in_face_order() {
        let parts = PartSet::new()
            .with(5, Part::ImporterItem)
            .with(1, Part::ExporterItem)
            .with(2, Part::ImporterItem);
        assert_eq!(
            parts.faces(Part::ImporterItem).collect::<Vec<_>>(),
            vec![2, 5]
        );
        assert_eq!(parts.faces(Part::ExporterItem).collect::<Vec<_>>(), vec![1]);
        assert_eq!(PartSet::new().faces(Part::None).count(), FACE_COUNT);
        assert_eq!(PartSet::new().faces(Part::ImporterItem).next(), None);
    }

    #[test]
    fn faces_are_the_engine_direction_order() {
        assert_eq!(FACE_NAMES, ["down", "up", "north", "south", "west", "east"]);
        assert_eq!(face_normal(0), [0, -1, 0]);
        assert_eq!(face_normal(1), [0, 1, 0]);
        assert_eq!(face_normal(2), [0, 0, -1]);
        assert_eq!(face_normal(3), [0, 0, 1]);
        assert_eq!(face_normal(4), [-1, 0, 0]);
        assert_eq!(face_normal(5), [1, 0, 0]);
        for face in 0..FACE_COUNT {
            assert_eq!(face_of_normal(face_normal(face)), Some(face));
        }
        assert_eq!(face_of_normal([0, 0, 0]), None);
    }

    #[test]
    fn the_opposite_face_is_the_side_facing_back() {
        for face in 0..FACE_COUNT {
            let back = opposite(face);
            assert_eq!(
                face_normal(back),
                face_normal(face).map(|step| -step),
                "face {face}"
            );
            assert_eq!(opposite(back), face);
        }
    }

    #[test]
    fn neighbours_are_the_six_touching_positions() {
        assert_eq!(
            neighbours([0, 0, 0]),
            [
                [0, -1, 0],
                [0, 1, 0],
                [0, 0, -1],
                [0, 0, 1],
                [-1, 0, 0],
                [1, 0, 0]
            ]
        );
    }

    #[test]
    fn the_network_is_the_connected_cable_set() {
        // A line of cables x = 0..=2, with a hole at x = 3.
        let cables = |pos: Pos| pos[1] == 0 && pos[2] == 0 && (0..=2).contains(&pos[0]);
        let mut network = collect_network([0, 0, 0], cables, 64);
        network.sort();
        assert_eq!(network, vec![[0, 0, 0], [1, 0, 0], [2, 0, 0]]);
        assert!(
            !collect_network([0, 0, 0], cables, 64).contains(&[5, 0, 0]),
            "a disconnected cable must not join the network"
        );
    }

    #[test]
    fn the_network_is_bounded_against_a_runaway_loop() {
        // An infinite plane of cables: the safety cap stops the walk.
        assert_eq!(collect_network([0, 0, 0], |_pos| true, 25).len(), 25);
    }

    #[test]
    fn the_root_is_the_lowest_position_whatever_the_order() {
        let network = vec![[2, 0, 0], [-1, 0, 3], [0, 0, 0], [0, -2, 0]];
        assert_eq!(root(&network), Some([-1, 0, 3]));
        assert_eq!(root(&[]), None);
        let mut reversed = network.clone();
        reversed.reverse();
        assert_eq!(root(&reversed), root(&network));
    }

    #[test]
    fn the_store_merges_a_repeated_item_and_keeps_first_seen_order() {
        let mut store = Store::new();
        assert!(store.is_empty());
        assert_eq!(store.add("minecraft:cobblestone", (), 64), 64);
        assert_eq!(store.add("minecraft:stick", (), 8), 8);
        assert_eq!(store.add("minecraft:cobblestone", (), 36), 100);
        assert_eq!(store.total(), 108);
        assert!(!store.is_empty());
        let items: Vec<&str> = store.entries().iter().map(|stack| &*stack.item).collect();
        assert_eq!(items, vec!["minecraft:cobblestone", "minecraft:stick"]);
        assert_eq!(store.entries()[0].count, 100);
    }

    #[test]
    fn removing_from_the_store_drops_an_empty_entry() {
        let mut store = Store::new();
        store.add("minecraft:cobblestone", (), 100);
        store.add("minecraft:stick", (), 8);
        assert_eq!(store.remove("minecraft:cobblestone", &(), 40), 40);
        assert_eq!(store.entries()[0].count, 60);
        assert_eq!(store.remove("minecraft:cobblestone", &(), 60), 60);
        assert_eq!(store.total(), 8);
        let items: Vec<&str> = store.entries().iter().map(|stack| &*stack.item).collect();
        assert_eq!(items, vec!["minecraft:stick"]);
        // Removing more than is held removes what is there, and an unknown item
        // removes nothing.
        assert_eq!(store.remove("minecraft:stick", &(), 99), 8);
        assert!(store.is_empty());
        assert_eq!(store.remove("minecraft:stick", &(), 1), 0);
    }

    #[test]
    fn an_importer_takes_the_first_takeable_slot_up_to_its_rate() {
        let slots = vec![
            SlotView {
                slot: 0,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 100,
                can_take: true,
            },
            SlotView {
                slot: 1,
                item: "minecraft:stick".to_owned(),
                state: (),
                count: 8,
                can_take: true,
            },
        ];
        assert_eq!(
            plan_import(&slots, ITEM_RATE),
            Some(ImportMove {
                slot: 0,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 64,
            })
        );
        // A slot with less than the rate moves what it holds.
        let small = vec![SlotView {
            slot: 3,
            item: "minecraft:stick".to_owned(),
            state: (),
            count: 5,
            can_take: true,
        }];
        assert_eq!(plan_import(&small, ITEM_RATE).map(|m| m.count), Some(5));
        // A slot the side may not take from is skipped, and empty slots too.
        let refused = vec![
            SlotView {
                slot: 0,
                item: "minecraft:stone".to_owned(),
                state: (),
                count: 9,
                can_take: false,
            },
            SlotView {
                slot: 1,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 0,
                can_take: true,
            },
            SlotView {
                slot: 2,
                item: "minecraft:dirt".to_owned(),
                state: (),
                count: 2,
                can_take: true,
            },
        ];
        assert_eq!(
            plan_import(&refused, ITEM_RATE).map(|m| (m.slot, m.item, m.count)),
            Some((2, "minecraft:dirt".to_owned(), 2))
        );
        // Nothing to take at all.
        let empty: Vec<SlotView> = Vec::new();
        assert_eq!(plan_import(&empty, ITEM_RATE), None);
        assert_eq!(plan_import(&refused[..2], ITEM_RATE), None);
    }

    #[test]
    fn a_committed_import_lands_in_the_store() {
        let mut store = Store::new();
        let moved = ImportMove {
            slot: 0,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 64,
        };
        assert_eq!(commit_import(&mut store, &moved), 64);
        assert_eq!(store.total(), 64);
        assert_eq!(commit_import(&mut store, &moved), 128);
        assert_eq!(store.entries().len(), 1);
    }

    #[test]
    fn an_exporter_pushes_the_first_stored_stack_up_to_its_rate() {
        let mut store = Store::new();
        assert_eq!(plan_export(&store, ITEM_RATE), None);
        store.add("minecraft:cobblestone", (), 100);
        store.add("minecraft:stick", (), 8);
        assert_eq!(
            plan_export(&store, ITEM_RATE),
            Some(ExportMove {
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 64,
            })
        );
        // After the first stack is gone the next one is chosen.
        store.remove("minecraft:cobblestone", &(), 100);
        assert_eq!(plan_export(&store, ITEM_RATE).map(|m| m.count), Some(8));
        // A rate above what is stored moves what is there.
        store.remove("minecraft:stick", &(), 8);
        store.add("minecraft:dirt", (), 5);
        assert_eq!(plan_export(&store, 1000).map(|m| m.count), Some(5));
    }

    #[test]
    fn a_committed_export_takes_only_what_the_target_accepted() {
        let mut store = Store::new();
        store.add("minecraft:cobblestone", (), 100);
        let moved = ExportMove {
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 64,
        };
        // The destination had room for 10: the rest stays in the network.
        assert_eq!(commit_export(&mut store, &moved, 10), 10);
        assert_eq!(store.total(), 90);
        assert_eq!(commit_export(&mut store, &moved, 64), 64);
        assert_eq!(store.total(), 26);
        // Nothing inserted leaves the store untouched.
        assert_eq!(commit_export(&mut store, &moved, 0), 0);
        assert_eq!(store.total(), 26);
    }

    #[test]
    fn the_status_follows_the_parts_and_the_store() {
        let mut store = Store::new();
        let empty_fluids = Fluids::new();
        let parts = PartSet::new().with(2, Part::ImporterItem);
        assert_eq!(
            status_for(parts, &store, &empty_fluids, 0),
            Status::Inactive
        );
        store.add("minecraft:cobblestone", (), 1);
        assert_eq!(status_for(parts, &store, &empty_fluids, 0), Status::Active);
        // A cable with no part is never active, however full the network is.
        assert_eq!(
            status_for(PartSet::new(), &store, &empty_fluids, 0),
            Status::Inactive
        );
        assert_eq!(Status::Active.name(), "active");
        assert_eq!(Status::Inactive.name(), "inactive");
    }

    #[test]
    fn fluid_part_names_round_trip() {
        for part in [
            Part::ImporterFluid,
            Part::ExporterFluid,
            Part::InterfaceFluid,
            Part::InterfaceFilterFluid,
            Part::ImporterItem,
            Part::None,
        ] {
            assert_eq!(Part::from_name(part.name()), Some(part));
        }
        assert_eq!(Part::ImporterFluid.name(), "importer_fluid");
        assert_eq!(Part::ExporterFluid.name(), "exporter_fluid");
        assert_eq!(Part::InterfaceFilterFluid.name(), "interface_filter_fluid");
        // Another mod's part value is still not ours.
        assert_eq!(Part::from_name("interface_filter_mana"), None);
    }

    #[test]
    fn energy_part_names_round_trip() {
        for part in [
            Part::ImporterEnergy,
            Part::ExporterEnergy,
            Part::ImporterItem,
            Part::None,
        ] {
            assert_eq!(Part::from_name(part.name()), Some(part));
        }
        assert_eq!(Part::ImporterEnergy.name(), "importer_energy");
        assert_eq!(Part::ExporterEnergy.name(), "exporter_energy");
        assert_eq!(
            Part::from_item("integratedtunnels:part_importer_energy"),
            Some(Part::ImporterEnergy)
        );
        assert_eq!(
            Part::from_item("integratedtunnels:part_exporter_energy"),
            Some(Part::ExporterEnergy)
        );
        // The world energy parts are the world family of the same channel.
        assert_eq!(
            Part::from_name("importer_world_energy"),
            Some(Part::ImporterWorldEnergy)
        );
        assert_eq!(
            Part::from_name("exporter_world_energy"),
            Some(Part::ExporterWorldEnergy)
        );
        // The energy interface is its own saved part.
        assert_eq!(
            Part::from_name("interface_energy"),
            Some(Part::InterfaceEnergy)
        );
    }

    #[test]
    fn energy_parts_are_saved_and_target_the_energy_channel() {
        for part in [Part::ImporterEnergy, Part::ExporterEnergy] {
            assert!(part.is_saved(), "{part:?} is saved in the block entity");
            assert_eq!(part.target_channel(), Some(Channel::Energy));
            assert!(!part.is_item());
            assert!(!part.is_fluid());
            assert!(!part.is_world());
        }
    }

    #[test]
    fn plan_energy_move_is_bounded_by_source_room_and_rate() {
        let wide = NETWORK_ENERGY_CAPACITY;
        // The rate is the cap when both ends are wide.
        assert_eq!(plan_energy_move(5000, 0, wide, ENERGY_RATE), 1000);
        // A small source moves what it holds.
        assert_eq!(plan_energy_move(500, 0, wide, ENERGY_RATE), 500);
        // The destination's room wins over the rate.
        assert_eq!(plan_energy_move(5000, 999_500, 1_000_000, ENERGY_RATE), 500);
        // Full destination and empty source move nothing.
        assert_eq!(plan_energy_move(5000, 1_000_000, 1_000_000, ENERGY_RATE), 0);
        assert_eq!(plan_energy_move(0, 0, wide, ENERGY_RATE), 0);
        // A destination already over capacity takes nothing (never underflows).
        assert_eq!(plan_energy_move(5000, 2_000_000, 1_000_000, ENERGY_RATE), 0);
    }

    #[test]
    fn an_energy_part_is_active_only_with_energy_in_the_channel() {
        let empty = Store::<()>::new();
        let no_fluids = Fluids::new();
        let parts = PartSet::new().with(5, Part::ImporterEnergy);
        assert_eq!(status_for(parts, &empty, &no_fluids, 0), Status::Inactive);
        assert_eq!(status_for(parts, &empty, &no_fluids, 5000), Status::Active);
        // No energy part: a full channel does not make the cable active.
        let none = PartSet::new();
        assert_eq!(status_for(none, &empty, &no_fluids, 5000), Status::Inactive);
        // The exporter follows the same channel rule.
        let exporter = PartSet::new().with(1, Part::ExporterEnergy);
        assert_eq!(status_for(exporter, &empty, &no_fluids, 1), Status::Active);
    }

    #[test]
    fn an_energy_part_facing_no_handler_is_an_error() {
        let parts = PartSet::new().with(4, Part::ExporterEnergy);
        let empty = Store::<()>::new();
        let fluids = Fluids::new();
        let absent = [false; FACE_COUNT];
        let no_target = status_with_targets(parts, &empty, &fluids, 0, &absent);
        assert_eq!(no_target, Status::Error);
        let mut present = [false; FACE_COUNT];
        present[4] = true;
        let charged = status_with_targets(parts, &empty, &fluids, 5000, &present);
        assert_eq!(charged, Status::Active);
    }

    #[test]
    fn describe_energy_names_fe() {
        assert_eq!(describe_energy(0), "0 FE");
        assert_eq!(describe_energy(5000), "5000 FE");
    }

    #[test]
    fn an_importer_takes_the_first_tank_up_to_its_rate() {
        let tanks = vec![
            TankView {
                tank: 0,
                fluid: "minecraft:lava".to_owned(),
                amount: 0,
            },
            TankView {
                tank: 1,
                fluid: "minecraft:water".to_owned(),
                amount: 4000,
            },
        ];
        assert_eq!(
            plan_fluid_import(&tanks, FLUID_RATE),
            Some(FluidImport {
                tank: 1,
                fluid: "minecraft:water".to_owned(),
                amount: 1000,
            })
        );
        // A tank holding less than the rate moves what it holds.
        let small = vec![TankView {
            tank: 0,
            fluid: "minecraft:lava".to_owned(),
            amount: 500,
        }];
        assert_eq!(
            plan_fluid_import(&small, FLUID_RATE).map(|m| m.amount),
            Some(500)
        );
        // An empty network of tanks moves nothing.
        assert_eq!(plan_fluid_import(&[], FLUID_RATE), None);
        assert_eq!(plan_fluid_import(&tanks[..1], FLUID_RATE), None);
    }

    #[test]
    fn a_committed_fluid_import_lands_in_the_channel() {
        let mut fluids = Fluids::new();
        let moved = FluidImport {
            tank: 0,
            fluid: "minecraft:water".to_owned(),
            amount: 1000,
        };
        assert_eq!(commit_fluid_import(&mut fluids, &moved), 1000);
        assert_eq!(fluids.total(), 1000);
        assert_eq!(commit_fluid_import(&mut fluids, &moved), 2000);
        assert_eq!(fluids.entries().len(), 1);
        // A different fluid is its own entry, after the first.
        let lava = FluidImport {
            tank: 1,
            fluid: "minecraft:lava".to_owned(),
            amount: 500,
        };
        commit_fluid_import(&mut fluids, &lava);
        assert_eq!(fluids.entries()[1].fluid, "minecraft:lava");
        assert_eq!(fluids.total(), 2500);
    }

    #[test]
    fn an_exporter_pushes_the_first_fluid_up_to_its_rate() {
        let mut fluids = Fluids::new();
        assert_eq!(plan_fluid_export(&fluids, FLUID_RATE), None);
        fluids.add("minecraft:water", 1500);
        fluids.add("minecraft:lava", 500);
        assert_eq!(
            plan_fluid_export(&fluids, FLUID_RATE),
            Some(FluidExport {
                fluid: "minecraft:water".to_owned(),
                amount: 1000,
            })
        );
        fluids.remove("minecraft:water", 1500);
        assert_eq!(
            plan_fluid_export(&fluids, FLUID_RATE).map(|m| (m.fluid, m.amount)),
            Some(("minecraft:lava".to_owned(), 500))
        );
    }

    #[test]
    fn a_committed_fluid_export_takes_only_what_the_tank_accepted() {
        let mut fluids = Fluids::new();
        fluids.add("minecraft:water", 1000);
        let moved = FluidExport {
            fluid: "minecraft:water".to_owned(),
            amount: 1000,
        };
        // A cauldron takes whole levels: the first third only.
        assert_eq!(commit_fluid_export(&mut fluids, &moved, 333), 333);
        assert_eq!(fluids.total(), 667);
        assert_eq!(commit_fluid_export(&mut fluids, &moved, 0), 0);
        assert_eq!(fluids.total(), 667);
        assert_eq!(fluids.entries()[0].amount, 667);
    }

    #[test]
    fn the_status_is_active_on_either_channel() {
        let items: Store = Store::new();
        let mut fluids = Fluids::new();
        let parts = PartSet::new().with(4, Part::ImporterFluid);
        assert_eq!(status_for(parts, &items, &fluids, 0), Status::Inactive);
        fluids.add("minecraft:water", 1000);
        assert_eq!(status_for(parts, &items, &fluids, 0), Status::Active);
        // A fluid part with only items in the network is not its work, and an
        // item part with only fluids is not its work either: each channel's
        // parts are active on their own channel.
        let mut items: Store = Store::new();
        items.add("minecraft:cobblestone", (), 1);
        assert_eq!(
            status_for(parts, &items, &Fluids::new(), 0),
            Status::Inactive,
            "a fluid part is not active on the item channel"
        );
        let item_parts = PartSet::new().with(4, Part::ImporterItem);
        assert_eq!(
            status_for(item_parts, &Store::<()>::new(), &fluids, 0),
            Status::Inactive,
            "an item part is not active on the fluid channel"
        );
        assert_eq!(status_for(item_parts, &items, &fluids, 0), Status::Active);
    }

    #[test]
    fn the_fluid_line_names_each_stack() {
        let mut fluids = Fluids::new();
        assert_eq!(describe_fluids(&fluids), "0 mB");
        fluids.add("minecraft:water", 1000);
        fluids.add("minecraft:lava", 500);
        assert_eq!(
            describe_fluids(&fluids),
            "2 stacks, 1500 mB (minecraft:water x1000 mB, minecraft:lava x500 mB)"
        );
        let mut many = Fluids::new();
        for index in 0..10 {
            many.add(&format!("minecraft:fluid_{index}"), 1);
        }
        let line = describe_fluids(&many);
        assert!(line.starts_with("10 stacks, 10 mB (minecraft:fluid_0 x1 mB"));
        assert!(line.ends_with(", …)"), "{line}");
    }

    #[test]
    fn a_stored_stack_keeps_its_state_and_merges_only_equal_state() {
        let mut store: Store<String> = Store::new();
        assert_eq!(
            store.add("minecraft:diamond_pickaxe", "damage=10".to_owned(), 1),
            1
        );
        assert_eq!(
            store.add("minecraft:diamond_pickaxe", "damage=20".to_owned(), 1),
            1
        );
        assert_eq!(store.entries().len(), 2, "different state must not merge");
        assert_eq!(
            store.add("minecraft:diamond_pickaxe", "damage=10".to_owned(), 2),
            3
        );
        assert_eq!(store.entries()[0].count, 3);
        assert_eq!(store.total(), 4);
        assert_eq!(
            store.remove("minecraft:diamond_pickaxe", &"damage=10".to_owned(), 5),
            3
        );
        assert_eq!(store.entries().len(), 1);
        assert_eq!(store.entries()[0].state, "damage=20".to_owned());
        // A state that is not stored removes nothing.
        assert_eq!(
            store.remove("minecraft:diamond_pickaxe", &"damage=10".to_owned(), 1),
            0
        );
    }

    #[test]
    fn a_planned_import_carries_the_slot_state_through_the_store() {
        let slots = vec![SlotView {
            slot: 2,
            item: "minecraft:diamond_pickaxe".to_owned(),
            state: "damage=10".to_owned(),
            count: 1,
            can_take: true,
        }];
        let plan = plan_import(&slots, ITEM_RATE).expect("the damaged pickaxe is takeable");
        assert_eq!(plan.state, "damage=10".to_owned());
        let mut store: Store<String> = Store::new();
        commit_import(&mut store, &plan);
        assert_eq!(
            plan_export(&store, ITEM_RATE).map(|moved| moved.state),
            Some("damage=10".to_owned()),
            "the exporter plans the exact stored state"
        );
    }

    #[test]
    fn the_interface_is_an_item_part_and_drives_the_status() {
        // Upstream's Item Interface attaches an inventory to the network's item
        // channel, so it is an item part: its name round-trips, it drives the
        // cable's active status off the item store, and it is not a fluid part.
        assert_eq!(Part::from_name("interface_item"), Some(Part::InterfaceItem));
        assert_eq!(Part::InterfaceItem.name(), "interface_item");
        assert!(Part::InterfaceItem.is_item());
        assert!(!Part::InterfaceItem.is_fluid());
        // The filtering variant is its own part now, not the plain one.
        assert_eq!(
            Part::from_name("interface_filter_item"),
            Some(Part::InterfaceFilterItem)
        );
        let parts = PartSet::new().with(1, Part::InterfaceItem);
        let mut store = Store::new();
        assert_eq!(
            status_for(parts, &store, &Fluids::new(), 0),
            Status::Inactive
        );
        store.add("minecraft:cobblestone", (), 64);
        assert_eq!(status_for(parts, &store, &Fluids::new(), 0), Status::Active);
    }

    #[test]
    fn an_interface_shows_one_slot_per_stack_and_one_empty_slot_when_empty() {
        // The handler an interface exposes to the inventory on its face lists the
        // store: one slot per stored stack. An empty network still lists one
        // (empty) slot, because a handler whose every listed slot is full is
        // refused by the game's hopper before it ever tries an insert.
        let mut store = Store::new();
        assert_eq!(filtered_slots(&store, None), 1);
        assert_eq!(filtered_stack(&store, 0, None), None);
        store.add("minecraft:cobblestone", (), 64);
        assert_eq!(filtered_slots(&store, None), 1);
        assert_eq!(
            filtered_stack(&store, 0, None).map(|stack| (stack.item.as_str(), stack.count)),
            Some(("minecraft:cobblestone", 64))
        );
        store.add("minecraft:stick", (), 8);
        assert_eq!(filtered_slots(&store, None), 2);
        assert_eq!(
            filtered_stack(&store, 1, None).map(|stack| stack.item.as_str()),
            Some("minecraft:stick")
        );
        assert_eq!(filtered_stack(&store, 2, None), None);
        // A network never reads as full: the capacity is what a saved count can be.
        assert_eq!(STORE_COUNT_LIMIT, i32::MAX as u32);
    }

    #[test]
    fn world_part_names_round_trip_and_are_item_parts() {
        for part in [Part::ImporterWorldItem, Part::ExporterWorldItem] {
            assert_eq!(Part::from_name(part.name()), Some(part));
            assert!(part.is_item(), "{part:?} moves items");
            assert!(part.is_world(), "{part:?} lives in the block entity");
            assert!(!part.is_fluid(), "{part:?} is not a fluid part");
        }
        assert_eq!(Part::ImporterWorldItem.name(), "importer_world_item");
        assert_eq!(Part::ExporterWorldItem.name(), "exporter_world_item");
        // The state-carried parts are not world parts.
        assert!(!Part::ImporterItem.is_world());
        assert!(!Part::InterfaceItem.is_world());
        assert!(!Part::None.is_world());
        // The world energy parts are not item parts.
        assert!(!Part::ImporterWorldEnergy.is_item());
    }

    #[test]
    fn world_fluid_part_names_round_trip_and_are_fluid_world_parts() {
        for part in [Part::ImporterWorldFluid, Part::ExporterWorldFluid] {
            assert_eq!(Part::from_name(part.name()), Some(part));
            assert!(part.is_fluid(), "{part:?} moves fluids");
            assert!(part.is_world(), "{part:?} lives in the block entity");
            assert!(part.is_saved(), "{part:?} is saved in the block entity");
            assert!(!part.is_item(), "{part:?} is not an item part");
        }
        assert_eq!(Part::ImporterWorldFluid.name(), "importer_world_fluid");
        assert_eq!(Part::ExporterWorldFluid.name(), "exporter_world_fluid");
        // The world item parts are different parts.
        assert_eq!(
            Part::from_name("importer_world_item"),
            Some(Part::ImporterWorldItem)
        );
        // The world energy parts are not fluid parts.
        assert!(!Part::ImporterWorldEnergy.is_fluid());
    }

    #[test]
    fn a_world_fluid_part_drives_the_fluid_status() {
        let items: Store = Store::new();
        let mut fluids = Fluids::new();
        let parts = PartSet::new().with(2, Part::ImporterWorldFluid);
        assert_eq!(status_for(parts, &items, &fluids, 0), Status::Inactive);
        fluids.add("minecraft:water", 1000);
        assert_eq!(status_for(parts, &items, &fluids, 0), Status::Active);
        // The exporter half drives it too.
        let exporter = PartSet::new().with(5, Part::ExporterWorldFluid);
        assert_eq!(status_for(exporter, &items, &fluids, 0), Status::Active);
        // The item channel is not a fluid part's work.
        let mut items: Store = Store::new();
        items.add("minecraft:cobblestone", (), 1);
        assert_eq!(
            status_for(parts, &items, &Fluids::new(), 0),
            Status::Inactive
        );
    }

    #[test]
    fn world_energy_part_names_round_trip_and_target_the_energy_channel() {
        for part in [Part::ImporterWorldEnergy, Part::ExporterWorldEnergy] {
            assert_eq!(Part::from_name(part.name()), Some(part));
            assert!(part.is_world(), "{part:?} lives in the block entity");
            assert!(part.is_saved(), "{part:?} is saved in the block entity");
            assert_eq!(part.target_channel(), Some(Channel::Energy));
            assert!(!part.is_item(), "{part:?} is not an item part");
            assert!(!part.is_fluid(), "{part:?} is not a fluid part");
        }
        assert_eq!(Part::ImporterWorldEnergy.name(), "importer_world_energy");
        assert_eq!(Part::ExporterWorldEnergy.name(), "exporter_world_energy");
        assert_eq!(
            Part::from_item("integratedtunnels:part_importer_world_energy"),
            Some(Part::ImporterWorldEnergy)
        );
        assert_eq!(
            Part::from_item("integratedtunnels:part_exporter_world_energy"),
            Some(Part::ExporterWorldEnergy)
        );
        // The plain energy parts are different parts.
        assert_eq!(
            Part::from_name("importer_energy"),
            Some(Part::ImporterEnergy)
        );
        // A world energy part drives the energy status like the other energy parts.
        let items: Store = Store::new();
        let fluids = Fluids::new();
        let parts = PartSet::new().with(0, Part::ImporterWorldEnergy);
        assert_eq!(status_for(parts, &items, &fluids, 0), Status::Inactive);
        assert_eq!(status_for(parts, &items, &fluids, 1), Status::Active);
        let exporter = PartSet::new().with(5, Part::ExporterWorldEnergy);
        assert_eq!(status_for(exporter, &items, &fluids, 1), Status::Active);
    }

    #[test]
    fn saved_parts_fill_only_the_faces_the_state_leaves_none() {
        let state = PartSet::new()
            .with(0, Part::ImporterItem)
            .with(2, Part::ExporterFluid);
        let saved = PartSet::new()
            .with(0, Part::ExporterWorldItem) // hidden: a state part wins
            .with(1, Part::ImporterWorldItem)
            .with(2, Part::InterfaceItem) // hidden
            .with(5, Part::ExporterWorldItem);
        let effective = with_saved_parts(state, saved);
        assert_eq!(effective.get(0), Some(Part::ImporterItem));
        assert_eq!(effective.get(1), Some(Part::ImporterWorldItem));
        assert_eq!(effective.get(2), Some(Part::ExporterFluid));
        assert_eq!(effective.get(5), Some(Part::ExporterWorldItem));
        assert_eq!(effective.get(3), Some(Part::None));
        // Nothing saved: the state alone.
        assert_eq!(with_saved_parts(state, PartSet::new()), state);
    }

    #[test]
    fn a_world_importer_takes_the_first_item_entity_up_to_its_rate() {
        let entities = vec![
            EntityItemView {
                entity: 7,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 100,
            },
            EntityItemView {
                entity: 9,
                item: "minecraft:stick".to_owned(),
                state: (),
                count: 8,
            },
        ];
        assert_eq!(
            plan_world_import(&entities, ITEM_RATE),
            Some(WorldImport {
                entity: 7,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 64,
            })
        );
        // A small stack moves what it holds.
        assert_eq!(
            plan_world_import(&entities[1..], ITEM_RATE).map(|moved| moved.count),
            Some(8)
        );
        // No entity (or a zero rate) moves nothing.
        let empty: Vec<EntityItemView> = Vec::new();
        assert_eq!(plan_world_import(&empty, ITEM_RATE), None);
        assert_eq!(plan_world_import(&entities, 0), None);
    }

    #[test]
    fn a_committed_world_import_lands_in_the_store() {
        let mut store = Store::new();
        let moved = WorldImport {
            entity: 3,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 64,
        };
        assert_eq!(commit_world_import(&mut store, &moved), 64);
        assert_eq!(store.total(), 64);
    }

    #[test]
    fn a_world_export_leaves_the_store_only_when_the_item_entity_spawned() {
        let mut store = Store::new();
        store.add("minecraft:cobblestone", (), 64);
        let moved = ExportMove {
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 64,
        };
        // The spawn was refused: the store keeps its items.
        assert_eq!(commit_world_export(&mut store, &moved, false), 0);
        assert_eq!(store.total(), 64);
        // The item entity exists: they leave the store.
        assert_eq!(commit_world_export(&mut store, &moved, true), 64);
        assert!(store.is_empty());
    }

    #[test]
    fn a_world_item_part_drives_the_item_status() {
        let parts = PartSet::new().with(4, Part::ImporterWorldItem);
        let mut store = Store::new();
        assert_eq!(
            status_for(parts, &store, &Fluids::new(), 0),
            Status::Inactive
        );
        store.add("minecraft:cobblestone", (), 1);
        assert_eq!(status_for(parts, &store, &Fluids::new(), 0), Status::Active);
        // The exporter half drives it too.
        let exporter = PartSet::new().with(1, Part::ExporterWorldItem);
        assert_eq!(
            status_for(exporter, &store, &Fluids::new(), 0),
            Status::Active
        );
    }

    #[test]
    fn world_block_part_names_round_trip_and_are_world_item_parts() {
        for part in [Part::ImporterWorldBlock, Part::ExporterWorldBlock] {
            assert_eq!(Part::from_name(part.name()), Some(part));
            assert!(part.is_item(), "{part:?} moves items");
            assert!(part.is_world(), "{part:?} lives in the block entity");
            assert!(!part.is_fluid(), "{part:?} is not a fluid part");
        }
        assert_eq!(Part::ImporterWorldBlock.name(), "importer_world_block");
        assert_eq!(Part::ExporterWorldBlock.name(), "exporter_world_block");
        // The item-entity world parts are different parts.
        assert_eq!(
            Part::from_name("importer_world_item"),
            Some(Part::ImporterWorldItem)
        );
        // The world energy parts are not item parts.
        assert!(!Part::ImporterWorldEnergy.is_item());
    }

    #[test]
    fn a_world_block_importer_takes_every_drop_capped_at_its_rate() {
        let drops = vec![
            BlockDrop {
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 100,
            },
            BlockDrop {
                item: "minecraft:stick".to_owned(),
                state: (),
                count: 0,
            },
            BlockDrop {
                item: "minecraft:dirt".to_owned(),
                state: (),
                count: 5,
            },
        ];
        let plan = plan_world_block_import(&drops, ITEM_RATE).expect("the block dropped items");
        assert_eq!(plan.drops.len(), 2, "an empty drop is not moved");
        assert_eq!(plan.drops[0].item, "minecraft:cobblestone");
        assert_eq!(
            plan.drops[0].count, 64,
            "one stack is capped at the part's rate"
        );
        assert_eq!(plan.drops[1].count, 5);
        // A block that dropped nothing (or a zero rate) moves nothing.
        let empty: Vec<BlockDrop> = Vec::new();
        assert_eq!(plan_world_block_import(&empty, ITEM_RATE), None);
        assert_eq!(plan_world_block_import(&drops, 0), None);
    }

    #[test]
    fn a_committed_world_block_import_lands_in_the_store() {
        let mut store = Store::new();
        let plan = WorldBlockImport {
            drops: vec![
                BlockDrop {
                    item: "minecraft:cobblestone".to_owned(),
                    state: (),
                    count: 64,
                },
                BlockDrop {
                    item: "minecraft:cobblestone".to_owned(),
                    state: (),
                    count: 8,
                },
                BlockDrop {
                    item: "minecraft:stick".to_owned(),
                    state: (),
                    count: 2,
                },
            ],
        };
        assert_eq!(commit_world_block_import(&mut store, &plan), 74);
        assert_eq!(store.entries().len(), 2, "equal drops merge");
        assert_eq!(store.entries()[0].count, 72);
        assert_eq!(store.total(), 74);
    }

    #[test]
    fn a_world_block_exporter_places_one_block_of_the_first_stack_only() {
        let targets = vec![
            BlockTarget {
                item: "minecraft:stick".to_owned(),
                state: (),
                placeable: false,
            },
            BlockTarget {
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                placeable: true,
            },
        ];
        assert_eq!(
            plan_world_block_export(&targets),
            None,
            "the store's first stack is not a placeable block: the tick moves nothing"
        );
        let block_first = vec![
            BlockTarget {
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                placeable: true,
            },
            BlockTarget {
                item: "minecraft:dirt".to_owned(),
                state: (),
                placeable: true,
            },
        ];
        assert_eq!(
            plan_world_block_export(&block_first),
            Some(BlockPlacement {
                item: "minecraft:cobblestone".to_owned(),
                state: ()
            })
        );
        let empty: Vec<BlockTarget> = Vec::new();
        assert_eq!(plan_world_block_export(&empty), None);
    }

    #[test]
    fn a_world_block_export_leaves_the_store_only_when_the_block_was_placed() {
        let mut store = Store::new();
        store.add("minecraft:cobblestone", (), 2);
        let moved = BlockPlacement {
            item: "minecraft:cobblestone".to_owned(),
            state: (),
        };
        // The placement was refused: the store keeps everything.
        assert_eq!(commit_world_block_export(&mut store, &moved, false), 0);
        assert_eq!(store.total(), 2);
        // One block was placed: exactly one item leaves.
        assert_eq!(commit_world_block_export(&mut store, &moved, true), 1);
        assert_eq!(store.total(), 1);
    }

    #[test]
    fn a_world_block_part_drives_the_item_status() {
        let parts = PartSet::new().with(0, Part::ImporterWorldBlock);
        let mut store = Store::new();
        assert_eq!(
            status_for(parts, &store, &Fluids::new(), 0),
            Status::Inactive
        );
        store.add("minecraft:cobblestone", (), 1);
        assert_eq!(status_for(parts, &store, &Fluids::new(), 0), Status::Active);
        let exporter = PartSet::new().with(3, Part::ExporterWorldBlock);
        assert_eq!(
            status_for(exporter, &store, &Fluids::new(), 0),
            Status::Active
        );
    }

    #[test]
    fn the_store_line_names_each_stack_and_caps_the_list() {
        let mut store = Store::new();
        assert_eq!(describe_store(&store), "0 items");
        store.add("minecraft:cobblestone", (), 128);
        store.add("minecraft:stick", (), 64);
        assert_eq!(
            describe_store(&store),
            "2 stacks, 192 items (minecraft:cobblestone x128, minecraft:stick x64)"
        );
        let mut many = Store::new();
        for index in 0..10 {
            many.add(&format!("minecraft:item_{index}"), (), 1);
        }
        let line = describe_store(&many);
        assert!(line.starts_with("10 stacks, 10 items (minecraft:item_0 x1"));
        assert!(line.ends_with(", …)"), "{line}");
        assert!(!line.contains("minecraft:item_9"), "{line}");
    }

    #[test]
    fn player_simulator_part_names_round_trip_and_is_saved() {
        assert_eq!(
            Part::from_name("player_simulator"),
            Some(Part::PlayerSimulator)
        );
        assert_eq!(Part::PlayerSimulator.name(), "player_simulator");
        assert!(Part::PlayerSimulator.is_item(), "it moves items");
        assert!(
            Part::PlayerSimulator.is_saved(),
            "it lives in the block entity"
        );
        assert!(
            !Part::PlayerSimulator.is_world(),
            "it is not one of the world parts"
        );
        assert!(!Part::PlayerSimulator.is_fluid());
        // The state-carried parts stay state-carried.
        assert!(!Part::ImporterItem.is_saved());
        assert!(!Part::None.is_saved());
        // Another mod's simulator is not ours.
        assert_eq!(Part::from_name("player_simulator_fluid"), None);
    }

    #[test]
    fn a_simulator_fills_the_first_free_player_slot_from_the_store() {
        let mut store = Store::new();
        assert_eq!(plan_player_fill(&store, &[], ITEM_RATE), None);
        store.add("minecraft:cobblestone", (), 100);
        assert_eq!(
            plan_player_fill(&store, &[], ITEM_RATE),
            Some(PlayerFill {
                slot: 0,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 64,
            })
        );
        // Slot 0 held: the first free slot is next.
        let held = vec![PlayerSlot {
            slot: 0,
            item: "minecraft:stick".to_owned(),
            state: (),
            count: 1,
        }];
        assert_eq!(
            plan_player_fill(&store, &held, ITEM_RATE).map(|fill| fill.slot),
            Some(1)
        );
        // A smaller stack fills what it holds; a zero rate fills nothing.
        let mut small = Store::new();
        small.add("minecraft:stick", (), 8);
        assert_eq!(
            plan_player_fill(&small, &[], ITEM_RATE).map(|fill| fill.count),
            Some(8)
        );
        assert_eq!(plan_player_fill(&store, &[], 0), None);
        // A full main inventory has nowhere to put anything (equipment slots
        // are not the network's).
        let full: Vec<PlayerSlot> = (0..PLAYER_SLOTS)
            .map(|slot| PlayerSlot {
                slot,
                item: "minecraft:stone".to_owned(),
                state: (),
                count: 1,
            })
            .collect();
        assert_eq!(full.len(), PLAYER_SLOTS as usize);
        assert_eq!(plan_player_fill(&store, &full, ITEM_RATE), None);
    }

    #[test]
    fn a_player_fill_leaves_the_store_only_when_the_slot_was_written() {
        let mut store = Store::new();
        store.add("minecraft:cobblestone", (), 10);
        let filled = PlayerFill {
            slot: 2,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 10,
        };
        // The write was refused: the store keeps everything.
        assert_eq!(commit_player_fill(&mut store, &filled, false), 0);
        assert_eq!(store.total(), 10);
        // The slot took them: the store gives them up.
        assert_eq!(commit_player_fill(&mut store, &filled, true), 10);
        assert!(store.is_empty());
    }

    #[test]
    fn a_simulator_takes_the_first_player_stack_up_to_its_rate() {
        let slots = vec![
            PlayerSlot {
                slot: 4,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 100,
            },
            PlayerSlot {
                slot: 9,
                item: "minecraft:stick".to_owned(),
                state: (),
                count: 3,
            },
        ];
        assert_eq!(
            plan_player_take(&slots, ITEM_RATE),
            Some(PlayerTake {
                slot: 4,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 64,
            })
        );
        // A short stack moves what it holds; an empty inventory (or a zero
        // rate) moves nothing.
        assert_eq!(
            plan_player_take(&slots[1..], ITEM_RATE).map(|take| take.count),
            Some(3)
        );
        assert_eq!(plan_player_take::<()>(&[], ITEM_RATE), None);
        assert_eq!(plan_player_take(&slots, 0), None);
    }

    #[test]
    fn a_player_take_leaves_the_slot_only_what_the_target_refused() {
        let slot = PlayerSlot {
            slot: 1,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 100,
        };
        let take = plan_player_take(std::slice::from_ref(&slot), ITEM_RATE)
            .expect("a non-empty slot is taken from");
        // The destination took the whole planned 64: 36 stay in the slot.
        assert_eq!(
            after_take(&slot, take.count),
            Some(PlayerSlot {
                slot: 1,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 36,
            })
        );
        // The destination refused everything: the slot keeps its 100.
        assert_eq!(after_take(&slot, 0), Some(slot.clone()));
        // It took all 100 (the plan was rate-capped, the slot was not): empty.
        assert_eq!(after_take(&slot, 100), None);
    }

    #[test]
    fn the_player_inventory_reads_as_a_store() {
        let slots = vec![
            PlayerSlot {
                slot: 0,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 8,
            },
            PlayerSlot {
                slot: 5,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 2,
            },
            PlayerSlot {
                slot: 7,
                item: "minecraft:stick".to_owned(),
                state: (),
                count: 3,
            },
        ];
        let store = player_store(&slots);
        assert_eq!(store.entries().len(), 2, "equal items merge");
        assert_eq!(store.entries()[0].count, 10);
        assert_eq!(store.total(), 13);
        assert_eq!(
            describe_store(&store),
            "2 stacks, 13 items (minecraft:cobblestone x10, minecraft:stick x3)"
        );
        assert_eq!(describe_store(&player_store::<()>(&[])), "0 items");
    }

    #[test]
    fn the_fluid_interface_is_a_saved_fluid_part_and_drives_the_status() {
        // Upstream's Fluid Interface attaches the tank on its face to the
        // network's fluid channel, so it is a fluid part; a seventh state value
        // on six faces would exceed the pin's 65,536-state cap, so it is saved
        // in the cable's block entity instead.
        assert_eq!(
            Part::from_name("interface_fluid"),
            Some(Part::InterfaceFluid)
        );
        assert_eq!(Part::InterfaceFluid.name(), "interface_fluid");
        assert!(Part::InterfaceFluid.is_fluid());
        assert!(!Part::InterfaceFluid.is_item());
        assert!(Part::InterfaceFluid.is_saved());
        assert!(!Part::InterfaceFluid.is_world());
        // The filtering variant is its own part, not the plain one.
        assert_eq!(
            Part::from_name("interface_filter_fluid"),
            Some(Part::InterfaceFilterFluid)
        );
        assert!(!Part::InterfaceFilterFluid.is_item());
        let parts = PartSet::new().with(3, Part::InterfaceFluid);
        let mut fluids = Fluids::new();
        assert_eq!(
            status_for(parts, &Store::<()>::new(), &fluids, 0),
            Status::Inactive
        );
        fluids.add("minecraft:water", 1000);
        assert_eq!(
            status_for(parts, &Store::<()>::new(), &fluids, 0),
            Status::Active
        );
        // The item channel is not its work.
        let mut items: Store = Store::new();
        items.add("minecraft:cobblestone", (), 1);
        assert_eq!(
            status_for(parts, &items, &Fluids::new(), 0),
            Status::Inactive
        );
    }

    #[test]
    fn a_fluid_interface_shows_one_tank_per_fluid_and_one_empty_tank_when_empty() {
        // The handler a fluid interface exposes lists the channel: one tank per
        // stored fluid, and one empty tank when the channel holds nothing, so an
        // insert still has a tank the game can put it in.
        let mut fluids = Fluids::new();
        assert_eq!(interface_fluid_tanks(&fluids), 1);
        assert_eq!(interface_fluid(&fluids, 0), None);
        fluids.add("minecraft:water", 1000);
        assert_eq!(interface_fluid_tanks(&fluids), 1);
        assert_eq!(
            interface_fluid(&fluids, 0).map(|entry| (entry.fluid.as_str(), entry.amount)),
            Some(("minecraft:water", 1000))
        );
        fluids.add("minecraft:lava", 500);
        assert_eq!(interface_fluid_tanks(&fluids), 2);
        assert_eq!(
            interface_fluid(&fluids, 1).map(|entry| entry.fluid.as_str()),
            Some("minecraft:lava")
        );
        assert_eq!(interface_fluid(&fluids, 2), None);
    }

    #[test]
    fn a_repeated_click_delivery_is_ignored_but_a_later_click_is_not() {
        // The game may hand one ctl click to a mod twice (press and release):
        // the repeat at the same place must not undo the first move.
        let mut guard = ClickGuard::default();
        assert!(guard.allow(100, 7, [1, 2, 3], 2));
        assert!(!guard.allow(101, 7, [1, 2, 3], 2), "the release is ignored");
        // A different face, player or place is a different click.
        assert!(guard.allow(102, 7, [1, 2, 3], 3));
        assert!(guard.allow(102, 8, [1, 2, 3], 3));
        assert!(guard.allow(102, 8, [4, 2, 3], 3));
        // After the window the same place may click again.
        assert!(guard.allow(200, 7, [1, 2, 3], 2));
        assert_eq!(CLICK_REPEAT_TICKS, 5);
    }

    #[test]
    fn a_player_simulator_part_drives_the_item_status() {
        let parts = PartSet::new().with(5, Part::PlayerSimulator);
        let mut store = Store::new();
        assert_eq!(
            status_for(parts, &store, &Fluids::new(), 0),
            Status::Inactive
        );
        store.add("minecraft:cobblestone", (), 1);
        assert_eq!(status_for(parts, &store, &Fluids::new(), 0), Status::Active);
    }

    #[test]
    fn the_filtering_interface_is_a_saved_item_part_and_drives_the_status() {
        // Upstream's Filtering Item Interface attaches the inventory on its
        // face to the item channel through a filter; a seventh state value on
        // six faces would exceed the pin's 65,536-state cap, so it is saved in
        // the cable's block entity instead.
        assert_eq!(
            Part::from_name("interface_filter_item"),
            Some(Part::InterfaceFilterItem)
        );
        assert_eq!(Part::InterfaceFilterItem.name(), "interface_filter_item");
        assert!(Part::InterfaceFilterItem.is_item());
        assert!(Part::InterfaceFilterItem.is_saved());
        assert!(!Part::InterfaceFilterItem.is_world());
        assert!(!Part::InterfaceFilterItem.is_fluid());
        // The plain interface stays state-carried.
        assert!(!Part::InterfaceItem.is_saved());
        // The fluid filtering variant is a fluid part, not this one.
        assert_eq!(
            Part::from_name("interface_filter_fluid"),
            Some(Part::InterfaceFilterFluid)
        );
        assert!(!Part::InterfaceFilterFluid.is_item());
        let parts = PartSet::new().with(2, Part::InterfaceFilterItem);
        let mut store = Store::new();
        assert_eq!(
            status_for(parts, &store, &Fluids::new(), 0),
            Status::Inactive
        );
        store.add("minecraft:cobblestone", (), 1);
        assert_eq!(status_for(parts, &store, &Fluids::new(), 0), Status::Active);
    }

    #[test]
    fn a_filter_passes_its_own_item_only() {
        // Upstream's default item predicate checks the item id, not the stack
        // (PROP_CHECK_NBT defaults to false), and no filter allows everything.
        assert!(filter_matches(None, "minecraft:stick"));
        assert!(filter_matches(Some("minecraft:stick"), "minecraft:stick"));
        assert!(!filter_matches(
            Some("minecraft:stick"),
            "minecraft:cobblestone"
        ));
    }

    #[test]
    fn a_filtered_interface_lists_only_the_stacks_the_filter_passes() {
        let mut store = Store::new();
        // Nothing stored: one empty slot, filtered or not.
        assert_eq!(filtered_slots(&store, None), 1);
        assert_eq!(filtered_slots(&store, Some("minecraft:stick")), 1);
        assert_eq!(filtered_stack(&store, 0, Some("minecraft:stick")), None);
        store.add("minecraft:cobblestone", (), 64);
        store.add("minecraft:stick", (), 8);
        // Unfiltered: every entry, in arrival order.
        assert_eq!(filtered_slots(&store, None), 2);
        assert_eq!(
            filtered_stack(&store, 0, None).map(|stack| stack.item.as_str()),
            Some("minecraft:cobblestone")
        );
        assert_eq!(
            filtered_stack(&store, 1, None).map(|stack| stack.item.as_str()),
            Some("minecraft:stick")
        );
        // Filtered: the stick is slot 0 of the view, the cobblestone is hidden.
        assert_eq!(filtered_slots(&store, Some("minecraft:stick")), 1);
        assert_eq!(
            filtered_stack(&store, 0, Some("minecraft:stick")).map(|stack| stack.item.as_str()),
            Some("minecraft:stick")
        );
        assert_eq!(filtered_stack(&store, 1, Some("minecraft:stick")), None);
        // A filter that matches nothing still shows one empty slot.
        assert_eq!(filtered_slots(&store, Some("minecraft:diamond")), 1);
        assert_eq!(filtered_stack(&store, 0, Some("minecraft:diamond")), None);
    }

    #[test]
    fn the_filtering_fluid_interface_is_a_saved_fluid_part_and_drives_the_status() {
        // Upstream's Filtering Fluid Interface attaches the tank on its face
        // to the fluid channel through a filter; a seventh state value on six
        // faces would exceed the pin's 65,536-state cap, so it is saved in the
        // cable's block entity instead.
        assert_eq!(
            Part::from_name("interface_filter_fluid"),
            Some(Part::InterfaceFilterFluid)
        );
        assert_eq!(Part::InterfaceFilterFluid.name(), "interface_filter_fluid");
        assert!(Part::InterfaceFilterFluid.is_fluid());
        assert!(Part::InterfaceFilterFluid.is_saved());
        assert!(!Part::InterfaceFilterFluid.is_world());
        assert!(!Part::InterfaceFilterFluid.is_item());
        // The plain fluid interface is saved too (the state cap applies to
        // every fluid interface face); the filtering variant is its own part.
        assert!(Part::InterfaceFluid.is_saved());
        let parts = PartSet::new().with(4, Part::InterfaceFilterFluid);
        let mut fluids = Fluids::new();
        assert_eq!(
            status_for(parts, &Store::<()>::new(), &fluids, 0),
            Status::Inactive
        );
        fluids.add("minecraft:water", 1000);
        assert_eq!(
            status_for(parts, &Store::<()>::new(), &fluids, 0),
            Status::Active
        );
        // The item channel is not its work.
        let mut items: Store = Store::new();
        items.add("minecraft:cobblestone", (), 1);
        assert_eq!(
            status_for(parts, &items, &Fluids::new(), 0),
            Status::Inactive
        );
    }

    #[test]
    fn a_fluid_filter_passes_its_own_fluid_only() {
        // Upstream's default fluid predicate checks the full fluid stack with
        // its NBT (PROP_CHECK_NBT defaults to true for fluids); this port's
        // channel stores an id and an amount only, so id equality is the rule.
        assert!(fluid_filter_matches(None, "minecraft:water"));
        assert!(fluid_filter_matches(
            Some("minecraft:water"),
            "minecraft:water"
        ));
        assert!(!fluid_filter_matches(
            Some("minecraft:water"),
            "minecraft:lava"
        ));
    }

    #[test]
    fn a_filtered_fluid_interface_lists_only_the_tanks_the_filter_passes() {
        let mut fluids = Fluids::new();
        // Nothing stored: one empty tank, filtered or not.
        assert_eq!(filtered_fluid_tanks(&fluids, None), 1);
        assert_eq!(filtered_fluid_tanks(&fluids, Some("minecraft:water")), 1);
        assert_eq!(filtered_fluid(&fluids, 0, Some("minecraft:water")), None);
        fluids.add("minecraft:lava", 500);
        fluids.add("minecraft:water", 1000);
        // Unfiltered: every entry, in arrival order.
        assert_eq!(filtered_fluid_tanks(&fluids, None), 2);
        assert_eq!(
            filtered_fluid(&fluids, 0, None).map(|entry| entry.fluid.as_str()),
            Some("minecraft:lava")
        );
        assert_eq!(
            filtered_fluid(&fluids, 1, None).map(|entry| entry.fluid.as_str()),
            Some("minecraft:water")
        );
        // Filtered: the water is tank 0 of the view, the lava is hidden.
        assert_eq!(filtered_fluid_tanks(&fluids, Some("minecraft:water")), 1);
        assert_eq!(
            filtered_fluid(&fluids, 0, Some("minecraft:water"))
                .map(|entry| (entry.fluid.as_str(), entry.amount)),
            Some(("minecraft:water", 1000))
        );
        assert_eq!(filtered_fluid(&fluids, 1, Some("minecraft:water")), None);
        // A filter that matches nothing still shows one empty tank.
        assert_eq!(filtered_fluid_tanks(&fluids, Some("minecraft:oil")), 1);
        assert_eq!(filtered_fluid(&fluids, 0, Some("minecraft:oil")), None);
    }

    #[test]
    fn a_part_with_no_target_makes_the_cable_error() {
        let parts = PartSet::new().with(4, Part::ImporterItem);
        let empty = Store::<()>::new();
        let fluids = Fluids::new();
        let mut present = [true; FACE_COUNT];
        present[4] = false;
        // The part is there but the block on its face is no container: error,
        // not the inactive of a part with nothing to move (upstream's error
        // state, mapped to the target check this port can make).
        assert_eq!(
            status_with_targets(parts, &empty, &fluids, 0, &present),
            Status::Error
        );
        // The same face on a container keeps the channel rule: inactive while
        // the store is empty.
        present[4] = true;
        assert_eq!(
            status_with_targets(parts, &empty, &fluids, 0, &present),
            Status::Inactive
        );
        // Work in the store would read active, but an invalid target wins: the
        // part cannot do its work.
        let mut store = Store::new();
        store.add("minecraft:cobblestone", (), 1);
        present[4] = false;
        assert_eq!(
            status_with_targets(parts, &store, &fluids, 0, &present),
            Status::Error
        );
        assert_eq!(status_for(parts, &store, &fluids, 0), Status::Active);
        assert_eq!(Status::Error.name(), "error");
    }

    #[test]
    fn only_container_parts_can_error() {
        assert_eq!(Part::ImporterItem.target_channel(), Some(Channel::Items));
        assert_eq!(Part::ExporterItem.target_channel(), Some(Channel::Items));
        assert_eq!(Part::InterfaceItem.target_channel(), Some(Channel::Items));
        assert_eq!(Part::ImporterFluid.target_channel(), Some(Channel::Fluids));
        assert_eq!(Part::ExporterFluid.target_channel(), Some(Channel::Fluids));
        assert_eq!(Part::InterfaceFluid.target_channel(), Some(Channel::Fluids));
        assert_eq!(
            Part::InterfaceFilterItem.target_channel(),
            Some(Channel::Items)
        );
        assert_eq!(
            Part::InterfaceFilterFluid.target_channel(),
            Some(Channel::Fluids)
        );
        // The world parts act on the level and the simulator on a player: no
        // container behind the face can be missing for them.
        for part in [
            Part::ImporterWorldItem,
            Part::ExporterWorldItem,
            Part::ImporterWorldBlock,
            Part::ExporterWorldBlock,
            Part::ImporterWorldFluid,
            Part::ExporterWorldFluid,
            Part::PlayerSimulator,
            Part::None,
        ] {
            assert_eq!(part.target_channel(), None, "{part:?}");
            let alone = PartSet::new().with(2, part);
            let empty = Store::<()>::new();
            let no_fluids = Fluids::new();
            let none_present = [false; FACE_COUNT];
            assert_eq!(
                status_with_targets(alone, &empty, &no_fluids, 0, &none_present),
                Status::Inactive,
                "{part:?}"
            );
        }
    }

    #[test]
    fn every_part_names_the_item_it_returns() {
        for part in [
            Part::ImporterItem,
            Part::ExporterItem,
            Part::ImporterFluid,
            Part::ExporterFluid,
            Part::InterfaceItem,
            Part::InterfaceFluid,
            Part::InterfaceFilterItem,
            Part::InterfaceFilterFluid,
            Part::InterfaceEnergy,
            Part::InterfaceFilterEnergy,
            Part::ImporterWorldItem,
            Part::ExporterWorldItem,
            Part::ImporterWorldBlock,
            Part::ExporterWorldBlock,
            Part::ImporterWorldFluid,
            Part::ExporterWorldFluid,
            Part::ImporterWorldEnergy,
            Part::ExporterWorldEnergy,
            Part::PlayerSimulator,
        ] {
            let Some(item) = part.item() else {
                panic!("{part:?} has no item");
            };
            assert!(item.starts_with("integratedtunnels:part_"), "{item}");
            assert_eq!(Part::from_item(&item), Some(part), "{item}");
        }
        assert_eq!(Part::None.item(), None);
        assert_eq!(
            Part::ImporterItem.item().as_deref(),
            Some("integratedtunnels:part_importer_item")
        );
        // The dummy pickaxe is content, not a part; another mod's item is not ours.
        assert_eq!(Part::from_item("integratedtunnels:dummy_pickaxe"), None);
        assert_eq!(Part::from_item("minecraft:stone"), None);
        assert_eq!(Part::from_item(""), None);
    }

    #[test]
    fn a_removed_part_returns_its_item_except_in_creative() {
        assert_eq!(
            removed_part_item(Part::ImporterItem, false).as_deref(),
            Some("integratedtunnels:part_importer_item")
        );
        // Upstream drops nothing in creative (`dropMainElement = false`).
        assert_eq!(removed_part_item(Part::ImporterItem, true), None);
        // An empty face has no part to return.
        assert_eq!(removed_part_item(Part::None, false), None);
    }

    #[test]
    fn every_part_has_a_display_name_and_the_menu_title_names_it_and_its_face() {
        for part in [
            Part::None,
            Part::ImporterItem,
            Part::ExporterItem,
            Part::ImporterFluid,
            Part::ExporterFluid,
            Part::InterfaceItem,
            Part::InterfaceFluid,
            Part::InterfaceFilterItem,
            Part::InterfaceFilterFluid,
            Part::InterfaceEnergy,
            Part::InterfaceFilterEnergy,
            Part::ImporterWorldItem,
            Part::ExporterWorldItem,
            Part::ImporterWorldBlock,
            Part::ExporterWorldBlock,
            Part::ImporterWorldFluid,
            Part::ExporterWorldFluid,
            Part::ImporterWorldEnergy,
            Part::ExporterWorldEnergy,
            Part::PlayerSimulator,
        ] {
            assert!(!part.display_name().is_empty(), "{part:?}");
        }
        assert_eq!(Part::ImporterItem.display_name(), "Item Importer");
        assert_eq!(
            settings_title(Part::ImporterItem, 4),
            "Item Importer (west)"
        );
        assert_eq!(
            settings_title(Part::InterfaceFilterItem, 5),
            "Filtering Item Interface (east)"
        );
        // An out-of-range face still yields a title rather than a panic.
        assert_eq!(settings_title(Part::ImporterItem, 9), "Item Importer (?)");
    }

    #[test]
    fn the_filter_slot_is_only_the_item_filtering_interfaces_first_slot() {
        assert_eq!(
            settings_slot(
                Part::InterfaceFilterItem,
                MenuBacking::Native(FILTER_MENU_SLOT)
            ),
            SettingsSlot::Filter
        );
        // A fluid filter is a fluid id, not an item stack.
        assert_eq!(
            settings_slot(
                Part::InterfaceFilterFluid,
                MenuBacking::Native(FILTER_MENU_SLOT)
            ),
            SettingsSlot::Other
        );
        // Another part's first slot is not a filter.
        assert_eq!(
            settings_slot(Part::ImporterItem, MenuBacking::Native(FILTER_MENU_SLOT)),
            SettingsSlot::Other
        );
        // The second slot is never the filter.
        assert_eq!(
            settings_slot(Part::InterfaceFilterItem, MenuBacking::Native(1)),
            SettingsSlot::Other
        );
        // Player inventory slots move items whichever part the menu is for.
        assert_eq!(
            settings_slot(Part::None, MenuBacking::Player(9)),
            SettingsSlot::Player
        );
        assert_eq!(
            settings_slot(Part::ImporterItem, MenuBacking::Other),
            SettingsSlot::Other
        );
    }

    #[test]
    fn a_filter_click_sets_the_cursor_item_and_an_empty_cursor_clears_it() {
        let stick = Stack {
            item: "minecraft:stick".into(),
            state: (),
            count: 1,
        };
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Filter,
                None,
                Some(&stick),
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::SetFilter(Some("minecraft:stick".into()))
        );
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Filter,
                Some(&stick),
                None,
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::SetFilter(None)
        );
        // Other click types and other slots change no filter.
        assert_eq!(
            plan_settings_click(SettingsSlot::Filter, None, Some(&stick), false, 1, 64),
            SettingsClick::Nothing
        );
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Other,
                None,
                Some(&stick),
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn a_player_slot_click_moves_stacks_as_a_chest_would() {
        let stick = Stack {
            item: "minecraft:stick".into(),
            state: (),
            count: 8,
        };
        let stone = Stack {
            item: "minecraft:cobblestone".into(),
            state: (),
            count: 3,
        };
        // Empty cursor: the whole stack, or half (rounded up) with the right button.
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                Some(&stick),
                None,
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Take { amount: 8 }
        );
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                Some(&stick),
                None,
                true,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Take { amount: 4 }
        );
        // Empty slot: the whole cursor, or one.
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                None,
                Some(&stone),
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Place { amount: 3 }
        );
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                None,
                Some(&stone),
                true,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Place { amount: 1 }
        );
        // Same item: up to the room (the stack cap), one with the right button.
        let nearly_full = Stack {
            item: "minecraft:stick".into(),
            state: (),
            count: 62,
        };
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                Some(&nearly_full),
                Some(&stick),
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Place { amount: 2 }
        );
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                Some(&nearly_full),
                Some(&stick),
                true,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Place { amount: 1 }
        );
        // Different items: a swap.
        assert_eq!(
            plan_settings_click(
                SettingsSlot::Player,
                Some(&stick),
                Some(&stone),
                false,
                CLICK_PICKUP,
                64
            ),
            SettingsClick::Swap
        );
        // Nothing in either: nothing.
        assert_eq!(
            plan_settings_click(SettingsSlot::Player, None, None, false, CLICK_PICKUP, 64),
            SettingsClick::Nothing
        );
        // Non-pickup clicks are not executed.
        assert_eq!(
            plan_settings_click(SettingsSlot::Player, Some(&stick), None, false, 1, 64),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn the_energy_interface_is_a_saved_energy_part_and_drives_the_status() {
        // Upstream's Energy Interface attaches the energy buffer on its face to
        // the network's energy channel and exposes the channel back to it
        // (`PartTypeInterfaceEnergy.EnergyStorage` forwards to the channel's
        // external handler). A seventh state value on six faces would exceed
        // the pin's 65,536-state cap, so it is saved in the block entity.
        assert_eq!(
            Part::from_name("interface_energy"),
            Some(Part::InterfaceEnergy)
        );
        assert_eq!(Part::InterfaceEnergy.name(), "interface_energy");
        assert_eq!(Part::InterfaceEnergy.display_name(), "Energy Interface");
        assert!(Part::InterfaceEnergy.is_saved());
        assert!(!Part::InterfaceEnergy.is_world());
        assert!(!Part::InterfaceEnergy.is_item());
        assert!(!Part::InterfaceEnergy.is_fluid());
        assert!(!Part::InterfaceEnergy.is_filtering_interface());
        assert_eq!(
            Part::InterfaceEnergy.target_channel(),
            Some(Channel::Energy)
        );
        assert_eq!(
            Part::from_item("integratedtunnels:part_interface_energy"),
            Some(Part::InterfaceEnergy)
        );
        let parts = PartSet::new().with(3, Part::InterfaceEnergy);
        let empty = Store::<()>::new();
        let fluids = Fluids::new();
        assert_eq!(status_for(parts, &empty, &fluids, 0), Status::Inactive);
        assert_eq!(status_for(parts, &empty, &fluids, 100), Status::Active);
        // The item channel is not its work.
        let mut items: Store = Store::new();
        items.add("minecraft:cobblestone", (), 1);
        assert_eq!(status_for(parts, &items, &fluids, 0), Status::Inactive);
    }

    #[test]
    fn the_filtering_energy_interface_is_a_saved_energy_part_with_a_range_filter() {
        assert_eq!(
            Part::from_name("interface_filter_energy"),
            Some(Part::InterfaceFilterEnergy)
        );
        assert_eq!(
            Part::InterfaceFilterEnergy.name(),
            "interface_filter_energy"
        );
        assert_eq!(
            Part::InterfaceFilterEnergy.display_name(),
            "Filtering Energy Interface"
        );
        assert!(Part::InterfaceFilterEnergy.is_saved());
        assert!(Part::InterfaceFilterEnergy.is_filtering_interface());
        assert_eq!(
            Part::InterfaceFilterEnergy.target_channel(),
            Some(Channel::Energy)
        );
        assert_eq!(
            Part::from_item("integratedtunnels:part_interface_filter_energy"),
            Some(Part::InterfaceFilterEnergy)
        );
        // The item and fluid filtering variants are their own parts.
        assert!(Part::InterfaceFilterItem.is_filtering_interface());
        assert!(Part::InterfaceFilterFluid.is_filtering_interface());
        assert!(!Part::InterfaceFluid.is_filtering_interface());
    }

    #[test]
    fn an_energy_filter_passes_only_amounts_in_its_range() {
        // No filter admits everything.
        assert!(EnergyFilter::ANY.passes(0));
        assert!(EnergyFilter::ANY.passes(5000));
        assert!(EnergyFilter::ANY.passes(u32::MAX));
        let range = EnergyFilter::new(6000, 7000);
        assert!(!range.passes(5999));
        assert!(range.passes(6000));
        assert!(range.passes(6500));
        assert!(range.passes(7000));
        assert!(!range.passes(7001));
        // A reversed range passes nothing.
        assert!(!EnergyFilter::new(7000, 6000).passes(6500));
        assert_eq!(describe_energy_filter(range), "6000..7000");
    }

    #[test]
    fn an_energy_filter_is_parsed_from_min_colon_max() {
        assert_eq!(
            parse_energy_filter("6000:7000"),
            Some(EnergyFilter::new(6000, 7000))
        );
        assert_eq!(parse_energy_filter("0:0"), Some(EnergyFilter::new(0, 0)));
        assert_eq!(parse_energy_filter("0:4294967295"), Some(EnergyFilter::ANY));
        // A reversed range, a missing side, a non-number and an extra colon fail.
        assert_eq!(parse_energy_filter("10:5"), None);
        assert_eq!(parse_energy_filter("6000"), None);
        assert_eq!(parse_energy_filter("abc"), None);
        assert_eq!(parse_energy_filter("1:2:3"), None);
        assert_eq!(parse_energy_filter(""), None);
    }

    #[test]
    fn plan_filtered_energy_move_is_bounded_by_source_room_rate_and_filter() {
        let wide = NETWORK_ENERGY_CAPACITY;
        // The rate bounds a wide move.
        assert_eq!(
            plan_filtered_energy_move(5000, 0, wide, ENERGY_RATE, EnergyFilter::ANY),
            1000
        );
        // A small source moves what it holds.
        assert_eq!(
            plan_filtered_energy_move(500, 0, wide, ENERGY_RATE, EnergyFilter::ANY),
            500
        );
        // The channel's room still bounds it.
        assert_eq!(
            plan_filtered_energy_move(5000, 999_500, 1_000_000, ENERGY_RATE, EnergyFilter::ANY),
            500
        );
        // A filter set above the source's amount passes nothing; one that
        // includes it moves as without a filter.
        assert_eq!(
            plan_filtered_energy_move(5000, 0, wide, ENERGY_RATE, EnergyFilter::new(6000, 7000)),
            0
        );
        assert_eq!(
            plan_filtered_energy_move(5000, 0, wide, ENERGY_RATE, EnergyFilter::new(0, 5000)),
            1000
        );
        // An empty source moves nothing, filtered or not.
        assert_eq!(
            plan_filtered_energy_move(0, 0, wide, ENERGY_RATE, EnergyFilter::ANY),
            0
        );
    }

    #[test]
    fn a_filtered_energy_handler_moves_only_amounts_in_its_range() {
        // Insert: the room, when the amount that would move passes.
        assert_eq!(
            plan_filtered_energy_insert(0, 10_000, 5000, EnergyFilter::ANY),
            5000
        );
        assert_eq!(
            plan_filtered_energy_insert(9000, 10_000, 5000, EnergyFilter::ANY),
            1000
        );
        assert_eq!(
            plan_filtered_energy_insert(0, 10_000, 5000, EnergyFilter::new(6000, 7000)),
            0
        );
        assert_eq!(
            plan_filtered_energy_insert(0, 10_000, 6500, EnergyFilter::new(6000, 7000)),
            6500
        );
        // Extract: what the channel holds, when the amount that would leave passes.
        assert_eq!(
            plan_filtered_energy_extract(5000, 1000, EnergyFilter::ANY),
            1000
        );
        assert_eq!(
            plan_filtered_energy_extract(500, 1000, EnergyFilter::ANY),
            500
        );
        assert_eq!(
            plan_filtered_energy_extract(5000, 1000, EnergyFilter::new(6000, 7000)),
            0
        );
        assert_eq!(
            plan_filtered_energy_extract(5000, 1000, EnergyFilter::new(0, 5000)),
            1000
        );
    }
}
