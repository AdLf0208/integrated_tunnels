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

/// The parts a broken cable drops, with their faces, in face order: the
/// state's parts and the block entity's saved ones alike (the caller has
/// already merged them with [`with_saved_parts`]). Upstream's
/// `PartHelpers.removePart` asks each part for its drops and spawns them when
/// the cable is removed; the face is what lets the drop carry the part's saved
/// state back.
pub fn broken_cable_parts(parts: PartSet) -> Vec<(usize, Part)> {
    (0..FACE_COUNT)
        .filter_map(|face| {
            let part = parts.get(face)?;
            (part != Part::None).then_some((face, part))
        })
        .collect()
}

/// The part items a broken cable drops, in face order: one item per occupied
/// face, the state's parts and the block entity's saved ones alike. A cable
/// with no part drops only its own loot.
pub fn broken_cable_part_items(parts: PartSet) -> Vec<String> {
    broken_cable_parts(parts)
        .into_iter()
        .filter_map(|(_, part)| part.item())
        .collect()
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

/// Everything one cable saves of its network's channels: the item store, the
/// fluid channel, the energy channel and the simulated player's inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Channels<D = ()> {
    pub items: Store<D>,
    pub fluids: Fluids,
    pub energy: u32,
    pub player: Vec<PlayerSlot<D>>,
}

impl<D> Default for Channels<D> {
    fn default() -> Channels<D> {
        Channels {
            items: Store::new(),
            fluids: Fluids::new(),
            energy: 0,
            player: Vec::new(),
        }
    }
}

/// The one channel set a network's cables share, and the cables whose own copies
/// must be cleared: `cables` holds one saved set per cable, and they are merged
/// in position order (the root is the lowest position, so its entries come
/// first). A cable that joins below an old root re-roots the network; without
/// this adoption the old root's channels would never be read again.
///
/// Items merge by item and state, fluids by id, both summing, and energy sums
/// (saturating). The simulated player's record is the **first non-empty** one:
/// it mirrors one fake player shared by the whole level, so two cables' records
/// are the same inventory seen twice and must never be added.
pub fn adopt_network_channels<D: Clone + PartialEq>(
    cables: impl IntoIterator<Item = (Pos, Channels<D>)>,
) -> (Channels<D>, Vec<Pos>) {
    let mut cables: Vec<(Pos, Channels<D>)> = cables.into_iter().collect();
    cables.sort_by_key(|(pos, _)| *pos);
    cables.dedup_by_key(|(pos, _)| *pos);
    let Some(root) = cables.first().map(|(pos, _)| *pos) else {
        return (Channels::default(), Vec::new());
    };
    let mut merged = Channels::default();
    let mut clear = Vec::new();
    for (pos, channels) in cables {
        let holds_anything = !channels.items.is_empty()
            || !channels.fluids.is_empty()
            || channels.energy != 0
            || !channels.player.is_empty();
        if !holds_anything {
            continue;
        }
        merge_channels(&mut merged, &channels);
        if pos != root {
            clear.push(pos);
        }
    }
    (merged, clear)
}

/// Merges one saved channel set into `merged` with the network's rule: items
/// and fluids by id (summing), energy summed (saturating), the player record
/// only when `merged` has none yet (it mirrors one shared fake player).
fn merge_channels<D: Clone + PartialEq>(merged: &mut Channels<D>, channels: &Channels<D>) {
    merged.items.merge(&channels.items);
    merged.fluids.merge(&channels.fluids);
    merged.energy = merged.energy.saturating_add(channels.energy);
    if merged.player.is_empty() {
        merged.player = channels.player.clone();
    }
}

/// A cable's saved channel set captured when its block entity was removed,
/// before the network's next pass could read it: the level it stood in, the
/// position it was removed from, and what it held. See
/// [`adopt_removed_channels`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removed<D = ()> {
    pub dimension: String,
    pub pos: Pos,
    pub channels: Channels<D>,
}

