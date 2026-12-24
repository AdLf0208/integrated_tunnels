//! Integrated Tunnels for Horizon: an Item Importer and an Item Exporter part on
//! a tunnel cable, and the network that moves items between them.
//!
//! Integrated Tunnels (see `FINDINGS.md`) puts parts on an Integrated Dynamics
//! cable's block entity: an Item Importer moves items from the inventory on its
//! face into the network's slotless item channel, and an Item Exporter moves them
//! from that channel into the inventory on its face. There is no cross-mod API at
//! this pin, so this mod ships its own carrier cable with the same six-face part
//! protocol, and the parts are the two items it declares.
//!
//! The rules are what [`runtime`] decides (parts, network, store, the per-tick
//! move); this crate's glue reads the cable's block state and block entity, calls
//! those rules and writes the result back:
//!
//! - [`cable`] is the game side: the block entity type, the queue a cable's tick
//!   fills, the once-per-network pass at the end of the level's tick, and the
//!   `/integratedtunnels` command handlers;
//! - this file is the one `impl Hooks`: the part registration, the right-click
//!   placement, the tick pass and the command surface.
pub mod runtime;

mod cable;

use std::sync::{Arc, Mutex};

use mod_api::{
    self, BlockChangedByEvent, BlockDropsEvent, Command, ENERGY, FLUIDS, Flow, Hand, Hooks,
    HostSide, ITEMS, LevelHost, LevelTickPostEvent, MenuClickedEvent, MenuClosedEvent,
    RegisterCommandsEvent, Registrar, RegistrationContext, RightClickBlockEvent,
    RunModCommandEvent, ServerHost,
};

use crate::cable::{Cable, PartMenus, Placement, Queue};
use crate::runtime::ClickGuard;