/// Adopts the channel sets of removed cables into a network's channels: a set
/// is taken when the network has a cable touching the position it was removed
/// from, so breaking the root hands its store to the surviving network instead
/// of dropping it with the block entity. A set is also matched by `dimension`,
/// the level's name, because the removal hook and the pass hold different level
/// handles. Sets merge in capture order with the network's rule
/// ([`merge_channels`]); the answer's second half is the positions taken, so
/// the caller drops exactly those once its pass commits and a network never
/// takes one twice.
pub fn adopt_removed_channels<D: Clone + PartialEq>(
    channels: Channels<D>,
    network: &[Pos],
    dimension: Option<&str>,
    removed: &[Removed<D>],
) -> (Channels<D>, Vec<Pos>) {
    let mut merged = channels;
    let mut taken = Vec::new();
    for orphan in removed {
        if Some(orphan.dimension.as_str()) != dimension {
            continue;
        }
        if !network
            .iter()
            .any(|cable| neighbours(*cable).contains(&orphan.pos))
        {
            continue;
        }
        merge_channels(&mut merged, &orphan.channels);
        taken.push(orphan.pos);
    }
    (merged, taken)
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

    /// Merges `other` into this store: an entry for the same item and state adds
    /// its count in place (this store's order stays), a new entry is appended in
    /// `other`'s order.
    pub fn merge(&mut self, other: &Store<D>) {
        for stack in &other.entries {
            self.add(&stack.item, stack.state.clone(), stack.count);
        }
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

/// Where the far end of an item import is: a container outside the network, or
/// the network's own interface handler (the item store exposed on a cable face).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemEnd {
    /// A container outside the network: the items join the store.
    External,
    /// The network's own interface handler: it debits the very store the pass
    /// holds, so the pass's copy must not change again.
    OwnChannel,
}

/// Records items the engine actually took from an item source; answers the
/// store's total for that item and state. An external container's items join the
/// store, while a pull through the network's own handler is a round trip that
/// nets zero: the handler already saved the same store's debit, and upstream's
/// network item store is one object.
pub fn credit_item_import<D: Clone + PartialEq>(
    store: &mut Store<D>,
    moved: &ImportMove<D>,
    source: ItemEnd,
) -> u32 {
    match source {
        ItemEnd::External => commit_import(store, moved),
        ItemEnd::OwnChannel => store
            .entries()
            .iter()
            .find(|stack| stack.item == moved.item && stack.state == moved.state)
            .map_or(0, |stack| stack.count),
    }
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

/// The simulated player's inventory a fresh fake player is seeded from: a
/// world reload recreates the player empty, so the network's saved record is
/// what the channel held. Once the live inventory holds anything it is the
/// truth and nothing is restored - a restore would duplicate what an exporter
/// already took out.
pub fn restore_player<D: Clone>(
    saved: &[PlayerSlot<D>],
    live: &[PlayerSlot<D>],
) -> Option<Vec<PlayerSlot<D>>> {
    if live.is_empty() && !saved.is_empty() {
        Some(saved.to_vec())
    } else {
        None
    }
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

    /// Merges `other` into this channel: an entry for the same fluid adds its
    /// amount in place (this channel's order stays), a new fluid is appended in
    /// `other`'s order.
    pub fn merge(&mut self, other: &Fluids) {
        for entry in &other.entries {
            self.add(&entry.fluid, entry.amount);
        }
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

/// Where the far end of a fluid import is: a tank outside the network, or the
/// network's own interface handler (the fluid channel exposed on a cable face).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidEnd {
    /// A tank outside the network: the fluid joins the channel.
    External,
    /// The network's own interface handler: it debits the very channel the pass
    /// holds, so the pass's copy must not change again.
    OwnChannel,
}

/// Records fluid the engine actually took from a fluid source; answers the
/// channel's total for that fluid. An external tank's fluid joins the channel,
/// while a pull through the network's own handler is a round trip that nets
/// zero: the handler already saved the same channel's debit, and upstream's
/// network fluid channel is one object.
pub fn credit_fluid_import(fluids: &mut Fluids, moved: &FluidImport, source: FluidEnd) -> u32 {
    match source {
        FluidEnd::External => commit_fluid_import(fluids, moved),
        FluidEnd::OwnChannel => fluids
            .entries()
            .iter()
            .find(|entry| entry.fluid == moved.fluid)
            .map_or(0, |entry| entry.amount),
    }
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

/// Where the far end of an energy move is: a buffer outside the network, or the
/// network's own interface handler (the energy channel exposed on a cable face).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergyEnd {
    /// A buffer outside the network: the FE joins or leaves the channel.
    External,
    /// The network's own interface handler: it debits or credits the very
    /// channel the pass holds, so the pass's copy must not change again.
    OwnChannel,
}

/// The channel after an importer took `taken` FE from an energy source: an
/// external buffer's FE joins the channel (bounded by its capacity), while a
/// pull through the network's own handler is a round trip that nets zero -
/// upstream's network energy storage is one object, so extracting from it and
/// inserting the same FE back leaves it unchanged.
pub fn credit_energy_import(channel: u32, taken: u32, source: EnergyEnd) -> u32 {
    match source {
        EnergyEnd::External => channel.saturating_add(taken).min(NETWORK_ENERGY_CAPACITY),
        EnergyEnd::OwnChannel => channel,
    }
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

/// The state a part's item carries when the part leaves its face: the part it
/// was, and the filter saved beside it (an item or fluid id, or an energy
/// range). Upstream's `IPartType.getItemStack(…, saveState)` writes the part's
/// state into the item's NBT; this is that state in this port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartState {
    /// The part the item came from.
    pub part: Part,
    /// The filter id of a filtering item or fluid interface.
    pub filter: Option<String>,
    /// The min/max range of a filtering energy interface.
    pub energy: Option<EnergyFilter>,
}

impl PartState {
    /// Whether the item carries nothing worth restoring.
    pub fn is_empty(&self) -> bool {
        self.part == Part::None || (self.filter.is_none() && self.energy.is_none())
    }
}

/// The state a part hands to its dropped item: only a filtering interface has
/// one, and only its own kind (an id for the item and fluid variants, a range
/// for the energy one). Every other part drops a plain item.
pub fn part_state(part: Part, filter: Option<&str>, energy: Option<EnergyFilter>) -> PartState {
    let mut state = PartState {
        part,
        filter: None,
        energy: None,
    };
    if part == Part::InterfaceFilterItem || part == Part::InterfaceFilterFluid {
        state.filter = filter.map(str::to_owned);
    } else if part == Part::InterfaceFilterEnergy {
        state.energy = energy;
    }
    state
}

/// The filter id a placement restores from a carried state: only on the part
/// that carried it, and only for the id-filtering variants.
pub fn restored_filter(part: Part, carried: &PartState) -> Option<&str> {
    let id_filter = part == Part::InterfaceFilterItem || part == Part::InterfaceFilterFluid;
    if carried.part != part || !id_filter {
        return None;
    }
    carried.filter.as_deref()
}

/// The energy range a placement restores from a carried state: only on the
/// filtering energy interface that carried it.
pub fn restored_energy_filter(part: Part, carried: &PartState) -> Option<EnergyFilter> {
    if carried.part != part || part != Part::InterfaceFilterEnergy {
        return None;
    }
    carried.energy
}

/// The rows of a part's settings menu: three rows of nine slots, the standard
/// chest menu `ServerPlayer.openMenu` opens (upstream's part screen is a custom
/// container; this pin's stamped menu surface is the chest menu plus
/// [`MenuRef`](mod_api::MenuRef) slots). Three rows keep the player inventory at
/// its usual place, which the click coordinates are laid out from.
pub const SETTINGS_MENU_ROWS: u8 = 3;

/// The settings-menu slot that shows a filtering interface's filter.
pub const FILTER_MENU_SLOT: usize = 0;

/// Vanilla's `ClickType.PICKUP` id, the plain click the settings menu
/// executes (the pin's menus move nothing themselves: the mod does, as
/// enderstorage's pouch menu does).
pub const CLICK_PICKUP: i32 = 0;

/// Vanilla's `ClickType.QUICK_MOVE` id, the shift-click: the one click kind
/// that moves a stack between the menu and the player without a cursor.
pub const CLICK_QUICK_MOVE: i32 = 1;

/// Vanilla's `ClickType.SWAP` id, the number-key (and F) click: the button is
/// the hotbar slot it exchanges with the clicked one.
pub const CLICK_SWAP: i32 = 2;

/// Vanilla's `ClickType.CLONE` id, the middle click: in creative it copies the
/// hovered stack onto an empty cursor.
pub const CLICK_CLONE: i32 = 3;

/// Vanilla's `ClickType.THROW` id, the drop key (Q): one item, or the whole
/// stack with the right button (Ctrl+Q).
pub const CLICK_THROW: i32 = 4;

/// Vanilla's `ClickType.QUICK_CRAFT` id, the drag: the button packs the stage
/// (`button & 3`: 0 start, 1 over a slot, 2 release) and the type
/// (`(button >> 2) & 3`: 0 even, 1 one each, 2 all in creative).
pub const CLICK_QUICK_CRAFT: i32 = 5;

/// Vanilla's `ClickType.PICKUP_ALL` id, the double click: with a stack on the
/// cursor, gather every matching stack from the inventory onto it (the pin's
/// `pickup_all`).
pub const CLICK_PICKUP_ALL: i32 = 6;

/// The button of a [`CLICK_SWAP`] click that names the off hand instead of a
/// hotbar slot (`key.swapOffhand`, F; the pin's `HotbarKey::Offhand`).
pub const OFFHAND_BUTTON: i32 = 40;

/// The off hand's `ENTITY_ITEMS` index: a swap with the off hand must not
/// target that slot itself (vanilla's `swap` returns for its own slot).
pub const OFFHAND_INVENTORY_SLOT: usize = 40;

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
    /// A player inventory slot a click may move items in, by its menu slot
    /// index (the pin lists the player's 36 slots first: hotbar 0-8, main
    /// inventory 9-35).
    Player(usize),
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
        MenuBacking::Player(index) => SettingsSlot::Player(index),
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
    /// Set the filter to this item id (or clear it) and give the carried stack
    /// back to the player's inventory: the shift-click on the filter slot, which
    /// consumes nothing because the filter is a display, not storage.
    SetFilterAndReturn(Option<String>),
    /// Take `amount` of the clicked slot's stack onto the cursor.
    Take { amount: u32 },
    /// Put `amount` of the cursor into the clicked slot.
    Place { amount: u32 },
    /// Exchange the clicked slot's stack with the cursor's.
    Swap,
    /// Exchange the clicked slot with this hotbar slot (the number key's
    /// click, vanilla's `swap`).
    SwapWithHotbar { hotbar: usize },
    /// Exchange the clicked slot with the player's off hand (the F key,
    /// vanilla's `swap` with button [`OFFHAND_BUTTON`]).
    SwapWithOffhand,
    /// Copy this many of the clicked slot's item onto the cursor (the middle
    /// click in creative, vanilla's `clone`).
    Clone { count: u32 },
    /// Drop this many of the clicked slot's stack into the world (the drop
    /// key, vanilla's `throw`).
    Throw { amount: u32 },
    /// Gather these amounts from these player slots (by index) onto the
    /// cursor: the double click, vanilla's `pickup_all`.
    PickupAll { from: Vec<(usize, u32)> },
}

/// One click in a part's settings menu, as the game delivered it.
///
/// `D` is what tells two stacks of the same item apart (the glue's component
/// patch; `()` when the menu carries no components): every stack field uses it,
/// so a plan compares exactly what the caller can see.
#[derive(Clone, Copy, Debug)]
pub struct MenuClick<'a, D = ()> {
    /// What the clicked slot is for.
    pub slot: SettingsSlot,
    /// The clicked slot's stack.
    pub slot_stack: Option<&'a Stack<D>>,
    /// The stack on the cursor.
    pub cursor: Option<&'a Stack<D>>,
    /// The stack of the hotbar slot a swap click names (`button`).
    pub hotbar_stack: Option<&'a Stack<D>>,
    /// The off hand's stack when the swap click names it (`button` is
    /// [`OFFHAND_BUTTON`]).
    pub offhand_stack: Option<&'a Stack<D>>,
    /// Whether the player is in creative (a middle click copies only there).
    pub creative: bool,
    /// The mouse button (0 left, 1 right); for a swap, the hotbar slot index.
    pub button: i32,
    /// Vanilla's click type id ([`CLICK_PICKUP`], [`CLICK_QUICK_MOVE`],
    /// [`CLICK_SWAP`], [`CLICK_CLONE`], [`CLICK_THROW`], [`CLICK_QUICK_CRAFT`],
    /// [`CLICK_PICKUP_ALL`]).
    pub mode: i32,
    /// The clicked item's stack size.
    pub max_stack: u32,
    /// Every player inventory slot of the menu, by its index: the sources a
    /// pickup-all gathers from (empty when the click kind never gathers).
    pub player_slots: &'a [Option<Stack<D>>],
}

/// Decide one click in a part's settings menu.
///
/// The rules are vanilla's for a player inventory slot (a pickup click takes,
/// places, merges or swaps; a number key exchanges with its hotbar slot; the
/// drop key throws; a middle click copies in creative) and a settings rule for
/// the filter slot: the cursor item becomes the filter, an empty cursor clears
/// it, and nothing is moved out of the slot (it shows the filter, it does not
/// store it). A shift-click on the filter sets it and gives the carried stack
/// back. Every other slot and click type moves nothing, so nothing a player
/// carries can enter a menu slot this mod does not read. A drag is answered by
/// [`QuickCraftDrag`] across its clicks, and a double click gathers matching
/// stacks onto the carried one.
pub fn plan_settings_click<D: PartialEq>(click: &MenuClick<'_, D>) -> SettingsClick {
    let right = click.button == 1;
    match click.mode {
        CLICK_PICKUP => match click.slot {
            SettingsSlot::Filter => {
                SettingsClick::SetFilter(click.cursor.map(|carried| carried.item.clone()))
            }
            SettingsSlot::Player(_) => match (click.slot_stack, click.cursor) {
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
                (Some(held), Some(carried)) if same_stack(held, carried) => {
                    let room = click.max_stack.saturating_sub(held.count);
                    SettingsClick::Place {
                        amount: (if right { 1 } else { room }).min(carried.count),
                    }
                }
                (Some(_), Some(_)) => SettingsClick::Swap,
                (None, None) => SettingsClick::Nothing,
            },
            SettingsSlot::Other => SettingsClick::Nothing,
        },
        // Shift-click: the filter is the only slot this menu can quick-move
        // to, and it consumes nothing, so the carried stack goes back to the
        // player. The player slots have no storage slot to move into (the
        // other native slots are inert), so a shift-click there moves nothing.
        CLICK_QUICK_MOVE => match (click.slot, click.cursor) {
            (SettingsSlot::Filter, Some(carried)) => {
                SettingsClick::SetFilterAndReturn(Some(carried.item.clone()))
            }
            _ => SettingsClick::Nothing,
        },
        // Number key or F: the clicked slot and the named hotbar slot (or the
        // off hand, button 40) exchange their stacks (vanilla's `swap`).
        // Clicking the named slot itself moves nothing, and the filter display
        // has no storage to exchange.
        CLICK_SWAP => match click.slot {
            SettingsSlot::Player(index)
                if click.button == OFFHAND_BUTTON
                    && index != OFFHAND_INVENTORY_SLOT
                    && (click.slot_stack.is_some() || click.offhand_stack.is_some()) =>
            {
                SettingsClick::SwapWithOffhand
            }
            SettingsSlot::Player(index)
                if (0..9).contains(&click.button)
                    && index != click.button as usize
                    && (click.slot_stack.is_some() || click.hotbar_stack.is_some()) =>
            {
                SettingsClick::SwapWithHotbar {
                    hotbar: click.button as usize,
                }
            }
            _ => SettingsClick::Nothing,
        },
        // Middle click: in creative it copies the hovered stack at its full size
        // onto an empty cursor (vanilla's `clone`).
        CLICK_CLONE => match click.slot {
            SettingsSlot::Player(_)
                if click.creative && click.cursor.is_none() && click.slot_stack.is_some() =>
            {
                SettingsClick::Clone {
                    count: click.max_stack,
                }
            }
            _ => SettingsClick::Nothing,
        },
        // Drop key: one item leaves the clicked player slot for the world, or
        // the whole stack with the right button (Ctrl+Q); the cursor must be
        // empty, as vanilla's throw branch requires.
        CLICK_THROW => match (click.slot, click.cursor, click.slot_stack) {
            (SettingsSlot::Player(_), None, Some(held)) => SettingsClick::Throw {
                amount: if right { held.count } else { 1 },
            },
            _ => SettingsClick::Nothing,
        },
        // Double click: with a stack carried, gather every matching stack onto
        // it (vanilla's `pickup_all`). The clicked slot must be empty: a stack
        // there was picked up by the press that precedes this click, and the
        // gather returns. The inert slots gather nothing, as every click on
        // them moves nothing.
        CLICK_PICKUP_ALL => match (click.slot, click.cursor, click.slot_stack) {
            (SettingsSlot::Player(_), Some(carried), None) => SettingsClick::PickupAll {
                from: gather_plan(carried, click.player_slots, right, click.max_stack),
            },
            _ => SettingsClick::Nothing,
        },
        _ => SettingsClick::Nothing,
    }
}

/// Whether two stacks are the same item in the same state: vanilla's
/// `ItemStack.isSameItemSameComponents`, which the pin's `quick_replace` and
/// its pickup merge both compare (the state is the glue's component patch).
fn same_stack<D: PartialEq>(a: &Stack<D>, b: &Stack<D>) -> bool {
    a.item == b.item && a.state == b.state
}

/// Vanilla's `pickup_all` gather: every stack of `slots` matching `carried`'s
/// item **and state** (the pin's `quick_replace` compares
/// `ItemStack.isSameItemSameComponents`), in the button's direction, capped at
/// `max` (the carried stack's maximum). Two passes: the first skips full stacks
/// so a partial one tops up first, the second takes from them too.
fn gather_plan<D: PartialEq>(
    carried: &Stack<D>,
    slots: &[Option<Stack<D>>],
    right: bool,
    max: u32,
) -> Vec<(usize, u32)> {
    let mut have = carried.count;
    let mut plan = Vec::new();
    // The gather takes as it goes (vanilla mutates the slots); the counts the
    // plan has already claimed are tracked so a later pass cannot take twice.
    let mut left: Vec<u32> = slots
        .iter()
        .map(|slot| slot.as_ref().map_or(0, |stack| stack.count))
        .collect();
    let total = slots.len() as isize;
    let (start, step) = if right { (total - 1, -1) } else { (0, 1) };
    for pass in 0..2 {
        let mut i = start;
        while i >= 0 && i < total && have < max {
            let index = i as usize;
            i += step;
            let Some(stack) = &slots[index] else {
                continue;
            };
            if !same_stack(stack, carried) || (pass == 0 && left[index] == max) {
                continue;
            }
            let taken = left[index].min(max - have);
            if taken > 0 {
                left[index] -= taken;
                have += taken;
                plan.push((index, taken));
            }
        }
    }
    plan
}

/// A drag (vanilla's quick craft) in a part's settings menu, kept across the
/// clicks the screen sends: the start, one per crossed slot, and the release.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct QuickCraftDrag {
    /// Vanilla's `quick_status`: 0 idle, 1 collecting.
    status: u8,
    /// Vanilla's `quick_type`: 0 even, 1 one each, 2 all (creative only).
    kind: i32,
    /// The slots crossed so far and the stacks they held when crossed.
    slots: Vec<DragSlot>,
}