/// The mod's session state: the cables its block entities ticked this tick, the
/// last bucket click on a fluid interface face (a click may arrive twice), and
/// the part settings menus it has open.
#[derive(Default)]
struct Mod {
    queue: Arc<Mutex<Queue>>,
    click_guard: Arc<Mutex<ClickGuard>>,
    part_menus: Arc<Mutex<PartMenus>>,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the cable's block entity type and attach the one part that makes it
    /// tick. A refusal here can only mean the same part attached twice, which is a
    /// broken build rather than a player's world.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        let kind = registrar
            .block_entity_type("tunnel_cable")
            .blocks(&["tunnel_cable"])
            .build();
        let attached = registrar.block_entity_part(&kind, Cable::new(Arc::clone(&self.queue)));
        debug_assert!(
            attached.is_ok(),
            "the cable part attaches once: {attached:?}"
        );
        // The part items, resolved once: a broken cable's drop list is built from
        // a level host, which cannot resolve item ids.
        cable::remember_part_items(registrar);
        // An Item Interface exposes the network's item store to the inventory
        // on its face: the cable block answers the ITEMS capability on that
        // side only, as upstream's part hands its channel handler to its target.
        // The provider decides from the read-only view (state + saved compound);
        // the handler is built lazily from that decision.
        let cable_block = registrar.block_key(cable::CABLE);
        registrar.block_capability_offer(
            &ITEMS,
            &cable_block,
            |level, _pos, side, state, entity, offer| {
                if let Some(filter) = cable::item_interface_at(level, side, state, entity) {
                    offer
                        .offer(move |_host, at| cable::interface_handler(at.level, at.pos, filter));
                }
            },
        );
        // A Fluid Interface exposes the network's fluid channel to the tank on
        // its face the same way, on the fluid capability.
        registrar.block_capability_offer(
            &FLUIDS,
            &cable_block,
            |level, _pos, side, state, entity, offer| {
                if let Some(filter) = cable::fluid_interface_at(level, side, state, entity) {
                    offer.offer(move |_host, at| {
                        cable::interface_fluid_handler(at.level, at.pos, filter)
                    });
                }
            },
        );
        // The cable's energy terminal: the FE-holding block an energy part can
        // face (upstream's cable has no energy storage; the parent's Energy
        // Battery is an energy-network position, and this pack installs no other
        // FE block). Capacity and per-call limits are that battery's at its
        // default 1,000,000 FE.
        registrar.block_energy(
            &cable_block,
            mod_api::ModEnergyBuffer {
                capacity: cable::TERMINAL_CAPACITY,
                max_insert: cable::TERMINAL_MAX_INSERT,
                max_extract: cable::TERMINAL_MAX_EXTRACT,
                insert_faces: [true; 6],
                extract_faces: [true; 6],
            },
        );
        // An Energy Interface exposes the network's energy channel to the
        // energy buffer on its face, as the item interface does on `ITEMS`:
        // the provider answers ahead of the cable's own terminal on that face.
        registrar.block_capability_offer_before_game(
            &ENERGY,
            &cable_block,
            |level, _pos, side, state, entity, offer| {
                if let Some(filter) = cable::energy_interface_at(level, side, state, entity) {
                    offer.offer(move |_host, at| {
                        cable::interface_energy_handler(at.level, at.pos, filter)
                    });
                }
            },
        );
    }

    /// Right-clicking a cable face with a part item places that part on the face
    /// (upstream's `ItemPart.useOn`). The main hand only: the game fires this hook
    /// once per hand.
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        if click.hand != Hand::Main {
            return Flow::Continue;
        }
        let Some(held) = click.stack else {
            // An empty hand on a part's face opens the part's settings menu
            // (upstream's `PartTypeBase.onPartActivated`), and a sneak click takes
            // the part off and returns its item (upstream removes a part with a
            // wrench held in a sneak click; this port has no wrench).
            let sneaking = match host.player(click.player) {
                Some(player) => player.is_secondary_use_active(&*host).unwrap_or(false),
                None => false,
            };
            if sneaking {
                return match cable::remove_part_from_face(
                    host,
                    click.pos,
                    click.hit.face,
                    click.player,
                ) {
                    Some(_) => Flow::Cancel,
                    None => Flow::Continue,
                };
            }
            return match cable::open_part_menu(
                host,
                &self.part_menus,
                click.pos,
                click.hit.face,
                click.player,
            ) {
                true => Flow::Cancel,
                false => Flow::Continue,
            };
        };
        // A fluid container (a bucket) clicked on a fluid interface face moves
        // fluid through the handler the cable exposes there; the click is ours
        // when something moved, as a tank block's use would take it.
        if cable::interface_fluid_interact(
            host,
            &self.click_guard,
            click.pos,
            click.hit.face,
            click.hand,
            click.player,
        ) {
            return Flow::Cancel;
        }
        match cable::place_part_from_item(host, click.pos, click.hit.face, held, click.player) {
            Placement::NotMine => Flow::Continue,
            Placement::Placed { face, part } => {
                cable::tell(host, click.player, &cable::placement_line(face, part));
                Flow::Cancel
            }
            Placement::Taken { face } => {
                cable::tell(host, click.player, &cable::taken_face_line(face));
                Flow::Cancel
            }
        }
    }

    /// A click in one of the part settings menus this mod opened: the pin's
    /// menus move nothing themselves, so the filter slot and the player's
    /// inventory slots are answered here.
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        cable::click_part_menu(host, &self.part_menus, event);
    }

    /// A settings menu closed: forget the cable face it configured.
    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        cable::close_part_menu(&self.part_menus, event);
    }

    /// A block changed on the server: when it was one of this mod's cables, the
    /// channels its block entity held are captured before the entity is gone,
    /// so the surviving network can adopt them (a root's break must not drop
    /// the store, the fluid and energy channels and the player record).
    fn block_changed_by(&self, level: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) {
        cable::capture_removed_channels(&self.queue, level, event);
    }

    /// A block broke and its drops are about to spawn: when it was one of this
    /// mod's cables, every part on it drops its item beside the cable's own
    /// loot (upstream's `PartHelpers.removePart` drops each part's main
    /// element when the cable goes). The parts on the block state and the ones
    /// saved in the block entity are both read here, before either is gone.
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        cable::drop_cable_parts(level, event);
        Flow::Continue
    }

    /// After the level's tick: run every queued cable network's transfers, once per
    /// network, in one transaction. A client's tick runs nothing.
    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        // The pass reaches containers through this level's `ITEMS` capability, and
        // `LevelRef::capability` answers only for the level the server ticks now.
        // Outside that window the queue is left alone and the next tick retries,
        // rather than dropping a network's work: the queue is bounded by the number
        // of cables, so waiting costs nothing.
        if !event.level.in_place(host) {
            return;
        }
        let (queued, mut removed) = {
            // Only this expression runs under the lock: one drain of the port's
            // own state, which cannot panic and so cannot poison it.
            let mut queue = self
                .queue
                .lock()
                .expect("the tunnel queue lock is held for one drain");
            (queue.take(event.level), queue.take_removed())
        };
        cable::run_networks(host, event.level, queued, &mut removed);
        if !removed.is_empty() {
            // The sets no network adopted (and any an aborted pass did not
            // commit) wait for the next tick.
            self.queue
                .lock()
                .expect("the tunnel queue lock is held for one restore")
                .restore_removed(removed);
        }
    }

    /// `/integratedtunnels info <pos>` and `/integratedtunnels part <pos> <face>
    /// <part>` (and `filter <pos> <face> <id>`): the harness readout and the
    /// paths a face is plumbed without a click (`ctl interact` only reaches a
    /// visible face).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .extend(cable::usages().map(|(usage, level)| Command::op(usage, level)));
    }

    /// Run the two usages [`Hooks::register_commands`] declares, after the game has
    /// parsed and permission-checked them.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match literals.as_slice() {
            ["integratedtunnels", "info"] => {
                cable::info(host, event.command);
                Flow::Cancel
            }
            ["integratedtunnels", "part"] => {
                cable::set_part(host, event.command);
                Flow::Cancel
            }
            ["integratedtunnels", "filter"] => {
                cable::set_filter(host, event.command);
                Flow::Cancel
            }
            ["integratedtunnels", "energy"] => {
                cable::set_energy(host, event.command);
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }
}