/// One slot a drag crossed.
#[derive(Debug, PartialEq, Eq)]
struct DragSlot {
    /// The slot's menu index.
    index: usize,
    /// The item it held (none when empty).
    item: Option<String>,
    /// Its count when crossed (0 when empty).
    count: u32,
}

/// What one quick-craft click did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragStep {
    /// Nothing to do: not this drag's stage, no cursor, or no destination.
    Nothing,
    /// The drag started, or a slot joined it.
    Collected,
    /// The drag ended: move these amounts from the cursor into each slot.
    Release(Vec<(usize, u32)>),
}

impl QuickCraftDrag {
    /// Whether a drag is collecting (the next click of another kind ends it).
    pub fn active(&self) -> bool {
        self.status != 0
    }

    /// Forget the drag: the menu closed, or another click arrived.
    pub fn reset(&mut self) {
        *self = QuickCraftDrag::default();
    }

    /// One click of the drag, with `button` as the game masks it.
    pub fn click(&mut self, click: &MenuClick<'_>) -> DragStep {
        let stage = click.button & 3;
        let kind = (click.button >> 2) & 3;
        let Some(cursor) = click.cursor else {
            self.reset();
            return DragStep::Nothing;
        };
        match stage {
            0 => {
                if kind != 0 && kind != 1 && !(kind == 2 && click.creative) {
                    self.reset();
                    return DragStep::Nothing;
                }
                self.status = 1;
                self.kind = kind;
                self.slots.clear();
                DragStep::Collected
            }
            1 => {
                if self.status != 1 {
                    return DragStep::Nothing;
                }
                match click.slot {
                    SettingsSlot::Player(index)
                        if !self.slots.iter().any(|slot| slot.index == index)
                            && click.slot_stack.is_none_or(|held| held.item == cursor.item) =>
                    {
                        self.slots.push(DragSlot {
                            index,
                            item: click.slot_stack.map(|held| held.item.clone()),
                            count: click.slot_stack.map_or(0, |held| held.count),
                        });
                        DragStep::Collected
                    }
                    _ => DragStep::Nothing,
                }
            }
            2 => {
                if self.status != 1 {
                    return DragStep::Nothing;
                }
                let kind = self.kind;
                let slots = std::mem::take(&mut self.slots);
                self.reset();
                let spread = spread_drag(kind, cursor, &slots, click.max_stack);
                if spread.is_empty() {
                    DragStep::Nothing
                } else {
                    DragStep::Release(spread)
                }
            }
            _ => {
                self.reset();
                DragStep::Nothing
            }
        }
    }
}

/// The split a released drag makes: how many go into each crossed slot, bounded
/// by the slot's room and by what the cursor still holds. Vanilla places
/// `count / slots` (even), one (one each) or the full stack (all, creative) per
/// slot; the leftover stays on the cursor.
fn spread_drag(
    kind: i32,
    cursor: &Stack<()>,
    slots: &[DragSlot],
    max_stack: u32,
) -> Vec<(usize, u32)> {
    if slots.is_empty() {
        return Vec::new();
    }
    let each = match kind {
        1 => 1,
        2 => max_stack,
        _ => cursor.count / slots.len() as u32,
    };
    let mut left = cursor.count;
    let mut spread = Vec::new();
    for slot in slots {
        let room = match &slot.item {
            Some(item) if *item != cursor.item => 0,
            Some(_) => max_stack.saturating_sub(slot.count),
            None => max_stack,
        };
        let want = each
            .saturating_add(slot.count)
            .min(slot.count.saturating_add(room))
            .min(slot.count.saturating_add(left));
        let amount = want.saturating_sub(slot.count);
        left = left.saturating_sub(amount);
        if amount > 0 {
            spread.push((slot.index, amount));
        }
    }
    spread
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
    fn a_broken_cable_drops_every_part_on_it_in_face_order() {
        // A state part (up), a saved one (south) and another state part (east):
        // the drop list is every part, in face order, one item each.
        let parts = PartSet::new()
            .with(5, Part::ExporterItem)
            .with(1, Part::ImporterItem)
            .with(3, Part::ImporterWorldItem);
        assert_eq!(
            broken_cable_part_items(parts),
            vec![
                "integratedtunnels:part_importer_item".to_string(),
                "integratedtunnels:part_importer_world_item".to_string(),
                "integratedtunnels:part_exporter_item".to_string(),
            ]
        );
        // A cable with no part drops nothing of its own (its loot is the game's).
        assert!(broken_cable_part_items(PartSet::new()).is_empty());
        // A lone saved part drops too: the block entity's carrier is not special.
        assert_eq!(
            broken_cable_part_items(PartSet::new().with(0, Part::PlayerSimulator)),
            vec!["integratedtunnels:part_player_simulator".to_string()]
        );
    }

    #[test]
    fn a_broken_cable_names_every_part_with_its_face_in_order() {
        let parts = PartSet::new()
            .with(3, Part::ImporterWorldItem)
            .with(5, Part::ExporterItem)
            .with(1, Part::ImporterItem);
        assert_eq!(
            broken_cable_parts(parts),
            vec![
                (1, Part::ImporterItem),
                (3, Part::ImporterWorldItem),
                (5, Part::ExporterItem),
            ]
        );
        assert!(broken_cable_parts(PartSet::new()).is_empty());
        // The item list is the same parts, without their faces.
        assert_eq!(
            broken_cable_part_items(parts),
            vec![
                "integratedtunnels:part_importer_item".to_string(),
                "integratedtunnels:part_importer_world_item".to_string(),
                "integratedtunnels:part_exporter_item".to_string(),
            ]
        );
    }

    #[test]
    fn a_dropped_part_carries_its_saved_filter_and_only_its_own_kind() {
        // A filtering item interface carries the filter saved beside it...
        let carried = part_state(
            Part::InterfaceFilterItem,
            Some("minecraft:cobblestone"),
            None,
        );
        assert_eq!(carried.part, Part::InterfaceFilterItem);
        assert_eq!(carried.filter.as_deref(), Some("minecraft:cobblestone"));
        assert!(carried.energy.is_none());
        assert!(!carried.is_empty());
        // ... and restores it only on the same part.
        assert_eq!(
            restored_filter(Part::InterfaceFilterItem, &carried),
            Some("minecraft:cobblestone")
        );
        assert_eq!(restored_filter(Part::InterfaceFilterFluid, &carried), None);
        assert_eq!(restored_filter(Part::InterfaceFilterEnergy, &carried), None);
        assert_eq!(restored_filter(Part::ImporterItem, &carried), None);
        // A part that owns no filter carries none, even with one saved on the face.
        let importer = part_state(Part::ImporterItem, Some("minecraft:stick"), None);
        assert!(importer.filter.is_none());
        assert!(importer.is_empty());
        // The energy variant carries the range, never an id.
        let energy = part_state(
            Part::InterfaceFilterEnergy,
            None,
            Some(EnergyFilter::new(100, 200)),
        );
        assert!(energy.filter.is_none());
        assert_eq!(energy.energy, Some(EnergyFilter::new(100, 200)));
        assert_eq!(
            restored_energy_filter(Part::InterfaceFilterEnergy, &energy),
            Some(EnergyFilter::new(100, 200))
        );
        assert_eq!(
            restored_energy_filter(Part::InterfaceFilterItem, &energy),
            None
        );
        // A plain item (no saved filter) carries nothing to restore.
        assert!(part_state(Part::InterfaceFilterItem, None, None).is_empty());
        assert_eq!(
            restored_filter(Part::InterfaceFilterItem, &PartState::default()),
            None
        );
        assert_eq!(
            restored_energy_filter(Part::InterfaceFilterEnergy, &PartState::default()),
            None
        );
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
    fn a_broken_cable_splits_the_network_and_each_piece_keeps_its_own_root() {
        // x = 0..=4 with x = 2 broken: two pieces, each rooted at its lowest.
        let cables =
            |pos: Pos| pos[1] == 0 && pos[2] == 0 && (0..=4).contains(&pos[0]) && pos[0] != 2;
        let left = collect_network([1, 0, 0], cables, 64);
        let right = collect_network([3, 0, 0], cables, 64);
        assert_eq!(root(&left), Some([0, 0, 0]));
        assert_eq!(root(&right), Some([3, 0, 0]));
        // Every cable of one piece agrees on its root, whichever cable asks.
        assert_eq!(root(&collect_network([0, 0, 0], cables, 64)), root(&left));
        assert_eq!(root(&collect_network([4, 0, 0], cables, 64)), root(&right));
    }

    #[test]
    fn a_network_adopts_every_channels_copy_on_its_root() {
        // Three cables in a line: the far one holds the channels of an old root
        // (8 items, 1000 mB, 3000 FE, a player mirror), the middle one a piece a
        // bridging cable joined (5 items, 500 mB of the same fluid plus 250 mB
        // of another, 2000 FE, the same shared player seen again).
        let mut far_items = Store::new();
        far_items.add("minecraft:cobblestone", (), 8);
        let mut far_fluids = Fluids::new();
        far_fluids.add("minecraft:water", 1000);
        let far_player = vec![PlayerSlot {
            slot: 0,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 8,
        }];
        let far = Channels {
            items: far_items,
            fluids: far_fluids,
            energy: 3000,
            player: far_player.clone(),
        };
        let mut middle_items = Store::new();
        middle_items.add("minecraft:cobblestone", (), 5);
        middle_items.add("minecraft:stick", (), 2);
        let mut middle_fluids = Fluids::new();
        middle_fluids.add("minecraft:water", 500);
        middle_fluids.add("minecraft:lava", 250);
        let middle_player = vec![PlayerSlot {
            slot: 3,
            item: "minecraft:stick".to_owned(),
            state: (),
            count: 3,
        }];
        let middle = Channels {
            items: middle_items,
            fluids: middle_fluids,
            energy: 2000,
            player: middle_player.clone(),
        };
        // One saved channel set per cable, handed over in a shuffled order: the
        // root is the lowest position, not the first entry.
        let cables = vec![
            ([2, 0, 0], far),
            ([0, 0, 0], Channels::default()),
            ([1, 0, 0], middle),
        ];
        let (merged, clear) = adopt_network_channels(cables);
        assert_eq!(merged.items.total(), 15);
        // The root's own order comes first; the other stores only add to it.
        let items: Vec<&str> = merged
            .items
            .entries()
            .iter()
            .map(|stack| &*stack.item)
            .collect();
        assert_eq!(items, vec!["minecraft:cobblestone", "minecraft:stick"]);
        // Fluids merge by id, summing, in the same first-arrival order.
        assert_eq!(merged.fluids.total(), 1750);
        let fluids: Vec<&str> = merged
            .fluids
            .entries()
            .iter()
            .map(|entry| &*entry.fluid)
            .collect();
        assert_eq!(fluids, vec!["minecraft:water", "minecraft:lava"]);
        // Energy is a sum.
        assert_eq!(merged.energy, 5000);
        // The player record mirrors ONE fake player shared by the level: two
        // cables' records are the same inventory seen twice, so the first
        // non-empty one is taken and they are never added (3, not 11).
        assert_eq!(merged.player, middle_player);
        assert_eq!(clear, vec![[1, 0, 0], [2, 0, 0]]);
        // Once the channels live on the root there is nothing to clear.
        let (same, clear) = adopt_network_channels(vec![
            ([0, 0, 0], merged.clone()),
            ([1, 0, 0], Channels::default()),
            ([2, 0, 0], Channels::default()),
        ]);
        assert_eq!(same, merged);
        assert!(clear.is_empty());
        // A saturated energy sum stays at the maximum instead of wrapping.
        let saturated: Channels = Channels {
            energy: u32::MAX,
            ..Channels::default()
        };
        let one: Channels = Channels {
            energy: 1,
            ..Channels::default()
        };
        let (adopted, _) = adopt_network_channels(vec![([0, 0, 0], saturated), ([1, 0, 0], one)]);
        assert_eq!(adopted.energy, u32::MAX);
        // An empty network answers empty channels.
        assert_eq!(
            adopt_network_channels(Vec::<(Pos, Channels<()>)>::new()),
            (Channels::default(), Vec::new())
        );
    }

    #[test]
    fn a_removed_root_hands_its_channels_to_the_surviving_network() {
        // The root at [0,0,0] was broken: its store, fluid channel, energy and
        // player mirror were captured before its block entity went away.
        // [1,0,0] is the surviving cable; [0,0,1] is a second network touching
        // the same removed position; [3,0,0] touches nothing.
        let mut items = Store::new();
        items.add("minecraft:cobblestone", (), 8);
        let mut fluids = Fluids::new();
        fluids.add("minecraft:water", 1000);
        let player = vec![PlayerSlot {
            slot: 0,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 8,
        }];
        let captured = Removed {
            dimension: "minecraft:the_end".to_owned(),
            pos: [0, 0, 0],
            channels: Channels {
                items,
                fluids,
                energy: 3000,
                player: player.clone(),
            },
        };
        let mut removed = vec![captured.clone()];
        // The network touching the removed position adopts the set ...
        let (adopted, taken) = adopt_removed_channels(
            Channels::default(),
            &[[1, 0, 0]],
            Some("minecraft:the_end"),
            &removed,
        );
        assert_eq!(adopted.items.total(), 8);
        assert_eq!(adopted.fluids.total(), 1000);
        assert_eq!(adopted.energy, 3000);
        assert_eq!(adopted.player, player);
        assert_eq!(taken, vec![[0, 0, 0]]);
        // ... and only once: the caller drops what it took.
        removed.retain(|orphan| !taken.contains(&orphan.pos));
        let (second, taken) = adopt_removed_channels(
            Channels::default(),
            &[[0, 0, 1]],
            Some("minecraft:the_end"),
            &removed,
        );
        assert_eq!(second, Channels::default());
        assert!(taken.is_empty());
        // A network that does not touch it, or one in another level, never adopts.
        for (network, dimension) in [
            (vec![[3, 0, 0]], Some("minecraft:the_end")),
            (vec![[1, 0, 0]], Some("minecraft:overworld")),
            (vec![[1, 0, 0]], None),
        ] {
            let (none, taken) = adopt_removed_channels(
                Channels::default(),
                &network,
                dimension,
                std::slice::from_ref(&captured),
            );
            assert_eq!(none, Channels::default());
            assert!(taken.is_empty());
        }
        // The network's own channels merge by the same rule: items and fluids
        // sum, energy sums, and the player mirror, one shared fake player seen
        // twice, is taken once.
        let mut own_items = Store::new();
        own_items.add("minecraft:stick", (), 2);
        let own = Channels {
            items: own_items,
            energy: 1000,
            ..Channels::default()
        };
        let (merged, _) = adopt_removed_channels(
            own,
            &[[1, 0, 0]],
            Some("minecraft:the_end"),
            std::slice::from_ref(&captured),
        );
        assert_eq!(merged.items.total(), 10);
        assert_eq!(merged.energy, 4000);
        assert_eq!(merged.player, player);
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
    fn a_fresh_player_is_seeded_from_the_channel_and_a_used_one_is_not() {
        let saved = vec![
            PlayerSlot {
                slot: 0,
                item: "minecraft:cobblestone".to_owned(),
                state: (),
                count: 8,
            },
            PlayerSlot {
                slot: 4,
                item: "minecraft:stick".to_owned(),
                state: (),
                count: 2,
            },
        ];
        // A world reload recreates the fake player empty: the network's saved
        // record is what the channel held, so it seeds the fresh player.
        assert_eq!(restore_player(&saved, &[]), Some(saved.clone()));
        // Once the player holds anything its live inventory is the truth:
        // restoring would duplicate what an exporter already took.
        assert_eq!(restore_player(&saved, &saved[1..]), None);
        // Nothing saved, nothing to restore; a live player is never overwritten.
        assert_eq!(restore_player::<()>(&[], &[]), None);
        assert_eq!(restore_player(&[], &saved), None);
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
            SettingsSlot::Player(9)
        );
        assert_eq!(
            settings_slot(Part::ImporterItem, MenuBacking::Other),
            SettingsSlot::Other
        );
    }

    /// A stack for the settings-menu click plans.
    fn stack(item: &str, count: u32) -> Stack<()> {
        Stack {
            item: item.into(),
            state: (),
            count,
        }
    }

    /// One settings-menu click with the defaults: left button, pickup, 64 max,
    /// no hotbar or off hand stack, not creative.
    fn menu_click<'a>(
        slot: SettingsSlot,
        slot_stack: Option<&'a Stack<()>>,
        cursor: Option<&'a Stack<()>>,
    ) -> MenuClick<'a> {
        MenuClick {
            slot,
            slot_stack,
            cursor,
            hotbar_stack: None,
            offhand_stack: None,
            creative: false,
            button: 0,
            mode: CLICK_PICKUP,
            max_stack: 64,
            player_slots: &[],
        }
    }

    /// The plan for one default click.
    fn click(
        slot: SettingsSlot,
        slot_stack: Option<&Stack<()>>,
        cursor: Option<&Stack<()>>,
    ) -> SettingsClick {
        plan_settings_click(&menu_click(slot, slot_stack, cursor))
    }

    #[test]
    fn a_filter_click_sets_the_cursor_item_and_an_empty_cursor_clears_it() {
        let stick = stack("minecraft:stick", 1);
        assert_eq!(
            click(SettingsSlot::Filter, None, Some(&stick)),
            SettingsClick::SetFilter(Some("minecraft:stick".into()))
        );
        assert_eq!(
            click(SettingsSlot::Filter, Some(&stick), None),
            SettingsClick::SetFilter(None)
        );
        // Other click types and other slots change no filter.
        assert_eq!(
            plan_settings_click(&MenuClick {
                mode: CLICK_SWAP,
                ..menu_click(SettingsSlot::Filter, None, Some(&stick))
            }),
            SettingsClick::Nothing
        );
        assert_eq!(
            click(SettingsSlot::Other, None, Some(&stick)),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn a_player_slot_click_moves_stacks_as_a_chest_would() {
        let stick = stack("minecraft:stick", 8);
        let stone = stack("minecraft:cobblestone", 3);
        // Empty cursor: the whole stack, or half (rounded up) with the right button.
        assert_eq!(
            click(SettingsSlot::Player(9), Some(&stick), None),
            SettingsClick::Take { amount: 8 }
        );
        assert_eq!(
            plan_settings_click(&MenuClick {
                button: 1,
                ..menu_click(SettingsSlot::Player(9), Some(&stick), None)
            }),
            SettingsClick::Take { amount: 4 }
        );
        // Empty slot: the whole cursor, or one.
        assert_eq!(
            click(SettingsSlot::Player(9), None, Some(&stone)),
            SettingsClick::Place { amount: 3 }
        );
        assert_eq!(
            plan_settings_click(&MenuClick {
                button: 1,
                ..menu_click(SettingsSlot::Player(9), None, Some(&stone))
            }),
            SettingsClick::Place { amount: 1 }
        );
        // Same item: up to the room (the stack cap), one with the right button.
        let nearly_full = stack("minecraft:stick", 62);
        assert_eq!(
            click(SettingsSlot::Player(9), Some(&nearly_full), Some(&stick)),
            SettingsClick::Place { amount: 2 }
        );
        assert_eq!(
            plan_settings_click(&MenuClick {
                button: 1,
                ..menu_click(SettingsSlot::Player(9), Some(&nearly_full), Some(&stick))
            }),
            SettingsClick::Place { amount: 1 }
        );
        // Different items: a swap.
        assert_eq!(
            click(SettingsSlot::Player(9), Some(&stick), Some(&stone)),
            SettingsClick::Swap
        );
        // Nothing in either: nothing.
        assert_eq!(
            click(SettingsSlot::Player(9), None, None),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn a_quick_move_filter_click_sets_the_filter_and_gives_the_cursor_back() {
        let stick = stack("minecraft:stick", 2);
        let quick_move = |slot, slot_stack, cursor| {
            plan_settings_click(&MenuClick {
                mode: CLICK_QUICK_MOVE,
                ..menu_click(slot, slot_stack, cursor)
            })
        };
        // Shift-clicking the filter sets it from the cursor and returns the
        // cursor to the inventory: the filter is a display, so nothing is
        // consumed and the whole carried stack goes back.
        assert_eq!(
            quick_move(SettingsSlot::Filter, None, Some(&stick)),
            SettingsClick::SetFilterAndReturn(Some("minecraft:stick".into()))
        );
        // Nothing carried: nothing to set and nothing to give back.
        assert_eq!(
            quick_move(SettingsSlot::Filter, Some(&stick), None),
            SettingsClick::Nothing
        );
        // No storage slot to quick-move into: the other slots stay put.
        assert_eq!(
            quick_move(SettingsSlot::Player(9), Some(&stick), None),
            SettingsClick::Nothing
        );
        assert_eq!(
            quick_move(SettingsSlot::Other, None, Some(&stick)),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn a_swap_click_exchanges_a_player_slot_with_the_named_hotbar_slot() {
        let stick = stack("minecraft:stick", 3);
        let swap = MenuClick {
            button: 1,
            mode: CLICK_SWAP,
            hotbar_stack: Some(&stick),
            ..menu_click(SettingsSlot::Player(7), Some(&stick), None)
        };
        assert_eq!(
            plan_settings_click(&swap),
            SettingsClick::SwapWithHotbar { hotbar: 1 }
        );
        // The clicked slot is the named hotbar slot: vanilla returns.
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Player(1),
                ..swap
            }),
            SettingsClick::Nothing
        );
        // Two empty slots: nothing to exchange.
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot_stack: None,
                hotbar_stack: None,
                ..swap
            }),
            SettingsClick::Nothing
        );
        // The filter display and inert slots have no storage to swap.
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Filter,
                ..swap
            }),
            SettingsClick::Nothing
        );
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Other,
                ..swap
            }),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn an_offhand_swap_click_exchanges_a_player_slot_with_the_off_hand() {
        let stick = stack("minecraft:stick", 3);
        let cobble = stack("minecraft:cobblestone", 5);
        // F over a player slot: the click names the off hand with button 40.
        let offhand_swap = MenuClick {
            button: OFFHAND_BUTTON,
            mode: CLICK_SWAP,
            offhand_stack: Some(&cobble),
            ..menu_click(SettingsSlot::Player(1), Some(&stick), None)
        };
        assert_eq!(
            plan_settings_click(&offhand_swap),
            SettingsClick::SwapWithOffhand
        );
        // Either side alone is enough: the exchange handles an empty side.
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot_stack: None,
                ..offhand_swap
            }),
            SettingsClick::SwapWithOffhand
        );
        assert_eq!(
            plan_settings_click(&MenuClick {
                offhand_stack: None,
                ..offhand_swap
            }),
            SettingsClick::SwapWithOffhand
        );
        // Both empty: nothing to exchange (vanilla's swap returns).
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot_stack: None,
                offhand_stack: None,
                ..offhand_swap
            }),
            SettingsClick::Nothing
        );
        // The filter display and inert slots have no storage to exchange.
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Filter,
                ..offhand_swap
            }),
            SettingsClick::Nothing
        );
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Other,
                ..offhand_swap
            }),
            SettingsClick::Nothing
        );
        // The off hand slot itself: vanilla's swap returns for its own slot.
        assert_eq!(
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Player(OFFHAND_INVENTORY_SLOT),
                ..offhand_swap
            }),
            SettingsClick::Nothing
        );
        // The number keys still plan their hotbar exchange.
        assert_eq!(
            plan_settings_click(&MenuClick {
                button: 2,
                offhand_stack: None,
                ..offhand_swap
            }),
            SettingsClick::SwapWithHotbar { hotbar: 2 }
        );
    }

    #[test]
    fn a_throw_click_drops_one_or_the_whole_stack_from_a_player_slot() {
        let stick = stack("minecraft:stick", 5);
        let throw = |slot, slot_stack, cursor, button| {
            plan_settings_click(&MenuClick {
                mode: CLICK_THROW,
                button,
                ..menu_click(slot, slot_stack, cursor)
            })
        };
        // Q: one item leaves the slot; Ctrl+Q: the whole stack.
        assert_eq!(
            throw(SettingsSlot::Player(9), Some(&stick), None, 0),
            SettingsClick::Throw { amount: 1 }
        );
        assert_eq!(
            throw(SettingsSlot::Player(9), Some(&stick), None, 1),
            SettingsClick::Throw { amount: 5 }
        );
        // A carried stack: vanilla's throw branch requires an empty cursor.
        assert_eq!(
            throw(SettingsSlot::Player(9), Some(&stick), Some(&stick), 0),
            SettingsClick::Nothing
        );
        // The filter is a display: nothing is thrown from it.
        assert_eq!(
            throw(SettingsSlot::Filter, Some(&stick), None, 0),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn a_clone_click_copies_only_in_creative_with_an_empty_cursor() {
        let stick = stack("minecraft:stick", 3);
        let clone = |slot, slot_stack, cursor, creative| {
            plan_settings_click(&MenuClick {
                mode: CLICK_CLONE,
                creative,
                ..menu_click(slot, slot_stack, cursor)
            })
        };
        // Middle click in creative: the hovered stack at full size onto the cursor.
        assert_eq!(
            clone(SettingsSlot::Player(9), Some(&stick), None, true),
            SettingsClick::Clone { count: 64 }
        );
        // Survival, a carried cursor or an empty slot: nothing.
        assert_eq!(
            clone(SettingsSlot::Player(9), Some(&stick), None, false),
            SettingsClick::Nothing
        );
        assert_eq!(
            clone(SettingsSlot::Player(9), Some(&stick), Some(&stick), true),
            SettingsClick::Nothing
        );
        assert_eq!(
            clone(SettingsSlot::Player(9), None, None, true),
            SettingsClick::Nothing
        );
        // The filter display is not a source of items to copy.
        assert_eq!(
            clone(SettingsSlot::Filter, Some(&stick), None, true),
            SettingsClick::Nothing
        );
    }

    #[test]
    fn a_pickup_all_click_gathers_matching_stacks_onto_the_cursor() {
        fn pickup_all<'a>(
            slot: SettingsSlot,
            slot_stack: Option<&'a Stack<()>>,
            cursor: Option<&'a Stack<()>>,
            button: i32,
            slots: &'a [Option<Stack<()>>],
        ) -> SettingsClick {
            plan_settings_click(&MenuClick {
                mode: CLICK_PICKUP_ALL,
                button,
                player_slots: slots,
                ..menu_click(slot, slot_stack, cursor)
            })
        }
        let carried = stack("minecraft:stick", 3);
        let slots = [
            Some(stack("minecraft:stick", 3)),
            None,
            Some(stack("minecraft:cobblestone", 5)),
            Some(stack("minecraft:stick", 3)),
        ];
        // The double click's gather: every matching stack joins the cursor in
        // slot order, the unrelated one stays.
        let gather = SettingsClick::PickupAll {
            from: vec![(0, 3), (3, 3)],
        };
        assert_eq!(
            pickup_all(SettingsSlot::Player(1), None, Some(&carried), 0, &slots),
            gather
        );
        // An empty cursor gathers nothing (the pin returns before the loop).
        assert_eq!(
            pickup_all(SettingsSlot::Player(1), None, None, 0, &slots),
            SettingsClick::Nothing
        );
        // The clicked slot holds a stack: the press before this click already
        // picked it up, so the gather returns.
        let held = Some(&carried);
        assert_eq!(
            pickup_all(SettingsSlot::Player(0), held, held, 0, &slots),
            SettingsClick::Nothing
        );
        // The inert native slot gathers nothing (the port's rule).
        assert_eq!(
            pickup_all(SettingsSlot::Other, None, Some(&carried), 0, &slots),
            SettingsClick::Nothing
        );
        // The right button walks the menu backwards.
        let backwards = SettingsClick::PickupAll {
            from: vec![(3, 3), (0, 3)],
        };
        assert_eq!(
            pickup_all(SettingsSlot::Player(1), None, Some(&carried), 1, &slots),
            backwards
        );
        // The gather is capped by the cursor's room.
        let nearly_full = stack("minecraft:stick", 62);
        let capped = SettingsClick::PickupAll { from: vec![(0, 2)] };
        assert_eq!(
            pickup_all(SettingsSlot::Player(1), None, Some(&nearly_full), 0, &slots),
            capped
        );
        // The first pass skips a full stack, so a partial one tops up first.
        let one = stack("minecraft:stick", 1);
        let pass = [
            Some(stack("minecraft:stick", 64)),
            Some(stack("minecraft:stick", 63)),
        ];
        let topped = SettingsClick::PickupAll {
            from: vec![(1, 63)],
        };
        assert_eq!(
            pickup_all(SettingsSlot::Player(2), None, Some(&one), 0, &pass),
            topped
        );
    }

    #[test]
    fn a_gather_and_a_merge_compare_the_whole_stack_not_only_its_item() {
        fn shaped(item: &str, state: &'static str, count: u32) -> Stack<&'static str> {
            Stack {
                item: item.into(),
                state,
                count,
            }
        }
        let worn = shaped("minecraft:diamond_pickaxe", "damaged", 1);
        let fresh = shaped("minecraft:diamond_pickaxe", "fresh", 1);
        // The gather's sources: two worn pickaxes around one fresh.
        let slots = [Some(worn.clone()), Some(fresh.clone()), Some(worn.clone())];
        let gather = |carried: &Stack<&'static str>| {
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Player(1),
                slot_stack: None,
                cursor: Some(carried),
                hotbar_stack: None,
                offhand_stack: None,
                creative: false,
                button: 0,
                mode: CLICK_PICKUP_ALL,
                max_stack: 64,
                player_slots: &slots,
            })
        };
        // A worn pickaxe on the cursor gathers the other worn one, never the fresh.
        assert_eq!(
            gather(&worn),
            SettingsClick::PickupAll {
                from: vec![(0, 1), (2, 1)]
            }
        );
        // The differential: the fresh one on the cursor gathers only the fresh one.
        assert_eq!(
            gather(&fresh),
            SettingsClick::PickupAll { from: vec![(1, 1)] }
        );
        // The merge joins a slot only when its components match...
        let merge = |slot_stack: &Stack<&'static str>, carried: &Stack<&'static str>| {
            plan_settings_click(&MenuClick {
                slot: SettingsSlot::Player(1),
                slot_stack: Some(slot_stack),
                cursor: Some(carried),
                hotbar_stack: None,
                offhand_stack: None,
                creative: false,
                button: 0,
                mode: CLICK_PICKUP,
                max_stack: 64,
                player_slots: &[],
            })
        };
        assert_eq!(merge(&worn, &worn), SettingsClick::Place { amount: 1 });
        // ...and swaps with a different one instead of silently merging it.
        assert_eq!(merge(&fresh, &worn), SettingsClick::Swap);
    }

    #[test]
    fn a_drag_collects_player_slots_and_spreads_the_cursor_on_release() {
        let two = stack("minecraft:stick", 2);
        let mut drag = QuickCraftDrag::default();
        // Press: the drag starts (type 0, even).
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 0,
                cursor: Some(&two),
                ..menu_click(SettingsSlot::Player(9), None, None)
            }),
            DragStep::Collected
        );
        assert!(drag.active());
        // Moving over two empty player slots collects both.
        for slot in [6, 7] {
            assert_eq!(
                drag.click(&MenuClick {
                    mode: CLICK_QUICK_CRAFT,
                    button: 1,
                    cursor: Some(&two),
                    ..menu_click(SettingsSlot::Player(slot), None, None)
                }),
                DragStep::Collected
            );
        }
        // The same slot crossed again is not collected twice.
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 1,
                cursor: Some(&two),
                ..menu_click(SettingsSlot::Player(7), None, None)
            }),
            DragStep::Nothing
        );
        // Release: one into each (2 items over 2 slots), and the drag ends.
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 2,
                cursor: Some(&two),
                ..menu_click(SettingsSlot::Player(7), None, None)
            }),
            DragStep::Release(vec![(6, 1), (7, 1)])
        );
        assert!(!drag.active());
        // A released drag does nothing more.
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 2,
                cursor: Some(&two),
                ..menu_click(SettingsSlot::Player(7), None, None)
            }),
            DragStep::Nothing
        );
    }

    #[test]
    fn a_drag_on_an_inert_slot_collects_nothing_and_loses_nothing() {
        let stick = stack("minecraft:stick", 4);
        let drag_click = |button, slot| MenuClick {
            mode: CLICK_QUICK_CRAFT,
            button,
            cursor: Some(&stick),
            ..menu_click(slot, None, None)
        };
        let mut drag = QuickCraftDrag::default();
        assert_eq!(
            drag.click(&drag_click(0, SettingsSlot::Player(9))),
            DragStep::Collected
        );
        // The filter display and an inert native slot are not drag destinations.
        assert_eq!(
            drag.click(&drag_click(1, SettingsSlot::Filter)),
            DragStep::Nothing
        );
        assert_eq!(
            drag.click(&drag_click(1, SettingsSlot::Other)),
            DragStep::Nothing
        );
        // No destination: the release plans nothing, so the cursor keeps its stack.
        assert_eq!(
            drag.click(&drag_click(2, SettingsSlot::Other)),
            DragStep::Nothing
        );
    }

    #[test]
    fn a_drag_spreads_one_each_or_the_full_stack_by_type() {
        let eight = stack("minecraft:stick", 8);
        // Type 1 (one each): one into each of two slots; the rest stays carried.
        let mut drag = QuickCraftDrag::default();
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 4,
                cursor: Some(&eight),
                ..menu_click(SettingsSlot::Player(9), None, None)
            }),
            DragStep::Collected
        );
        for slot in [6, 7] {
            assert_eq!(
                drag.click(&MenuClick {
                    mode: CLICK_QUICK_CRAFT,
                    button: 5,
                    cursor: Some(&eight),
                    ..menu_click(SettingsSlot::Player(slot), None, None)
                }),
                DragStep::Collected
            );
        }
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 6,
                cursor: Some(&eight),
                ..menu_click(SettingsSlot::Player(7), None, None)
            }),
            DragStep::Release(vec![(6, 1), (7, 1)])
        );
    }

    #[test]
    fn a_drag_split_is_bounded_by_the_slot_room_and_never_loses_items() {
        let sixty_four = stack("minecraft:stick", 64);
        let nearly_full = stack("minecraft:stick", 62);
        let mut drag = QuickCraftDrag::default();
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 0,
                cursor: Some(&sixty_four),
                ..menu_click(SettingsSlot::Player(9), None, None)
            }),
            DragStep::Collected
        );
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 1,
                cursor: Some(&sixty_four),
                ..menu_click(SettingsSlot::Player(6), Some(&nearly_full), None)
            }),
            DragStep::Collected
        );
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 1,
                cursor: Some(&sixty_four),
                ..menu_click(SettingsSlot::Player(7), None, None)
            }),
            DragStep::Collected
        );
        // 64 / 2 = 32 each; slot 6 has room for 2, slot 7 takes its 32.
        assert_eq!(
            drag.click(&MenuClick {
                mode: CLICK_QUICK_CRAFT,
                button: 2,
                cursor: Some(&sixty_four),
                ..menu_click(SettingsSlot::Player(7), None, None)
            }),
            DragStep::Release(vec![(6, 2), (7, 32)])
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

    #[test]
    fn a_pull_through_the_networks_own_handler_nets_zero() {
        // Measured in game before the rule: a channel holding 150 FE read 300
        // after an Energy Importer pulled the 150 through the interface
        // handler, which had already debited that same channel. The round trip
        // leaves the channel unchanged.
        assert_eq!(credit_energy_import(150, 150, EnergyEnd::OwnChannel), 150);
        // An external buffer's FE still joins the channel.
        assert_eq!(credit_energy_import(150, 150, EnergyEnd::External), 300);
        assert_eq!(credit_energy_import(0, 150, EnergyEnd::External), 150);
        // Bounded by the channel's capacity, and an empty pull moves nothing.
        assert_eq!(
            credit_energy_import(NETWORK_ENERGY_CAPACITY - 10, 150, EnergyEnd::External),
            NETWORK_ENERGY_CAPACITY
        );
        assert_eq!(credit_energy_import(0, 0, EnergyEnd::External), 0);
        assert_eq!(credit_energy_import(0, 0, EnergyEnd::OwnChannel), 0);
    }

    #[test]
    fn an_item_pull_through_the_networks_own_handler_nets_zero() {
        // Measured in game before the rule: an Item Importer facing an item
        // interface's exposed handler pulled the network's own 8 cobblestone,
        // whose handler had already saved the store's debit, and the pass wrote
        // its local copy (8 + the pulled 8) back: the store read 2,816 items.
        let moved = ImportMove {
            slot: 0,
            item: "minecraft:cobblestone".to_owned(),
            state: (),
            count: 8,
        };
        let mut own = Store::new();
        own.add("minecraft:cobblestone", (), 8);
        assert_eq!(credit_item_import(&mut own, &moved, ItemEnd::OwnChannel), 8);
        assert_eq!(own.total(), 8);
        // An external container's items still join the store.
        let mut external = Store::new();
        external.add("minecraft:cobblestone", (), 8);
        assert_eq!(
            credit_item_import(&mut external, &moved, ItemEnd::External),
            16
        );
        assert_eq!(external.total(), 16);
        // A pull that took nothing changes nothing either way.
        let nothing = ImportMove {
            count: 0,
            ..moved.clone()
        };
        assert_eq!(credit_item_import(&mut own, &nothing, ItemEnd::External), 8);
    }

    #[test]
    fn a_fluid_pull_through_the_networks_own_handler_nets_zero() {
        // Measured in game before the rule (run 51229768478): a Fluid Importer
        // facing a fluid interface's exposed handler pulled the network's own
        // 1000 mB, whose handler had already saved the channel's debit, and the
        // pass wrote its local copy (1000 + the pulled amount) back: the channel
        // read 47000 mB after a few ticks.
        let moved = FluidImport {
            tank: 0,
            fluid: "minecraft:water".to_owned(),
            amount: 1000,
        };
        let mut own = Fluids::new();
        own.add("minecraft:water", 1000);
        assert_eq!(
            credit_fluid_import(&mut own, &moved, FluidEnd::OwnChannel),
            1000
        );
        assert_eq!(own.total(), 1000);
        // An external tank's fluid still joins the channel.
        let mut external = Fluids::new();
        external.add("minecraft:water", 1000);
        assert_eq!(
            credit_fluid_import(&mut external, &moved, FluidEnd::External),
            2000
        );
        assert_eq!(external.total(), 2000);
        // A pull that took nothing changes nothing either way.
        let nothing = FluidImport {
            amount: 0,
            ..moved.clone()
        };
        assert_eq!(
            credit_fluid_import(&mut own, &nothing, FluidEnd::External),
            1000
        );
    }
}
