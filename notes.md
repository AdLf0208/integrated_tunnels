# Integrated Tunnels → Horizon (slices 1–2)

Port of **Integrated Tunnels 1.13.0** (`CyclopsMC/IntegratedTunnels`, **MIT** per
the jar's `META-INF/neoforge.mods.toml`), Minecraft 1.21.1 NeoForge, from the
exact ATM10 jar: `integratedtunnels-1.21.1-neoforge-1.13.0.jar`, **747,565 B**,
SHA-256 `9b5bed5e69d071bf9266c0d9186bfaa952970493e93defda0cce35edb978e19e`,
**808 entries**, kept at `ports/_shared/licence-cache/`. The jar inventory, the
upstream source read and the behaviour extracted are in [`FINDINGS.md`](FINDINGS.md).

**Class + tier:** `content` / **`deep`** (ledger row; provenance
`ports/_shared/source-map/atm10-sources.csv`). Approach per Horizon's
`docs/modpacks.md` (§ "Tiers"): a deep mod needs new vanilla machinery — here a
block entity, a per-face part protocol and a network that moves items on the
level's tick, none of which a `data`/`logic`/`machines` carry would express.
`precheck-mod.py integratedtunnels` reports `content · deep · addon · P0`, licence
`MIT` rank 0.

**Licence:** MIT → **rank 0** (permissive). Local-only until the maintainer
approves publishing (ARCHITECTURE.md §8); the file keeps the Cyclops copyright
and the MIT text (`LICENSE`, `LICENSE-NOTICE.md`).
**Why now:** licence-first queue (rank 0), and its parent `integrateddynamics` is
**ours and ported-partial**, so the part protocol could be mirrored from a
working implementation instead of guessed.

**Format: the SDK package (2026-11-18), version 0.2.0.** This port was migrated from
the retired `.hnmod` container to the flat SDK package — one `.hmod` carrying the content
(`assets/`, `data/`) **and** the code (`src/`) — see
[`## Migration to the SDK format`](#migration-to-the-sdk-format) for the file map, the
helper→hook table and every trap. `src/runtime.rs` is **byte-identical** to the retired
`mixins/integratedtunnels/runtime.rs` (sha256
`123e45abe9c446638b727c358777d26e3c696b367904085bfb33dac4cdadee1c`), including the copy
inside the built package. The previous submission, **PR #810** (0.1.0, the `.hnmod`), was
closed by the 2026-11-18 format purge; 0.2.0 supersedes it.

## Slice 1: the item tunnel

An **Item Importer** part on a tunnel cable face pulls items out of the inventory
behind that face into the cable network's slotless item store at the jar's rate
(64 items per part per tick), an **Item Exporter** part on another cable face
hands them into the inventory behind *its* face, and the cable's
`/integratedtunnels info` readout shows the parts, the store and the status. It
is upstream's `import_all_items`/`exporter_item` pair without the variable-card
layer.

### What the slice does

- **`integratedtunnels:tunnel_cable`** — a 4 px non-occluding core (hardness
  3.0), six `part_<face>` enum properties (`none|importer_item|exporter_item`),
  a `status` property (`inactive|active`), a block entity holding the network's
  item store, and a self-drop loot table. This carrier is the port's own block:
  see "Deviations" — there is no cross-mod API, two packs cannot share a
  namespace, and the parent port's cable enumerates only `none|reader|writer`.
- **Parts** — `integratedtunnels:part_importer_item` and
  `integratedtunnels:part_exporter_item` **items** (the jar's ids), placed on a clicked cable
  face (`right_click_block`) and consumed outside creative; parts live in the
  cable's state (and its block entity), as upstream's multipart data lives in
  the cable. A face that already holds a part is refused (the unported screen).
- **Importer** — `native_container_slots` (API 48) reads the slots the face
  reaches, `native_extract_item` takes up to **64** items from the first slot the
  side may take from, and the items join the network store
  (`runtime::plan_import` + `commit_import`). The engine's answer, not the plan,
  is what is stored.
- **Exporter** — `runtime::plan_export` picks the store's first stack (up to 64)
  and `native_insert_item` (API 20) hands it into the inventory behind its face;
  what the destination refuses stays in the store (`commit_export`).
- **Network** — the connected cable set (6-way adjacency, bounded to 1,024
  cables); the store lives on the network's **root** cable (lowest position) so
  every cable of one network agrees without extra state; importers run first,
  then exporters, so items imported this tick can leave the same tick.
- **Cadence** — a cable's block-entity tick only **queues** it (a tick's own
  block-entity writes are reverted); the store is read and written at
  `level_tick_post`, once per network.
- **Harness readout** — `/integratedtunnels info <x> <y> <z>` prints the six
  parts, the network's store (`2 stacks, 192 items (…); status active`) and the
  status; `/integratedtunnels part <x> <y> <z> <face> <none|importer_item|
  exporter_item>` places/removes a part (the path `ctl interact` needs when a
  face is not clickable).

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Parts sit on an Integrated Dynamics cable's block entity | the port ships its own `integratedtunnels:tunnel_cable` carrier with the same six-slot protocol | no cross-mod API at the pin (ARCHITECTURE §3); two packs cannot share a namespace; the parent port's cable property enumerates only `none|reader|writer`, so another pack's part has nowhere to live. A pack with both ports sees two cable families (gap below) |
| The part is one of seven aspects (boolean/integer/slot/itemstack/list/predicate/nbt) selected in a GUI | one importer/exporter part with the **default aspect's** behaviour: `item.boolean.import`/`export`, rate 64, channel 0, slot −1, no round-robin | the aspect/card layer is the variable system, out of slice; the defaults are the jar's (`PROPERTIES_RATESLOT`) |
| The network store holds full `ItemStack`s, NBT included | the store holds an item id and a count per entry | no filter/NBT aspect in the slice; a component-carrying item would be normalised on import. Recorded as a gap |
| A part consumes network energy (`importerItemBaseConsumption` 1/tick) | no energy | the parent port's slice has no energy network; the energy parts and the network's energy buffer are gaps |
| A part sleeps for `inventoryUnchangedTickCount` ticks after moving nothing | every importer/exporter re-checks each tick | an optimisation only; the sleep is per-connection upstream and invisible in game |
| The part asks for a target through `IItemTarget` capabilities (other mods' slotless handlers included) | the engine's container view through the pin's API 48 helpers (chests, barrels, furnaces, mod containers) | the pin's helper is the capability surface for mods; a slotless, non-container source is not reachable |
| `status=error` when the target is invalid | only `inactive`/`active` | the slice has no error state to report; the jar's `*_error` models are not carried |
| Parts drop themselves and keep their state on break | the cable's state properties hold the parts; the carrier drops itself | the part items are carried, the part-removal screen is not |

### Upstream defects fixed

**None found in this slice's path.** The importer/exporter aspects, the rate
default and the two recipes were read line by line against the jar's data and
nothing is internally inconsistent: no id/tag mismatch, no unreachable recipe,
no off-by-one in the movement (the rate is the predicate's `maxQuantity`, used as
an amount), no slot index written where another is read. Checked on
2026-11-11 against tag `1.21.1-1.13.0`; a later slice carrying filters, slots or
the world parts will re-run this check on those paths.

### Gaps (next slices)

1. the **variable/aspect layer**: variable cards, the aspect selection GUI, and
   the other six item aspects (integer count, slot index, itemstack, list,
   predicate, NBT) — the whole point of the mod's "advanced" behaviour;
2. the **energy** parts and the energy network channel — the **fluid** half is
   [slice 2](#slice-2-the-fluid-tunnel-022);
3. the **world parts** (`importer/exporter_world_item|fluid|energy|block`) and
   the block break/place handlers (the `ExtendedFakePlayer`, the
   `dummy_pickaxe`);
4. the **interface** parts (item/fluid/energy and their filtering variants) and
   the **player simulator**;
5. **part screens**, the part-removal/drop path and the part `error` state;
6. **network energy**: `getConsumptionRate`, the energy buffer, the energy parts;
7. **cable interop**: an Integrated Tunnels part cannot sit on the sibling port's
   `integrateddynamics:cable` (properties and namespaces), and this carrier
   cannot be crafted (upstream's cable recipe is Integrated Dynamics content);
8. **NBT fidelity** in the store (components on stored items);
9. the two part **recipes** (they need `integrateddynamics:variable_transformer_
   input|output`, which the parent port does not carry), advancements and the
   info book (`tunnels_info.xml`, `tunnels_tutorials.xml`);
10. the multipart **renderer** (upstream draws parts and cable arms with a block
    entity renderer; this port draws them with multipart block models).

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Migration to the SDK format

*Recipe followed from `ports/imfast/notes.md` → `## Migration to the SDK format` (the first
migration), 2026-11-18. Version **0.1.0 → 0.2.0**; **PR #810** (the `.hnmod`) is superseded.*

**Pins.** SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (surface + api-source cached
at `ports/_shared/sdk/0b14f8a/`), mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (was
`5a64af93…`), launcher 0.2.78, `package_format` 6, `content_api` 0.2. The old campaign pin
`1d63e0a` does not apply to a package build.

**Why.** Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`; the registry closed
every `.hnmod` submission on 2026-11-18 with one reason ("republish this as a native `.hmod` with the
SDK from the next Nightly"). The new unit is **one flat `.hmod`** — content, native code, or both —
so this port no longer needs the AE2 embedded-content trick at all.

**The tool is run directly in the port.** `ports/tools/build-slot.sh` speaks the retired staging
tool (`tools/horizon.py`, `mixins/`), which this layout no longer has, so every command below ran in
`ports/integratedtunnels` with `CARGO_INCREMENTAL=0` and no `--target-dir`. That is a deliberate
exception to the build-slot rule, forced by the format, and it should end when the runner learns the
SDK layout.

### 1. Files created

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and the only identity: `id = "integratedtunnels"`, `version = "0.2.0"`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `license = "MIT"`, and `[native]` pinned to `0b14f8a` / `e59da90` |
| `Cargo.toml` | one crate; its only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`: `register`, `right_click_block`, `level_tick_post`, `register_commands`, `run_mod_command` |
| `src/cable.rs` | the game glue (the old `support.rs`): the block entity **Part**, the tick queue, the once-per-network pass, the store's NBT, the two command handlers |
| `src/runtime.rs` | copied byte-for-byte from `mixins/integratedtunnels/runtime.rs` (`cp`, then `cmp`) |
| `.gitignore` | `/target`, `/.horizon`, `/Cargo.lock` |
| `assets/`, `data/` | the carried content, moved from `content/` (same files, no separate build) |
| `LICENSE`, `LICENSE-NOTICE.md`, `README.md` | inside the package |
| `tools/e2e.sh` | kept, with its launch path rewritten for a launcher-built game |

### 2. Files deleted (and where the evidence went)

| Deleted | Why | Kept as evidence |
|---|---|---|
| `mixins/integratedtunnels/` (plan + 8 helpers + `support.rs` + `runtime.rs` + the embedded `.hmod`) | the container is retired; `runtime.rs` moved to `src/` | `ports/_shared/evidence/integratedtunnels/retired-hnmod-0.1.0/mixins/` |
| `integratedtunnels.hnmod` (21,682 B) | unloadable on launcher ≥ 0.2.70 | same folder |
| `content/horizon-mod.toml`, `content/integratedtunnels.hmod` (9,812 B) | one manifest and one package now | same folder, `content-old/` |
| `compatibility.json` | `[native]` in the manifest is the pin now | same folder |
| `rust-toolchain.toml` | the pinned Horizon commit and the launcher decide the toolchain | same folder |
| `tools/horizon.py`, `tools/package.py`, `tools/package.sh`, `tools/assemble_content.py` | staging and `.hnmod` packaging are gone | same folder, `tools/` |
| `Cargo.lock` | not needed without registry deps, and it changes the artifact (trap 5) | not kept |

**Kept unchanged:** `notes.md`, `FINDINGS.md`, `LICENSE`, `LICENSE-NOTICE.md`, and the scenario in
`tools/e2e.sh` (its assertions are format-independent).

### 3. Manifest field mapping (this port)

| Old (`.hnmod` + `content/`) | New (one `.hmod`) |
|---|---|
| `horizon-mixin.toml` `[mod] id = "integratedtunnels"` | `id` (also the resource namespace) |
| `[mod] version = "0.1.0"` (bundle) and `0.1.0` (content) | `version = "0.2.0"` — one version for the one package |
| `[mod] priority = 100` | gone; ordering is `#[listener(priority = …)]` |
| `[compatibility] horizon_revision = "1d63e0a5…"` | `[native] horizon = "0b14f8ac…"` |
| mixins `5a64af938ec8…` | `[native] mixins = "e59da9094f0c…"` |
| `[[module]] runtime` + `[[module]] state` (`support.rs`) | `src/runtime.rs` and `src/cable.rs` — ordinary Rust modules; no plan section, no support module |
| 8 `[[injection]]` entries | 5 `Hooks` methods + 2 `BlockEntityPart` methods (table below) |
| `horizon-native.json` | gone |
| `content/horizon-mod.toml` | one `horizon-mod.toml` at the package root; `assets/` and `data/` beside it |
| — | `side = "both"` (the cable is placed and ticked by an integrated server, which belongs to the client installation), `capabilities = ["registries"]` (fixed shared value) |

### 4. Old injection → new surface

| Old injection (helper) | New surface | Notes |
|---|---|---|
| `embedded_content.rs` (`content_root` HEAD, `native_data!`) | **gone** | one package carries `assets/` + `data/`; nothing is written to `.horizon-cache` and no dev-list append is needed |
| `block_entity.rs` (`block_entity`, HEAD) | *not needed* | a declared block entity type starts with an empty compound; `BlockEntityPart::block_entity` only adds initial data, and there is none |
| `block_entity_ticks.rs` | `BlockEntityPart::block_entity_ticks` → `event.ticks = true` | a **Part** method, not a `Hooks` method |
| `block_entity_tick.rs` | `BlockEntityPart::block_entity_tick` → queue `event.pos` | the Part gets `host: &mut dyn ServerHost`, `event.pos`, `event.entity` (the saved data, writable) |
| `level_tick.rs` (`level_tick_post`) | `Hooks::level_tick_post(host: HostSide, event: &mut LevelTickPostEvent)` | `event.level: LevelRef`; the whole pass runs in **one transaction** per network |
| `right_click.rs` | `Hooks::right_click_block(host: HostSide, event: &mut RightClickBlockEvent) -> Flow` | `event.click: BlockClick` (pos, hit.face, hand, stack, player); returns `Flow::Cancel` to take the click |
| `register_commands.rs` | `Hooks::register_commands` → `Command::new(usage)` | real usages: `integratedtunnels info <pos:block_pos>`, `integratedtunnels part <pos:block_pos> <face:word> <part:word>` |
| `perform_command.rs` (`perform_command`) | `Hooks::run_mod_command` → `Flow` | `perform_command` no longer exists; the invocation carries parsed `literals` and typed `arguments` |
| `support.rs` (`static STATE: Mutex<…>`) | `Mod { queue: Arc<Mutex<Queue>> }` + `Cable { queue }` | the macro boxes one `Default` `Mod`; the Part gets a clone of the same `Arc` in `register` |
| — | `Hooks::register` | `r.block_entity_type("tunnel_cable").blocks(&["tunnel_cable"]).build()` then `r.block_entity_part(&kind, Cable::new(…))` |

### 5. What changed in the glue's behaviour (not in `runtime.rs`)

- **One transaction per network per tick.** Every import/export and the store write now share the
  network's transaction, and a store write the engine refuses (`merge_data` answering not-`Ok(true)`)
  aborts it, so no item leaves or enters a container without the store recording it. In 0.1.0 the
  store was written straight into the block entity's NBT, which could not fail.
- **The queue is per level.** A block-entity tick event carries no level handle, so the tick
  resolves the level in place (`host.levels().list_levels()` + `level.in_place(host)`) and keys the
  queue by `LevelRef`. 0.1.0 kept one position set for every dimension.
- **The container view is the `ITEMS` capability** (`ResourceHandler::size/resource/amount/extract/
  insert_any`) instead of the retired `native_container_slots`/`native_extract_item`/
  `native_insert_item` helpers. The handler is already side-filtered, so `SlotView::can_take` is
  `true` for every slot it lists; the engine's `extract` is the last word on what may be taken.
- **The pass runs only while its level is in place** (`level.in_place(host)` at `level_tick_post`),
  because `LevelRef::capability` — the container view the movers use — answers only for the level the
  server ticks now. Outside that window the queue is left for the next tick (bounded by the cable
  count), so a network's work is never dropped. The status property is written in the same window,
  since `ServerHost::set_block_property` also acts on the level in place. It is cosmetic: the
  `/integratedtunnels info` readout derives the status from the store, as before.
- **Placement consumes through `ItemPlace::extract`**, which gives without losing any for a creative
  player — the rule 0.1.0 spelled out as `game_mode != 1`.

### 6. Ladder measured for 0.2.0

Run in the port, `CARGO_INCREMENTAL=0`, in the order below (logs in
`ports/_shared/evidence/integratedtunnels/`):

| Step | Command | Result |
|---|---|---|
| Runtime unit tests | `cargo test` | **17 passed**, 0 failed (`sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` (never `--all`) | clean (`sdk-fmt.log`) |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` | `target/horizon-mod/integratedtunnels.hmod`, EXIT 0 (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check integratedtunnels.hmod` | `integratedtunnels 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, **37,602 B**, sha256 `c72e5302004d32f13772d8ba976c75be208e947624fff312b8d60019d0695e0b`, **EXIT 0** (`sdk-check.log`, `sdk-check-json.log`) |
| What it uses | `cargo horizon-mod check … --uses` | 330 surface entries (`sdk-uses.json`), EXIT 0 |
| Fits the pinned build | `cargo horizon-mod fits integratedtunnels.hmod --build nightly` | `0b14f8a  made for`, EXIT 0 (`sdk-fits.log`) |
| Reproducible | `cargo horizon-mod build` again | byte-identical, same 37,602 B and sha256 |
| Fresh clone | `.horizon/`, `target/`, `Cargo.lock` removed, then `cargo horizon-mod build` | SDK fetched by itself; same size, same sha256 (`sdk-fresh-clone.log`) |
| `runtime.rs` untouched | `cmp src/runtime.rs <retired>` and `unzip -p … \| sha256sum` | `123e45ab…dae1c` in all three places (`sdk-runtime-sha256.txt`) |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/integratedtunnels` | `Skills line present` |

### 7. Traps, all hit in this migration (16–26 are new to this port)

The first fifteen are the reference's (`ports/imfast/notes.md` §6) and were all re-confirmed here:
a leftover old path refuses the package, a 38-char pin reads as missing, `check` with no file checks
wasm, `fmt --all` formats the SDK, a packed `Cargo.lock` changes the artifact, `side` is the
installation side, `capabilities = ["registries"]` is mandatory, `runtime.rs` must be `pub mod`,
session state must be `Mutex`, `ServerTickPhase`/`#[non_exhaustive]` wildcards, context types changed
shape, `commands()` is `WorldOnly`, no `rust-toolchain.toml`, `horizon-mod build` does pack a native
project, and the e2e needs a launcher-built game. New here:

16. **Most `host::levels` / `host::items` / `host::players` names are *backend* methods, not host
    methods.** `level_in_place`, `block_property`, `container_listing`, `player_level` and
    `game_extract` fail with "no method named … found for `&mut dyn ServerHost`"; each is reached
    through a **handle**: `level.in_place(host)`, `level.block_property(host, pos, key)`,
    `player.level(host)`, `ItemPlace::extract(host, tx, …)`. Grep
    `generated/mod_api_generated_host.rs` for `impl <Handle>` before writing a call.
17. **Containers are the `ITEMS` capability, not a host helper.** `level.capability(host, &ITEMS,
    pos, Some(side))` gives `Capability<dyn ResourceHandler<ItemResource>>` (`size`, `resource`,
    `amount`, `extract`, `insert`, `insert_any`). It returns `None` for a level that is **not in
    place**, which is why the pass belongs in `level_tick_post`.
18. **`JavaString` is not re-exported.** Write NBT with `Tag::String("x".into())`,
    `Tag::compound([("k", tag)])` and `Compound::insert("k".into(), tag)`; read an entry's field with
    `Tag::get(&str)` (the `Compound` itself is a `BTreeMap<JavaString, Tag>`, so its `get` needs a
    `JavaString`).
19. **A part is a trait impl, not a hook.** `#[mod_api::horizon_part] impl BlockPart for Cable {}`
    **plus** `#[mod_api::horizon_part] impl BlockEntityPart for Cable { … }`, attached in
    `Hooks::register`; `block_entity_ticks` and `block_entity_tick` live on the Part and never on
    `Hooks`. The Part's methods need `event.ticks`/`event.pos`/`event.entity`, never a level.
20. **The macro boxes one `Default` mod instance.** Shared state must be an `Arc<Mutex<…>>` on the
    mod struct, cloned into the Part in `register`; a `Mutex` field alone is unreachable from the
    Part, and the §0 rule against statics still holds.
21. **A block-entity tick event has no level handle** (`pos` and `entity` only), so the ticking level
    is resolved with `host.levels().list_levels()` + `level.in_place(host)`. That is one backend call
    per open level per cable per tick — measured acceptable here, and it makes the queue per level.
22. **`ServerHost::set_block_property` acts on the level in place** and keeps the block entity. It is
    the right call for a state property; `LevelRef::set_block` is **not** a substitute, because a
    block write drops the block entity (and with it the network's store).
23. **`perform_command` is gone.** A mod command is a registered usage (`Command::new(…)`) handled by
    `run_mod_command`, which receives parsed literals and typed arguments — so the old free-text
    parsing of `/integratedtunnels info x y z` became `<pos:block_pos> <face:word> <part:word>`.
24. **The embedded-content pattern is unnecessary.** `content_root` + `native_data!` +
    `.horizon-cache` existed only because the registry took one file per project; the SDK package
    carries `assets/` and `data/` beside `src/`.
25. **`cargo horizon-mod build` packs every root document.** The first build shipped the old
    `README.md` (which described `content/` and the `.hnmod`) inside the package; a stale root file
    is a packaging bug. Rewrite it before building and read `unzip -l` afterwards.
26. **The e2e could not be re-run here** — a native package is compiled into the client by the
    launcher (`horizon-launcher native-build <port> --instance <i> --trust-native-code`), and
    `horizon-launcher` is not installed in this environment. `tools/e2e.sh` keeps every assertion
    and now takes `GAME=<launcher-built horizon-client>`; record that run before claiming `ported`.

### 8. Changelog / supersede text (for the resubmission that replaces #810)

> **0.2.0 — republished as a native `.hmod` (the SDK format).** Horizon's mod-API merge retired the
> `.hnmod` container, so this release replaces the closed submission #810 with one flat `.hmod` that
> carries the carrier block, the two part items, their assets and the network code together — the
> embedded-content workaround of 0.1.0 (and its `.horizon-cache` write) is gone, and one file
> installs both halves. Built against SDK nightly `0b14f8a` (mixins `e59da90`, api 0.2, format
> native-1). Behaviour is unchanged: an Item Importer pulls up to 64 items a tick from the inventory
> behind its face into the cable network's store, an Item Exporter pushes up to 64 a tick out, and
> `/integratedtunnels info <pos>` reports the parts, the store and the status. Every move and the
> store write now share one transaction per network per tick, so a store the engine cannot record
> moves nothing. `src/runtime.rs` is byte-identical to 0.1.0 and keeps its 17 tests.

### 9. Gaps this migration adds to the slice's list

- **The in-game e2e is not re-run** (trap 26); it stays the scenario of record from 0.1.0 until a
  launcher-built game exists here.
- **`SlotView::can_take` is always `true`** for the `ITEMS` handler, because the handler is already
  side-filtered. A mod container that lists a slot through a side but refuses the extract makes that
  importer idle for the tick (no fallback to the next slot) — a narrower behaviour than 0.1.0's
  per-slot `can_take`; recorded rather than worked around.
- **The store's counts are saved as `i32`** (saturating at `i32::MAX`), the shape 0.1.0 read; a
  network holding more than 2³¹ of one item would clamp.
- **A network whose root cable has no block entity moves nothing.** The store write is part of the
  pass's transaction, so when `merge_data` cannot reach the root (a cable placed while this mod was
  disabled, a chunk that unloaded mid-tick) the tick's moves are rolled back instead of silently
  losing what left the source — a deliberate behaviour change from 0.1.0, which could drop the
  store; re-placing the cable gives the network a home for it again.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Review fixes (2026-11-18) — registry review #1187

| Finding | Fix | Test / proof |
|---|---|---|
| `src/lib.rs:115` — `/integratedtunnels part` is level 0 and rewrites any loaded cable without reach or a part item | `part` is registered with `Command::op(usage, 2)`; `info` stays a level-0 readout | `cable::tests::the_part_command_is_operator_only_and_the_readout_is_not` |
| `src/cable.rs:287` — an import saved only the item id and count, so a filled shulker (or a damaged tool) was rebuilt as a fresh stack and lost its state | the importer leaves any stack with components or damage in its container (`round_trips`); the store keeps its id+count shape, and nothing is silently flattened | `cable::tests::a_stack_with_state_is_left_out_of_the_store`; the e2e asserts a filled shulker stays in the chest while a plain stack flows |
| `src/cable.rs:345` — a per-start cap let overlapping traversals repeat a large network's transfers | one **shared** per-tick `seen` set and budget (`walk_component`); a component that does not fit is refused whole and the rest of the tick stops, so no cable is walked or transfers twice | `cable::tests::{a_component_that_fits_is_walked_once, a_component_larger_than_the_shared_budget_is_refused_whole}` |

The `Parts` type was renamed `PartSet` (a port-local type whose name collided with the SDK's
`Parts`, which `fits` flagged as a changed item on the newest Nightly); behaviour is unchanged
and `src/runtime.rs` is otherwise untouched.

**Found while proving the leg:** the e2e still passed `--dev-mod <port>` to a game that already
compiles the package in; removed (the flat `.hmod` is its own content). **Ladder:** 21 tests,
clippy `-D warnings` 0, `fmt --check` clean, two builds byte-identical, `check` and `fits` exit 0;
`launcher-game.sh run integratedtunnels` → `PASS` + `EXIT:0`, `GAME=$CONTROL_GAME` →
`EXIT:1` (`../_shared/evidence/integratedtunnels-e2e/`).

Package 0.2.1: **39,418 B**, SHA-256 `87ab0b4b23892527a1c8ba6550a7b084d3fe058384f35ce860c5427e1639bfaa`;
a second build is byte-identical (`cmp`), `check` and `fits` exit 0.

## Slice 2: the fluid tunnel (0.2.3)

**Gap line** (`## Gaps (next slices)` above, item 2): *"the **fluid and energy** parts and the
fluid/energy network channels"*. This slice takes the **fluid** half. Energy is not attemptable as a
faithful in-game leg at this pin: the game has no vanilla FE block to feed or drain, so a transfer
would have no failure-capable assertion (the API has the energy capability; a proof needs a mod
tank, which this port must not add).

**Why it fits the tier (`deep`).** The jar's Fluid Importer/Exporter are the same face-mounted part
protocol as the item parts already ported (a part on a cable face, moved once per part tick), plus a
second network channel (`FLUIDS` instead of `ITEMS`). No new engine machinery, no entity, no
renderer.

**Upstream read** (`CyclopsMC/IntegratedTunnels`, tag `1.21.1-1.13.0`, commit `dd9ade64e31b`,
re-cloned for this slice; the clone is deleted after these findings):
`part/PartTypeImporterFluid.java`, `part/PartTypeExporterFluid.java`,
`part/aspect/TunnelAspects.java` (`Write.Fluid.BOOLEAN_IMPORT`/`BOOLEAN_EXPORT` are the default
aspects), `part/aspect/TunnelAspectWriteBuilders.java` (`Fluid.PROPERTIES_RATE`: `PROP_RATE`
default **1000 mB**, channel 0, round-robin off, passive IO true, `PROP_CHECK_AMOUNT` false),
`core/TunnelFluidHelpers.java` (`matchAll(rate, exactAmount)`), `GeneralConfig.java`
(`importerFluidBaseConsumption`/`exporterFluidBaseConsumption` = 1 energy/tick, a gap as for the
item parts). Each part moves through `TunnelHelpers.moveSingleStateOptimized` once per tick, so the
importer moves **up to 1000 mB per part per tick**.

### What the slice does

- **`part_importer_fluid` / `part_exporter_fluid`** — the jar's two items, models and textures
  (`importer_fluid_active|inactive`, `exporter_fluid_active|inactive`, copied from the jar), added to
  the cable's `part_<face>` vocabulary and to the creative tab, with the jar's lang lines.
- **Fluid channel** — a slotless fluid store beside the item store, saved on the network's root
  cable as a `fluids` list of `{fluid, amount}` compounds. A fluid id is the resolved registry name
  (or the host's retained name for an unresolved fluid), so a network merges by fluid id and keeps
  first-arrival order, as upstream's channel does.
- **Importer** — reads the tanks of the `FLUIDS` capability behind its face, takes the first tank
  holding fluid up to [`runtime::FLUID_RATE`] (1000 mB) with the engine's `extract`, and records what
  the engine actually took.
- **Exporter** — pushes the channel's first fluid up to 1000 mB with `insert_any`, and removes only
  what the destination accepted. A cauldron takes whole levels, so a partial fill stays in the
  channel.
- **Status** — each channel's parts make the cable active on **their own** channel: an item part
  while the item store holds anything, a fluid part while the fluid channel does. This is stricter
  than 0.2.1's "any part and any items" and is what phase I asserts (a fluid-only network with 1000
  mB shows `active`).
- **Readout** — `/integratedtunnels info <pos>` gains a third line, `…: fluids 1 stack, 1000 mB
  (minecraft:water x1000 mB)`; the two existing lines are unchanged, and the part command accepts
  `none|importer_item|exporter_item|importer_fluid|exporter_fluid`.
- **Same transaction** — the item store and the fluid channel are read once per network per tick,
  written together, and a refused write aborts the whole pass as before.

### Deliberate deviations (fluid)

| Upstream | Here | Why |
|---|---|---|
| The fluid part asks for an `IFluidTarget` (NeoForge fluid handlers, including slotless ones) | the engine's `FLUIDS` capability through the pin's API | the pin's capability is the mod-facing fluid surface; a slotless non-tank source is not reachable |
| The channel stores full `FluidStack`s with data components | the channel stores a fluid id and an amount (no components) | the slice has no NBT aspect; a component-carrying fluid (a potion fluid) is stored as its plain fluid — recorded gap |
| A part consumes 1 energy/tick | no energy | no energy network in this port (unchanged gap) |
| `status=error` for an invalid target | `inactive`/`active` only | unchanged from slice 1 |

### Upstream defects fixed (fluid)

**None found in this slice's path.** The boolean import/export aspect, the 1000 mB default and the
two part recipes were read line by line: no id/tag mismatch, no unreachable recipe shape, no
off-by-one (the rate is the predicate's amount, not a multiplier). The **recipes are not carried**:
they need `integratedtunnels:part_interface_fluid` (the interface family, gap 4) and
`integrateddynamics:variable_transformer_input|output`, which the parent port does not carry — the
same reason the two item part recipes are absent.

### Coverage (whole port, ruling 2026-11-20)

| Family (jar) | State | Proof |
|---|---|---|
| Item Importer / Exporter parts | **tested** | e2e A/A2/B/C/D/E/F/G + `cable::tests` + `runtime::tests` |
| Fluid Importer / Exporter parts | **tested** | e2e I (drain a full cauldron), J (fill an empty one), K1/K2 (each part removed stops its half), L (both items read back); `runtime::tests::*fluid*` |
| Carrier cable block + its part items | **tested** | e2e scene, G, L, `runtime::tests::part_names_round_trip` |
| Carrier cable self-drop loot table | **tested** | e2e M rolls `integratedtunnels:blocks/tunnel_cable` through `/loot give` and reads the cable back |
| `/integratedtunnels info` / `part` commands | **tested** | every phase reads the parsed lines; `part` is level 2 (`cable::tests`) |
| Varying/aspect layer (variable cards, 6 other item aspects, fluid aspects) | **not ported** | gap 1 — the parent's variable system |
| Energy parts and channel | **not ported** | gap 2 (energy half) — no vanilla FE block to prove a transfer against |
| World parts (import/export world item/fluid/energy/block) | **not ported** | gap 3 — needs the fake player and drill |
| Interface parts, player simulator | **not ported** | gap 4 |
| Part screens, part removal/drop, `error` state | **not ported** | gap 5 |
| Network energy | **not ported** | gap 6 |
| Sibling cable (`integrateddynamics:cable`) interop | **not ported** | gap 7 — no cross-mod API at the pin |
| Item NBT fidelity in the store | **not ported** | gap 8 — component stacks stay in their container (e2e H asserts that) |
| Part recipes, advancements, info book | **not ported** | gap 9 — ingredients are content the parent port does not carry |
| Multipart block-entity renderer | **not ported** | gap 10 — parts are drawn by multipart block models |

### Ladder measured for 0.2.3 (`ports/_shared/evidence/integratedtunnels/`)

| Step | Result |
|---|---|
| RED first | `sdk-test-red-fluid.log`: `cargo test` failed to compile against the new tests — `error[E0425]: cannot find value `FLUID_RATE` in this scope`, `error[E0433]: cannot find type `Fluids` in this scope`, `error[E0599]: no variant, associated function, or constant named `ImporterFluid` …` (51 errors) |
| Runtime tests | **28 passed**, 0 failed (`sdk-test.log`, sha + size in the log header) |
| Lints | clippy `--all-targets -- -D warnings` exit 0, **0 warnings** (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` clean (`sdk-fmt.log`) |
| Package | two builds, `rm -f Cargo.lock` before each: **byte-identical**, 49,232 B, sha256 `1dbd235c13792d22c1478643cc79b1b4f09bf418144f74883125d576dc176fa9`, **46 entries**, no `Cargo.lock` (`sdk-build.log`) |
| Registry check | `integratedtunnels 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 49,232 B, same sha, EXIT 0 (`sdk-check.log`) |
| Fits the pin | `0a875da  made for`, EXIT 0 (`sdk-fits.log`) |
| Fits another build | `0b14f8a  fits`, EXIT 0 (`sdk-fits-other.log`) |
| Gate | `verify-sdk-package.py integratedtunnels` → **1/1** |
| In game | `launcher-game.sh build` → `Compiling integratedtunnels (1 of 1)` (manifest bumped, trap §9d-1); `PASS` + `EXIT:0` (`evidence/integratedtunnels-e2e/e2e-launcher.log`), control (same Nightly, no package) `EXIT:1`, `SELFTEST=1` `EXIT:1`; `check-e2e-logs.py integratedtunnels-e2e --strict` → `logs=3 ok=3` |

**Pin.** This slice repins `[native] horizon` from `0b14f8a` to **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`**
(mixins unchanged at `e59da909…`). `.horizon/sdk` was **deleted** before the first build so the fetch
is the new commit (trap §9d-17a); the build prints `SDK 0a875da` and `check` names the new pin.

**Version.** The first build of this slice was 0.2.2; it shipped without the two
`assets/integratedtunnels/items/part_{importer,exporter}_fluid.json` item definitions (and with the
slice-1 README), so the items would have rendered as nothing even though the ids worked. 0.2.3 is the
corrected package — those two entries (46 in all, 49,232 B) — and `check`, both `fits` runs and all
three game legs were re-run on it. The game build was forced by the version bump, as the launcher
reuses a build whose `horizon-mod.toml` is byte-identical (trap §9d-1), and its log confirms
`Compiling integratedtunnels (1 of 1)`.

**`src/runtime.rs` is no longer byte-identical to the retired 0.1.0 bundle**, and that is deliberate:
slice 2's rules live in it beside slice 1's (the campaign's rule is one pure unit-tested runtime per
port, and splitting the part vocabulary across two modules would have been worse). The tree and the
packed copy still hash the same (`bf298bd7…dd938b`, `sdk-runtime-sha256.txt`); the retired file is
kept at `ports/_shared/evidence/integratedtunnels/retired-hnmod-0.1.0/mixins/integratedtunnels/runtime.rs`.

**Measured on the way (campaign dialect question, §9d-11/13):** the carried loot table keeps
`"bonus_rolls": 0.0` and `"rolls": 1.0`, the two shapes `check_261_dialect.py` flags as *unverified*,
and phase M proves 26.3 accepts them: `/loot give @s loot integratedtunnels:blocks/tunnel_cable`
returned a tunnel cable in game. They are therefore not fatal for this family and were not rewritten
(the checker's recipe-ingredient and loot-`conditions` shapes remain the fatal ones).

**The e2e's chat readout had to become marker-based.** The chat history holds the newest 100 lines;
the fluid phases pushed the old "count matching lines" wait past that cap, so a fresh reply could no
longer be told from an old one (`FAIL: no /integratedtunnels info fluid reply` on the first two legs).
`read_info`/`set_part` now bracket each command with a unique player-chat marker and read the block of
lines immediately older than it (`tools/e2e.sh`), which is cap-independent.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Verification (0.1.0, the retired `.hnmod`)

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6). Every build, test and
e2e ran through `ports/tools/build-slot.sh` (`CARGO_INCREMENTAL=0`, no bare
cargo, no `--target-dir`); the in-game runs used the pin-matched shared
`horizon-ctl` (`ports/_shared/bin/horizon-1d63e0a5/horizon-ctl`) and the
port-built fast game, built and run in **one** lease.

### Ladder

| Step | Command (through the slot runner) | Result |
|---|---|---|
| runtime RED → GREEN | `cargo test --offline` in the port (18 tests written first) | first run failed to compile the `todo!()` bodies, then **18 passed**; the lint fix below removed one test with its two redundant predicates, and the final sources run **17 passed**, 0 failed |
| fmt / clippy | `cargo fmt --all --check`; `cargo clippy --all-targets --locked --offline -- -D warnings` | pass, **0 warnings** |
| stage / check / test / build | `python3 tools/horizon.py stage`, `check`, `test`, `build` at the pin | stage green (its report has no `cargo_exit`; it only builds the mixin CLI), then **`cargo_exit: 0` for check, test and build**, **0 warnings**, **17 passed** embedded (`game::integratedtunnels::tests`), 1240 filtered — `ladder-check.json`, `ladder-build.json`, `ladder-test.log` |
| content `.hmod` | `tools/package.sh` (`cargo-horizon-mod build` + `check`) | **9,812 B**, SHA-256 `aa337de3ff37f07acf85eb8d955f9c2fd2ff6c448da2222c262f72c8235003e3`, **24 entries**, "no code: content only" |
| native `.hnmod` | `tools/package.sh` (`tools/package.py`) | **21,682 B**, SHA-256 `0c8bcfe277ef4a179a3291ee68812598bb57ced74463594e5545a98fa5f8e99a`, **13 entries**, embeds `mixins/integratedtunnels/data/integratedtunnels-content.hmod` (byte-identical to `content/`) |
| reproducibility | `tools/package.sh` in the final lease, then `tools/package.py` run twice more against the same sources | byte-identical: `.hmod` `aa337de3…03e` (24 entries) every time, and the rebuilt `.hnmod` reproduces the delivered one byte-for-byte (`0c8bcfe2…e99a`, 21,682 B) — `evidence/integratedtunnels/ladder-package.log` |
| bundle check | `cargo horizon-mod check integratedtunnels.hnmod --kind native-mod` | exit 0, `integratedtunnels 0.1.0 (native-mod, format native-1/1d63e0a5…/5a64af93…, for 26.3)` |
| e2e (one `.hnmod`, embedded, **no `--dev-mod`**) | `EMBEDDED=1 CONTROL=1 tools/e2e.sh`, built and run in one lease | **PASS**, `EXIT:0` — `ports/_shared/evidence/integratedtunnels/e2e-embedded.log` |
| e2e (dev-mod leg, same binary, `--dev-mod content/`) | `tools/e2e.sh` | **PASS**, `EXIT:0` — `e2e-devmod.log` |
| control | the same binary with `.horizon-cache` unusable | `block: minecraft:air` — the ids are unknown without the embedded file, so the embedded leg proves something |
| selftest | `SELFTEST=1 tools/e2e.sh` (phase B expects 6401 conserved, which the network cannot produce) | **FAIL + `EXIT:1`** at phase B: `FAIL: B: store + sink = 6400, expected 6401` — the scenario can fail — `e2e-selftest.log` |
| log check | `python3 ports/tools/check-e2e-logs.py integratedtunnels --strict` | exit **0**: `logs=3 ok=3 missing-exit=0 bad-exit=0` (`e2e-devmod.log` PASS+EXIT:0, `e2e-embedded.log` PASS+EXIT:0, `e2e-selftest.log` FAIL+EXIT:1) |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/integratedtunnels` | `SKILLS GATE: PASS` |
| readiness | `python3 ports/tools/upstream_ready.py integratedtunnels` | **exit 1**, two submission-level blockers outside this job's write ownership: (a) the ledger row is still `pending` — the orchestrator sets `ported-partial`; (b) "add-on whose required parent(s) integrateddynamics are not in the registry – the reviewer closes this (see refinedstorage_quartz_arsenal, #498)". With the status flipped in a scratch copy of the tree, (a) clears and only (b) remains: every per-port gate (artifact in the port, `Skills:` line, `PASS + EXIT:0` e2e, pin, MIT) passes. Evidence: `evidence/integratedtunnels/gates.log` |

Ladder and gate logs: `ports/_shared/evidence/integratedtunnels/` (`ladder-check.log`,
`ladder-test.log`, `ladder-build.log`, `ladder-package.log`,
`ladder-check-native.log`, `ladder-check.json`, `ladder-build.json`, `gates.log`).

**The lint fix.** The first game build reported one `dead_code` warning: `runtime`
exposed `Part::imports`/`Part::exports`, which only their own test used — the tick
selects faces with `Parts::faces(Part::ImporterItem)`/`(Part::ExporterItem)`, which
already says which way the items go. Both predicates and that test were removed
(rather than silenced), the whole ladder was re-run on the final sources, and every
staged step is now **0 warnings**.

### Artifacts (0.2.0, the delivered package)

One deliverable, in the port root (never `target/`):

- `ports/integratedtunnels/integratedtunnels.hmod` — **37,602 B**, SHA-256
  `c72e5302004d32f13772d8ba976c75be208e947624fff312b8d60019d0695e0b`, **32 entries**: the manifest,
  `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, 28 content files under
  `assets/integratedtunnels/` and `data/integratedtunnels/`, `src/lib.rs`, `src/cable.rs`,
  `src/runtime.rs` and `uses.json`. No `Cargo.lock` (trap 5), no `.horizon/`.

What 0.1.0 delivered (kept only as evidence, both files retired to
`_shared/evidence/integratedtunnels/retired-hnmod-0.1.0/`):

- `integratedtunnels.hnmod` — **21,682 B**, SHA-256
  `0c8bcfe277ef4a179a3291ee68812598bb57ced74463594e5545a98fa5f8e99a`,
  **13 entries**: `horizon-native.json`, `horizon-mixin.toml`, 10 `.rs` files and
  `mixins/integratedtunnels/data/integratedtunnels-content.hmod` (**9,812 B**,
  SHA-256 `aa337de3…03e`, byte-identical to `content/integratedtunnels.hmod`).
- `content/integratedtunnels.hmod` — the content half, embedded above.

### In-game scenario (quoted from `evidence/integratedtunnels/e2e-embedded.log`)

```
== A: a source chest drains into the network store, at a bounded rate ==
  Tunnel Cable at 200,101,0: parts down=none,up=none,north=none,south=none,west=importer_item,east=none
  Tunnel Cable at 200,101,0: store 1 stack, 384 items (minecraft:cobblestone x384); status active
  rate: 384 items imported within ~15 ticks (64 per tick in the unit tests)
== A2: the source empties into the store ==
  Tunnel Cable at 200,101,0: store 1 stack, 6400 items (minecraft:cobblestone x6400); status active
== B: an exporter hands the store to a sink chest, and nothing is lost ==
  Tunnel Cable at 201,101,0: parts …east=exporter_item…
  Tunnel Cable at 201,101,0: store 1 stack, 4672 items (minecraft:cobblestone x4672); status active
  has(202,101,0) minecraft:cobblestone x1728: ok
== C: with the exporter removed the store grows and the sink stays put ==
  Tunnel Cable at 200,101,0: store 1 stack, 4736 items (minecraft:cobblestone x4736); status active
== D: with the importer removed a full source chest stays full ==
  Tunnel Cable at 200,101,0: parts …west=none…; store 4736 items; status inactive
== E: both parts back, the source drains into the store again ==
  Tunnel Cable at 200,101,0: store 1 stack, 4800 items (minecraft:cobblestone x4800); status active
== F: a part on a face with no container behind it does nothing ==
  Tunnel Cable at 206,102,0: store 0 items; status inactive
== G: right-clicking a cable face with the Item Importer places the part ==
  Tunnel Cable at 206,102,4: parts …west=importer_item…
  embedded content written: …/integratedtunnels-embedded-content.hmod (9812 B) sha256=aa337de3…03e
  embedded content is byte-identical to the built content/ mod
== control: the same binary with an unusable .horizon-cache ==
  block: minecraft:air
PASS: an Item Importer pulled a chest into the tunnel network's store at a bounded rate, an Item Exporter handed it to a second chest without losing any (6400), and removing either part stopped its half of the loop
EXIT:0
```

What the scenario proves: 6,400 items behind the importer's face move into the
network store **not in one tick** (384 at the first sample, far below 6,400 — the
64-per-tick rate), the source empties and the store holds exactly what the chest
held; an exporter on another cable face hands the store to a second chest that
fills to its own capacity with **nothing lost** (store + sink = 6,400); removing
the exporter stops the sink and lets the store grow; removing the importer leaves
a full chest full; a part with no container behind its face does nothing; and
upstream's right-click placement works — **from the one `.hnmod` alone, with no
`--dev-mod`** — while the control (content cache blocked) registers nothing.

## Slice 3: re-cut at `7ec3f5b`, item state in the store (0.2.4)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). The previous package named the retired `0a875da`
and was re-cut with `ports/tools/repin-port.sh integratedtunnels --bump patch --apply`
(manifest `[native] horizon`, the per-port SDK cache) plus the `Cargo.toml` version line
kept in step. `horizon-mod.toml` and `Cargo.toml` both read `0.2.4`.

**Gap line.** The port's `## Gaps (next slices)` row **8**: *"the **NBT fidelity** in the
store (components on stored items)"*, whose coverage row read *"Item NBT fidelity in the
store | not ported | gap 8 — component stacks stay in their container (e2e H asserts
that)"*. No `## Next slice` section existed at the tail of this file, so the first
workable row of the port's own gap list was taken, and every row was gated:

| Gap row | Verdict this slice | Cite |
|---|---|---|
| 1 variable/aspect layer | **blocked(no-parent-variable-system)** | the aspects are Integrated Dynamics' variable system; the parent port is `ported-partial` and there is no cross-mod API (ARCHITECTURE §3, "No cross-mod API between ports"); 0 `aspect` hits in the pin's `horizon-mod-vocab` |
| 2 energy parts / 6 network energy | **blocked(no-vanilla-energy-oracle)** | the pin does stamp `Capabilities.Energy.BLOCK` (`item/energy_capability.rs`), but no vanilla block feeds or drains FE, so a transfer has no fail-capable in-game assertion (the slice-2 ruling, unchanged) |
| 3 world parts | **re-gate next slice** | `PlayersServerHost::fake_player` is stamped now (`host/players.rs:26`), so the fake-player half is no longer absent; the block break/place handlers still need their own gate |
| 4 interface parts / player simulator | **re-gate next slice** | `player_inventory` (`players.rs:661`), `player_inventory_slots` (`:670`), `player_ender_chest` (`:676`) and `player_set_inventory_slot` (`:1778`) are stamped |
| 5 part screens / removal / error | **not carried** | the screen surface exists; the aspect screen itself is gap 1's blocked parent, and a removal path has no upstream read this slice |
| 7 sibling cable interop | **blocked(no-cross-mod-api)** | ARCHITECTURE §3; two packages cannot share a namespace |
| 8 NBT fidelity | **carried by this slice** | see below |
| 9 part recipes / advancements / book | **blocked(no-parent-content)** | the recipes need `integrateddynamics:variable_transformer_input|output`; the parent port carries no `variable_transformer` content |
| 10 multipart renderer | **blocked(no-client-oracle)** | `ctl screenshot` returns an image, not an asserted value; the parts are already drawn by multipart models |

### What the slice does

- **The store keeps the game's own item state.** `runtime::Store` is now generic over the
  state it keeps per entry (`Stack<D> { item, state: D, count }`), and the glue
  instantiates it with the stack's **component patch** (`Patch(Option<Compound>)`,
  `ItemStack::to_nbt`'s `components`). Two stacks of one item merge only when their patch
  is equal, so a worn pickaxe and a fresh one are two entries, not one.
- **Import** no longer skips component-bearing stacks: it records the patch of the
  resource the engine names, so a shulker's contents or a tool's wear travel with it.
- **Export** rebuilds the exact stack (`ItemStack::new` + `set_components`, which
  normalises damage) and hands it to `insert_any`; what the destination refuses stays.
- **Saved shape.** Each store entry is `{item, count}` plus `stack: <components>` when it
  has a patch; an entry saved by 0.2.3 (no `stack`) reads back as an unpatched stack.
- **Readout.** `/integratedtunnels info` names the patch's component ids beside the count:
  `1 stack, 1 item (minecraft:diamond_pickaxe x1 ({minecraft:damage})); status active`.
- The depth bound is the game's own: `data merge` refuses at `too_deep` 512
  (`horizon-client-core/src/nbt_path.rs:451`); a component patch is a handful of levels,
  so the store's write is never refused for depth.

### Upstream defects fixed

**None.** The flattening was this port's slice limitation, not the Java mod's bug: upstream
keeps full `ItemStack`s in its channel. Nothing in the jar was inconsistent here.

### Coverage (supersedes the slice-2 table for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Item NBT fidelity in the store (components, damage) | **tested** | e2e H (a damaged pickaxe enters the store, the sink reads `"minecraft:damage": 10`, the inverted claim `damage 0` fails), `runtime::tests::{a_stored_stack_keeps_its_state_and_merges_only_equal_state, a_planned_import_carries_the_slot_state_through_the_store}` |
| Every other slice-2 row | unchanged | see the tables above; the per-gap gate table above records what is blocked and what re-gates |

### Ladder measured for 0.2.4

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author
repo `AdLf0208/integrated_tunnels`; run **49776565072** accepted, `49774717133`
superseded by the harness's FAIL-order fix):

| Step | Result |
|---|---|
| ROUTE_DECISION | `backend=github kind=full` (Circle token suspended → GH) |
| RED first | `sdk-test-red-nbt.log`: 11 compile errors against the new tests (`E0061`, `E0107`, `E0560`, `E0609`) |
| Unit tests (hosted) | **29 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | launcher `native-build` `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`); inverted `SELFTEST` leg `FAIL: B: store + sink = 6400, expected 6401` + `EXIT:1` |
| Package | two builds byte-identical, **50,463 B**, sha256 `ff47ca81f293f38833dd29078cb84ea7789149ad7017992085a39051c262129d`, 46 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` |
| Registry check | `integratedtunnels 0.2.4 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, same sha, `EXIT 0` (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b made for`, `EXIT 0` (`sdk-fits.log`); `--build nightly` resolves to `nightly-2026-12-13-7ec3f5b`, which this box's releases list has no SDK entry for (`EXIT 2`) — a local trust-record quirk of the channel, not the package |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |
| Screenshots | the harness captures no frames (`--headless`); no visual claim is made and no `e2e-shots` artifact exists |

Evidence: `ports/_shared/evidence/integratedtunnels/repin-7ec3f5b/` (ladder logs and the
two hosted e2e logs) and `ports/_shared/evidence/github-actions-probes/integratedtunnels/`
(the mirrored run records).

**0.2.4 changelog (for the registry update):** Re-cut at Horizon `7ec3f5b` and the network
item store keeps each stack's component patch: an Item Importer no longer skips a damaged
tool or a filled shulker, an Item Exporter rebuilds the exact stack, and the
`/integratedtunnels` readout names the patch beside the count. Proven in game: a diamond
pickaxe with damage 10 crosses the store and still reads damage 10 in the sink chest, while
the same read against damage 0 fails as required.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 4: the Item Interface part (0.2.5)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). Both manifests read `0.2.5`.

**Gap line.** The port's `## Next slice` (written by the 0.2.4 slice): *"the interface item part
(gap 4), from the row 'the **interface** parts (item/fluid/energy and their filtering variants)
and the **player simulator**'"*. The artefact governs the assertion: the jar's
`parttype.integratedtunnels.interface_item.info` says **"Attaches an item inventory to the
network"**, and `PartTypeInterfaceItem` adds the target block position to the channel and hands
the channel's external handler to it. The proposed player-inventory assertion was therefore not
the shape upstream has (a block face cannot reach a player's inventory); it is replaced by a
chest, two hoppers and the face-`none` differentials, recorded here rather than dropped.

### What the slice does

- **`part_interface_item`** — the jar's item, model and texture (`interface_item.png`, 220 B),
  in the cable's `part_<face>` vocabulary and the creative tab, with the jar's lang lines.
- **The channel source** — an interface's inventory is a position of the network channel: an
  exporter on the same network takes from it (`move_resources`, all-or-nothing per move) when
  the store has nothing, exactly as upstream's positioned channel exposes it.
- **The exposed handler** — the cable block answers the `ITEMS` capability on an interface
  face (`Registrar::block_capability`): a store-backed `ResourceHandler<ItemResource>` whose
  slots are the store's entries (one empty slot when it holds nothing), whose `insert` writes
  the store and whose `extract` takes from it, both through `merge_data` in the caller's
  transaction. A hopper above pushes its items in; a hopper below pulls them out.

### The state cap (a platform limit, hit and fixed here)

The first 0.2.5 build failed at launch: `block integratedtunnels:tunnel_cable: TooManyStates`.
Six `part_<face>` enums of six values times two `status` values is **93,312** states, over the
engine's `u16` cap of **65,536** (`horizon-mod-runtime/src/block_definitions.rs`). The
`status` property is cosmetic (the `/integratedtunnels info` readout derives the status from
the store, as the 0.2.0 notes already said), so it was **removed from the block state**
(46,656 states now) and the multipart uses each part's active model. Recorded as a design
limit: six per-face enums are the most this carrier can hold, so a seventh part kind needs the
parts moved into the block entity first.

### Deliberate deviations (interface)

| Upstream | Here | Why |
|---|---|---|
| The target inventory is a position of a multi-position channel | the store is the channel and the interface's inventory is an extra source the exporters draw from | the port's channel is the root cable's saved store (one position); the observable effect, an exporter taking from the attached inventory, is kept |
| The target sees the whole channel through its handler, target position disabled | the handler serves the store only | the store is the network's own position; the attached inventory is not duplicated into its own view (upstream's `disablePosition`) |
| `status` drives the part model | no `status` block property; the readout derives it | the state cap above |

### Upstream defects fixed

**None in this slice's path.** The interface is consistent between code and data (the lang
line, the handler and the target registration agree); the state cap is the pin's limit, not
the Java mod's defect.

### Coverage (supersedes the slice-3 table for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Item Interface part (attach an inventory to the channel) | **tested** | e2e N1 (exporter hands the chest's 64 on to the sink, store 0, chest 0) and N1b (no interface: nothing moves) |
| Item Interface's exposed handler (insert) | **tested** | e2e N2 (a hopper's 8 reach the store) and N2b (no interface: the hopper keeps its 8) |
| Item Interface's exposed handler (extract) | **tested** | e2e N3 (a hopper pulls 8 out of the channel) and N3b (no handler face: the channel keeps its 8) |
| Filtering interface variants, player simulator | **not ported** | gap 4 remains for them |
| Interface settings screen / channel selection | **not ported** | gap 5 (screens) |
| Interface recipe, advancement | **not ported** | gap 9 (parent content) |

### Ladder measured for 0.2.5

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **49901594445**, commit `595d91d`; the first run
**49896550210** failed on the state cap and is the fix's evidence):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_BACKEND=github` (pipeline order GitHub → Cloudflare → CircleCI; GH core 89%) |
| RED first | `sdk-test-red-interface.log`: 14 compile errors against the new tests (`E0425`/`E0599`: no `Part::InterfaceItem`, no `interface_slots`/`interface_stack`/`STORE_COUNT_LIMIT`), `EXIT:101` |
| Unit tests (hosted) | **31 passed**, 0 failed (`sdk-test.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings (`sdk-fmt.log`, `sdk-clippy.log`) |
| Native build (hosted) | `Compiling integratedtunnels (1 of 1)`; `native-7ec3f5b-7df253fa49c7 built and selected` (`topup-native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`topup-e2e.log`); inverted `SELFTEST` leg `FAIL: B: store + sink = 6400, expected 6401` + `EXIT:1` (`topup-e2e-selftest.log`) |
| Package | two builds byte-identical, **54,353 B**, sha256 `b61ffd8b22cadb1e7e19ad0a3df637925d9c60b041601fee72b1be7e05cb5021`, 51 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` |
| Registry check | `integratedtunnels 0.2.5 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, same sha, `EXIT 0` (`sdk-check.log`) |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b made for`, `EXIT 0` (`sdk-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |
| Screenshots | the harness launches `--headless` and captures no frames; no visual claim is made and no `e2e-shots` artifact exists |

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**0.2.5 changelog (for the registry update):** Adds the Item Interface part: the inventory on
its cable face joins the network's item channel as a source for the exporters, and the cable
exposes the network's item store to that inventory as an item handler (a hopper can push into
it and pull from it). Proven in game: a chest of 64 behind the interface left through an
exporter into a sink with the store empty; a hopper's 8 items reached the store through the
handler and another hopper pulled them back out; each case's no-interface differential moved
nothing. The block's `status` state property was removed (the readout still derives it):
six part enums are the engine's 65,536-state ceiling.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 5: the World Item Importer/Exporter (0.2.6)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.6`.

**Gap line.** The port's `## Next slice` (written by the 0.2.5 slice): *"the world item
importer/exporter (gap 3), from the row 'the **world parts**
(`importer/exporter_world_item|fluid|energy|block`) and the block break/place handlers (the
`ExtendedFakePlayer`, the `dummy_pickaxe`')"*. This slice is the **item entity half** only: the
block break/place handlers still need the fake player and the drill, and the world fluid/energy
parts stay gaps.

### What the slice does

- **`part_importer_world_item` / `part_exporter_world_item`** — the jar's two items, their item
  models and active textures (`importer_world_item_active.png` 432 B,
  `exporter_world_item_active.png` 365 B), item definitions, creative-tab entries and lang
  lines. **No `part_<face>` value and no multipart entry** (see the state cap below): the item
  models render in hand and inventory; the multipart model is a recorded gap.
- **The parts are saved in the cable's block entity** as `world_<face>` (a part name), read
  through `with_saved_parts`: a part the block state carries wins on its face, and a saved world
  part fills a face the state leaves `none`. One `world_<face>` key is written per face.
- **Importer** — lists the dropped item entities in the face block's box
  (`LevelRef::entities_in` → `Host::item_entity` → `ItemEntityRef::stack`), takes the first
  stack up to [`runtime::ITEM_RATE`] (64), **removes** the entity when it is emptied
  (`EntityRef::remove`, `RemovalReason::Discarded`) and otherwise writes the remainder
  (`ItemEntityRef::set_stack`). What the engine reports is what enters the store
  (`runtime::plan_world_import` + `commit_world_import`).
- **Exporter** — spawns the store's first stack at the centre of the block on its face
  (`LevelRef::spawn_item_with_motion`) with the jar's defaults: velocity **0.1** along the
  face, pickup delay **10**. The store gives the items up only when the entity was spawned
  (`runtime::commit_world_export`).
- **Readout** — `/integratedtunnels info` prints the effective parts (a saved world part shows
  as `west=importer_world_item` while the blockstate stays `none`), and `/integratedtunnels
  part` accepts both names. A `none` on an already-empty face is the state it already has: the
  property write answers "no change", which the command no longer reports as a refusal.

### The state cap

Six `part_<face>` enums of six values are **46,656** states; a seventh value on every face is
7^6 = **117,649** (eight: 262,144), over the pin's 65,536-state `u16` cap
(`horizon-mod-runtime/src/block_definitions.rs`). The two world parts are therefore saved in
the block entity, as the 0.2.5 section anticipated ("a seventh part kind needs the parts moved
into the block entity first").

### Deliberate deviations (world item)

| Upstream | Here | Why |
|---|---|---|
| The import wrapper lists the `ItemEntity`s of `new AABB(pos)` filtered by `ignorePickupDelay \|\| !hasPickUpDelay` (default ignore = true) and extracts `maxQuantity` from the first one | the same face block's box through `entities_in`; pickup delay is not filtered at all (the default ignores it); the first stack moves up to 64 | same observable behaviour under the default aspect; the filter only exists for the non-default aspect |
| The export wrapper sets the item's lifespan to the `PROP_LIFESPAN` default 6000 | the item keeps its own default lifespan (6000 for ordinary items) | the lifespan property is not part of the carried default aspect; a non-default item lifespan differs, recorded |
| The export wrapper's `dispense` variant runs a dispenser behaviour | not carried | `PROP_DISPENSE` defaults false |
| A part consumes 1 energy per tick | no energy | unchanged gap 6 |
| The part is a blockstate/multipart part | saved in the block entity, item model only | the state cap above |

### Upstream defects fixed

**None found in this slice's path.** The two world item aspects, their property defaults and
the two storage wrappers were read line by line: the import wrapper's split/remove/set-remainder
matches vanilla `ItemEntity` semantics, the export wrapper's spawn position (`pos + 0.5`) and
heading (facing at 0.1) have no unit or id mismatch, and the rate is the predicate's amount,
not a multiplier.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| World Item Importer (pick up items from the world) | **tested** | e2e W1 (a summoned cobblestone on the face left the world, the store read `1 item`) and W3 (no part: the entity stayed, the store stayed empty); `runtime::tests::a_world_importer_takes_the_first_item_entity_up_to_its_rate` |
| World Item Exporter (place items into the world) | **tested** | e2e W2 (the store read 0 and one cobblestone entity existed again); `runtime::tests::a_world_export_leaves_the_store_only_when_the_item_entity_spawned` |
| The two world part items / ids | **tested** | e2e W0 (both ids given and read back from the inventory; the command placed the importer and the parts line named it) |
| Saved-part overlay (world parts in the block entity) | **tested** | `runtime::tests::saved_parts_fill_only_the_faces_the_state_leaves_none`; e2e W0–W3 place and clear them through the command |
| World parts' blockstate / multipart model | **not ported** | the state cap; the items render in hand and inventory |
| World block break/place handlers (`ExtendedFakePlayer`, `dummy_pickaxe`) | **not ported** | gap 3 remains for them (this slice is the item entity half) |
| World fluid/energy parts | **not ported** | gaps 2/3 (energy has no vanilla oracle; the world fluid target is another family) |
| World part recipes, advancements | **not ported** | gap 9 (parent content) |

### Ladder measured for 0.2.6

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **49970021409**, commit `f9cbd88`):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=github kind=full` (pipeline order GitHub → Cloudflare → CircleCI; GH core 89–98%) |
| RED first | `sdk-test-red-world.log`: 28 compile errors against the new tests (no `Part::ImporterWorldItem`, `EntityItemView`, `WorldImport`, `with_saved_parts`, …) |
| Unit tests (hosted) | **37 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-fadad350dadf built and selected for its instance`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): W0 both ids and the importer on a face; W1 the dropped cobblestone entered the store and left the world; W2 the exporter dropped it back and the store read 0; W3 with no part the entity stayed and the store stayed empty |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| Package | two builds byte-identical, **62,404 B**, sha256 `85bd14b598f9d8f7be757deaaf15594664d26b1c05078bc47963fdecf955e44d`, 61 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` |
| Registry check | `integratedtunnels 0.2.6 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, same sha, `EXIT 0` |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b made for`, `EXIT 0` |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |
| Screenshots | the harness launches `--headless` and captures no frames; no visual claim is made and no `e2e-shots` artifact exists |

The runs before the green one are the fix record: **49952446692** (ladder: `JavaString: From<String>` not
satisfied in `saved_world_parts`/`set_world_part` → `.as_str().into()`); **49954417924** (e2e W1 failed:
the summoned item sat one block off because `summon_item` appended `.5` to `-13` (−13.5, outside the face
block) → the block centre is computed with `awk`; the `part … none` command also reported an
already-`none` face as refused → a no-change property write now counts as placed); **49962979928** (a
temporary readout probe tripped `needless_range_loop`; removed) and **49964777078** (default e2e `PASS` +
`EXIT:0`; the SELFTEST leg failed correctly but without the marker the hosted guard accepts → the
inverted B message now ends `(selftest, must fail)`).

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**0.2.6 changelog (for the registry update):** Adds the World Item Importer and World Item Exporter
parts. An importer picks dropped item entities off the block on its cable face into the network's item
store (up to 64 a tick, removing the entity when emptied and keeping the remainder otherwise); an
exporter drops the store's items back into the world on its face with the jar's 0.1 velocity and 10-tick
pickup delay. The two parts are saved in the cable's block entity because six per-face state enums are
already the engine's 65,536-state ceiling, so the blockstate is unchanged and the items render in hand
and inventory. Proven in game: a summoned cobblestone left the world with the store reading one item, an
exporter spawned it back with the store empty, and with no world part the entity stayed and the store
stayed empty.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the world **block** importer/exporter (gap 3's other half), from the row *"the block
break/place handlers (the `ExtendedFakePlayer`, the `dummy_pickaxe`)"*.
**Why it fits `deep`:** the same face-mounted part protocol, now with the engine's block surface:
`PlayersServerHost::fake_player` is stamped (`host/players.rs:26`), so a break/place can act as a
player; the block state, drops and placement APIs are already used by this port and others at the
pin. The importer breaks the block on its face (the dummy pickaxe) and takes its drops into the
store; the exporter places the store's block item there.
**In-game assertion:** in The End's arena, place a `minecraft:stone` on a World Block Importer's
face, wait, and assert the block is now air, the store line reads the stone, and a chest slot
receives it; then a World Block Exporter with one stone in the store places `minecraft:stone` on
its face (read back with `ctl block`), the store back at 0; the differential is the same faces set
to `none`, where the stone stays and the store stays empty.

## Slice 6: the World Block Importer/Exporter (0.2.7)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.7`.

**Gap line.** The port's previous `## Next slice`: *"the world **block** importer/exporter (gap 3's
other half), from the row 'the block break/place handlers (the `ExtendedFakePlayer`, the
`dummy_pickaxe`)'"*. This slice is the **block** half of gap 3; the world fluid/energy parts stay
gaps.

### The surface gate at the pin (measured 2026-12-17, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| `ExtendedFakePlayer` | `PlayersServerHost::fake_player(level, uuid, name) -> Option<PlayerRef>` (`horizon-mod-vocab/src/host/players.rs:26`) | **stamped** |
| block placement | `PlayerRef::place_block(host, level, pos, state, update_neighbour_shapes)`; `LevelRef::set_block`; `HostBlockStates::{item_block, block_state_default, block_states().replaceable}` | **stamped** |
| block break with drops | `LevelRef::destroy_block(host, pos, drop, tool, collect)`; `LevelRef::block_drops`; `PlayerRef::destroy_block` | **stamped** |
| `dummy_pickaxe` | no SDK symbol: the jar's own item (`ItemDummyPickAxe`, a diamond-tier digger whose `isCorrectToolForDrops` is always true) | **carried as content** (`data/integratedtunnels/horizon/item/dummy_pickaxe.json`, `minecraft:diamond_pickaxe` template) |

Nothing is `blocked(<symbol>)`: the fake player, the placement and the break surface all exist at
`7ec3f5b`, so the slice could be built.

### What the slice does

- **`part_importer_world_block` / `part_exporter_world_block`** — the jar's two items, their item
  models and active textures (`importer_world_block_active.png` 311 B,
  `exporter_world_block_active.png` 295 B), item definitions, creative-tab entries and lang lines.
  **No `part_<face>` value and no multipart entry** (the state cap below): the item models render
  in hand and inventory; the multipart model is a recorded gap.
- **The parts are saved in the cable's block entity** as `world_<face>` (the same overlay the world
  item parts use): a part the block state carries wins on its face, and a saved world part fills a
  face the state leaves `none`.
- **Importer** — breaks the block on its face through the level's own drop path
  (`LevelRef::destroy_block(drop = true, tool = the carried dummy pickaxe, collect = true)`) and
  takes the rolled drops into the store (`runtime::plan_world_block_import` +
  `commit_world_block_import`). Upstream's `ItemStorageBlockWrapper` computes a block's drops with
  `ItemDummyPickAxe` and removes the block once they are extracted; the pin's call does both and
  hands the drops back.
- **Exporter** — places the store's first stack on its face as the fake player: it resolves the
  item's block (`HostBlockStates::item_block`) and that block's default state, refuses a face whose
  block is not replaceable (upstream's rule, which `place_block` itself does not check), creates the
  fake player (`41C82C87-7AfB-4024-BB57-13D2C99CAE77`) and calls
  `PlayerRef::place_block(…, update_neighbour_shapes = false)` (upstream's `PROP_BLOCK_UPDATE`
  default false). **One block per tick** (upstream's wrapper places exactly one block per
  insertion), and the store gives the item up only when the block was placed
  (`runtime::plan_world_block_export` + `commit_world_block_export`).
- **Readout** — `/integratedtunnels info` prints both parts on their faces, and
  `/integratedtunnels part` accepts both names.

### The state cap

Six `part_<face>` enums of six values are **46,656** states; a seventh value on every face is
7^6 = **117,649**, over the pin's 65,536-state `u16` cap
(`horizon-mod-runtime/src/block_definitions.rs`). The world block parts are therefore saved in the
block entity, as the 0.2.5 section anticipated.

### Deliberate deviations (world block)

| Upstream | Here | Why |
|---|---|---|
| The importer breaks the block as an `ExtendedFakePlayer` holding the dummy pickaxe, then removes it after extracting its drops | the level's `destroy_block` with the dummy pickaxe as the tool, its drops collected into the store | the pin's call is the same level drop path with the same tool and one transaction; the fake player is used where a `PlayerRef` is actually required (placement). Observable result identical for the default aspect |
| The dummy pickaxe harvests **every** block (`isCorrectToolForDrops` overridden to true) | a carried item with the `minecraft:diamond_pickaxe` template | the pin's content item schema cannot express an always-correct tool; a block whose correct tool is not a pickaxe drops as it would for a diamond pickaxe |
| The exporter computes the placement state from a `BlockPlaceContext` and transfers the item's block-entity components | the block's default state is placed; a stack with components is not placed at all | no use context at this API (`place_block` takes a state); refusing keeps a shulker's contents or a pot's sherds from being silently lost |
| The fake player is named `[IntegratedTunnels]` | `[Integrated]` | the pin refuses a connectionless player name longer than 16 printable ASCII characters (`lan/conn.rs::valid_name`) |
| A part consumes 1 energy per tick | no energy | unchanged gap 6 |
| The part is a blockstate/multipart part | saved in the block entity, item model only | the state cap above |

### Upstream defects fixed

**None found in this slice's path.** The two block aspects, their property defaults and the
storage wrapper were read line by line: the drop roll uses the same dummy pickaxe the block removal
uses, the placement accepts exactly one `BlockItem` item, and the replaceability check matches the
place path's own guard. The 16-character name cap is the pin's limit, not the Java mod's defect.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| World Block Importer (break the face block into the store) | **tested** | e2e B2 (the block on the face became air and the store read `1 item` of `minecraft:cobblestone`), B1 (no part: the block stayed, the store stayed empty); `runtime::tests::{a_world_block_importer_takes_every_drop_capped_at_its_rate, a_committed_world_block_import_lands_in_the_store}` |
| World Block Exporter (place the stored block on the face) | **tested** | e2e B4 (the block stood at the face again and the store read 0), B3 (no exporter: the store kept the drop); `runtime::tests::{a_world_block_exporter_places_one_block_of_the_first_stack_only, a_world_block_export_leaves_the_store_only_when_the_block_was_placed}` |
| The two world block part items / ids | **tested** | e2e B0 (both ids given and read back; the command placed the importer and the parts line named it) |
| Saved-part overlay for the new parts | **tested** | `runtime::tests::world_block_part_names_round_trip_and_are_world_item_parts`; e2e B0–B4 (the blockstate stays `none` while the parts work) |
| The dummy pickaxe item | **carried** | used by the importer's break; the pin cannot express its always-harvest tool, so it is a diamond-pickaxe template (deviation above) |
| World block parts' blockstate / multipart model | **not ported** | the state cap; the items render in hand and inventory |
| Silk touch / fortune / match-block / blacklist properties | **not ported** | gap 1 (the variable/aspect layer) |
| World fluid/energy parts | **not ported** | gaps 2/3 |
| World block recipes, advancements | **not ported** | gap 9 (the recipes need `integrateddynamics:logic_director`, parent content) |

### Ladder measured for 0.2.7

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **49994859096**, branch head after the fix):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=github kind=full` (pipeline order GitHub → Cloudflare → CircleCI; GH core 93%) |
| RED first | run **49981592215** (ladder): `unit.log` `EXIT:101`, **30 compile errors** against the new tests (`E0422`, `E0425`, `E0599`: no `Part::ImporterWorldBlock`, `BlockDrop`, `plan_world_block_import`, …) |
| Unit tests (hosted) | **43 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-75e8004235ee built and selected for its instance`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): B0 both ids and the importer on a face; B1 the no-part differential; B2 the block became air and the store read its drop; B3 the store kept it without an exporter; B4 the exporter placed the block and the store read 0 |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| Package | two builds byte-identical, **70,575 B**, sha256 `cc9f34039809b32c57d338e3f8ba92c3d20cb8f93610d46fda421b3b94684dc0`, 74 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` |
| Registry check | `integratedtunnels 0.2.7 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, same sha, `EXIT 0` |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b made for`, `EXIT 0` |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |
| Screenshots | the harness launches `--headless` and captures no frames; no visual claim is made and no `e2e-shots` artifact exists |

The run before the green one is the fix record: **49986556311** (full) reached B4 and failed it
(`the network store holds 1 items, expected 0`): the fake player was created with upstream's
19-character name `[IntegratedTunnels]`, which the pin refuses (a connectionless name is at most
16 printable ASCII characters, `lan/conn.rs::valid_name`), so `fake_player` answered `None` and the
exporter did nothing. The name is now `[Integrated]` (a recorded deviation) and the same phases
pass. Evidence: `ports/_shared/evidence/integratedtunnels/block-0.2.7/` and
`ports/_shared/evidence/github-actions-probes/integratedtunnels/run-49994859096/`.

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**0.2.7 changelog (for the registry update):** Adds the World Block Importer and World Block
Exporter parts. An importer breaks the block on its cable face with the carried dummy pickaxe and
takes its drops into the network's item store; an exporter places the store's first block item on
its face as a fake player, one block per tick, and the store gives it up only when the block was
placed. Both parts are saved in the cable's block entity (six per-face state enums are already the
engine's 65,536-state ceiling), and a stack carrying components is not placed (it would lose them).
Proven in game: a cobblestone on the importer's face became air with the store reading its drop, the
face with no part left the block and the store alone, and an exporter put the block back with the
store at 0.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 7: the Player Simulator part (0.2.8)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.8`.

**Gap line.** The previous `## Next slice`: *"the **player simulator** part (gap 4's other
half), from the row 'the **interface** parts (item/fluid/energy and their filtering variants)
and the **player simulator**'"*. The artefact governs the assertion: the jar's
`parttype.integratedtunnels.player_simulator.info` says **"Simulates player actions"**, and
`PartTypePlayerSimulator` clicks the block on its face as the `ExtendedFakePlayer` with the
network's items exposed as extra player-inventory slots (`NetworkPlayerInventory`) and the
player's leftovers returned to the channel (`returnPlayerInventory`).

### The surface gate at the pin (measured 2026-12-17, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| `ExtendedFakePlayer` | `PlayersServerHost::fake_player(level, uuid, name) -> Option<PlayerRef>` (`horizon-mod-vocab/src/host/players.rs:26`) | **stamped** (used by 0.2.7) |
| `NetworkPlayerInventory` (network items as player slots) | `PlayerRef::inventory_slots(host)` (`mod_api_generated_host.rs:4758`, decl `players.rs:670`), `PlayerRef::set_inventory_slot(host, slot, stack)` (`:5549`, decl `players.rs:1778`), `PlayerRef::inventory(host)` (`:4750`, decl `players.rs:661`) | **stamped** |
| the click itself (right-click / attack a block as the fake player) | no API: only advancement triggers (`player_trigger_block_use`, `player_trigger_item_used_on_block`) fire criteria and run no use | **blocked(no-player-interaction-api)** |

The click is the recorded `blocked` gap; the inventory attachment both directions is this
slice.

### What the slice does

- **`part_player_simulator`** — the jar's item, model and active texture
  (`player_simulator_active.png`, 339 B), the item definition, the creative-tab entry and
  the jar's lang lines. **No `part_<face>` value and no multipart entry** (the state cap
  below): the item model renders in hand and inventory.
- **The part is saved in the cable's block entity** (`world_<face>`, the overlay
  `Part::is_saved` now names; the world parts and the simulator share it).
- **The simulated player** is the pin's fake player (upstream's profile
  `41C82C87-7AfB-4024-BB57-13D2C99CAE77`, name `[Integrated]`), resolved once per network
  in the pass.
- **Fill (the attach half)** — after the importers, the store's first stack goes into the
  player's first free main-inventory slot (`plan_player_fill` + `commit_player_fill`),
  written with `PlayerRef::set_inventory_slot`; the store gives the items up only when the
  write succeeded.
- **Take (the return half)** — an exporter whose store is empty is fed from the simulated
  player's slots: `plan_player_take` picks the first non-empty slot up to [`runtime::ITEM_RATE`],
  the engine's `insert_any` is the truth about what the destination took, and `after_take`
  leaves the rest in the slot (written back with `set_inventory_slot`).
- **Readout** — `/integratedtunnels info` prints a fourth line while a simulator sits on the
  cable: `…: player 1 stack, 8 items (minecraft:cobblestone x8)`.

### The state cap

Six `part_<face>` enums of six values are **46,656** states; a seventh value on every face
is 7^6 = **117,649**, over the pin's 65,536-state `u16` cap
(`horizon-mod-runtime/src/block_definitions.rs`). The simulator is therefore saved in the
block entity, as the world parts are.

### Deliberate deviations (player simulator)

| Upstream | Here | Why |
|---|---|---|
| The part clicks the block on its face as the fake player (seven write aspects, first default) | no click: the player's inventory is attached to the channel and moved by importers/exporters | the pin has no player-interaction API (surface gate above); the aspect layer is gap 1 |
| `NetworkPlayerInventory` exposes the channel as extra slots *during* a click; `returnPlayerInventory` puts the player's leftovers back after it | the network fills the player's free slots after the importers, and an exporter with an empty store takes from the player's slots | the two halves without the click between them; the click is what would consume/produce in between |
| The part consumes 1 energy/tick | no energy | unchanged gap 6 |
| The part is a blockstate/multipart part | saved in the block entity, item model only | the state cap above |
| The fake player is named `[IntegratedTunnels]` | `[Integrated]` | the pin's 16-character connectionless-name cap (0.2.7's recorded deviation) |

### Upstream defects fixed

**None found in this slice's path.** The seven click aspects, their property defaults and
the two inventory wrappers were read line by line: the network inventory's borrow/return
pairs every extracted stack, and the rate is the predicate's amount, not a multiplier.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Player Simulator part item / id | **tested** | e2e P0 (the id given and read back, the command places it, the readout names it and the player line reads 0 items) |
| The simulated player's inventory as a channel position (fill) | **tested** | e2e P1 (an importer's 8 reached the player, the store read 0, the chest emptied); `runtime::tests::{a_simulator_fills_the_first_free_player_slot_from_the_store, a_player_fill_leaves_the_store_only_when_the_slot_was_written}` |
| The simulated player's inventory as a source (take) | **tested** | e2e P3 (the exporter put the player's 8 into a chest and the player read 0); `runtime::tests::{a_simulator_takes_the_first_player_stack_up_to_its_rate, a_player_take_leaves_the_slot_only_what_the_target_refused}` |
| `none` differential | **tested** | e2e P2 (no simulator: the sink chest stayed 0; P3 then received exactly 8, so the player was unchanged) |
| The click itself (all seven aspects) | **blocked(no-player-interaction-api)** | the surface gate above |
| Player simulator recipe, advancement | **not ported** | gap 9 (the recipe needs the four world parts and `c:gems/emerald`) |
| Player simulator blockstate / multipart model | **not ported** | the state cap; the item renders in hand and inventory |
| The aspect layer (variable cards, other aspects) | **not ported** | gap 1 |
| Energy | **not ported** | gap 6 |

### Ladder measured for 0.2.8

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; ROUTE_DECISION `backend=github kind=full`; green run
**50025609708**, branch head `f7bff46`):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=github kind=full` (pipeline order GitHub → Cloudflare → CircleCI; GH core 90%) |
| RED first | run **50011084465**: `unit.log` `EXIT:101`, **42 compile errors** against the new tests (`E0422`/`E0425`/`E0599`: no `Part::PlayerSimulator`, `PlayerSlot`, `plan_player_fill`, …), and the new e2e phase failed on the old code: `FAIL: P0: the player simulator is not on the west face` + `EXIT:1` |
| Unit tests (hosted) | **51 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-50f5536fb5e1 built and selected for its instance`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): P0 the part id and its placement, the player line at 0; P1 the importer's 8 reached the simulated player (store 0, chest 0); P2 no part: the sink chest stayed 0; P3 the exporter took the player's 8 into the chest |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| Package | two builds byte-identical, **76,951 B**, sha256 `b978bbb7a7121e4023d196c2b5e1824b0536aded1b31b720778a31963bb5cfcc`, **79 entries**, deployed at `ports/integratedtunnels/integratedtunnels.hmod` |
| Registry check | `integratedtunnels 0.2.8 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, same sha, `EXIT 0` |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b made for`, `EXIT 0` |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |
| Screenshots | the harness launches `--headless` and captures no frames; no visual claim is made and no `e2e-shots` artifact exists |

The run before the green one is the fix record: **50016566299** (full) passed the ladder
(51 tests, clippy 0) and the native build but failed the e2e at P0
(`FAIL: P0: the readout has no player line`): `fake_player` refuses inside a player's
command turn, so `/integratedtunnels info` could not resolve the simulated player. The pass
now saves the simulated player's inventory in the root cable's block entity and the readout
prints that saved state; the same phases pass on the next run.

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**0.2.8 changelog (for the registry update):** Adds the Player Simulator part. The part resolves the fake player it simulates and attaches that player's inventory to the network's item channel both ways: after the importers run, the store's first stack is put into the player's first free main-inventory slot, and an exporter whose store is empty is fed from the player's slots, putting back only what the destination refused. It is saved in the cable's block entity (six per-face state enums are already the engine's 65,536-state ceiling), and `/integratedtunnels info` reads the simulated player's inventory back. The click that upstream simulates is not expressible at this pin (no player-interaction API) and is recorded as a gap. Proven in game: an importer's 8 items reached the simulated player, with the part removed the exporter moved nothing, and with it back the player's 8 left for a chest.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **world fluid** importer/exporter (gap 3's remaining half), from the row *"the
world parts (`importer/exporter_world_item|fluid|energy|block`)"*.
**Why it fits `deep`:** the same face-mounted part protocol and the carried `FLUIDS`
capability: a world fluid importer reads the tank of the block on its face, and the
exporter pours the fluid channel back into it.
**In-game assertion:** in The End's arena, a water cauldron on a World Fluid Importer's face
drains into the network's fluid channel (`/integratedtunnels info` reads 1000 mB), and a
World Fluid Exporter fills an empty cauldron from it (read back with `ctl block` as
`minecraft:water_cauldron[level=3]`, the channel back at 0 mB); the differential is the same
rig with both faces set to `none`, where the cauldrons and the channel stay unchanged.

## Slice 8: the World Fluid Importer/Exporter (0.2.9)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.9`.

**Gap line.** The previous `## Next slice`: *"the **world fluid** importer/exporter (gap 3's
remaining half), from the row 'the world parts
(`importer/exporter_world_item|fluid|energy|block`)'"*. This slice is the fluid half of the
world parts; the world energy parts stay gaps (energy has no vanilla oracle, the slice-2
ruling).

### The surface gate at the pin (measured 2026-12-17, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the fluid tank of the block on the face | `FLUIDS` = `CapabilityKey<dyn ResourceHandler<FluidResource>>` (`horizon-mod-vocab/src/block/fluid_capability.rs:236`); its doc names *"a mod block's tanks … and a cauldron: one tank … filled and drained by whole levels"*; `LevelRef::capability(host, &FLUIDS, pos, side)` | **stamped** (used by the 0.2.3 fluid parts) |
| naming a fluid | `FluidResource::of`/`fluid()`, `FluidIdentity::{Resolved,Unresolved}`, `Host::fluid_key`, `FluidStack::new` | **stamped** (0.2.3) |

Nothing is `blocked(<symbol>)`: the pin's capability surface covers this family, and the
cauldron is the pin's own fail-capable world tank.

### What the slice does

- **`part_importer_world_fluid` / `part_exporter_world_fluid`** — the jar's two items, their
  item models, active models and textures (`importer_world_fluid_active.png` 438 B,
  `exporter_world_fluid_active.png` 361 B), item definitions, creative-tab entries and lang
  lines. **No `part_<face>` value and no multipart entry** (the state cap below): the item
  models render in hand and inventory.
- **The parts are saved in the cable's block entity** as `world_<face>` (the overlay the other
  world parts and the player simulator use).
- **Importer** — reads the fluid tanks of the block on its face through the `FLUIDS`
  capability, takes the first non-empty tank up to [`runtime::FLUID_RATE`] (1000 mB) with the
  engine's `extract`, and records what the engine actually took into the network's fluid
  channel (`runtime::plan_fluid_import` + `commit_fluid_import`, the container fluid part's
  own rules).
- **Exporter** — pushes the channel's first fluid up to 1000 mB into the tank on its face with
  `insert_any`, and removes only what the destination accepted
  (`runtime::plan_fluid_export` + `commit_fluid_export`). A cauldron takes whole levels, so a
  partial fill stays in the channel.
- **Status** — the fluid parts of a cable make it active while the fluid channel holds
  anything (the world fluid parts count as fluid parts, like the container ones).
- **Readout** — `/integratedtunnels info` prints the saved world fluid parts on their faces and
  the fluid channel line; `/integratedtunnels part` accepts both names.

### The state cap

Six `part_<face>` enums of six values are **46,656** states; a seventh value on every face is
7^6 = **117,649**, over the pin's 65,536-state `u16` cap
(`horizon-mod-runtime/src/block_definitions.rs`). The world fluid parts are therefore saved in
the block entity, as the other world parts are.

### Deliberate deviations (world fluid)

| Upstream | Here | Why |
|---|---|---|
| The import picks up a **source liquid block** (`pickUpFluids` acts only on a `LiquidBlock`) and the export places a fluid block, wrapping the position with `FluidStorageBlockWrapper`/`FluidHandlerBlock` | the block on the face is reached through the pin's `FLUIDS` capability (cauldrons and mod tanks), the same surface the container fluid parts use | the pin has no fluid handler on a plain liquid block; the capability is the mod-facing fluid surface. A cauldron is a real world tank and is the pin's fail-capable oracle |
| The exporter refuses a non-replaceable face block unless `ignoreReplacable` is set (the boolean aspect's default is false) | no replaceability rule: what the face block's tank refuses stays in the channel; what it accepts is committed | the target is the block's tank through its own handler, which is exactly what accepts or refuses; the block is not replaced |
| Bucket sounds on a move, and a neighbour update when `blockUpdate` is set | not carried | sounds and updates are not part of the carried default aspect's observable transfer; the cauldron's own handler updates its block state |
| A part consumes 1 energy per tick | no energy | unchanged gap 6 |
| The part is a blockstate/multipart part | saved in the block entity, item model only | the state cap above |

### Upstream defects fixed

**None found in this slice's path.** The two world fluid aspects, their 1000 mB match-all
predicate and the face-block wrapper were read line by line: the rate is `BUCKET_VOLUME` as an
amount (not a multiplier), the wrapper's max quantity is the same bucket, and the cauldron
content is the game's own. The liquid-block-only import and the replaceability refusal are
upstream design choices the pin's capability surface does not express; they are deviations
above, not defects.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| World Fluid Importer (drain the face block's tank into the channel) | **tested** | e2e WF2 (the full cauldron emptied and the channel read 1000 mB); `runtime::tests::an_importer_takes_the_first_tank_up_to_its_rate` |
| World Fluid Exporter (fill the face block's tank from the channel) | **tested** | e2e WF4 (the channel read 0 and the sink cauldron `minecraft:water_cauldron[level=3]`); `runtime::tests::a_committed_fluid_export_takes_only_what_the_tank_accepted` |
| The two world fluid part items / ids | **tested** | e2e WF0 (both ids given and read back; the command placed the importer and the parts line named it) |
| Saved-part overlay for the new parts | **tested** | `runtime::tests::world_fluid_part_names_round_trip_and_are_fluid_world_parts`; e2e WF0–WF4 (the blockstate stays `none` while the parts work) |
| `none` differential | **tested** | e2e WF1 (a full cauldron stayed full and the channel stayed 0) and WF3 (the channel kept its 1000 mB and the sink stayed empty) |
| The status on the fluid channel | **tested** | `runtime::tests::a_world_fluid_part_drives_the_fluid_status`; e2e WF2 reads `status active` |
| Plain liquid-block import/place, replaceability rule, bucket sounds | **not ported** | the deviations above |
| World fluid parts' blockstate / multipart model | **not ported** | the state cap; the items render in hand and inventory |
| World energy parts | **not ported** | gap 2/3 (no vanilla energy oracle) |
| World fluid recipes, advancements | **not ported** | gap 9 (the recipes need `integrateddynamics:logic_director`, parent content) |

### Ladder measured for 0.2.9

Hosted (the Tier G primary pipeline, routed by the 2026-12-17 capacity-aware queue; no backend
was tried first and failed). The delivered package is from green run **50068703390** on
**Groundbox** (`ROUTE_DECISION backend=groundbox kind=full
runner_label=groundbox-4vcpu-ubuntu-2404`: 22 active jobs ≥ the 20 limit, Cloudflare is
platform-ineligible for a cargo/e2e slice, Sengi was at capacity 8/8, Groundbox at 3/4), branch
head `b75c8c5`. Earlier runs of the same slice: **50040561173** (RED, GitHub) and
**50055604044** (Sengi; its package carried the author repo's stale README, so the final README
was put on the test branch and the package rebuilt).

| Step | Result |
|---|---|
| ROUTE_DECISION | delivered run: `backend=groundbox kind=full runner_label=groundbox-4vcpu-ubuntu-2404` (GH core 92%, 22 active jobs, Sengi 8/8); RED: `backend=github kind=full run=50040561173` |
| RED first | run 50040561173: `unit.log` `EXIT:101`, **6 `E0599` errors** (no `Part::ImporterWorldFluid`/`ExporterWorldFluid`); the new e2e phase `FAIL: the World Fluid Importer item id is not in the inventory` (`Unknown item 'integratedtunnels:part_importer_world_fluid'`) + `EXIT:1` |
| Unit tests (hosted) | **53 passed**, 0 failed (`sdk-test-0.2.9.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, **0 warnings** |
| Native build (hosted) | `native-7ec3f5b-7b3c3221e092 built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human-0.2.9.log`): WF0 both ids and the importer on a face; WF1 no parts: a full cauldron stayed full and the channel 0; WF2 the importer drained it (`fluids 1 stack, 1000 mB (minecraft:water x1000 mB)`); WF3 no exporter: the channel kept 1000 and the sink stayed empty; WF4 the exporter filled the sink and the channel read `0 mB` |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical, **81,611 B**, sha256 `0514132e2c64d3a67db1371f732fc49fe8328844d86e48777f410077e3b79376`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `integratedtunnels 0.2.9 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, `EXIT 0` |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b  made for`, `EXIT 0` |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** (every packed file is the tree's bytes) |
| Screenshots | the harness launches `--headless` and captures no frames; no visual claim is made and no `e2e-shots` artifact exists |

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-4vcpu-ubuntu-2404); single backend: no other backend tried

**0.2.9 changelog (for the registry update):** Adds the World Fluid Importer and World Fluid
Exporter parts. They read and fill the fluid tank of the block on their cable face through the
game's fluid capability (a cauldron is one tank of whole levels), up to 1000 mB a tick: the
importer moves the tank's fluid into the network's fluid channel, the exporter pours the channel
back into it, and what the target refuses stays in the channel. Both parts are saved in the
cable's block entity (six per-face state enums are already the engine's 65,536-state ceiling),
and the blockstate is unchanged. Proven in game: a full water cauldron on an importer's face
drained into the channel (1000 mB), an exporter filled an empty cauldron back to
`water_cauldron[level=3]` (channel 0), and with both faces set to none the cauldrons and the
channel stayed unchanged. Upstream's plain liquid-block path and its replaceability rule are
not expressible at the pin's capability surface (recorded above as deviations).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **Fluid Interface** part (`part_interface_fluid`, gap 4's fluid half), from the
row *"the **interface** parts (item/fluid/energy and their filtering variants)"*.
**Why it fits `deep`:** the same interface protocol the 0.2.5 slice proved for items, on the
fluid channel: the tank on its face becomes a position of the network's fluid channel (an
exporter may take from it) and the cable exposes the channel to it as a `FLUIDS` handler
(`Registrar::block_capability` with `FLUIDS`, insert/extract through `merge_data`).
**In-game assertion:** in The End's arena, a water cauldron on a Fluid Interface's face is
handed by a fluid exporter on the same cable to a sink cauldron (`ctl block` reads
`minecraft:water_cauldron[level=3]`, the source empty), and an empty cauldron beside the
interface's exposed handler takes 1000 mB out of the channel (`ctl block` level 3, the channel
reads 0); the differential is the same rig with no interface, where nothing moves.

## Slice 9: the Fluid Interface part (0.2.10)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.10`.

**Gap line.** The previous `## Next slice`: *"the **Fluid Interface** part
(`part_interface_fluid`, gap 4's fluid half), from the row 'the **interface** parts
(item/fluid/energy and their filtering variants)'"*. This slice is the fluid half of the
interface family; the filtering variants and the energy interface stay gaps.

### The surface gate at the pin (measured 2026-12-17, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the tank on the face as a network position | `FLUIDS` = `CapabilityKey<dyn ResourceHandler<FluidResource>>` (`horizon-mod-vocab/src/block/fluid_capability.rs:236`); `LevelRef::capability(host, &FLUIDS, pos, side)` | **stamped** (used by the 0.2.3 fluid parts) |
| the channel exposed to the face | `Registrar::block_capability(&FLUIDS, &block, provider)` (`parts/blocks.rs:68`), the same registration the Item Interface makes for `ITEMS` | **stamped** |
| the handler's insert/extract | `ResourceHandler::{size, resource, amount, capacity, insert, extract}` (`content/resource.rs:489`) over the channel's `Fluids`, saved with `merge_data` | **stamped** (the 0.2.5 store handler pattern) |
| a container clicking the handler | `mod_api::fluid_util::interact_with_fluid_handler` / `first_stack_contained` (`block/fluid_util.rs`) | **stamped** (the bucket-on-tank vocabulary) |
| energy | none | gap 6, unchanged |

Nothing is `blocked(<symbol>)` for the part or the handler.

### What the slice does

- **`part_interface_fluid`** - the jar's item, model, block model and texture
  (`interface_fluid.png`, 210 B), item definition, creative-tab entry and the jar's lang
  lines (`Fluid Interface`, `Attaches a fluid tank to the network`). **No `part_<face>`
  value and no multipart entry** (the state cap below): the item model renders in hand and
  inventory.
- **The part is saved in the cable's block entity** (`world_<face>`), like the world
  parts and the player simulator.
- **The channel source** - a fluid interface's face tank is an extra position of the
  network's fluid channel: a fluid exporter on the same network takes from it when the
  channel has nothing (`export_fluid_from_interfaces`, `move_resources` all-or-nothing
  per move, the fluid mirror of the 0.2.5 item rule).
- **The exposed handler** - the cable answers the `FLUIDS` capability on a fluid
  interface face (`Registrar::block_capability`): an `InterfaceFluidHandler` whose tanks
  are the channel's entries (one empty tank when it holds nothing), whose `insert` writes
  the channel and whose `extract` takes from it, both through `merge_data` in the
  caller's transaction.
- **The bucket driver** - a fluid container clicked on the face empties into the handler
  (`right_click_block` → `fluid_util::interact_with_fluid_handler`), because a cauldron
  cannot act on its own; a one-shot `ClickGuard` (game time, player, pos, face; 5 ticks)
  keeps a click the game delivers twice from undoing the first move.

### The state cap

Six `part_<face>` enums of six values are **46,656** states; a seventh value on every face
is 7^6 = **117,649**, over the pin's 65,536-state `u16` cap
(`horizon-mod-runtime/src/block_definitions.rs`). The fluid interface is therefore saved
in the block entity, as the other saved parts are.

### The drain direction: a measured pin gap

The handler's extract runs (the channel went 1000 → 0 mB), but the receiving bucket's
write **does not survive**: after the click the server inventory read
`[{count: 1, Slot: 8b, id: "minecraft:bucket"}]` and held no water bucket anywhere, so the
fluid would be lost. The filled-bucket write is the pin's held-stack write class that is
not kept (`item_place.rs` writes it through the command slot writer; the same write from a
command persists). The port therefore **refuses to drain into a hand container that does
not already hold fluid** (`first_stack_contained`), and the direction is recorded as
`blocked(held-stack-write-not-kept)`. The insert direction is unaffected and is proven.

### Deliberate deviations (fluid interface)

| Upstream | Here | Why |
|---|---|---|
| The target tank is a position of a multi-position channel | the channel is the root cable's saved store and the interface's tank is an extra source the exporters draw from | the port's channel is one position; the observable effect, an exporter taking from the attached tank, is kept (the 0.2.5 deviation) |
| The target sees the whole channel through its handler, its own position disabled | the handler serves the channel store only | the store is the network's own position; the attached tank is not duplicated into its own view (upstream's `disablePosition`) |
| A drain fills the player's container | refused while the pin drops that write | the measured loss above; never ship a silent fluid loss |
| `status` drives the part model | no `status` block property; the readout derives it | the state cap |

### Upstream defects fixed

**None found in this slice's path.** `PartTypeInterfaceFluid` and
`PartTypeInterfacePositionedAddon` agree with their data (the lang line, the handler and
the target registration); the drain refusal is the pin's limitation, not the Java mod's
defect.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Fluid Interface part (attach a tank to the channel) | **tested** | e2e IF2 (the exporter handed the interface cauldron's 1000 mB to the sink, `water_cauldron[level=3]`, source empty); IF1 (no interface: both cauldrons and the channel unchanged); `runtime::tests::the_fluid_interface_is_a_saved_fluid_part_and_drives_the_status` |
| Fluid Interface's exposed handler (insert) | **tested** | e2e HF1 (a water bucket click filled the channel, 1000 mB) and HF2 (a fluid exporter poured it into a sink cauldron - the fluid was really in the channel); HF0 (no interface: nothing entered) |
| Fluid Interface's exposed handler (extract) | **blocked(held-stack-write-not-kept)** | e2e HF3: the port refuses; the measured loss is quoted above |
| The `part_interface_fluid` item / id | **tested** | e2e IF0 (given, read back, placed by the command, the parts line names it, the blockstate stays none) |
| Saved-part overlay for the new part | **tested** | `runtime::tests::saved_parts_fill_only_the_faces_the_state_leaves_none`, e2e IF0/HF1-HF3 |
| The click-repeat guard | **tested** | `runtime::tests::a_repeated_click_delivery_is_ignored_but_a_later_click_is_not` |
| Filtering interface variants, energy interface | **not ported** | gap 4 remains for them |
| Interface settings screen / channel selection | **not ported** | gap 5 (screens) |
| Interface recipes, advancements | **not ported** | gap 9 (parent content) |

### Ladder measured for 0.2.10

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50140022056**; the earlier green **50136039059**
is superseded: its package carried the author repo's stale README, which `prepare` does not
copy, so the final README was put on the test branch and the package rebuilt):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404` (GitHub-hosted active 27 ≥ 20, Cloudflare ineligible for cargo/e2e, Sengi 9/8, Groundbox 3/4) |
| RED first | run **50094425153**: `unit.log` `E0599` (no `Part::InterfaceFluid`), `E0425` (no `interface_fluid_tanks`); the new e2e phase failed on the old package: `Unknown item 'integratedtunnels:part_interface_fluid'` + `EXIT:1` |
| Unit tests (hosted) | **56 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-091620b12e3c built and selected for its instance`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): IF0-IF2 and HF0-HF3 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **86,609 B**, sha256 `e3e2acf18eddc4f91d6227ff990e024f6dbe3a8a2459f88911d8902abaa1e2f5`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |

Runs before this green one (the fix record): 50104456901 (fmt: the exporter call), 50111008238
(e2e: `HFZ` unbound in a `local` line; the player fell into the void without a platform),
50116165721 (the pour phase: a hand insert write is not kept), 50120321267 (the drain phase:
same measured gap, restructured), 50127453475 (`E0308`: `PlayerRef` where a uuid was
wanted), 50128569033 (HF0: vanilla poured the bucket into the air), 50132051012 and
50133881722 (the player pushed off the small platform before HF3).

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

**0.2.10 changelog (for the registry update):** Adds the Fluid Interface part. The tank on its
cable face joins the network's fluid channel as a position the fluid exporters draw from, and the
cable exposes that channel to the face as a fluid handler (a bucket can empty into it; the drain
into a bucket is refused while the game drops that held-stack write). Proven in game: a fluid
exporter handed an interface cauldron's 1000 mB to a sink cauldron with the source empty (no
interface moved nothing), a water bucket click filled the channel through the exposed handler and
an exporter poured it on into a cauldron, and the no-interface rig moved nothing.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **filtering interface** variant (`part_interface_filter_item`), from gap
row 4 *"the interface parts (item/fluid/energy and their filtering variants)"* (the fluid
half closed in 0.2.10).
**Why it fits `deep`:** the same interface protocol, plus the filter the variant adds:
upstream `PartTypeInterfaceFilteringItem` keeps its own filter inventory and passes only
matching stacks through the handler and the channel position. Saved in the cable's block
entity like the fluid interface (the state cap), with a `/integratedtunnels filter`
command standing in for the unported settings screen.
**In-game assertion:** in The End's arena, a filter interface holding one `minecraft:stick`
behind a chest with sticks and cobblestone lets an exporter take the sticks only, the
cobblestone staying in the chest; the same rig without a filter takes both; and a hopper
pushing cobblestone into the exposed handler is refused while sticks are accepted.
**Re-gate first:** the filtering `PartTypeInterfaceFilteringItem` source at
`1.21.1-1.13.0` (its filter inventory and the exact match rule) and the energy interface
row (still `blocked(no-vanilla-energy-oracle)`).

## Slice 10: the Filtering Item Interface (0.2.11)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.11`.

**Gap line.** The previous `## Next slice`: *"the **filtering interface** variant
(`part_interface_filter_item`), from gap row 4 'the interface parts (item/fluid/energy and their
filtering variants)' (the fluid half closed in 0.2.10)"*. This slice is the item filtering
variant; the filtering fluid interface and the energy interface stay gaps (the energy
interface is `blocked(no-vanilla-energy-oracle)`, the fluid one is another family).

### The surface gate at the pin (measured 2026-12-17, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the face container as a channel position | `LevelRef::capability(host, &ITEMS, pos, side)` | **stamped** (0.2.5) |
| the channel exposed to the face | `Registrar::block_capability(&ITEMS, &block, provider)` | **stamped** (0.2.5) |
| the handler's insert/extract | `ResourceHandler::{size, resource, amount, capacity, insert, extract}` over the store, saved with `merge_data` | **stamped** (0.2.5) |
| a move obeying a predicate | `move_resources(host, from, to, filter, max, tx)` (`content/resource.rs:591`) | **stamped** (the interface source already uses it) |
| comparing an item without `host` | `ItemKey` is `Copy + PartialEq + Eq + Hash`; `ItemResource::item() -> ItemKey`; `Host::item_key` | **stamped** |
| energy | none | gap 6, unchanged |

Nothing is `blocked(<symbol>)` for this slice.

### Upstream re-gate (`CyclopsMC/IntegratedTunnels` tag `1.21.1-1.13.0`, `dd9ade6`; clone deleted after the read)

- `PartTypeInterfaceFilteringItem` extends `PartTypeInterfacePositionedAddonFiltering` and
  registers five write aspects (`BOOLEAN/ITEMSTACK/LIST/PREDICATE/NBT_SET_FILTER`); its target
  capability is the item handler; `getConsumptionRate` is `interfaceItemBaseConsumption`
  (**1 energy/tick**, a gap as for every part).
- `PartTypeInterfacePositionedAddonFiltering.onAddingPositionToNetwork` adds the target position
  to the channel **only when a filter is set** and applies it with `setPositionedStorageFilter`;
  `onRemovingPositionFromNetwork` removes the position and clears the filter.
- The filter is `PositionedAddonsNetworkIngredientsFilter(predicate, applyToInsertions,
  applyToExtractions, allowAllIfNotApplied)`; the defaults are apply to both = true,
  allow-all-if-not-applied = false, blacklist = false, rate = 64, check stack size = false,
  **check NBT = false** (so the default predicate is item-id equality).
  `testInsertion`/`testExtraction`/`testView` run the predicate when the direction applies.
- Upstream's own gametest `testItemsImporterToFilteredInterfaceItem`: an importer moves only the
  matching `acacia_leaves` through the filtered interface, while white wool and a diamond
  pickaxe stay in the source chest.

### What the slice does

- **`part_interface_filter_item`** - the jar's item, model and texture
  (`interface_filter_item_inactive.png`, 426 B - the texture the jar's item model names), item
  definition, block model (the connector geometry), creative-tab entry and the jar's lang
  lines (`Filtering Item Interface`, `Attaches an item inventory to the network and filters
  it`). **No `part_<face>` value and no multipart entry** (the state cap below).
- **The part is saved in the cable's block entity** (`world_<face>`) and the filter beside it as
  `filter_<face>` (an item id): a seventh state value on six faces is 7^6 = 117,649, over the
  pin's 65,536-state cap.
- **`/integratedtunnels filter <pos> <face> <item|none>`** (level 2) sets or clears the filter;
  the item argument is a greedy `text` because a `word` stops at the `:` of an item id. An
  unknown item is refused, and the command refuses a face without a filtering interface.
- **The channel position** - an exporter on the network takes from the interface's face
  container only what the filter passes (`move_resources` with the filter as its predicate; the
  plain interface passes everything).
- **The exposed handler** - the `ITEMS` provider on that face lists, inserts and extracts only
  what the filter passes; a non-matching stack is refused by both the slot view and the
  resource check.

### Deliberate deviations (filtering interface)

| Upstream | Here | Why |
|---|---|---|
| The filter is a variable-card aspect (`SET_FILTER`), evaluated on the part | the filter is one item id per face, set by a command | the aspect/variable layer is gap 1 (`blocked(no-parent-variable-system)`); the command stands in for the settings screen |
| The position joins the channel only once a filter is set | with no filter the interface behaves as a plain interface (allows everything) | without the aspect layer nothing could ever set one, and an inert part would be worse; `allowAllIfNotApplied` is at least a property upstream exposes |
| The filter applies to the target position only | the predicate also gates the handler the cable exposes on that face | upstream filters the position, not the handler; here those are the only two item surfaces the part has, and a handler that ignored the filter would be a silent bypass |
| A filter matches a full `ItemStack` predicate (NBT checks are properties, default off) | item-id equality | upstream's default `PROP_CHECK_NBT` is false, so this is its default rule |
| A part consumes 1 energy/tick | no energy | unchanged gap 6 |
| The part is a blockstate/multipart part | saved in the block entity, item model only | the state cap above |

### Upstream defects fixed

**None found in this slice's path.** The filter predicate, its property defaults and the
position add/remove pair were read line by line: the predicate applies to insertions and
extractions (and views) exactly as the properties say, and the position is re-added whenever
the filter changes. The port's handler-side filtering is an approximation recorded above, not
a defect of the Java mod.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Filtering Item Interface part id / placement / saved overlay | **tested** | e2e FF0 (given, read back, placed by the command, the parts line names it, the blockstate stays `none`, the filter command's replies) |
| The filter on the channel position (exporter takes only matching) | **tested** | e2e FF1 (32 sticks left, 16 cobblestone stayed); `runtime::tests::a_filtered_interface_lists_only_the_stacks_the_filter_passes` |
| The unfiltered differential | **tested** | e2e FF2 (clearing the filter let the cobblestone leave too) |
| The filter on the exposed handler (insert) | **tested** | e2e FF3 (cobblestone refused, the hopper kept its 8), FF4 (the same hopper accepted after clearing), FF5 (sticks accepted while the filter is set) |
| The filter rule itself | **tested** | `runtime::tests::{a_filter_passes_its_own_item_only, the_filtering_interface_is_a_saved_item_part_and_drives_the_status}` |
| Filtering **fluid** interface | **not ported** | gap 4 remains for it |
| Energy interface | **blocked(no-vanilla-energy-oracle)** | gap 2 |
| Interface settings screen / channel selection | **not ported** | gap 5 (screens) |
| Filtering interface recipe, advancement | **not ported** | gap 9 (parent content) |

### Ladder measured for 0.2.11

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; final green run **50171640435**, whose branch carries the final
README commit):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=github kind=full run=50171640435 runner_label=ubuntu-24.04` (GH queued: active 69 ≥ limit 20; Cloudflare platform-ineligible; Sengi 8/8; Groundbox 4/4; BuildPulse probe 403; CircleCI token invalid) |
| RED first | run **50146398894**: `unit.log` `EXIT:101`, **21 compile errors** against the new tests (`E0425` x14, `E0599` x7: no `filter_matches`/`filtered_slots`/`filtered_stack`, no `Part::InterfaceFilterItem`) |
| Unit tests (hosted) | **59 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-a1ebcf8e1760 built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): FF0-FF5 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **90,792 B**, sha256 `38e6ffb105fdc5699a2090645125bb4134c915599d4bc58bd406bcf2fa2b3936`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `integratedtunnels 0.2.11 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, `EXIT 0` |
| Fits the pin | `cargo horizon-mod fits … --build 7ec3f5b` → `7ec3f5b  made for`, `EXIT 0` |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |

The runs before the green one are the fix record: **50151564553** (ladder: `cargo fmt --check`
found four formatting diffs in `cable.rs`); **50154251344** (ladder: `E0106`, the lifetime
elision of `filtered_stack` with two reference inputs); **50155269048** (ladder: one unit test
failed - `the_interface_is_an_item_part_and_drives_the_status` still asserted the filtering
variant is not this port's, which the slice makes false); **50156052077** (full: the e2e failed
at FF0 - `word` stops at `:` so `/integratedtunnels filter … minecraft:stick` did not parse;
the item argument is now greedy `text`); **50160546322** and **50167398751** (green, package
90,557 B `62ac656e…`, superseded: the package carried the author repo's stale README, which
`prepare` does not copy). The final README was committed to the test branch (commit `19e23b2`)
and the package rebuilt in **50171640435** (90,792 B `38e6ffb1…`), which
`verify-sdk-package.py` accepts file by file. Evidence:
`ports/_shared/evidence/github-actions-probes/integratedtunnels/run-50171640435/` and the
earlier `run-*` folders beside it.

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**0.2.11 changelog (for the registry update):** Adds the Filtering Item Interface part. The
inventory on its cable face joins the network's item channel as a position that only passes
what an item filter names, and the cable exposes the channel to that face as an item handler
that only lists, accepts and gives matching stacks. The filter is saved in the cable's block
entity beside the part (six per-face state enums are already the engine's 65,536-state
ceiling) and is set with `/integratedtunnels filter <pos> <face> <item|none>` - the aspect
screen that sets it upstream is not ported, and an unset filter allows everything. Proven in
game: a filtered interface let an exporter take 32 sticks while 16 cobblestone stayed in the
chest on its face; clearing the filter let the same rig take the cobblestone too; and a hopper's
cobblestone was refused by the exposed handler while the same hopper emptied once the filter
was cleared, and sticks passed while it was set.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **Filtering Fluid Interface** (`part_interface_filter_fluid`), the fluid mirror
of this slice, from gap row 4 *"the interface parts (item/fluid/energy and their filtering
variants)"* (the item filtering half closed in 0.2.11).
**Why it fits `deep`:** the same interface protocol on the fluid channel: the tank on its face
becomes a filtered position of the fluid channel, and the exposed `FLUIDS` handler only passes
matching fluids. Saved in the cable's block entity (the state cap), with the filter command
extended by a fluid id or a separate filter key.
**In-game assertion:** in The End's arena, a filter interface with `minecraft:water` behind a
tank holding water and lava lets a fluid exporter take only the water, the lava staying in the
face tank; the same rig without a filter takes both; and a bucket clicked into the exposed
handler is refused for a non-matching fluid.
**Re-gate first:** `PartTypeInterfaceFilteringFluid` at `1.21.1-1.13.0` (its filter predicate
and the fluid-stack match flags), and the energy interface row (still
`blocked(no-vanilla-energy-oracle)`).

## Slice 11: the Filtering Fluid Interface (0.2.12)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.12`.

**Gap line.** The previous `## Next slice`: *"the **Filtering Fluid Interface**
(`part_interface_filter_fluid`), the fluid mirror of this slice, from gap row 4 'the interface
parts (item/fluid/energy and their filtering variants)' (the item filtering half closed in
0.2.11)"*. This slice is the fluid filtering variant; the energy interface stays
`blocked(no-vanilla-energy-oracle)` and the aspect/variable layer stays
`blocked(no-parent-variable-system)`.

### The surface gate at the pin (measured 2026-12-18, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the tank on the face as a channel position | `FLUIDS` = `CapabilityKey<dyn ResourceHandler<FluidResource>>` (`horizon-mod-vocab/src/block/fluid_capability.rs:236`); `LevelRef::capability(host, &FLUIDS, pos, side)` | **stamped** (0.2.3/0.2.10) |
| the channel exposed to the face | `Registrar::block_capability(&FLUIDS, &block, provider)` (`parts/blocks.rs:68`) | **stamped** (0.2.10) |
| the handler's insert/extract | `ResourceHandler::{size, resource, amount, capacity, insert, extract}` (`content/resource.rs:489`) over the channel, saved with `merge_data` | **stamped** (0.2.5/0.2.10) |
| a bucket clicking the handler | `fluid_util::interact_with_fluid_handler` / `first_stack_contained` (`block/fluid_util.rs`) | **stamped** (0.2.10) |
| a move obeying a predicate | `move_resources(host, from, to, filter, max, tx)` (`content/resource.rs:591`) | **stamped** (0.2.11) |
| energy | none | gap 6, unchanged |

Nothing is `blocked(<symbol>)` for this slice.

### Upstream re-gate

Recorded in [`FINDINGS.md`](FINDINGS.md) §12 from `CyclopsMC/IntegratedTunnels` tag
`1.21.1-1.13.0` (`dd9ade6`): `PartTypeInterfaceFilteringFluid` extends
`PartTypeInterfacePositionedAddonFiltering`; its `PROPERTIES_FILTER_CHECKS` defaults are
apply-to-insertions/extractions true, allow-all-if-not-applied false, blacklist false, rate
1000, check amount false and **check NBT true** (the item variant's is false); upstream's own
`GameTestsFluids` test a water filter moving water and a non-matching differential.

### What the slice does

- **`part_interface_filter_fluid`** - the jar's item, model and texture
  (`interface_filter_fluid_inactive.png`, 421 B - the texture the jar's item model names), item
  definition, block model, creative-tab entry and the jar's lang lines. **No `part_<face>`
  value and no multipart entry** (the state cap).
- **The part is saved in the cable's block entity** (`world_<face>`) with its filter beside it
  (`filter_<face>`, a fluid id) - a seventh state value on six faces is 7^6 = 117,649, over
  the pin's 65,536-state cap.
- **`/integratedtunnels filter <pos> <face> <id|none>`** serves both filtering variants: the
  argument is resolved as an item id on an item filtering interface and as a fluid id on a
  fluid one (an unknown id is refused; a face without a filtering interface is refused).
- **The channel position** - a fluid exporter on the network takes from the interface's face
  tank only what the filter passes (`export_fluid_from_interfaces`, `move_resources` with the
  filter as its predicate; the plain interface passes everything).
- **The exposed handler** - the `FLUIDS` provider on that face lists, inserts and extracts
  only what the filter passes; a non-matching fluid is refused by both the tank view and the
  insert.

### Deliberate deviations (filtering fluid interface)

| Upstream | Here | Why |
|---|---|---|
| The filter is a variable-card aspect (`SET_FILTER`) evaluated on the part | one id per face, set by a command | the aspect layer is gap 1 (`blocked(no-parent-variable-system)`); the command stands in for the settings screen |
| The position joins the channel only once a filter is set | with no filter the interface allows everything | the 0.2.11 deviation: without the aspect layer nothing could ever set one, and an inert part would be worse |
| The filter applies to the target position only | the predicate also gates the handler the cable exposes on that face | a handler that ignored the filter would be a silent bypass |
| A filter matches a full `FluidStack` including components (check NBT true) | fluid-id equality | the channel stores an id and an amount (no components), the 0.2.3 shape |
| A part consumes energy/tick | no energy | gap 6 |
| The part is a blockstate/multipart part | saved in the block entity, item model only | the state cap |

### Upstream defects fixed

**None found in this slice's path.** The filter predicate, its property defaults and the
position add/remove pair were read line by line at `dd9ade6`: the predicate applies to
insertions, extractions and views exactly as the properties say. The NBT-true difference is a
consequence of this port's id+amount channel, recorded above as a deviation.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Filtering Fluid Interface part id / placement / saved overlay | **tested** | e2e FFF0 (given, read back, placed by the command, the parts line names it, the blockstate stays `none`, `not_a_fluid` refused and `minecraft:lava` accepted); `runtime::tests::the_filtering_fluid_interface_is_a_saved_fluid_part_and_drives_the_status` |
| The filter on the channel position | **tested** | e2e FFF1 (a lava filter kept the water in the face cauldron, sink empty, channel 0) and FFF2 (the differential: with the filter cleared the water left, source empty, sink `water_cauldron[level=3]`) |
| The filter on the exposed handler (insert) | **tested** | e2e FFF3 (lava bucket: 1000; water bucket: 2000; the water filter then refused the lava bucket, still 2000), FFF4 (after clearing, the lava entered: 3000), FFF5 (a matching water bucket entered: 4000); `runtime::tests::{a_fluid_filter_passes_its_own_fluid_only, a_filtered_fluid_interface_lists_only_the_tanks_the_filter_passes}` |
| The handler's extract (filtered) | **blocked(held-stack-write-not-kept)** | the 0.2.10 measured gap, unchanged: the receiving bucket's write is not kept by the pin |
| Energy interface | **blocked(no-vanilla-energy-oracle)** | gap 2 |
| Interface settings screen / channel selection | **not ported** | gap 5 (screens) |
| Filtering interface recipe, advancement | **not ported** | gap 9 (parent content) |

### Ladder measured for 0.2.12

Hosted (Tier G primary queue, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author
repo `AdLf0208/integrated_tunnels`; final green run **50278969517**).

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404` (GitHub-hosted active 31 >= 20, Cloudflare platform-ineligible for a cargo/e2e slice, Sengi 22/8, Groundbox 10/4) |
| RED first | run **50196664573**: `unit.log` `EXIT:101`, **13 `E0599`** errors (no `Part::InterfaceFilterFluid`), EXIT:101 |
| Unit tests (hosted) | **62 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0` / `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-35d2b5349c6e built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0`: FFF0-FFF5 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **94,075 B**, sha256 `c2195c73267d623df3ae8fb900a535b9f486ce1851a2b258180e086e8d50aa3d`, 104 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `integratedtunnels 0.2.12 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, `EXIT 0` |
| Fits the pin | `7ec3f5b  made for`, `EXIT 0` |
| Package verification | `verify-sdk-package.py integratedtunnels` -> **1/1** |

The runs before the green one are the fix record: **50199332916** (ladder: `E0106` lifetime
elision, `E0277` comparing `&FluidIdentity`), **50199966497** (one unit test failed:
`the_filtering_fluid_interface_is_a_saved_fluid_part_and_drives_the_status`), **50263118388**
and **50267218038** (e2e: a `ctl` command exited 1), **50269421911** (e2e FFF3: the aim at the
west face failed - the stand was 4 blocks away), **50271210942** (the player had died in the
void before FFF3: its stand position is outside the arena floor, so the aim saw a corpse 337
blocks away; the arena floor now covers every scene down to z=-36 and `bucket_click` refuses a
dead player), **50273757790** (FFF4: the refused click's lava pour turned to obsidian in front
of the west face and pushed the player off; `bucket_click` now clears the pour and re-stands
before every click), **50275682103** (with `--sneak` the first click inserted nothing - the
sneaking click path never reached the handler - so the sneak was dropped again).

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

**0.2.12 changelog (for the registry update):** Adds the Filtering Fluid Interface part. The
tank on its cable face joins the network's fluid channel as a position that only passes what a
fluid filter names, and the cable exposes the channel to that face as a fluid handler that only
lists, accepts and gives matching fluids. The filter is saved in the cable's block entity beside
the part (six per-face state enums are already the engine's 65,536-state ceiling) and is set with
`/integratedtunnels filter <pos> <face> <fluid|none>` - the aspect screen that sets it upstream is
not ported, and an unset filter allows everything. Proven in game: a lava filter kept a water
cauldron on the interface's face from leaving through an exporter while clearing the filter let it
go; a lava bucket filled the channel (1000 mB), a water bucket joined it (2000 mB), a water filter
then refused the lava bucket, and the same bucket entered once the filter was cleared (3000 mB)
while a matching water bucket was accepted with the filter set (4000 mB).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **part removal/drop path and the part `error` state** (gap 5), from the row
*"part screens, the part-removal/drop path and the part `error` state"*.
**Why it fits `deep`:** the same face-mounted part protocol plus the readout: a part is removed
from its face (the item returned to the player or dropped) and a part whose target is invalid
reports `error` in `/integratedtunnels info` instead of looking inactive. Both are
`right_click_block`/readout work on the already-proven carrier.
**In-game assertion:** in The End's arena, place an Item Importer on a cable face, remove it
through the removal path, and assert the parts line reads `none` while the player's inventory
holds one `integratedtunnels:part_importer_item`; then place an importer on a face with no
container behind it and assert the readout line says `status error` (where it says `inactive`
today), with the same face on a chest saying `active`.
**Re-gate first:** upstream's `PartTypeBase`/`PartState` removal and error-state code at
`1.21.1-1.13.0` (how a part is removed and what sets `error`), and the pin's part-drop surface.

## Slice 12: the part removal path and the part `error` state (0.2.13)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.13`.

**Gap line.** The previous `## Next slice`: *"the **part removal/drop path and the part `error`
state** (gap 5), from the row 'part screens, the part-removal/drop path and the part `error`
state'"*. This slice is the removal and error half of gap 5; the part settings screen stays a
gap.

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| taking a part off a face | this port's own `part_<face>` state property / `world_<face>` block-entity key, written by `ServerHost::set_block_property` and `merge_data` (already used by every slice) | **stamped** |
| what the removal returns | `ItemPlace::{PlayerSlot, PlayerHand}` with `ItemPlace::insert` over `ItemsBackendMut::game_insert` (`horizon-mod-vocab/src/host/items.rs:470-476`, `block/item_place.rs:542`): into the player's place, the rest to their inventory or dropped at the root commit | **stamped** |
| the player and their game mode | `Host::player(uuid) -> Option<PlayerRef>` (`host/players.rs:18`), `PlayerRef::inventory_slots` (`:4758`), `PlayerRef::is_creative` (`generated/mod_api_generated_host.rs:4781`) | **stamped** |
| a part's error state | no SDK concept: the readout is this port's command output; `LevelRef::capability` on `ITEMS`/`FLUIDS` is the target check | **stamped** (the readout) |

Nothing is `blocked(<symbol>)`.

### Upstream re-gate (`CyclopsMC/IntegratedTunnels` `1.21.1-1.13.0` `dd9ade6` + parent `CyclopsMC/IntegratedDynamics` `1.21.1-1.38.2`)

Recorded in [`FINDINGS.md`](FINDINGS.md) §13. A part is removed by a **wrench-tagged item in a
sneak click** (`VoxelShapeComponentsFactoryHandlerParts` → `PartHelpers.removePart` →
`PartContainerDefault.removePart`): the part's drops are spawned to the player
(`ItemStackHelpers.spawnItemStackToPlayer`), **nothing is dropped by a creative player**
(`dropMainElement = false`), and `saveState = true` puts the part's state in the returned item.
The `error` state is the per-aspect error list of `IPartStateWriter` (`addError`/`getErrors`,
persisted and shown by the part's `status=error` model) set when an aspect's evaluation throws,
cleared at every variable-content update.

### What the slice does

- **`Part::item` / `Part::from_item`** - a part names the item that places it
  (`integratedtunnels:part_<name>`) and an item id maps back; the dummy pickaxe and other mods'
  items map to nothing.
- **`Status::Error` and `status_with_targets`** - a container part (`Part::target_channel`:
  item parts on `ITEMS`, fluid parts on `FLUIDS`) whose face has no handler on its channel is
  `error`, and the error wins over the channel rule (the part cannot do its work whatever the
  store holds); the world parts and the player simulator have no face target and never error.
- **Removal path** - an empty-main-hand right-click on a part's face takes the part off
  (blockstate property or saved key, and its filter) and returns its item: the first free
  main-inventory slot through the game's own insert, nothing for a creative player.
- **Readout** - `/integratedtunnels info` resolves each container part's face target and prints
  `status error` where it printed `inactive`.

### Deliberate deviations (removal / error)

| Upstream | Here | Why |
|---|---|---|
| A part is removed by a **wrench-tagged item held in a sneak click** | an empty main-hand click removes it | the port carries no wrench item and neither does the parent port; no vanilla 26.3 item is in `c:tools/wrench`. Recorded rather than shipping an unreachable gesture |
| The removed item carries the part's state (`saveState = true`) | the part item comes back plain and the face's filter is cleared | the port's part items carry no state; a saved filter would have no reader on re-place |
| The return goes through `Inventory.add` (first empty slot, else dropped) | the first free main-inventory slot through `ItemPlace::PlayerSlot` (the main hand when the inventory is full) | the pin's insert at a player's place is `ItemAccess.insert`, whose remainder vanilla puts in the inventory or drops - the same observable outcome |
| `error` is a per-aspect error list with messages, shown by the `status=error` model | one error condition (missing face target) printed by the readout | the block's `status` property was removed by the 0.2.5 state cap; the aspect layer that produces the messages is gap 1 |
| A part's own screen opens on activation | the click removes the part | no part screen is ported (gap 5's other half) |

### Upstream defects fixed

**None found in this slice's path.** The removal's drop/creative pair and the error list's
set/clear pair were read line by line: the creative rule is applied to the main element only,
the state is saved on removal, and the error list is cleared exactly when the variable contents
update. The wrench gesture and the saved state are not expressible here (deviations above), not
Java defects.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Part removal path (part off the face, item returned) | **tested** | e2e R0 (placed by click, consumed) and R1 (removed, parts line `none`, one item back); `runtime::tests::every_part_names_the_item_it_returns` |
| Removal differential (no part, nothing returned) | **tested** | e2e R2 |
| Creative removal returns nothing | **tested** | e2e R3; `runtime::tests::a_removed_part_returns_its_item_except_in_creative` |
| Part `error` state (no container behind the face) | **tested** | e2e E1 (`status error` with air), E3 (stone); `runtime::tests::{a_part_with_no_target_makes_the_cable_error, only_container_parts_can_error}` |
| The same face on a chest is `active` | **tested** | e2e E2 (store 64, status active) |
| Part settings screens | **not ported** | gap 5's screen half |
| Wrench removal gesture | **not ported** | no wrench item exists in this pack (deviation above) |

### Ladder measured for 0.2.13

Hosted (Tier G primary; the delivered run **50436256824** on Groundbox, branch head `8ab9dfb` +
prepare `8cfda46`; the final README commit `8ab9dfb` is on the branch):

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=groundbox kind=full run=50436256824 runner_label=groundbox-2vcpu-ubuntu-2404` |
| RED first | run **50430885384** (Groundbox): `fmt.log` clean, `unit.log` `EXIT:101`, **37 compile errors** all against the new tests and their glue (`E0425` x7: `status_with_targets`/`removed_part_item`, `E0433` x8: `Channel`, `E0599` x20: `Part::target_channel` and the item round-trip); the e2e job was skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **66 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, **0 warnings** |
| Native build (hosted) | `native-7ec3f5b-… built and selected for its instance`, `EXIT:0` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): R0–R3 and E1–E3 as quoted below |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **96,925 B**, sha256 `ecdf2ef707a9f00d804553f00b4374a4b7516ca8db038b5d0fd0c7a0c18e17c6`, 104 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `integratedtunnels 0.2.13 (native-mod, format native-1/7ec3f5b…/e59da909…, for 26.3)`, `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` → **1/1** |

The runs before the green one are the fix record: **50428297525** and **50430064311** (RED
attempts whose `fmt.log` still listed the new test lines - rustfmt wanted them wrapped; no
test ran), **50431367935** (green attempt 1: `fmt.log` wanted `removed_part_item` on one line),
**50432132521** (e2e: `PLAYER_COUNT` parsed the `/clear` reply "No items were found on player …"
that `read_info`'s 15-line window picked up - every select is now anchored on the
`Tunnel Cable at …: <field> ` prefix), **50433259901** (e2e FFF4: a bucket click did not enter
the channel - the pre-existing fluid-bucket flake, passed on the next identical run),
**50434632579** (e2e R2: the item R1 returned sat in the selected slot, so the "no part" click
placed it again - R2 now clicks from an empty slot). The delivered run is the next one.

The in-game evidence (quoted from `e2e-human.log` of run 50436256824):

```
== R0: a part placed by the click path is removed by an empty-hand click ==
  Tunnel Cable at 200,102,-33: parts …west=importer_item…
  the part is on the face and the item was consumed
== R1: the empty-hand click removes it and returns its item ==
  Tunnel Cable at 200,102,-33: parts …west=none…
  the part left the face and its item is back in the inventory
== R3: a creative player gets nothing back (upstream drops nothing in creative) ==
== E1: a part with no container behind its face reports error ==
  Tunnel Cable at 200,102,-35: store 0 items; status error
== E2: the same face on a chest reports active ==
  Tunnel Cable at 200,102,-35: store 1 stack, 64 items (minecraft:cobblestone x64); status active
== E3: a stone face (a block, not a container) is error too ==
  Tunnel Cable at 200,102,-35: store 1 stack, 64 items (minecraft:cobblestone x64); status error
```

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50436256824 runner_label=groundbox-2vcpu-ubuntu-2404 override=--backend); first tried github -> failed: queue backlog at cap (running 18/20 queued 24/20; ROUTE_ADMISSION refused); fallback groundbox

**0.2.13 changelog (for the registry update):** Adds the part removal path and the part `error`
state. An empty-hand click on a part's cable face takes the part off and returns its item to
the player's inventory (nothing in creative, as upstream); `/integratedtunnels info` now
reports `status error` when a container part's face has no item or fluid handler behind it,
instead of looking inactive. Proven in game: a placed importer was removed by the click with
one item back and the parts line `none`, the same click with no part returned nothing, a
creative removal returned nothing, and an importer on air or stone read `error` while the same
face on a chest read `active` with its 64 items in the store.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **part settings screen** (gap 5's screen half), from the row *"part screens,
the part-removal/drop path and the part `error` state"* (removal and error closed in 0.2.13).
**Why it fits `deep`:** upstream opens a part's screen when it is activated; the pin has the
menu/screen surface (`RegisterMenusEvent`, `MenuRef`, `ctl screen`/`ctl click-slot`) already
proven by this campaign's machine ports, and the cable's block entity holds every part's state.
**In-game assertion:** in The End's arena, an item filtering interface on a face opens its menu
on an empty-hand click (`ctl screen` parses the title and one filter slot), `ctl click-slot`
with a stick in the cursor sets the filter, and an exporter then takes only sticks while
cobblestone stays; the same click on a `none` face opens nothing.
**Re-gate first:** the pin's menu/screen registration and slot surfaces, and upstream's
`PartTypeBase`/`PartContainer` screen-open path at `1.21.1-1.13.0`; the empty-hand click now
opens the screen instead of removing the part, so the removal gesture moves to a sneak click
and its e2e phase is re-proved.

## Slice 13: the part settings screen (0.2.14)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.14`.

**Gap line.** The previous `## Next slice`: *"the **part settings screen** (gap 5's screen half),
from the row 'part screens, the part-removal/drop path and the part `error` state' (removal and
error closed in 0.2.13)"*. This slice is that screen half; the aspect layer behind it stays gap 1.

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| opening a part's screen | `ServerHost::open_menu` (a chest menu: rows, title, items by slot) and `MenuRef` (`host/menus.rs`), `MenuReplace` | **stamped** |
| the screen's slots | `MenuRef::slot`/`slot_backing`/`carried`, `ItemPlace::MenuSlot`/`PlayerCursor` | **stamped** |
| clicks in it | `Hooks::menu_clicked` / `menu_closed` (the pin's menus move nothing themselves: the mod answers each click, as enderstorage's pouch menu does) | **stamped** |
| a client layout for a content menu | `Hooks::menu_screen`, reached only for a **content** menu type (`containers::mod_menu_type`): a blockless vanilla `minecraft:generic_9x1` is never asked | **not needed** (the chest menu's slot ids 300+ and the inventory ids 0-35 place every slot) |
| `RegisterMenusEvent` (named in the brief) | **0 hits** in the SDK source and docs | **absent** — the pin's menu surface is the rows above; the chest-menu route is the stamped one |

Nothing is `blocked(<symbol>)`.

### Upstream re-gate (`CyclopsMC/IntegratedTunnels` `1.21.1-1.13.0` + parent `CyclopsMC/IntegratedDynamics` `1.21.1-1.38.2`)

Recorded in [`FINDINGS.md`](FINDINGS.md) §14. `PartTypeBase.onPartActivated` opens the part's
container on any non-sneaking activation (a sneak passes to the wrench's removal); the filtering
interface's provider is `ContainerInterfaceSettings`, and its filter is the filter aspect in the
aspects GUI, not a slot of that menu.

### What the slice does

- **`Part::display_name`, `settings_title`, `MenuBacking`, `SettingsSlot`, `SettingsClick`,
  `plan_settings_click`** (runtime) - the pure rules of one settings-menu click: the filter slot
  sets the filter from the cursor (an empty cursor clears it) and moves nothing; a player slot
  does vanilla's pickup (take whole/half, place all/one, merge to the stack cap, swap); every
  other slot and click type moves nothing.
- **The menu** - an empty-hand click on a part's face opens a three-row chest menu titled
  `<Part name> (<face>)` (`open_menu`); the filtering item interface's first slot shows its
  filter. The open menu's cable face is kept per player and window, and dropped on
  `menu_closed`. One menu per player and face: a repeated delivery of the same click keeps it.
- **The clicks** - `menu_clicked` executes the plan through `ItemPlace::MenuSlot`/`PlayerCursor`
  transactions; nothing a player carries can enter a menu slot the mod does not read.
- **Removal** - the empty-hand click no longer removes a part: a **sneak** empty-hand click does
  (upstream's wrench gesture, which this pack has no item for).
- **Readout** - `/integratedtunnels info` prints `filters <face>=<id>,…` when a filtering
  interface carries a filter (the screen's slot and the command's value in one line).

### Deliberate deviations (part settings screen)

| Upstream | Here | Why |
|---|---|---|
| the part screen is a custom container: aspect list, channel, offsets sub-GUIs | a three-row chest menu with the filter slot only | the aspect layer is gap 1; the pin's stamped menu surface is the chest menu plus `MenuRef` slots |
| the filter is the filter aspect, set in the aspects GUI | the filtering item interface's filter slot in the settings menu | same reason |
| a fluid filter is a fluid stack in its slot | the fluid interface's screen shows no filter slot; `/integratedtunnels filter` sets it | the slot is an item stack; a fluid id has no item form (the channel stores id+amount, no components) |
| a part is removed by a wrench-tagged item in a sneak click | a sneak empty-hand click | no wrench item exists in this pack (slice 12's deviation, kept) |
| the aspect screen carries the part's state item | the removed part item is plain and the face's filter cleared | as slice 12 |
| shift-click, number-key swap, throw, drag and creative clone work in the menu | only the pickup click is executed | the pin moves nothing itself; the executed set is the one this slice proves, and a refused click changes nothing |

### Upstream defects fixed

**None found in this slice's path.** `onPartActivated`'s order (sneak first, then enhancement,
wrench, then the container provider) is consistent, and the provider is the part type's own; the
filter aspect's set/clear pair was read in slice 11. Checked on 2026-12-19 against `dd9ade6` and
the parent `1.21.1-1.38.2`.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| A part's settings menu opens on activation | **tested** | e2e S0 (title `Filtering Item Interface (west)`, the filter slot drawn and empty); `runtime::tests::every_part_has_a_display_name_and_the_menu_title_names_it_and_its_face` |
| The filter slot sets and clears the filter | **tested** | e2e S1 (the slot shows the stick, an empty cursor clears it, it sets again; the readout `filters west=minecraft:stick`); `runtime::tests::a_filter_click_sets_the_cursor_item_and_an_empty_cursor_clears_it` |
| The screen's filter drives the interface | **tested** | e2e S2 (the exporter took only the 16 sticks; the 16 cobblestone stayed) and S3 (after the filter was cleared the cobblestone went too) |
| Player inventory clicks in the menu | **tested** | e2e S1 (a left click takes the stick onto the cursor and puts it back); `runtime::tests::a_player_slot_click_moves_stacks_as_a_chest_would` |
| A face with no part opens nothing | **tested** | e2e S4 (`ctl screen` stays `playing`) |
| The filter slot of another part moves nothing | **tested** | `runtime::tests::the_filter_slot_is_only_the_item_filtering_interfaces_first_slot` |
| Aspects, channel and offsets sub-GUIs | **not ported** | gap 1 (the variable/aspect layer) |
| The fluid filtering interface's filter slot | **not ported** | a fluid id has no item-stack slot form (the command sets it) |
| Quick-move, swap, throw, drag, creative-clone clicks | **not ported** | recorded gap; the plan executes the pickup click only |
| A custom part screen (its own drawing) | **not ported** | the chest-menu layout; a content menu type with `menu_screen` would be the route |

### Ladder measured for 0.2.14

Hosted (Tier G primary queue, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author
repo `AdLf0208/integrated_tunnels`; final green run **50457581494**).

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=groundbox kind=full run=50457581494 runner_label=groundbox-2vcpu-ubuntu-2404` |
| RED first | run **50441499347** (Groundbox): `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **80 errors** all against the new tests and their glue (`E0425` x36 missing functions and values, `E0433` x38 missing types, `E0432` x2 unresolved imports, `E0599` x2 no `display_name`); the e2e job was skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **70 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-3d22567d352e built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): S0-S4 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **103,723 B**, sha256 `c227e720a4408fc0ae8ae208d709459b48670c81cc6e017685f0a7b653106c1a`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The runs before the green one are the fix record: **50440487182** (RED run 1: fmt, 10 diffs),
**50441906323** (fmt: one if-else expansion), **50442716168** (ladder green; e2e S1: the filter
slot stayed empty), **50443548316** (e2e S1: the pickup click moved nothing), **50444846366**
(fmt: one chain), **50445591474** (e2e S1: the pickup moved on the server but the client cursor
readout was stale), **50446666928** (e2e S0: a held shift from the removal phases made the click
a sneak click), **50451462765** (e2e S1: the client cursor readout again), **50452538924** (fmt:
two debug lines), **50453168897** (the IT-DEBUG run: the click, backing and move all correct -
`taken=1 placed=1` - so the assertion on the client cursor was the fault). The delivered run is
the next one.

The in-game evidence (quoted from `e2e-human.log` of run 50457581494):

```
== S0: an empty-hand click on a part's face opens its settings menu ==
  the menu opened: title 'Filtering Item Interface (west)', the filter slot empty
== S1: the filter slot sets the filter from the cursor, and an empty cursor clears it ==
  Tunnel Cable at 200,102,-31: filters west=minecraft:stick
== S2: the filter lets only the filtered item through the exporter ==
  has(201,102,-31) minecraft:stick x16: ok
  has(199,102,-31) minecraft:cobblestone x16: ok
  the exporter took only the sticks; the cobblestone stayed in the chest
== S3: clearing the filter lets the cobblestone through (the differential) ==
  has(201,102,-31) minecraft:cobblestone x16: ok
```

Visual: screenshots read-open 1 frame(s), sha256 9129e2e623c7d4fb101e72028bbfa14387deac3950102867c07e4f03f53e9a65, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50457581494 runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

**0.2.14 changelog (for the registry update):** Adds the part settings screen. An empty-hand
click on a part's cable face now opens the part's menu instead of removing it: the filtering
item interface's filter slot sets its filter from the item you carry (an empty hand clears it),
and the menu's player-inventory slots move stacks as a chest does; every other slot and click
moves nothing. A sneak empty-hand click removes the part (the gesture the removal path had), and
`/integratedtunnels info` now prints the filters a cable's parts carry. Proven in game: the menu
opened with its title and filter slot, the filter set from the cursor and cleared again, an
exporter then took only the filtered item while the other stack stayed and took it once the
filter was cleared, and a face with no part opened nothing.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **energy channel and the energy parts** (gap 6), from the row *"the energy parts
and the energy network channel"*.
**Why it fits `deep`:** the pin stamps the energy capability hooks (`block_entity_energy`,
`item_energy_buffer`, and the `native_energy`/insert/extract/move helpers, ARCHITECTURE.md §3),
and the network pass already has a per-network root store to carry an energy buffer beside the item
and fluid channels.
**In-game assertion:** in The End's arena, an Energy Importer on a cable face drains an FE-holding
block behind it into the network buffer (`/integratedtunnels info` prints the stored FE and the
status active), an Energy Exporter fills a second FE block from that buffer (its stored FE rises by
the same amount), and with the exporter removed the buffer keeps the FE while the sink stays at 0
(the differential).
**Re-gate first:** upstream's `PartTypeImporterEnergy`/`ExporterEnergy` and the energy network
element at `1.21.1-1.13.0`, and the pin's energy capability surface for a block entity and an item.

## Slice 14: the energy channel and the energy parts (0.2.15)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.15`.

**Gap line.** The previous `## Next slice`: *"the **energy channel and the energy parts** (gap 6)"*.

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| a block's energy storage, as a part's face target | `ENERGY` capability (`horizon:energy`, block): `EnergyHandler` `amount`/`capacity`/`insert`/`extract` over a mod block entity's buffer | **stamped** |
| the cable as an FE-holding block | `Registrar::block_energy` with a `ModEnergyBuffer` (capacity, per-call insert/extract, per-face sides); the amount is the block entity's saved int `energy` | **stamped** |
| moving FE | `move_energy`, the `native_energy*` helpers; this port moves through the capability in one transaction | **stamped** |
| the network energy channel | no pin symbol: upstream's energy network is a positioned addons network over battery storages; this port models a channel as a store on the network root (items, fluids) | n/a (port model) |
| energy consumption of parts | upstream `energyConsumptionMultiplier` default **0** (`GeneralConfig.java:38`): no consumption unless configured | not applicable |

Nothing is `blocked(<symbol>)`.

### Upstream re-gate (`CyclopsMC/IntegratedTunnels` `1.21.1-1.13.0` `dd9ade6` + parent `CyclopsMC/IntegratedDynamics` `1.21.1-1.38.2` `807508c`)

`PartTypeImporterEnergy`/`PartTypeExporterEnergy` are aspect parts over
`TunnelAspects.Write.Energy.BOOLEAN_IMPORT/LONG_IMPORT` (and the export pair) whose
`PROP_RATE` default is **1000 FE**; the write aspect moves between the target's
`Capabilities.EnergyStorage.PART` and the network's `EnergyNetwork.NETWORK`
(`TunnelEnergyHelpers.moveEnergy`), and the parent's `EnergyNetwork` is a positioned
ingredients network that charges each element `getConsumptionRate() * multiplier`
per tick (`EnergyNetwork.java`, multiplier default 0). The parent's game tests hold
the FE in an `integrateddynamics:energy_battery` block. Upstream's cable has no
energy storage of its own.

### What the slice does

- **`Part::ImporterEnergy`, `Part::ExporterEnergy`** (runtime) - the two energy parts,
  saved in the cable's block entity (`world_<face>`; an eighth state value on six faces
  is 8^6 = 262,144 states, over the pin's 65,536), with `Channel::Energy` as their
  face-target channel, the names/ids `part_importer_energy`/`part_exporter_energy` and
  the jar's English names.
- **`plan_energy_move` / `describe_energy` / `ENERGY_RATE` / `NETWORK_ENERGY_CAPACITY`**
  (runtime) - one move is `min(source, room, 1000 FE)`, never negative; the readout
  names FE; the channel caps at the saved int's range.
- **The network energy channel** - an int `network_energy` saved on the root cable's
  block entity beside the item store and fluid channel, read at the start of the
  network pass and written with the stores, so an aborted pass moves nothing.
- **The cable's energy terminal** - the pin's `block_energy` buffer on the tunnel
  cable: capacity 1,000,000 FE (the parent battery's default), max insert 1,000,000
  (room-bounded), max extract 2,000 (`max(capacity/2000, 2000)`), every face both ways.
  It is the FE-holding block a part can face in a game that installs no other FE mod.
- **The parts** - an Energy Importer drains the face block's `ENERGY` capability into
  the channel, an Energy Exporter fills it from the channel, each 1000 FE per tick in
  the network's one transaction.
- **`/integratedtunnels energy <pos> <amount>`** (operator) - charges the terminal
  through the `ENERGY` capability, clamped by its capacity and per-call limit, and
  replies with the parsed amount afterwards and what went in.
- **Readout** - `/integratedtunnels info` prints `energy <channel> FE (terminal <pos> FE)`
  and the status counts an energy part (active while the channel holds FE, `error`
  when the face has no energy handler).

### Deliberate deviations (energy)

| Upstream | Here | Why |
|---|---|---|
| the cable has no energy storage; the parent's `energy_battery` is the energy network's position | the tunnel cable carries a 1,000,000 FE terminal through `block_energy` | no parent mod is installed in the game (no cross-mod API), so the parts need an FE-holding block to face; the terminal is also the harness oracle, as the parent battery is upstream's |
| the network energy is a positioned network of battery storages | an int saved at the root cable's block entity | this port's channel model (the item store and fluid channel are root stores too) |
| every part consumes `getConsumptionRate() * energyConsumptionMultiplier` per tick | no consumption | upstream's default multiplier is 0 (`GeneralConfig.java:38`): the shipped behaviour consumes nothing; a config layer is a later slice |
| the energy interface, filtering energy interface and world energy parts | not ported | gaps 4 and 3 (the interface and world families) |
| the parts have aspects (boolean/long import/export with a variable card) | the part moves at the aspect rate default whenever the channel moves | the aspect/variable layer is gap 1 |

### Upstream defects fixed

**None found in this slice's path.** The importer/exporter storage directions
(`source -> network` for the import, `network -> target` for the export) match the
aspect write builders' `PROP_IMPORT`/`PROP_EXPORT` calls. Checked on 2026-12-19 against
`dd9ade6` and the parent `807508c`.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The cable's energy terminal is an `ENERGY` capability | **tested** | e2e NB0/NB1: `/integratedtunnels energy` charged it, `info` read `terminal 5000 FE`, and a cap charge clamps; `horizon` `block_energy` |
| An Energy Importer drains an FE block into the channel | **tested** | e2e NB2 (`energy 5000 FE (terminal 0 FE)`, status active); `runtime::tests::an_energy_part_is_active_only_with_energy_in_the_channel` |
| An Energy Exporter fills an FE block from the channel | **tested** | e2e NB4 (channel 0, sink terminal 5000 FE) |
| The no-exporter differential | **tested** | e2e NB3 (the channel keeps 5000 FE, the sink stays 0) |
| The energy parts are saved in the block entity (the state cap) | **tested** | e2e NB0 (`part_west=none` after placement); `runtime::tests::energy_parts_are_saved_and_target_the_energy_channel` |
| The move is rate/room/source bounded | **tested** | `runtime::tests::plan_energy_move_is_bounded_by_source_room_and_rate` |
| An energy part on a face with no energy handler is `error` | **tested** | `runtime::tests::an_energy_part_facing_no_handler_is_an_error`; e2e NB5 (a chest has no buffer) |
| The energy command's refusals | **tested** | e2e NB5 (a chest position, a negative amount) |
| The energy interface and filtering energy interface | **not ported** | gap 4 (the interface family) |
| The world energy importer/exporter | **not ported** | gap 3 (the world parts) |
| Part energy consumption | **not ported** | upstream's default multiplier is 0; no config layer in this port |
| The energy parts' recipes and advancements | **not carried** | they need Integrated Dynamics ingredients the parent port does not carry |

### Ladder measured for 0.2.15

Hosted (Tier G primary queue, `gh-slice.sh` on `test/github-actions-integratedtunnels`,
author repo `AdLf0208/integrated_tunnels`; final green run **50468166620**, the
README re-cut of the first green run **50467377075**).

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=groundbox kind=full run=50468166620 runner_label=groundbox-2vcpu-ubuntu-2404` (GitHub's queue was at cap; groundbox was the queue's next ready backend) |
| RED first | run **50466714462** (Groundbox): `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **35 errors** all against the new tests and their glue (`E0061` x6, `E0425` x17, `E0599` x12); the e2e job was skipped by the `needs: ladder` gate. An earlier red **50464096741** failed at fmt only (rustfmt diffs in the new tests), so it was re-cut with rustfmt's layout |
| Unit tests (hosted) | **76 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-9b2a753bcfea built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): NB0-NB5 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **112,987 B**, sha256 `f0484d56223c6c1377bfe31be84f4a936be91acba522bb2382ae6ced9f173f97`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The runs before the green one are the fix record: **50466987959** (fmt: the
`set_stores` call and the `energy` usage tuple), **50467099340** (fmt: the two `use`
lists), **50467206621** (clippy: an unused trait import; fmt and unit green there, 76
passed), then **50467377075** (green; package 112,258 B sha `f1db9963…`) and
**50468166620** (the README re-cut: README is packed, so the port README was pushed to
the branch and the package rebuilt; only the README bytes differ).

The in-game evidence (quoted from `e2e-human.log` of run 50468166620):

```
== NB1: with no part a charged terminal stays charged and the channel stays empty ==
  Tunnel Cable at 203,101,-36: energy 0 FE (terminal 5000 FE)
  without a part the terminal and the channel are unchanged
== NB2: the Energy Importer drains the charged terminal into the channel ==
  Tunnel Cable at 203,101,-36: store 0 items; status active
  Tunnel Cable at 204,101,-36: energy 5000 FE (terminal 0 FE)
  the charged terminal emptied into the energy channel
== NB3: with no exporter the channel keeps the FE and the sink stays empty ==
  Tunnel Cable at 205,101,-36: energy 5000 FE (terminal 0 FE)
  without the exporter nothing reached the sink
== NB4: the Energy Exporter fills the sink terminal from the channel ==
  Tunnel Cable at 205,101,-36: energy 0 FE (terminal 5000 FE)
  the sink terminal holds the channel's FE; the channel is empty
```

Visual: screenshots read-open 1 frame(s), sha256 873cbe7072bda6260b3addeaabcae7d92b74fc9d184ff0639564ab5849559c77, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50468166620 runner_label=groundbox-2vcpu-ubuntu-2404 override=--backend); first tried github -> failed: queue backlog at cap, no queued job created; fallback groundbox

**0.2.15 changelog (for the registry update):** Adds the energy channel and the energy
parts. An Energy Importer part drains the FE buffer on its face into the network's
energy channel (1000 FE per tick) and an Energy Exporter fills a buffer from that
channel; the channel is saved on the cable network like the item and fluid channels.
The tunnel cable itself carries a 1,000,000 FE energy terminal (the pin's energy
capability) that parts can face and `/integratedtunnels energy <pos> <amount>`
charges, and `/integratedtunnels info` prints the channel and the terminal. Proven in
game: a charged terminal stayed charged without a part, an importer drained it into
the channel (status active), an exporter then filled a second terminal from the
channel, and with the exporter removed the channel kept the FE while the sink stayed
empty.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **Energy Interface and Filtering Energy Interface parts** (gap 4's energy
rows), from the row *"the interface parts (item/fluid/energy and their filtering variants)"*.
**Why it fits `deep`:** the energy capability surface the channel slice proved (`ENERGY`, the
`ModEnergyBuffer`) is exactly the interface's target, and the filtering variant's filter is the
energy filter aspect (a long range) the runtime can hold as two ints.
**In-game assertion:** in The End's arena, an Energy Interface on a cable face attaches the energy
terminal of the cable on that face to the channel: a charged terminal drains into the channel and
an exporter part on the same network fills a second terminal; with the interface removed the
terminal stays charged and the sink stays empty (the differential). A Filtering Energy Interface
with a filter set above the terminal's amount passes nothing, and clearing the filter lets it
through (the second differential).
**Re-gate first:** upstream's `PartTypeInterfaceEnergy`/`PartTypeInterfaceFilteringEnergy` at
`1.21.1-1.13.0` and the pin's `ENERGY` capability plus the `interface_handler` route this port
already uses for items and fluids.

## Slice 15: the Energy Interface and Filtering Energy Interface (0.2.16)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.16`.

**Gap line.** The previous `## Next slice`: *"the **Energy Interface and Filtering Energy
Interface parts** (gap 4's energy rows)"*.

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| a block's energy buffer, as the interface's face target | `ENERGY` capability (`horizon:energy`, block): `EnergyHandler` `amount`/`capacity`/`insert`/`extract` | **stamped** |
| the interface's own handler exposed to its face | `Registrar::block_capability_before_game` on the cable block, ahead of the cable's `block_energy` terminal | **stamped** |
| the network energy channel | no pin symbol: upstream's energy network is a positioned addons network; this port models the channel as an int on the network root (slice 14) | n/a (port model) |
| the filtering energy interface's filter | no pin symbol: a part setting saved in the block entity (the aspect layer is gap 1) | n/a (port model) |

Nothing is `blocked(<symbol>)`.

### Upstream re-gate (`CyclopsMC/IntegratedTunnels` `1.21.1-1.13.0` `dd9ade6` + parent `CyclopsMC/IntegratedDynamics` `1.21.1-1.38.2` `807508c`)

`PartTypeInterfaceEnergy` extends `PartTypeInterfacePositionedAddon<IEnergyNetwork,
IEnergyStorage, …>`: its target is the `Capabilities.EnergyStorage.BLOCK` instance on its face and
its own `EnergyStorage` forwards `receiveEnergy`/`extractEnergy`/`getEnergyStored`/
`getMaxEnergyStored`/`canExtract`/`canReceive` to the network's `getChannelExternal` handler while
the interface's position is disabled for the call (`PartTypeInterfaceEnergy.java`).
`PartTypeInterfaceFilteringEnergy` is the same over `IPositionedAddonsNetworkIngredientsFilter`,
its filter set by `TunnelAspects.Write.EnergyFilter.BOOLEAN_SET_FILTER` (a boolean predicate over
the energy value; its properties default `applyToInsertions`/`applyToExtractions` true). The
parent's game test charges a battery behind an importer and asserts the battery behind the
interface is filled, and with the filter value `false` that nothing moves
(`GameTestsEnergy.testEnergyImporterToInterfaceLong`,
`testEnergysImporterToFilteredInterfaceBooleanTrue/False`).

### What the slice does

- **`Part::InterfaceEnergy`, `Part::InterfaceFilterEnergy`** (runtime) - the two energy
  interfaces, saved in the cable's block entity (`world_<face>`; an eighth state value on six
  faces would exceed the pin's 65,536), with `Channel::Energy` as their face-target channel,
  the names/ids `interface_energy`/`interface_filter_energy` and the jar's English names
  ("Energy Interface", "Filtering Energy Interface").
- **`EnergyFilter`** (runtime) - the filtering variant's filter as a min/max range of an amount
  (`ANY` = no filter, `passes` = inclusive), parsed from the command's `<min>:<max>` and printed
  as `<min>..<max>`. Upstream's filter is a boolean predicate over the value; the range is that
  predicate's shape in a port with no variable layer.
- **`plan_filtered_energy_move`, `plan_filtered_energy_insert`, `plan_filtered_energy_extract`**
  (runtime) - the filtered move into the channel (the source amount must pass), and the filtered
  handler's insert/extract (the amount that would move must pass).
- **The interface's `ENERGY` handler** - an `EnergyHandler` on the cable face backed by the
  network's energy channel, registered with `block_capability_before_game` so it answers ahead of
  the cable's own terminal on that face (a terminal elsewhere on the cable is unchanged).
- **The interface position** - the energy buffer on an interface's face drains into the energy
  channel in the same network pass, before the exporters (a filtering interface only what its
  range passes), so an exporter on the network can hand it on in the same tick.
- **The range storage** - `filter_min_<face>`/`filter_max_<face>` ints beside the saved part; a
  cleared range is a negative minimum. `/integratedtunnels filter <pos> <face> <min>:<max|none>`
  sets and clears it, and `/integratedtunnels info` prints `filters west=6000..7000`.
- **Readout** - an energy interface drives the cable status (active while the channel holds FE),
  and an interface whose face has no `ENERGY` handler reports `error`.

### Deliberate deviations (energy interfaces)

| Upstream | Here | Why |
|---|---|---|
| the interface's `EnergyStorage` is the network's external handler, and the network is the union of positions including the face battery | the face buffer drains into the channel in the pass, and the `ENERGY` handler exposes the channel to the face | this port's channel is a root store, not a live positioned network: the pass is the only place a position can be joined to it |
| the filter is a boolean predicate set by an aspect with a variable card | a saved min/max range set by the command | the aspect/variable layer is gap 1 |
| the interface target is added to the positioned network with priority/channel | one channel (the root store) | this port has one channel, as the item and fluid interfaces do |
| part energy consumption `interfaceEnergyBaseConsumption` | none | no config layer; the parts' multiplier default is 0 upstream |

The `ENERGY` handler's insert/extract rules are unit-tested (`plan_filtered_energy_insert`/
`extract`) but not exercised in game: this pack installs no second FE-holding block whose code
would call the handler, and the `/integratedtunnels energy` command reads the unsided terminal.
A face-aware energy command is the next slice's way to prove it in game.

### Upstream defects fixed

**None found in this slice's path.** The interface's handler forwards both directions to the
channel, and the filter applies to insertions and extractions as its properties default. Checked
on 2026-12-19 against `dd9ade6` and the parent `807508c`.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The Energy Interface id is real and placed as a saved part | **tested** | e2e EB0 (`part_west=interface_energy`, the state still `none`); `runtime::tests::the_energy_interface_is_a_saved_energy_part_and_drives_the_status` |
| An Energy Interface drains its face buffer into the channel | **tested** | e2e EB2 (channel 5000 FE, terminal 0, status active) |
| The no-interface differential | **tested** | e2e EB1 (terminal 5000, channel 0, sink 0) |
| An Energy Exporter fills a second terminal from the channel | **tested** | e2e EB3 (sink 5000, channel 0) |
| A Filtering Energy Interface gates the drain by its range | **tested** | e2e EB4 (`6000:7000` blocks 5000), EB5 (cleared drains, sink 10000); `runtime::tests::an_energy_filter_passes_only_amounts_in_its_range` |
| The range parses from `<min>:<max>` | **tested** | `runtime::tests::an_energy_filter_is_parsed_from_min_colon_max`; e2e EB6 (a reversed range and `abc` refused) |
| The filtered move/handler rules | **tested** | `runtime::tests::plan_filtered_energy_move_is_bounded_by_source_room_rate_and_filter`, `a_filtered_energy_handler_moves_only_amounts_in_its_range` |
| An interface whose face has no energy buffer is `error` | **tested** | e2e EB6 (an air face) |
| The `ENERGY` handler exposed on the interface face | **unit only** | the rules are tested; no second FE block in the pack calls it in game (deviation above) |
| The world energy importer/exporter | **not ported** | gap 3 (the world parts) |
| The energy interface's aspects, recipes and advancements | **not carried** | gap 1; the recipes need Integrated Dynamics ingredients |

### Ladder measured for 0.2.16

RED first, hosted (`gh-slice.sh`): run **50473443854** on `test/github-actions-integratedtunnels`
(the red tree with rustfmt's layout): `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **68 errors** all
against the new tests and their glue (`E0425` x23, `E0433` x22, `E0599` x23: the missing
`EnergyFilter`, `plan_filtered_energy_*` and the two `Part` variants); the e2e job was skipped by
the `needs: ladder` gate.

GREEN, hosted, final run **50482994947** (`ROUTE_DECISION backend=github kind=full
runner_label=ubuntu-24.04`, push-triggered; the README re-cut of the first green run
**50481581346**):

| Step | Result |
|---|---|
| Unit tests (hosted) | **82 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-e2cfd3606fdb built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): EB0-EB6 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **120,612 B**, sha256 `1a85af0698b8dbe74d1a5548810e1df89b973b54eb1272cdb72db2699c22a2a1`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The runs before the final green one are the fix record: **50471600149** (fmt: three assert
layouts), **50474472174** (fmt: the use list, a const, one if-else and one `matches!`),
**50475265486** (ladder green, package 119,821 B `5115c4a8…`; e2e EB4: the filter was set after the
terminal was charged, so the unfiltered interface drained 2,000 FE while the command replied),
**50478205504** (e2e EB6: the "chest" was placed past the sink cable, so the interface faced a
terminal and read active), **50481581346** (green; its package still carried the author repo's old
README, so the README was pushed to the branch and re-run as **50482994947**).

The in-game evidence (quoted from `e2e-human.log` of run 50482994947):

```
== EB1: with no interface a charged terminal stays charged and the sink stays empty ==
  Tunnel Cable at 204,101,-34: store 0 items; status inactive
  Tunnel Cable at 203,101,-34: energy 0 FE (terminal 5000 FE)
  Tunnel Cable at 205,101,-34: energy 0 FE (terminal 0 FE)
== EB2: the Energy Interface drains the charged terminal into the channel ==
  Tunnel Cable at 204,101,-34: store 0 items; status active
  Tunnel Cable at 204,101,-34: energy 5000 FE (terminal 0 FE)
  Tunnel Cable at 203,101,-34: energy 5000 FE (terminal 0 FE)
== EB3: the Energy Exporter fills the sink terminal from the channel ==
  Tunnel Cable at 204,101,-34: energy 0 FE (terminal 0 FE)
  Tunnel Cable at 205,101,-34: energy 0 FE (terminal 5000 FE)
== EB4: a filter above the terminal's amount passes nothing ==
  Tunnel Cable at 204,101,-34: filters west=6000..7000
  Tunnel Cable at 203,101,-34: energy 0 FE (terminal 5000 FE)
  Tunnel Cable at 205,101,-34: energy 0 FE (terminal 5000 FE)
== EB5: clearing the filter lets the energy through ==
  Tunnel Cable at 203,101,-34: energy 0 FE (terminal 0 FE)
  Tunnel Cable at 205,101,-34: energy 0 FE (terminal 10000 FE)
```

Visual: screenshots read-open 1 frame(s), sha256 9c80d8dc1b28e5841ed97c96a8dd5f0ffb4b5ceb8284f1b36976ebf9a786fdd0, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, push-triggered run 50482994947); github circuit-open/queue-backlog -> dispatched with GHSLICE_ADMISSION_BYPASS=1, circle -> failed: HTTP 403 pipeline dispatch; fallback github

**0.2.16 changelog (for the registry update):** Adds the Energy Interface and the Filtering
Energy Interface. An Energy Interface attaches the FE buffer on its face to the network's energy
channel (the buffer drains into the channel and the channel is exposed back as the pin's ENERGY
capability), and the Filtering Energy Interface gates that with a saved min/max range
(`/integratedtunnels filter <pos> <face> <min>:<max|none>`). Proven in game: a charged terminal
stayed charged with no interface while an exporter on the network filled nothing, the interface
drained it into the channel (status active), the exporter then filled a second terminal, a range
of 6000..7000 blocked a 5000 FE terminal, and clearing the range let it through to the sink
(10,000 FE).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **World Energy Importer/Exporter** parts (gap 3's energy rows), from the row
*"the **world parts** (`importer/exporter_world_item|fluid|energy|block`)"*. **Why it fits
`deep`:** the `ENERGY` capability and the network energy channel this slice proved are exactly
what a world energy part targets, and the world parts' saved-in-block-entity placement is
already carried. **In-game assertion:** in The End's arena, a World Energy Importer on a cable
face drains the energy terminal of the cable on that face into the channel (`info` reads
`energy 5000 FE` and the faced terminal 0), and a World Energy Exporter fills a second terminal
from the channel (`info` reads the second terminal 5000 FE and the channel 0), while with the
part removed the terminal stays charged and the sink empty (the differential); with a
face-aware `energy` command available, also assert the exposed `ENERGY` handler of an Energy
Interface inserts into the channel (`energy <cable> <face> <amount>` reads the channel up by
the amount and the terminal unchanged). **Re-gate first:** upstream's
`PartTypeImporterEnergy`/`PartTypeExporterEnergy` world variants at `1.21.1-1.13.0` and the
pin's `ENERGY` capability.

## Slice 16: the World Energy Importer/Exporter and the face-aware energy command (0.2.17)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.17`.

**Gap line.** The previous `## Next slice`: *"the **World Energy Importer/Exporter** parts
(gap 3's energy rows)"*.

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the energy storage of the block on a world part's face | `ENERGY` capability (`horizon:energy`, block): `EnergyHandler` `amount`/`capacity`/`insert`/`extract` | **stamped** (proven by slices 14/15) |
| an entity's energy storage (upstream's actual world-energy target) | `horizon:entity_energy` entity capability (`horizon-mod-vocab/src/entity/entity_capability.rs:80`) | stamped, but the pack holds no energy-holding entity to prove a move against |
| the face-aware command's target | `LevelRef::capability(host, &ENERGY, pos, Some(side))` answers `block_capability_before_game` first (the interface handler, slice 15), then `block_energy` (the terminal) | **stamped** |

Nothing is `blocked(<symbol>)`.

### Upstream re-gate (`CyclopsMC/IntegratedTunnels` `1.21.1-1.13.0` `dd9ade6`)

`PartTypeImporterWorldEnergy`/`PartTypeExporterWorldEnergy` extend
`PartTypeTunnelAspectsWorld`; their first registered aspects are
`TunnelAspects.Write.World.ENTITY_ENERGY_BOOLEAN_IMPORT`/`ENTITY_ENERGY_BOOLEAN_EXPORT`,
whose properties are `TunnelAspectWriteBuilders.Energy.PROPERTIES_RATE.clone()`
(`PROP_RATE` default **1000 FE**, channel 0). `World.Energy.PROP_ENTITY_ENERGYTARGET`
resolves `IEnergyTarget.ofEntity(partTarget, entity, …)` with entity index 0, so upstream's
target is an **entity's** energy storage (`ICapabilityGetter.forEntity`), not a block's.
This pack has no energy-holding entity, so the port's world energy parts target the
`ENERGY` block handler on their face (the tunnel cable's terminal is exactly such a
block, and it is the only FE holder the pack installs) - a recorded deviation.

### What the slice does

- **`Part::ImporterWorldEnergy`, `Part::ExporterWorldEnergy`** (runtime) - the two world
  energy parts, saved in the cable's block entity (`world_<face>`, the same overlay as
  the other world parts: a seventh state value on six faces would exceed the pin's
  65,536), with `Channel::Energy` as their face-target channel, the names/ids
  `importer_world_energy`/`exporter_world_energy` and the jar's English names ("World
  Energy Importer", "World Energy Exporter").
- **The pass** - the World Energy Importer drains the face block's `ENERGY` handler into
  the network's energy channel (1000 FE per tick, before the exporters), and the World
  Energy Exporter fills the face block's handler from the channel; both share the
  network's one transaction, so an aborted pass moves nothing.
- **The face-aware energy command** - `/integratedtunnels energy <pos> <face> <amount>`:
  the query is `level.capability(host, &ENERGY, pos, Some(Direction::ALL[face]))`, so an
  Energy Interface on that face answers ahead of the cable's own terminal (its exposed
  `ENERGY` handler), and any other face reaches the terminal. The reply is the amount
  the target reads afterwards and what went in; an unknown face is refused.
- **Assets/data** - the jar's two item models, two block models (inlined from the
  port's world model: the jar's `world_interface` parent is not carried), two active
  textures (419/357 B, the jar's), the item definitions and the paper-template item
  declarations, the lang lines and the creative-tab entries.

### Deliberate deviations (world energy)

| Upstream | Here | Why |
|---|---|---|
| the world energy part targets an entity's energy storage (`IEnergyTarget.ofEntity`, entity index 0) | the part targets the `ENERGY` block handler on its face | the pack installs no energy-holding entity to prove a move against; the block handler is the pin's proven energy surface (slices 14/15) |
| the part consumes 1 energy/tick (`importerWorldEnergyBaseConsumption*`) | no consumption | `energyConsumptionMultiplier` defaults to 0 upstream; no config layer in this port |
| the aspects select boolean/long import/export with a variable card | the default boolean aspect's behaviour whenever the part ticks | the aspect/variable layer is gap 1 |

### Upstream defects fixed

**None found in this slice's path.** The import/export directions match the aspect write
builders (`PROP_IMPORT`/`PROP_EXPORT`) and the rate is the predicate's amount, not a
multiplier. Checked on 2026-12-19 against `dd9ade6`.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| World Energy part ids are real and placed as saved parts | **tested** | e2e WE0 (`part_west=importer_world_energy`, the state still `none`); `runtime::tests::world_energy_part_names_round_trip_and_target_the_energy_channel` |
| A World Energy Importer drains a faced terminal into the channel | **tested** | e2e WE1 (`energy 5000 FE`, terminal 0, status active) |
| A World Energy Exporter fills a second terminal from the channel | **tested** | e2e WE2 (channel 0, sink terminal 5000 FE) |
| The no-importer differential | **tested** | e2e WE3 (the charged terminal stayed charged, the channel stayed 0) |
| The face-aware energy command reaches an Energy Interface's `ENERGY` handler | **tested** | e2e FC1 (channel 5000 FE, the cable's own terminal 0) |
| Without an interface the same face charges the terminal | **tested** | e2e FC2 (channel kept, terminal 2000 FE) |
| The face-aware command refuses an unknown face | **tested** | e2e FC3; `cable::tests::the_part_command_is_operator_only_and_the_readout_is_not` (the usage names a face) |
| The entity energy target (upstream's actual world energy) | **not ported** | the pin stamps `horizon:entity_energy`, but no energy-holding entity exists in the pack; the block handler is the target (deviation above) |
| The world energy parts' recipes and advancements | **not carried** | they need Integrated Dynamics ingredients the parent port does not carry |

### Ladder measured for 0.2.17

RED first, hosted (`gh-slice.sh`): run **50487272983** on
`test/github-actions-integratedtunnels`: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **16
errors** all `E0599` on the missing `ImporterWorldEnergy`/`ExporterWorldEnergy` variants
(9 + 7); the e2e job was skipped by the `needs: ladder` gate.

GREEN, hosted, final run **50499512727** (push-triggered; `ROUTE_DECISION backend=github
kind=full runner_label=ubuntu-24.04`):

| Step | Result |
|---|---|
| Unit tests (hosted) | **83 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-… built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): WE0-WE3 and FC1-FC3 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **125,508 B**, sha256 `eca02cb458437f8f0f7190e2ab81588ef967927baa100b814657137f90da7192`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The runs before the green one are the fix record: **50490662297** (unit: the pre-existing
`world_block_part_names_round_trip_and_are_world_item_parts` still asserted the world
energy name was unknown; updated with the family), **50493148534** (ladder green, 83
tests; e2e failed at the pre-existing settings phase S1 with a stray `ender_pearl` in the
cursor - an environmental pickup, since the identical tree passed S1 in the next run),
**50495326686** (ladder green; e2e failed at FC1: `set_energy` queried the cable's
capability with the neighbour's side (`touching_side`, the opposite direction), so the
query resolved the opposite face and fell through to the terminal; fixed to
`Direction::ALL[face]`).

The in-game evidence (quoted from `e2e-human.log` of run 50499512727):

```
== WE0: both world energy part ids are real, and the command places the importer ==
== WE1: the World Energy Importer drains the faced terminal into the channel ==
== WE2: the World Energy Exporter fills a second terminal from the channel ==
== WE3: with the world importer removed a charged terminal stays charged ==
== FC1: energy <pos> <face> reaches an Energy Interface's ENERGY handler ==
== FC2: with no interface the same command charges the terminal ==
== FC3: the energy command refuses an unknown face ==
```

Visual: screenshots read-open 1 frame(s), sha256 e7c9288c6515e9fcf121b2191dcbcd43b787b7fc9b99fe4eb0489d4b497852aa, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50499512727; the dispatch admission refused on the open GH circuit, so the prepare push's run carried the slice); single backend: no other backend tried

**0.2.17 changelog (for the registry update):** Adds the World Energy Importer and World
Energy Exporter parts and makes `/integratedtunnels energy` face-aware. The World Energy
Importer drains the FE buffer on its face into the network's energy channel and the World
Energy Exporter fills a buffer from that channel, both saved in the cable's block entity
like the other world parts. `/integratedtunnels energy <pos> <face> <amount>` now inserts
on one face, so an Energy Interface's exposed `ENERGY` handler is reachable (the channel
rises and the cable's own terminal is untouched) while any other face charges the
terminal. Proven in game: a faced terminal drained into the channel through the world
importer, the world exporter filled a second terminal, removing the importer left a
charged terminal charged, and the face-aware command filled the channel through an
interface (terminal unchanged) and the terminal without one.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the World Energy Importer/Exporter's **entity half** or the remaining world
family rows; preferred: the **World Energy entity target** (upstream's actual
`IEnergyTarget.ofEntity`), from the row *"the world parts
(`importer/exporter_world_item|fluid|energy|block`)"*. **Why it fits `deep`:** the pin
stamps `horizon:entity_energy`, so the capability exists; what is missing is an
energy-holding entity in the pack to prove a move against. **In-game assertion:** place
an energy battery entity (or any entity whose handler the pin exposes), run a World
Energy Importer on its face, and read `info` channel up by the amount while the
entity's stored FE goes down; with the part removed both stay. **Re-gate first:** whether
any entity in the pack (or one the harness can spawn with a saved energy attachment)
answers `horizon:entity_energy` - if none does, the row stays `blocked(no-energy-entity)`
and the next workable family is the remaining interface/world rows. Alternatively, the
next robust slice is **the remaining world energy recipe/advancement carry**, blocked on
parent content.

## Slice 17: the entity energy target re-gate (blocked, evidence-only, 0.2.17 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.17`.

**Gap line.** The previous `## Next slice`: *"the **World Energy entity target** (upstream's actual
`IEnergyTarget.ofEntity`) ... Re-gate first: whether any entity in the pack (or one the harness can
spawn with a saved energy attachment) answers `horizon:entity_energy`."*

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| an entity's energy storage (upstream's `IEnergyTarget.ofEntity`) | `horizon:entity_energy` entity capability (`horizon-mod-vocab/src/entity/entity_capability.rs:79-80`): **stamped** | the key exists, but the pin's own doc says "Vanilla has no entity that holds energy, so only mods answer it" |
| a game default provider for it | `registration_capability_coverage.rs:48`: "ENTITY_ENERGY and ENTITY_FLUIDS have no game default provider" | **absent** |
| a pack provider for it | the only `ENTITY_ENERGY` registration in the pin is a `#[test]` (`native_item_places.rs:2496`, a pig provider returning `None`); `grep -rn 'entity_capability' ports/*/src` registers none (ports use only `block_entity_capability`) | **absent** |
| a harness-spawned entity with a saved energy attachment | `ctl summon KIND [X Y Z] [baby]` takes no NBT, and a handler comes from a registered provider, not saved data; `--dev-mod PATH` loads **content** mods only (`mods/mod.rs:94`), native code is compiled into the client | **absent** |

Verdict: **`blocked(no-energy-entity)`**. The pin stamps the capability, but nothing in the game or
in the pack answers it, and the harness cannot inject a provider or a saved energy attachment. The
world energy parts keep the block `ENERGY` handler as their target (the deviation recorded in slice
16). No product bytes changed and no invented provider was added.

### Evidence

[`ports/_shared/evidence/integratedtunnels/entity-target-regate-2026-12-19.txt`](../../ports/_shared/evidence/integratedtunnels/entity-target-regate-2026-12-19.txt)
holds the exact commands and their output (the key, the no-default line, the test-only
registration, the pack sweep, the ctl `summon` signature, the dev-mod form, and the port's
block-handler lines in `cable.rs:1962-1968`/`2007-2011`).

### Coverage

| Family (jar) | State | Proof |
|---|---|---|
| The entity energy target (upstream's actual world energy) | **blocked(no-energy-entity)** | the re-gate above: no provider in the game or the pack, no harness attachment |
| The World Energy block target (as shipped) | **tested** | slice 16's e2e WE0-WE3/FC1-FC3 on 0.2.17, unchanged |

Every one of the jar's 21 part item families (`unzip -l` models list) has a `Part` variant, so no
interface/world part row remains: the next workable family is the settings-menu click kinds below,
not another part id.

### Package

No re-cut: the delivered package stays `integratedtunnels.hmod` 125,508 B, sha256
`eca02cb458437f8f0f7190e2ab81588ef967927baa100b814657137f90da7192`, manifest 0.2.17, already on the
registry `main`.

### Upstream defects fixed

**None in this slice's path** (no code changed).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game phase ran: the entity re-gate is blocked with no energy-holding entity and the slice changes no product bytes), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only slice, no code changed, no pipeline run); no other backend tried

## Slice 18: the settings-menu click kinds - quick-move and right-click (0.2.18)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.18`.

**Gap line.** Slice 13's coverage row: *"Quick-move, swap, throw, drag, creative-clone
clicks | not ported | recorded gap; the plan executes the pickup click only"*.

### The surface gate at the pin (measured 2026-12-19, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the click's mode and button | `MenuClickedEvent { uuid, window, slot, button, mode }` (`mod_api_generated.rs:11884`): `mode` is `ClickType`'s id (`hooks/menu_clicked.rs`: "the click's `mode` (`ClickType`'s id)"), `button` 0 left / 1 right | **stamped** |
| quick-move's mode id | `input_ordinal`: Pickup 0, **QuickMove 1**, Swap 2, Clone 3, Throw 4, QuickCraft 5, PickupAll 6 (`game/network/remote/mod.rs:1942`) | **stamped** |
| driving shift and right clicks in game | `ctl click-slot SLOT [right] [shift]` (`horizon-ctl-commands.md:89`, positional flags) | **stamped** |
| the cursor and the player slots | `ItemPlace::{PlayerCursor, MenuSlot, PlayerSlot, PlayerHand}`; `MenuRef::{slot, carried, cursor}` | **stamped** (0.2.14's menu) |
| the vanilla click rules (the oracle) | the pin's own `menu/click.rs` `pickup_inner` (take half on right, place one, merge, swap) and its QuickMove branch | read, not guessed |

Nothing is `blocked(<symbol>)`.

### What the slice does

- **`CLICK_QUICK_MOVE`** (`runtime`) - vanilla's `ClickType.QUICK_MOVE` id (1).
- **`SettingsClick::SetFilterAndReturn`** - a shift-click on the filter sets it from the
  cursor and gives the carried stack back (the filter is a display, so nothing is
  consumed); every other slot moves nothing, because the menu has no storage slots to
  quick-move into (the filter is the only slot it reads, and the other native slots are
  inert).
- **The glue** - `click_part_menu` saves the filter, refreshes the slot and moves the
  carried stack into the player's first free main-inventory slot, in one transaction;
  the place search is the removal path's, now shared as `player_return_place`.
- **Right-click** - the pickup rules already took half (rounded up), placed one and
  merged one; this slice proves them in game instead of unit tests only.
- **Swap, throw, drag and creative clone** stay `Nothing` and a test pins modes 2-6.

### Deliberate deviations (click kinds)

| Upstream | Here | Why |
|---|---|---|
| A shift-click moves a stack between the container and the player inventory (`quickMoveStack`) | a shift-click on the player slots moves nothing; on the filter it sets the filter and returns the cursor | the menu's native slots are inert (the filter is a display, not storage); moving items into them would trap them when the menu closes |
| The filter aspect's slot is a real inventory of the part | a display slot | slice 13's shape |

### Upstream defects fixed

**None found in this slice's path.** The pickup rules were compared with the pin's own
`pickup_inner` (the vanilla port): right-click takes `div_ceil(2)`, places one and merges
one, and swaps only when the carried stack fits the slot. The plan's unconditional swap
on a carried stack larger than the slot's maximum is the one kept difference (a recorded
edge, unchanged by this slice).

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Quick-move (shift-click) on the filter | **tested** | e2e S6 (the filter set from the cursor, the carried stack back in the inventory, an empty-cursor click then cleared it); `runtime::tests::a_quick_move_filter_click_sets_the_filter_and_gives_the_cursor_back` |
| Right-click pickup in the menu | **tested** | e2e S5 (the right-click left 4 of 8 in the slot, and the next click placed the taken 4) |
| A refused slot's click | **tested** | e2e S7 (a shift-click on an inert native slot wrote nothing and left the cursor carried) |
| Swap, throw, drag, creative-clone clicks | **not executed** | no click of those kinds is driven by this harness; `runtime::tests::clicks_the_menu_does_not_execute_move_nothing` pins modes 2-6 to `Nothing` |

### Ladder measured for 0.2.18

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`).

RED first: run **50540900468** - `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **5 errors** all
against the new tests (4 `E0425` `CLICK_QUICK_MOVE`, 1 `E0599` `SetFilterAndReturn`); the e2e
job was skipped by the `needs: ladder` gate.

GREEN: run **50542595950**.

| Step | Result |
|---|---|
| Unit tests (hosted) | **85 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-… built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): S5-S7 as in the coverage table |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **126,388 B**, sha256 `74dea6ac0a55612eb5151fcf6d03e020a42bd490d4d136223e12b654db1ada85`, 138 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `integratedtunnels 0.2.18 (native-mod, …)`, `CHECK_EXIT=0` |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The run before the green one is the fix record: **50542084314** (ladder: the pre-existing
`a_filter_click_sets_the_cursor_item_and_an_empty_cursor_clears_it` asserted a mode-1 click on
the filter is `Nothing`, which this slice makes false - the assertion now uses mode 2, a still
unexecuted click type).

Visual: screenshots read-open 1 frame(s), sha256 f8e5f301a6b402de44fef01bf2a3561d026911f260f48816bac0569144be990c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, run 50542595950); single backend: no other backend tried

**0.2.18 changelog (for the registry update):** Adds the settings-menu quick-move and
right-click. A shift-click on a filtering item interface's filter slot sets the filter from
the carried item and returns the carried stack to the inventory (the filter is a display, so
nothing is consumed), and the menu's player slots answer right-clicks as a chest does (take
half, place one, merge one). Swap, throw, drag and creative clone are not executed. Proven in
game: a right-click left half of a stack and the next click placed it, a shift-click on the
filter set it and returned the cursor (an empty-cursor click then cleared it), and a
shift-click on an inert slot changed nothing.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the remaining click kinds of the settings menu - **swap (number key), throw
(Q), quick-craft drag and creative clone (middle click)** - now proved drivable: `ctl key
KEY tap` (`horizon-ctl-commands.md:77`), `ctl drag-at [right] X Y X Y...` (`:98`) and `ctl
click ID middle` (`:92`) exist at the pin, which the brief that opened this family did not
assume for drag/clone.
**Why it fits `deep`:** the same plan and menu; each kind is a pure rule in
`plan_settings_click` plus its glue, and the pin's `menu/click.rs` is the vanilla oracle for
each.
**In-game assertion:** in the filtering item interface's menu, a stack in hotbar slot 2 and
the hovered player slot swapped by `ctl key 2 tap` (the two slots read each other's item);
`ctl key q tap` over a player slot drops one item (an item entity appears and the slot count
drops by one); a left drag with a carried stack across two slots (`ctl drag-at`) spreads one
into each; and a middle click in creative clones the hovered stack onto the cursor. The
differential is the same clicks on an inert native slot, which change nothing.
**Re-gate first:** the pin's `Swap`/`Throw`/`QuickCraft`/`Clone` branches in
`menu/click.rs` and the ctl handlers' exact argument forms.

## Slice 19: the settings-menu swap and throw click kinds (0.2.19)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.19`.

**Gap line.** Slice 18's coverage row: *"Swap, throw, drag, creative-clone clicks | not executed |
no click of those kinds is driven by this harness"*.

### The surface gate at the pin (measured 2026-12-19/20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the click's mode and button | `MenuClickedEvent { uuid, window, slot, button, mode }` | **stamped** (0.2.18) |
| the click type ids | `input_ordinal`: Pickup 0, QuickMove 1, Swap 2, Clone 3, Throw 4, QuickCraft 5 | **stamped** |
| the vanilla rules (the oracle) | the pin's own `menu/click.rs` `click()`: QuickCraft (:44), Swap (:201), Clone (:206), Throw (:223) | read, not guessed |
| driving a swap and a throw | `ctl key KEY tap` (`horizon-ctl-commands.md:77`); the hotbar keys reach a container menu through the inventory screen path (`play_keys.rs:115-141`) | **stamped** |
| driving a drag | `ctl drag-at` (`:98`) exists, but a drag starts only with a carried stack (`inventory_input.rs:183-202`) and every native-menu click resend resets the client's carried (`lan/containers.rs:850` `resend_menu`) | **blocked(client-carried-reset-on-menu-resend)** |
| driving a creative clone | `ctl click ID middle` (`:92`); the creative switch replaces the open part menu, and the menu reopened afterwards is opened only on the server (`open ok window=1`) while the creative client stays on `playing` | **blocked(client-creative-menu-not-shown)** |

The drag and clone measurements (runs 50572338919, 50575571310, 50579787326, 50581769567) are
recorded with their exact log lines in
[`../_shared/evidence/integratedtunnels/click-kinds-regate-2026-12-20.txt`](../_shared/evidence/integratedtunnels/click-kinds-regate-2026-12-20.txt).

### What the slice does

- **`CLICK_SWAP` / `CLICK_CLONE` / `CLICK_THROW` / `CLICK_QUICK_CRAFT`** (runtime) - vanilla's click type ids beside `CLICK_PICKUP`/`CLICK_QUICK_MOVE`.
- **`SettingsSlot::Player(usize)`** - a player slot names its inventory index, which the number-key rule needs (a swap with the named hotbar slot itself moves nothing).
- **`MenuClick`** (runtime) - one click as the game delivered it: slot role, slot stack, cursor, hotbar stack, creative, button, mode, max stack.
- **`plan_settings_click(&MenuClick)`** - the one pure rule: the pickup/merge/swap rules of 0.2.14-0.2.18, plus Swap (`SwapWithHotbar`: the clicked player slot and the named hotbar slot exchange their stacks), Throw (`Throw { amount }`: one item, or the whole stack with the right button, from a player slot with an empty cursor) and Clone (`Clone { count }`: the hovered stack at its stack size onto an empty cursor in creative). Everything else is `Nothing`.
- **`QuickCraftDrag` / `DragStep` / `spread_drag`** (runtime) - the drag across its clicks: start, one per crossed slot, release; the split is vanilla's `getQuickCraftPlaceCount` (even / one each / all), bounded by each slot's room and by what the cursor holds.
- **The glue** - `exchange` (the number key; either side may be empty), `throw_from_slot` (take and spawn in one transaction, so a refused spawn puts the items back), `quick_craft_click` (the drag kept per open menu), and `move_between` now returns what the destination refused to the source.

### Deliberate deviations (click kinds)

| Upstream | Here | Why |
|---|---|---|
| Throw spawns the item with the player's look and velocity | spawned above the player with a small upward motion and a 40-tick pickup delay | the pin's `spawn_item_with_motion` is the stamped surface; the motion is not part of the carried default aspect |
| The offhand swap (F, button 40) swaps with the off hand | not executed | the plan executes hotbar swaps; the menu has no offhand slot |
| The drag's split comes from the screen's preview | the split is planned on the release from the collected slots | the preview is a drawing; the menu's click is the rule, and the counts are vanilla's |

### Upstream defects fixed

**None found in this slice's path.** The click rules were compared with the pin's own `menu/click.rs`
(the vanilla port): Swap's self-slot return, Clone's creative/empty-cursor pair, Throw's empty-cursor
and one-vs-all buttons and QuickCraft's stage/type packing all match.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Number-key Swap in the menu | **tested** | e2e S8 (the two slots read each other's item), S9 (the inert slot's differential); `runtime::tests::a_swap_click_exchanges_a_player_slot_with_the_named_hotbar_slot` |
| Drop-key Throw | **tested** | e2e S11 (5 -> 4 and one more item entity), S10 (the inert slot's differential); `runtime::tests::a_throw_click_drops_one_or_the_whole_stack_from_a_player_slot` |
| Middle-click Clone | **blocked(client-creative-menu-not-shown)** | the rule unit-tested (`a_clone_click_copies_only_in_creative_with_an_empty_cursor`); the menu a creative switch requires is not shown by the creative client |
| Drag (quick craft) | **blocked(client-carried-reset-on-menu-resend)** | the rules unit-tested (`a_drag_collects_player_slots_and_spreads_the_cursor_on_release`, `a_drag_spreads_one_each_or_the_full_stack_by_type`, `a_drag_split_is_bounded_by_the_slot_room_and_never_loses_items`, `a_drag_on_an_inert_slot_collects_nothing_and_loses_nothing`) |
| Offhand swap | **not executed** | the plan executes hotbar swaps |

### Ladder measured for 0.2.19

Hosted (Tier G primary; author repo `AdLf0208/integrated_tunnels`, branch
`test/github-actions-integratedtunnels`; final green run **50588166698**, head `fe2a1c5`).

| Step | Result |
|---|---|
| RED first | run **50548414272**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, compile errors only against the new tests (`E0422`/`E0425`: no `MenuClick`, `CLICK_SWAP`, `CLICK_THROW`, `CLICK_CLONE`); the e2e job was skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **91 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-e72895d017b2 built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): S8 (swap), S9 (its differential), S10 (throw differential), S11 (throw), plus every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **131,688 B**, sha256 `776df51d9eb6c3694ac027a660088e4792c8504c62a8e021d280c3d6adf6c71d`, 138 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The runs before the green one are the fix record: **50547371916** and **50548961810** (fmt layout
diffs in the new code); **50549982656** (a missing `SettingsSlot` import); **50551932701** (one unit
test failed: the drag's release read its type after `reset()` had cleared it - a real bug the test
caught, now `let kind = self.kind` before the reset); **50559863835** (e2e: the swap was not
executed - the pin resets the client's carried stack on every menu resend); **50570541136** (the
clone phase's creative switch replaced the menu); **50572338919** (the drag press arrived as a
plain click: the same carried reset); **50573898261**, **50575571310**, **50579787326** (the clone
reopen: first the sequence order, then the player out of reach, then the menu shown only on the
server) and **50581769567** (the entry tell that proved it); **50583978670** (S7 read a slot an
earlier phase had filled) and **50585987765** (S0's open flaked once - now retried).

Visual: screenshots read-open 1 frame(s), sha256 d1c856fe68b2315b63cb4a268fda55426417088f3f4c52cec2a2779c80c2cc78, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50588166698); single backend: no other backend tried

**0.2.19 changelog (for the registry update):** Adds the number-key swap and the drop key to the
part settings menu. A number key over a player slot exchanges that slot with the named hotbar
slot (as a chest does), and Q (or Ctrl+Q) drops one item (or the whole stack) from the hovered
slot into the world. The menu's player slots also answer a middle click in creative by copying
the hovered stack onto the cursor, and a drag by spreading the carried stack, where the game
delivers those clicks. Proven in game: pressing 2 over a slot holding cobblestone swapped it
with hotbar slot 2's sticks (both slots read the other's item), Q over 5 sticks left 4 and put
one item entity in the world, and the same keys over an inert menu slot changed nothing.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 20: the pickup-all click kind (0.2.20)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.20`.

**Gap line.** Slice 13's coverage row: *"Quick-move, swap, throw, drag, creative-clone clicks |
not ported | recorded gap; the plan executes the pickup click only"* - after slices 18/19 (quick-move,
right-click, swap, throw) the pickup-all (mode 6) is the last executable click kind.

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the click's mode and button | `MenuClickedEvent { uuid, window, slot, button, mode }`; `Input::PickupAll` is mode **6** (`input_ordinal`, `network/remote/mod.rs:1949`) | **stamped** (0.2.18) |
| the gather rule (the oracle) | the pin's own `menu/click.rs:560 pickup_all`: returns when the clicked slot holds a pickable item, else gathers matching stacks in two passes (the first skips full stacks), in the button's direction, capped at the carried stack's maximum | read, not guessed |
| the double click that produces it | `container_screen::double_click`: the same slot and button within **250 ms**, decided on the press and acted on at the **release** (`inventory_mouse_release` sends `PICKUP_ALL` for a non-shift double release) | **stamped** |
| driving it in game | `ctl click-at X Y` goes through the real window events (`synth_click` -> press/release), where the double-click chain lives; `ctl click-slot N` sends **one plain menu click** (`remote_click_body` -> `Input::Pickup`) and can never produce a `PICKUP_ALL` | **measured this slice** |
| the menu slots and cursor | `MenuRef::slot`/`slot_backing`, `ItemPlace::{MenuSlot, PlayerCursor, PlayerSlot}` | **stamped** (0.2.14) |

The brief's proposed gesture (click hotbar 0, double-click hotbar 1: cursor 6, both empty) was
re-derived against the pin: it reaches 6 through place-then-take, not through the gather, because
the second press with a carried stack starts a drag and the release's `pickup_all` returns on a
filled slot. The e2e gesture is therefore a carry, then a rapid pair on an **empty** slot (first
press places, second press takes, release gathers), with a third matching stack as the gather's
only source; recorded here rather than dropped.

### What the slice does

- **`CLICK_PICKUP_ALL`** (runtime) - vanilla's `ClickType.PICKUP_ALL` id (6) beside the other
  click ids.
- **`MenuClick::player_slots`** (runtime) - every player inventory slot of the open menu by its
  index, the gather's sources.
- **`SettingsClick::PickupAll { from }`** and **`gather_plan`** (runtime) - the one pure rule:
  with a carried stack and an empty clicked player slot, gather in vanilla's order (button
  direction, two passes, full stacks skipped first, capped by the carried stack's maximum and
  each slot's remaining count); an empty cursor, a clicked slot holding a stack, the filter
  display and the inert slots plan nothing.
- **The glue** - `click_part_menu` builds `player_slots` from the menu (`slot_backing` +
  `stack_shape`) and executes the plan with one `move_between` per gathered slot into the
  cursor, so a refused write returns the remainder to its slot.
- **Tests** - `runtime::tests::a_pickup_all_click_gathers_matching_stacks_onto_the_cursor`
  (gather order, cap, right-button direction, second pass, early return, empty cursor, inert
  slot).
- **In game** - S12: carry hotbar 0's 3, double-click the empty slot 2, place the cursor into
  slot 5: slot 5 reads **6** (3 taken back + hotbar 1's 3 gathered) and slots 0/1/2 are empty.
  S13: the differential - with the cursor carrying 3, the same pair on the inert native slot
  301 gathers nothing: slot 5 reads 3 and hotbar 1 keeps its 3.

### Deliberate deviations (pickup-all)

| Upstream | Here | Why |
|---|---|---|
| `pickup_all` gathers from **every** slot of the menu, whatever slot was clicked | only a click on a player slot gathers, and only player slots are sources | the port's inert-slot rule (the native slots hold no items the mod reads); the differential S13 depends on it |
| the gather matches the full stack (`quick_replace`, NBT included) | item-id equality | the menu's stack shape is `Stack<()>` (an id and a count); the item store's component fidelity is 0.2.4's, not the menu's |
| a pickup-all on a crafting result is refused (`canTakeItemForPickAll`) | no crafting result exists in this menu | nothing to refuse |

### Upstream defects fixed

**None found in this slice's path.** `pickup_all`'s early return, its two passes and its cap were
compared line by line with the port's rule at `7ec3f5b`; the port's differences are the two
deviations above, not defects of the Java mod.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Pickup-all (the double click's gather) | **tested** | e2e S12 (the placed stack reads 6, sources empty); `runtime::tests::a_pickup_all_click_gathers_matching_stacks_onto_the_cursor` |
| Pickup-all on an inert slot | **tested** | e2e S13 (slot 5 reads 3, hotbar 1 unchanged) |
| Quick-move, swap, throw, right-click | **tested** | slices 18/19, unchanged in this run |
| Drag and creative clone | **blocked(client-carried-reset-on-menu-resend)** / **blocked(client-creative-menu-not-shown)** | slice 19, unchanged |
| Offhand swap (F, button 40) | **not executed** | the plan executes hotbar swaps (the next slice) |
| The aspect layer behind the click kinds | **not ported** | gap 1 |

### Ladder measured for 0.2.20

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50599886190**, branch head `173cd24`).

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (queue order GitHub first; the dispatch admission was refused on an open GH circuit, so the prepare push's run carried the slice) |
| RED first | run **50593030233**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **6 errors** all against the new test (`E0425` `CLICK_PICKUP_ALL`, `E0599` `PickupAll` x4, `E0560` `MenuClick.player_slots`); the e2e job was skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **92 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-… built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): S12 and S13 as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **133,434 B**, sha256 `87d4dd15d54fbff0d9c1de593e2c30a54ee14518c1239ee67ba9f9baafba01f4`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=2`: `part-settings-menu.png` sha256 `51a76d2e…b7145` and `pickup-all.png` sha256 `0a8358de…64a86`, both read-open (`slice-20-visual-verdict.txt`), PNGs deleted |

The runs before the green one are the fix record: **50591511548** and **50592431167** (fmt:
struct-literal layout in the new test); **50593951943** (one unit test failed - the test helper
never passed the clicked slot's stack, so the early-return case gathered; and S12 read 3, the
`click-slot` pair being two plain menu clicks with no double click); **50595676187** (S12: the
second press placed the stack back, the gather early-returning on the filled slot); **50597751935**
(S12 after a one-tick sync wait: same result - the client's cursor is not predicted from the
server's resend, so the second press is a plain `PICKUP`; the final gesture works whether or not
the press is a drag).

Visual: screenshots read-open 2 frame(s), sha256 51a76d2e4afbb19def7a3ee1abe1ae4c18bc1c095b091f1688d846586bdb7145, 0a8358de2566d452c41df3616649f7b730d37438edaa4bf0ffd83a413b364a86, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50599886190); single backend: no other backend tried

**0.2.20 changelog (for the registry update):** Adds the pickup-all click to the part settings
menu: a double click on a player slot with a stack on the cursor gathers every matching stack of
the inventory onto it, in vanilla's order and capped by the stack size, while the filter display
and the inert native slots gather nothing. Proven in game: a carried stack plus a double click on
an empty slot left 6 sticks on the cursor (the stack taken back plus a second matching stack
gathered) with the source slots empty, and the same double click on an inert slot gathered
nothing, the matching stack staying where it was.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **offhand swap** click kind (F, button 40) in the settings menu, from slice 19's
coverage row *"Offhand swap | not executed | the plan executes hotbar swaps"*.
**Why it fits `deep`:** the same plan and menu; `plan_settings_click` gains the offhand exchange
(the offhand place is the pin's `ItemPlace::PlayerSlot` at the menu's offhand index) and the pin's
own `hotbar_swap` offhand branch is the oracle.
**In-game assertion:** in the filtering item interface's menu, with a stick in hotbar 1 and
cobblestone in the offhand, hover hotbar 1 and press F (`ctl key f tap`): the two slots read each
other's item; the differential is the same key over an inert native slot, where both stay.
**Re-gate first:** the pin's `hotbar_swap` offhand branch and how the chest menu exposes the
offhand slot to `MenuSlotBacking`.

## Slice 21: the offhand swap click kind (0.2.21)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.21`.

**Gap line.** Slice 19's coverage row: *"Offhand swap | not executed | the plan executes hotbar
swaps"*.

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the F key's click | `container_screen::hotbar_swap(hovered, carried_empty)`: `HotbarKey::Offhand` → menu button **40**, gated on an empty carried stack and a hovered slot (`container_screen.rs:259`) | **stamped** |
| the vanilla swap rule (the oracle) | `menu/click.rs:201` (`Input::Swap && ((0..9).contains(&button) || button == 40)`) and `swap()` (`:381`): `inv_slot = button` into the PLAYER container, a return for its own slot, the equipment source, the exchange and the split branch | read, not guessed |
| the off hand as a menu slot | `MenuSlotBacking::Player(usize)` is the `ENTITY_ITEMS` index (off hand 40), but a chest menu's slot list holds only the 36 player slots (`native_menu_refs.rs:menu_slot_backing`) | **the off hand is not a menu slot** |
| the off hand as an item place | `ItemPlace::PlayerSlot` uses `inventory_tick`'s numbers: off hand **-106** (`horizon-mod-vocab/src/block/item_place.rs:25`; `entity_capability.rs:298-317` maps `ENTITY_ITEMS` 40 → -106; `native_item_places.rs:97` maps it back to `Slot::Offhand`) | **stamped** |
| driving it in game | `ctl key f tap` (`control.rs:key_code` letters); `inventory_input.rs:66` turns F into `HotbarKey::Offhand` | **stamped** |

Nothing is `blocked(<symbol>)`.

### What the slice does

- **`OFFHAND_BUTTON`** (40, the swap click's off hand button) and
  **`OFFHAND_INVENTORY_SLOT`** (40, its `ENTITY_ITEMS` index for the self-slot guard) - runtime
  constants beside the click type ids.
- **`MenuClick::offhand_stack`** - the off hand's stack, read only when the click names it.
- **`SettingsClick::SwapWithOffhand`** - the off hand exchange.
- **`plan_settings_click`** - on `CLICK_SWAP` with button 40, a player slot other than the off
  hand slot, with either side non-empty, plans `SwapWithOffhand`; every other slot and the empty
  pair plan nothing. The number-key branch is unchanged.
- **The glue** - `OFFHAND_PLACE_SLOT = -106` names the off hand where its stack really is; the
  click reads both sides (`hotbar` for a number key, `offhand` for F) and executes the plan with
  the number-key exchange (`exchange`), one transaction with either side possibly empty.

### Deliberate deviations (offhand swap)

| Upstream | Here | Why |
|---|---|---|
| `swap()` checks `may_pickup`/`may_place`, splits a source larger than the target's max and returns the taken stack to the inventory | the port's `exchange` moves both stacks in one transaction | both places are ordinary player slots (max 64), where the split branch cannot arise; the number-key swap already uses the same exchange |

### Upstream defects fixed

**None found in this slice's path.** The pin's `hotbar_swap` and `swap()` were read line by line:
the self-slot return, the off hand indexing and the empty-pair return are all mirrored; the port's
simplification is the row above, not a defect of the Java mod.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Offhand swap (F, button 40) in the settings menu | **tested** | e2e S14 (the hovered player slot and the off hand read each other's item), S15 (the inert-slot differential: the off hand and hotbar 1 stayed); `runtime::tests::an_offhand_swap_click_exchanges_a_player_slot_with_the_off_hand` |
| Drag and creative clone | **blocked(client-carried-reset-on-menu-resend)** / **blocked(client-creative-menu-not-shown)** | slice 19, unchanged |
| The aspect layer behind the click kinds | **not ported** | gap 1 |

### Ladder measured for 0.2.21

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50611772732**, head `6df4734`).

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_BACKEND=github` / `ROUTE_RATIONALE=github primary (… GH active 16/20, GH core 90%)`; push-triggered run 50611772732 |
| RED first | run **50604738037**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **10 compile errors** all against the new test (`E0425` `OFFHAND_BUTTON`/`OFFHAND_INVENTORY_SLOT`, `E0560` `offhand_stack`, `E0599` `SwapWithOffhand`); the e2e job was skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **93 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-6560dae1e75b built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): S14 and S15 as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **134,237 B**, sha256 `c682a26d52f4c26dbb0edbe645059ef1ff919221bf903476d97b37172bba738a`, 138 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The runs before the green one are the fix record: **50607940701** (fmt: the temporary diagnostic's
closure layout); **50608351801** (e2e S14: the client refuses the F swap while the cursor carries a
stack, and an earlier click phase had left 3 sticks there - the e2e now drains the cursor and
asserts it is empty first); **50610052140** (S14 passed; S15 read the client's off hand copy, which
its own prediction empties and the server never resyncs - the differential now counts the server's
inventory with `/clear 0`).

Visual: screenshots read-open 3 frame(s), sha256 571850edae155d838084e02c91353984f2e09a18ba293ad9080b63bec0e3ad38, b02ff1dd8cf5095813cf140772db43b6de160d010b7b5ed1295104a880eda291, 1a7bdce5abc9d19f8caf34d6dc6118065441ab3827a7c31d1f2eeffc7335dd72, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50611772732); single backend: no other backend tried

**0.2.21 changelog (for the registry update):** Adds the off hand swap to the part settings menu:
pressing F over a player slot exchanges that slot with the off hand, both directions and with
either side empty, while the filter display and the inert native slots exchange nothing. Proven in
game: F over the hovered hotbar slot put the off hand's cobblestone there and the sticks in the off
hand, and the same key over an inert slot left the off hand and the hotbar slot as they were.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the settings menu's **component fidelity** in its click stacks, from slice 20's
deviation row *"the gather matches the full stack (`quick_replace`, NBT included) | item-id
equality | the menu's stack shape is `Stack<()>`"*.
**Why it fits `deep`:** the same plan and menu; `MenuClick`'s stacks gain the component patch the
item store already keeps (0.2.4's `Patch`), so the gather and the merge compare what vanilla's
`ItemStack.isSameItemSameComponents` compares, and the pickup/place rules stop merging a damaged
tool with a fresh one.
**In-game assertion:** in the filtering item interface's menu, with `minecraft:diamond_pickaxe`
damage 10 carried, a double click gathers only a matching damaged pickaxe while a fresh one
(`ctl data get entity @s` / the slot's components read back as `minecraft:damage`) stays where it
is; the differential is the same pair with equal damage, where both gather.
**Re-gate first:** the pin's `quick_replace`/`same_item_same_components` in `menu/click.rs` and
how `MenuRef::slot` reports a stack's components.

## Slice 22: component fidelity in the settings menu's click stacks (0.2.22)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.22`.

**Gap line.** Slice 20's deviation row: *"the gather matches the full stack (`quick_replace`, NBT
included) | item-id equality | the menu's stack shape is `Stack<()>`"*.

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the gather rule (the oracle) | `menu/click.rs:5 quick_replace`: a source matches when `have.same_item_same_components(stack)` (and is below its max); `pickup_all` (`:560`) calls it per slot | read, not guessed |
| the equality itself | `horizon-items/src/item_data.rs:1148`: item, damage and data | read |
| the merge rule | `menu/click.rs:330 pickup_inner`: `clicked.same_item_same_components(&carried)` before `safe_insert`; a different patch falls through to the swap | read |
| the menu's stacks | `MenuRef::slot` reports a full `ItemStack`; this port's `patch_of` already reads its normalised components for the store | **stamped** |
| driving it in game | `ctl screen` prints a slot's `damage` and `components` SNBT (`agent/mod.rs stack_value`); `item replace ... with <item>[<components>]` is proven in this harness (phase H, and the pin's own command tests) | **measured** |

Nothing is `blocked(<symbol>)`.

### What the slice does

- **`MenuClick<'a, D = ()>`** - the click's stack fields and gather sources now carry the state
  `D` that tells two stacks of one item apart.
- **`same_stack`** - one predicate for vanilla's `ItemStack.isSameItemSameComponents`: item and
  state equal. `plan_settings_click<D: PartialEq>` uses it in the merge arm (a different state
  plans `Swap` instead of merging) and `gather_plan<D: PartialEq>` in the gather.
- **The glue** - `stack_shape` fills the state with the store's own `Patch` (`patch_of`, the
  game's normalised component NBT, damage included), `player_slot_stacks` returns it, and the
  drag path converts to the id-based shape it still plans from (`drag_shape`).

### Deliberate deviations (component fidelity)

| Upstream | Here | Why |
|---|---|---|
| the drag's `quick_replace` also compares components | the drag keeps item-id equality | the drag is `blocked(client-carried-reset-on-menu-resend)` in game and outside this slice's family; converting its `DragSlot` to carry the patch is its own slice |
| the filter slot stores the carried stack (its aspect keeps the predicate) | the filter is the carried item id | upstream's default item predicate checks the item, not the NBT (`PROP_CHECK_NBT` false), so id equality is the carried default; a component filter is a later family |

### Upstream defects fixed

**None found in this slice's path.** The pin's `quick_replace`, `same_item_same_components` and the
merge branch were read line by line; the port now mirrors them where this slice reaches.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Pickup merge compares item + components | **tested** | `runtime::tests::a_gather_and_a_merge_compare_the_whole_stack_not_only_its_item` (equal state merges, different state swaps) |
| Pickup-all gather compares item + components | **tested** | e2e S16 (the marked stick gathered alone, the plain stick stayed), S17 (equal components gathered both); the same unit test |
| Offhand swap, number keys, drop, right-click, quick-move | **tested** | slices 18/19/21, unchanged in this run |
| Drag and creative clone | **blocked(client-carried-reset-on-menu-resend)** / **blocked(client-creative-menu-not-shown)** | slice 19, unchanged |
| The aspect layer behind the click kinds | **not ported** | gap 1 |

### Ladder measured for 0.2.22

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50617882112**, head `21d33ce`).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50617882112 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| RED first | run **50616760039**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101` - exactly the new test failed: `left: PickupAll { from: [(0, 1), (1, 1), (2, 1)] }` vs `right: PickupAll { from: [(0, 1), (2, 1)] }` (the item-only gather took the fresh pickaxe), 93 passed / 1 failed; the e2e job skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **94 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-a36b3e652f5f built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): S16 and S17 as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **135,203 B**, sha256 `124ff08a7d1ee2a9894bfb03091f3f0eac0ba3422a23d6a7971cf0a91f0343c8`, 138 entries, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=4`: `offhand-swap.png` sha256 `368cd6bc...ea443`, `part-settings-menu.png` `ae1d0569...771c6`, `pickup-all-components.png` `422cf4d1...6255c`, `pickup-all.png` `8383e557...aa60e`, all read-open (`slice-22-visual-verdict.txt`), PNGs deleted |

The runs before the green one are the fix record: **50615064180** (fmt: the new test's assert and
struct-literal layout); **50616760039** is the RED record itself.

Visual: screenshots read-open 4 frame(s), sha256 368cd6bc27059f474d4ef0f8864d02a8727edf7cd6c556c454e41034679ea443, ae1d05697e2508ffba1f067c51c1ed38b864f43e637b7c8853bde3ab1c1771c6, 422cf4d1b2a477a9171ad0405ba26c43b09ef04a1e3a36379649bf9f0686255c, 8383e5573d7ff319c44e1754a7da85bb86f47d7604fa41c9cc6534418e2aa60e, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50617882112); single backend: no other backend tried

**0.2.22 changelog (for the registry update):** Component fidelity in the settings-menu clicks: the
menu's stacks carry the item's component patch (the same Patch the network store keeps), so a
pickup merges only stacks of the same item and components and swaps otherwise, and a double click
gathers only matching stacks - a marked stick no longer gathers a plain one. Proven in game: with a
custom-data stick carried, the double click gathered only its twin (slot 5 read 3, the plain stick
stayed in hotbar 1), and with both sticks marked it gathered both (6). 94 tests, 0 warnings; hosted
run 50617882112 SHOT_GATE=PASS frames=4, default e2e PASS EXIT:0 and SELFTEST EXIT:1. Package built
twice byte-identical (135,203 B, sha256
124ff08a7d1ee2a9894bfb03091f3f0eac0ba3422a23d6a7971cf0a91f0343c8), check/fits EXIT:0; PNGs deleted.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the pickup swap's **max-stack rule**, from the swap arm's deviation: vanilla swaps only
when the carried stack fits the clicked slot's maximum (`pickup_inner`'s `carried.count <=
slot_max`), while the port swaps unconditionally.
**Why it fits `deep`:** the same plan and menu; `plan_settings_click`'s swap arm gains the
slot-max condition (a pickaxe slot is max 1, a full carried stack 64), so a carried stack that
cannot fit stays on the cursor instead of displacing the slot's item.
**In-game assertion:** in the filtering item interface's menu, carry 64 sticks and click a slot
holding one diamond pickaxe: both slots stay as they were; the differential is the same click with
one stick carried, where the two stacks swap.
**Re-gate first:** the pin's `slot_max` in `pickup_inner`'s swap branch and how `max_stack_size`
reports a stack's maximum.

## Slice 23: the swap's max-stack rule re-gate (equivalent in this menu, evidence-only, 0.2.22 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.22`.

**Gap line.** The previous `## Next slice`: *"the pickup swap's max-stack rule ... Re-gate first:
the pin's `slot_max` in `pickup_inner`'s swap branch and how `max_stack_size` reports a stack's
maximum."*

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the swap guard | `menu/click.rs:352`: `carried.count <= self.slot_max(env, s, &carried)` in `pickup_inner`'s swap arm | present, and it reads the **carried** stack |
| what `slot_max` is | `menu.rs:1937-1948` -> `slot_rules`; `menu.rs:1950-1969` (`Armor`/`Potion`/`Enchant`/`Beacon`/bucket-fuel = 1, `Mod` = 99, else `u32::MAX`); `slot_context.rs:116` `max_stack.clamp(1, 99).min(item_max)` | measured |
| what a stack's maximum is | `menu.rs:1685` = `item_max_stack` (`menu.rs:2344-2359`): the `max_stack_size` component is 1..=99 and the result is clamped to 1..=99; `component_values.rs:9` refuses anything outside | measured |
| the menu this port opens | `cable.rs:2884-2892` -> `host.open_menu` -> `open_native_menu` (`lan/containers.rs:558-604`) = `minecraft:generic_9x3`: 27 native slots + the player's 36 (`lan/menu.rs:640`), all `Role::Plain` (`menu.rs:667`); no armour, offhand or crafting slots |
| the slots the harness can click | `inventory_slots.rs:707-727`: ids `0..36` and the native slots as `300..` | measured |

Verdict: **the guard is a tautology in this menu**. For every reachable slot
`slot_max(carried) = min(item_max, 99) = item_max`, and a stack's count never
exceeds its own maximum, so `carried.count <= slot_max(carried)` always holds and the
pin swaps whenever the arm is reached. The port's unconditional swap
(`runtime.rs:1432`) is therefore behaviourally identical to the pin here. No product
bytes changed and no invented guard was added for a rule that can never fire.

The brief's in-game assertion cannot prove it: with 64 sticks carried over a pickaxe
in a player slot the pin reads `slot_max(64 sticks) = 64`, so `64 <= 64` **swaps**
(the pickaxe to the cursor, the sticks into the slot) - the pickaxe's own maximum of 1
is never consulted - and the one-stick differential swaps too. The only pin states where
the guard refuses are role-limited slots (armour, potion, enchant, beacon, fuel bucket,
lectern) or a container limit, none of which a chest menu has; even the armour case is
handled first by `pickup_equip_carried` (`click.rs:299`, `equip_movement.rs:225`).

### Evidence

[`ports/_shared/evidence/integratedtunnels/swap-max-regate-2026-12-20.txt`](../../ports/_shared/evidence/integratedtunnels/swap-max-regate-2026-12-20.txt)
holds the gate commands and their output, the exact pin lines quoted above, the arithmetic
and the brief's scenario evaluated.

### Coverage

| Family (jar) | State | Proof |
|---|---|---|
| The swap's max-stack guard (`pickup_inner`) | **equivalent in this menu** (no in-game differential: `blocked(no-distinguishing-slot-max)`) | the re-gate above: the guard is `carried.count <= min(item_max, 99)`, always true for a stack; the port's swap matches it |
| Every other click kind (quick-move, right-click, swap keys, throw, pickup-all, component merge) | **tested** | slices 18-22's e2e and unit tests, unchanged |

### Package

No re-cut: the delivered package stays `integratedtunnels.hmod` 135,203 B, sha256
`124ff08a7d1ee2a9894bfb03091f3f0eac0ba3422a23d6a7971cf0a91f0343c8`, manifest 0.2.22, already on the
registry `main` (no open PR).

### Upstream defects fixed

**None in this slice's path** (no code changed).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the swap max-stack re-gate is evidence-only, the pin's guard is a tautology in this menu and no product bytes changed), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only re-gate, no code changed, no pipeline run); no other backend tried

## Next slice

**Family:** the network store's **component fidelity**: the store keeps an item id and a count per
entry, so a stack carrying components or damage is left in its container (`cable.rs` `round_trips`)
instead of being imported. Give each store entry the stack's normalised component patch (the same
`Patch` the settings menu already reads with `patch_of`) and rebuild the exported stack from
id + count + patch.
**Why it fits `deep`:** the same store, network pass and transaction; the entry's merge key becomes
(item, patch) and the export reconstructs a component-carrying `ItemStack`.
**In-game assertion:** put a named stick (`minecraft:stick[minecraft:custom_name='"carried"']`) in a
chest behind an Item Importer, tick, and read the network's store line: it holds the named stack;
then an Item Exporter hands it into a second chest and `ctl command "data get block <pos> Items"`
reads back the custom name component - the differential is a plain stick, whose name is absent.
**Re-gate first:** whether the pin stamps writing a component patch onto a stack (`ItemStack`'s
component edit) and rebuilding an `ItemResource` from id + patch, before any code.

## Slice 24: the store's component-fidelity re-gate (already carried, evidence-only, 0.2.22 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.22`:
no bump, because no product byte changed.

**Gap line.** The previous `## Next slice`: *"the network store's component fidelity: the store
keeps an item id and a count per entry, so a stack carrying components or damage is left in its
container (`cable.rs` `round_trips`) instead of being imported."*

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| writing a component patch onto a stack | `ItemStack::set_components(&mut self, patch: Compound) -> Result<(), StackError>` (`horizon-mod-vocab/src/item/item_stack.rs:454`) | **stamped** |
| building an `ItemResource` from a stack | `ItemResource::of(stack: &ItemStack)` (`horizon-mod-vocab/src/content/resource.rs:148`) | **stamped** |
| reading a stack's components | `ItemStack::to_nbt(host) -> Option<Compound>` (`item_stack.rs:645`), the `components` compound | **stamped** |

### The port state: already carried by 0.2.4

The brief's premise is the 0.2.3 state. Since slice 3 (0.2.4) the network store is
`ItemStore = Store<Patch>` (`cable.rs:129`): `Stack<D>` keeps `{item, state, count}` and merges
only on (item, state) (`runtime.rs:471-553`), `patch_of` reads the stack's normalised components
from `to_nbt` (`cable.rs:133`), an import commits the patch of the resource the engine named
(`cable.rs:1280`, `:1308`), and an export rebuilds the stack with `ItemStack::new` +
`set_components` (`stack_with_patch`, `cable.rs:145`, used at `:1326` and by the
world/interface/player paths). The saved shape keeps the patch (the `stack` key of
`store_tag`/`store_at`, `cable.rs:551`/`:474`). The `round_trips` guard is gone; the only name
left is the test `a_saved_player_inventory_round_trips_through_its_nbt`.

### Coverage

| Family (jar) | State | Proof |
|---|---|---|
| The network store keeps a stack's components | **tested** (0.2.4) | e2e H on run 50617882112: `store 1 stack, 1 item (minecraft:diamond_pickaxe x1 ({minecraft:damage}))`, the sink entry reads `"minecraft:damage": 10`, the inverted claim fails; `runtime::tests::{a_stored_stack_keeps_its_state_and_merges_only_equal_state, a_planned_import_carries_the_slot_state_through_the_store}` |
| Writing a patch and rebuilding the resource at the pin | **stamped** | the gate table above |

### Verdict

**Already carried; nothing to build.** No product bytes changed, so no version bump and no CI
dispatch: the delivered package stays `integratedtunnels.hmod` **135,203 B**, sha256
`124ff08a7d1ee2a9894bfb03091f3f0eac0ba3422a23d6a7971cf0a91f0343c8`, manifest 0.2.22 (green
run 50617882112). Evidence:
[`../_shared/evidence/integratedtunnels/store-component-regate-2026-12-20.txt`](../_shared/evidence/integratedtunnels/store-component-regate-2026-12-20.txt).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran: the network store's component fidelity is already carried by 0.2.4 and proven by e2e H; this re-gate changes no product bytes), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only re-gate, no code changed, no pipeline run); no other backend tried

## Next slice

**Family:** the store's **persistence** of a component-carrying entry across a world reload,
from slice 3's saved-shape row (`stack: <components>` in the store NBT): in game, the patch is
proven through the in-memory save/load of every tick, not across the world file.
**Why it fits `deep`:** the same store and save shape; `store_tag`/`store_at` are exercised
through the game's own chunk save/load, with the harness relaunching the same world.
**In-game assertion:** import a named stick (`minecraft:stick[minecraft:custom_name='"carried"']`)
into the network, quit the world, relaunch it (`launch` takes the world name), and `/integratedtunnels
info` still reads `{minecraft:custom_name}` in the store line; an exporter then hands it to a chest
whose `data get block <pos> Items[0]` reads the name back - the differential is a plain stick,
whose entry carries no name.
**Re-gate first:** whether the harness can relaunch the same world inside one run (the socket is
re-made by `launch`) and whether the block entity's saved data survives the quit (the store write
is already `merge_data`).

## Slice 25: the store's persistence across a world reload (0.2.23)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.23`.

**Gap line.** The previous `## Next slice`: *"the store's **persistence** of a
component-carrying entry across a world reload, from slice 3's saved-shape row (`stack:
<components>` in the store NBT): in game, the patch is proven through the in-memory
save/load of every tick, not across the world file."*

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| quitting and reopening the same world | `save` ("Save the world"), `quit` ("Save and exit the game"), `worlds` and `launch --world NAME` ("world folder to open or create") (`horizon-ctl-commands.md:10,17,22,23`) | **stamped** |
| the harness relaunching in one run | `tools/e2e.sh` `launch()` removes the socket and launches the named world again; a carried precedent is actuallyadditions' "the machines survive save + quit + relaunch" leg | **stamped** |
| the store in the world file | `set_stores` writes the store on the root cable with `merge_data` at the pass (a block-entity write inside its own tick is reverted); `store_at` reads `entity.data(host)` - the block entity NBT the save carries | **stamped** |
| the saved-shape round trip | `store_tag` / `store_from_tag` (this slice's split of `store_at`'s parse) | **tested** |

Nothing is `blocked(<symbol>)`.

### What the slice does

- **`store_from_tag`** (glue) - the store's saved-shape parse, split out of `store_at` so the
  round trip is unit-tested: a `stack` compound reads back as the entry's patch, a missing or
  non-compound `stack` as an unpatched entry (a 0.2.3 entry), and a missing item/count or a
  zero count is skipped.
- **The unit test** `a_store_with_a_component_carrying_entry_round_trips_through_its_nbt` - a
  store holding a plain and a component-carrying stick survives `store_tag` -> `store_from_tag`
  entry for entry, and the malformed shapes are refused or read unpatched.
- **The in-game phase PS0-PS2** (`tools/e2e.sh`) - a named stick and a plain one enter the
  store; the world is saved, quit and the same world relaunched; the readout still names the
  component and the parts; the exporter hands both to a sink chest, where `data get block`
  reads the named one's `minecraft:custom_name` and none on the plain one (the differential).
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/persistence-store.png"`
  after the assertions (the owner's 2026-12-19 ruling; the harness had four screenshot calls
  and now has five).

### Deliberate deviations (persistence)

| Upstream | Here | Why |
|---|---|---|
| the part's channel state is saved by the part's own `PartState` NBT | the port's stores are keys of the root cable's block entity compound | the port's channel model (one store per network on its root cable), unchanged since slice 1 |
| (the in-game differential) | the plain stick is a second store entry, not a second rig | one readout line proves both: the named entry carries `{minecraft:custom_name}`, the plain one no annotation, and the sink readback repeats it per slot |

### Upstream defects fixed

**None found in this slice's path.** The store's persistence is this port's own model
(upstream's channel is a positioned network); nothing in the jar is internally inconsistent here.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The store's component-carrying entry across a world reload | **tested** | e2e PS0-PS2 (the named stick read back with its component after save+quit+relaunch and crossed the exporter with its name; the plain stick none); `cable::tests::a_store_with_a_component_carrying_entry_round_trips_through_its_nbt` |
| The saved shape's backward compatibility and malformed entries | **tested** | the same unit test (no `stack` reads unpatched; missing item/count and zero count skipped; a non-list tag is an empty store) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.23

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50624928884**, head `49bb492`).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50624928884 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| RED first | run **50624285852**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **4 `E0425`** errors, all `cannot find function store_from_tag` against the new test; the e2e job skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **95 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `EXIT:0` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): PS0 the named and plain sticks entered the store; PS1 the store, its `{minecraft:custom_name}` and the importer read back after save+quit+relaunch; PS2 the exporter filled the sink with both and only Items[0] carried the name; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **135,823 B**, sha256 `217edc8db5fbffeb03537c7454bdb1ff010d63c16c0d14e2e002217af93fd4b0`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=5`; all five read-open (`slice-25-visual-verdict.txt`), PNGs deleted |

Visual: screenshots read-open 5 frame(s), sha256 5985055d1e22f18baf48a636766be447c488c7329892738b6738952ed53d3bbb, 6151c0300b7f2ce40b7dd51481911af51b6944c072dd1a81b8378f6c83609520, 43a9ee5c415ad792e20ba959dd8c954f97b17a15d186b654247510aa750654ee, a7d9e0dee8100b5fc8116c8d6bec9f7d55fd2cff7be8b32c3c4233552b927b7f, fd509f59b86091978fed12294cdfeeaa58c0389e65aee9ed5473c27723a0583c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50624928884 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.23 changelog (for the registry update):** The network store's component-carrying entries
now survive a world reload, and the saved shape is unit-tested: the parse of the `store` list is
its own function (`store_from_tag`), and a round-trip test pins that a named or damaged stack reads
back with its component patch while an old entry without one reads back plain and a malformed entry
is skipped. Proven in game: a named stick and a plain one were imported into the store, the world
was saved, quit and reopened, the readout still named the component and the importer, and an
exporter handed both sticks to a sink chest whose first stack read `minecraft:custom_name` back
while the second carried none.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **rest of the network's saved state across a world reload** - the fluid channel, the energy channel and the simulated player's inventory, beside the item store this slice proved (the same `set_stores` compound, `cable.rs` `store_at`/`fluid_store_at`/`network_energy_at`/`saved_player`).
**Why it fits `deep`:** the same block entity save shape and relaunch harness this slice built; each channel already has an in-game producer (a cauldron for fluids, the energy command for FE, an importer for the simulated player), so each is one more assertion after the reopen.
**In-game assertion:** fill the fluid channel (a full cauldron behind a World Fluid Importer), the energy channel (`/integratedtunnels energy <pos> <face> 5000` on an Energy Interface face) and the simulated player's inventory (an importer's 8 with a Player Simulator), save + quit + relaunch, and `read_info` on the cable still reads `fluids 1 stack, 1000 mB (minecraft:water x1000 mB)`, `energy 5000 FE`, `player 1 stack, 8 items (minecraft:cobblestone x8)`; the differential is the same cable before the producers ran, whose lines read 0.
**Re-gate first:** that `/integratedtunnels info` prints the player line from saved data after a reload (it already does while a simulator sits on the cable) and that the cauldron and the terminal are reachable after a relaunch.

## Slice 26: the rest of the network's saved state across a world reload (0.2.24)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.24`.

**Gap line.** The previous `## Next slice`: *"the **rest of the network's saved state across a
world reload** - the fluid channel, the energy channel and the simulated player's inventory,
beside the item store slice 25 proved (the same `set_stores` compound, `cable.rs`
`store_at`/`fluid_store_at`/`network_energy_at`/`saved_player`)."*

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the fluid channel, energy channel and player record in the world file | `fluid_store_at`, `network_energy_at`, `saved_player`/`player_tag`/`player_from_tag`, all written by the pass's `set_stores` with `merge_data` | **already carried** (slices 2, 4, 7) |
| the fake player after a relaunch | `Guest::connectionless` (`lan/guest.rs:748`) builds a `GuestKind::Fake` from `with_defaults` - a fresh empty inventory; `lan_guest_joined` (`game/network/lan/mod.rs:3276`) is the only `playerdata::load_disk` caller, and a connectionless guest never joins that way | **the gap**: the network's saved record is the only copy of what the simulated player held |
| writing a restored slot | `PlayerRef::set_inventory_slot` (`horizon-mod-vocab/src/host/players.rs:1778`), journalled: *"An open transaction journals this write; an abort restores the previous value."* | **stamped** |
| the seeding rule | `runtime::restore_player` (this slice) | **tested** |

Nothing is `blocked(<symbol>)`.

### What the slice does

- **`restore_player`** (runtime) - the pure rule: a fresh (empty) live inventory is seeded from the
  network's saved record; once the live inventory holds anything it is the truth and nothing is
  restored (a restore would duplicate what an exporter took out). Unit test
  `a_fresh_player_is_seeded_from_the_channel_and_a_used_one_is_not`.
- **`restore_player_slots`** (glue) - rebuilds each saved slot with `stack_with_patch` and writes
  it with `set_inventory_slot`; an unrebuildable or refused slot is skipped, never guessed.
- **The pass** reads `saved_player` from the root cable beside the other stores, and seeds a fresh
  simulated player before the tick's moves; `set_stores` then writes the live state back.
- **The in-game phases PS3-PS8** (`tools/e2e.sh`) - the differential cable (0 mB, 0 FE, 0 items),
  then an importer fills the simulated player, a cauldron fills the fluid channel, the energy
  command fills the energy channel, save + quit + relaunch, the same three lines read back, and
  an exporter hands the restored inventory to a chest.
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/persistence-channels.png"`
  after PS7's assertions (the harness now has six screenshot calls).
- **The P scene's leftover parts are taken off at PS3.** The fake player is one guest shared by
  every network of the level, and the P0-P3 scene leaves its simulator and exporter live: its
  exporter drained whatever the new scene filled (measured: run 50642638161, the importer emptied
  the chest, the store read 0, the player read 0, the owner held 0 and an exporter out of the
  simulated player found 0). With them removed, PS4 reads `player 1 stack, 8 items
  (minecraft:cobblestone x8)` (run 50646185536).

### Deliberate deviations (saved player)

| Upstream | Here | Why |
|---|---|---|
| the network's simulated-player channel is `NetworkPlayerInventory`, a view of the channel | the port keeps a real fake player and mirrors it in the root cable's `player` tag, seeded back after a reload | the pin's fake player is a real guest with no persistence hook; the mirror is the channel record, and the seed is one write per saved slot |

### Upstream defects fixed

**None found in this slice's path.** The saved shapes were already the port's own (upstream's
channel is a positioned network), and the pin's fake-player lifecycle is coherent, not broken.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The fluid channel across a world reload | **tested** | PS5 (filled from a cauldron) and PS7 (after save+quit+relaunch: `fluids 1 stack, 1000 mB (minecraft:water x1000 mB)`) |
| The energy channel across a world reload | **tested** | PS6 (the energy command through an interface) and PS7 (after the relaunch: `energy 5000 FE`) |
| The simulated player's inventory across a world reload | **tested** | PS4 (filled by an importer), PS5/PS6 (kept beside the other parts) and PS7 (after the relaunch: `player 1 stack, 8 items (minecraft:cobblestone x8)`, restored from the saved record); `runtime::tests::a_fresh_player_is_seeded_from_the_channel_and_a_used_one_is_not` |
| The restored inventory is real, not only the readout | **tested** | PS8: an exporter hands the restored 8 to a chest (`has(201,102,12) minecraft:cobblestone x8: ok`) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.24

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; final green run **50654983557**, head `389ecb3` - the first
green run 50651035483 was rebuilt because README.md is packed into the `.hmod` and was edited
after it, which `verify-sdk-package.py` caught as a tree/package mismatch).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered the run on the default `ubuntu-24.04` runner (GitHub Actions primary); run 50654983557 is the final one |
| In-game RED first (0.2.23) | run **50646185536**: PS3-PS6 passed, `FAIL: PS7: the simulated player holds 0 items after the relaunch, expected 8 (the saved inventory must be restored)` + `EXIT:1` |
| RED first (unit) | run **50650397735**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, four `E0425: cannot find function restore_player` all against the new test; the e2e job skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **96 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `EXIT:0` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): PS3 the three channels at 0 before their producers; PS4 the simulated player's 8; PS5 the fluid channel's 1000 mB; PS6 the energy channel's 5000 FE; PS7 all three read back after save+quit+relaunch; PS8 the restored inventory exported to a chest |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **136,631 B**, sha256 `f4fa95e5050c1d6472da6df094918c2139f4b3d553cc47ac4db4815b3ccf7547`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=6`; all six read-open (`slice-26-visual-verdict.txt`), PNGs deleted |

The runs before the green one are the fix record: **50628777240** and **50632217965/50634944969**
(the harness's own `local` expansion under `set -u`, then the shared fake player drained by the P
scene); **50637236726** is the FFF3 aim race (a two-tick wait after the aim is now in
`bucket_click`); **50650397735** is the unit RED record itself.

Visual: screenshots read-open 6 frame(s), sha256 a1e12e6d96b4fec44372d9d69194309838f84fcadda8f6f2634589d2b1a9cdcc, e59c17fcae76ae772e904f8f27e903639e68b7cd6a6d4f4e62e4178f1af8da63, 589e1b6b3aec5e2a118e7ac68e06b9a46921247c7051159607673b2c945c4cd1, 7f5e864d2ea62c085f3b23d9f1dcb20b18897df47e6315f0f4eeb2e60136f29e, a8d9a50bf58e74aa58abde8c0ed13d78466689235e70e8345271265995ec4527, 60bb99aff1741e9a521f470898b26608c253d0b649f77f49696e1767241919ec, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50654983557 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.24 changelog (for the registry update):** The simulated player's inventory now survives a
world reload beside the item, fluid and energy channels: the fake player is recreated empty by a
relaunch, so the network's saved record seeds it before the tick's moves (`restore_player`, a pure
unit-tested rule: only an empty live inventory is seeded; once it holds anything it is the truth).
Proven in game: an importer filled the simulated player, a cauldron filled the fluid channel and
the energy command the energy channel, and after save + quit + relaunch the readout read
`1 stack, 8 items (minecraft:cobblestone x8)`, `1 stack, 1000 mB (minecraft:water x1000 mB)` and
`5000 FE`; an exporter then handed the restored 8 to a chest. 96 tests, 0 warnings; hosted run
50654983557 SHOT_GATE=PASS frames=6, default e2e PASS EXIT:0 and SELFTEST EXIT:1. Package built
twice byte-identical (136,631 B, sha256
f4fa95e5050c1d6472da6df094918c2139f4b3d553cc47ac4db4815b3ccf7547), check/fits EXIT:0; PNGs deleted.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** a **multi-cable network**: this port's model is one store per network on its root cable (the lowest position), and every slice so far ran a single-cable network. In game, place two adjacent tunnel cables, an Item Importer on one and an Item Exporter on the other: the items must cross one shared store, and the readout on *either* cable must name the same store; then break the link and prove each cable keeps its own.
**Why it fits `deep`:** the same pass and transaction, but the traversal (`collect_network`/`root`/`walk_component`) and the "every cable of one network agrees on the store" invariant become the asserted behaviour, including the split.
**In-game assertion:** `ctl` setblock two adjacent cables at (x, Y, z) and (x+1, Y, z), a chest behind an importer's face on the first and a sink chest behind an exporter's face on the second, tick, and `read_info` on the FIRST cable reads `store 8 items` while the SECOND cable's readout reads the same line; `data get block` on both cables' root (`x,Y,z`) shows the one store; then `setblock` air on the second cable and the exporter on the first takes the 8 - the split.
**Re-gate first:** that the root is the lowest position for both cables and that a block break/`setblock` air really re-roots the surviving network.

## Slice 27: the multi-cable network (0.2.25)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.25`.

**Gap line.** The previous `## Next slice`: *"a multi-cable network: this port's model is one store
per network on its root cable (the lowest position), and every slice so far ran a single-cable
network. In game, place two adjacent tunnel cables, an Item Importer on one and an Item Exporter on
the other: the items must cross one shared store, and the readout on either cable must name the same
store; then break the link and prove each cable keeps its own."*

### The surface gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the root of a network | `runtime.rs` `root` = the collected set's `min`; `info`, the pass and the interface handler all resolve it the same way | measured |
| a split | `collect_network` stops at a position `is_cable` refuses (the block state); `setblock air` removes it from the walk | measured |
| the store's home | the pass read `store_at(store_pos)` and wrote `set_stores(store_pos)` only | **the defect**: a cable joining **below** the old root re-roots the network, so the old root's items were never read again |

### What the slice does

- **`Store::merge`** (runtime) - merges another store's entries by (item, state), keeping this
  store's order and appending new entries in the other's order.
- **`adopt_network_store`** (runtime) - the family rule: given every cable's saved store, the
  merged store is the union in position order (the root's entries first, since the root is the
  lowest position) and the cables to clear are every non-root holder. Unit test
  `a_network_adopts_every_cables_store_on_its_root` (a shuffled input, the merge, the root's
  order, the no-op after adoption, the empty network) and the pin
  `a_broken_cable_splits_the_network_and_each_piece_keeps_its_own_root`.
- **The pass** (glue) reads every walked cable's store, works on the merged one, and after
  `set_stores` on the root clears the other holders with `clear_store` in the same transaction (a
  failed clear aborts it, so nothing is counted twice).
- **The in-game phases MC0-MC5** (`tools/e2e.sh`) - the multi-cable scene at z=6: MC0 one cable
  holds 8; MC1 a cable joins below the root and both readouts read the same `store 1 stack, 8
  items (minecraft:cobblestone x8)` body (the status suffix differs, each cable's own parts), and
  `data get block` finds the store on the root; MC2 an exporter on the far cable hands the 8 to a
  sink; MC3 the store refilled, then `setblock air` on the far cable and the root keeps 8; MC3b a
  cable two blocks away is its own network at 0; MC4 it imports 5 while the first network still
  reads 8; MC5 a bridging cable merges them to 13.
- **A screenshot** - the harness captures six frames in the same default e2e leg (the settings
  menus and the persisted readouts); the run's six frames were read-open.

### Deliberate deviations (multi-cable)

| Upstream | Here | Why |
|---|---|---|
| the channel's storage is a positioned network over the parts' positions | one store per network, kept on its root cable | this port's channel model since slice 1 |
| the fluid channel, the energy channel and the simulated player record are the same positioned network | they keep the root model with the same join limitation: this slice adopts the item store only | the family of this slice is the item store; each channel had its own slice (2, 14, 26) |
| breaking a cable keeps the network's contents | breaking the **root** drops the store with its block entity, so the next pass starts empty on the new root | no block-destroy write path is used here; recorded as a gap |

### Upstream defects fixed

**None found in this slice's path.** The store's placement is this port's own model, and the
positioned-network upstream behaviour needs the parent's network object.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| Every cable of one network shares one store | **tested** | MC1/MC5: both readouts read the same store; `data get block` finds it on the root; `runtime::tests::a_network_adopts_every_cables_store_on_its_root` |
| A joining cable's store is adopted, not stranded | **tested** | MC1 (RED run 50659680457 read 0 after the join; the green run reads 8); the unit test |
| Items cross one shared store between cables | **tested** | MC2: imported at 201, exported at 200 into the sink |
| A break splits the network and each piece keeps its own | **tested** | MC3 (the root keeps 8), MC3b/MC4 (the other piece reads its own 0 then 5 while the first still reads 8), MC5 (the rejoin merges to 13); `runtime::tests::a_broken_cable_splits_the_network_and_each_piece_keeps_its_own_root` |
| The fluid/energy/player channels across a join | **not ported in this slice** (root model, a join's copy is not adopted) | recorded above; their persistence is slice 26 |
| The root cable broken | **gap** (the store drops with it) | recorded above |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.25

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50663742848**, head `d7193e0`, 98 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered the run on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (0.2.24) | run **50659680457**: MC0 passed, `FAIL: MC1 (the new root reads the network's store): the network store holds 0 items, expected 8` + `EXIT:1` |
| RED (unit) | run **50662889155**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **3 `E0425`** errors, all `cannot find function adopt_network_store` against the new test; the e2e job skipped by the `needs: ladder` gate (run 50661958141 is the fmt fix record: one over-long line) |
| Unit tests (hosted) | **98 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `EXIT:0` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): MC0-MC5 as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **138,215 B**, sha256 `1a331318cdbce872a395dca021d9b83d00a6f31f5ff17f3175ededc0e698e3a7`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=6`; all six read-open (`slice-27-visual-verdict.txt`), PNGs deleted |

Visual: screenshots read-open 6 frame(s), sha256 3c99ddfa1ccd533c0c1bb2b059d1ba4628c2f13dc52afdca345f9cdd208a908b, 9a877d2d6d734221637dd0a7fb5d07090d0aaec6350c8357d056a37f359a91a1, 88d72ad22fa98ebb07182a8f4bac4322da3f4a50843dd2c30f17ca02ac291136, 5e7575b477cb9458bbb69676a78d14e24700ecc0b8b77445f5da7e65023ceae8, a7d5e8a202ae5316c807f41f91a88823ede0447a882d124364a6c7c5be736b76, 3ab9f9bf40a4ed8e3f04bbb272c79e72c1d8bcd7bad1363f2142baf1a83382ca, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50663742848 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.25 changelog (for the registry update):** A network of several tunnel cables now behaves
as one network. The pass adopts every cable's saved store on the network's root (the lowest
position) and clears the other copies, so a cable joining below the current root no longer strands
the store that was there: the readout on any cable names the same store, items imported on one
cable leave through an exporter on another, and when the link breaks each piece keeps its own
store (a rejoin merges them). Proven in game: after a join both cables read the same `1 stack, 8
items` line and the root's block entity held it; the far cable's exporter handed the 8 on; after
`setblock air` the root kept 8 while the other piece read its own 0 then 5; the rejoin read 13.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **other channels' adoption across a join**: the fluid channel, the energy channel and
the simulated player record keep the root model this slice left them, so a cable joining below a
root still strands their copies (the same defect the item store had). `adopt_network_store` is the
shape; each channel needs its own merge rule (fluid by id, energy summed, the player record taken
from the first non-empty cable rather than summed: the record mirrors one shared fake player).
**Why it fits `deep`:** the same traversal, transaction and store write; the merge rule per channel
is the new asserted behaviour, including the split.
**In-game assertion:** two networks, one holding 1000 mB in its fluid channel (a cauldron behind a
World Fluid Importer) and one holding 5000 FE (the energy command on an interface face), joined by
a bridging cable: the root's readout reads `1000 mB` and `5000 FE`; `setblock air` on the bridge
leaves the root's channels intact while the other piece reads its own zeros, and its own refill
stays separate.
**Re-gate first:** what each channel's saved shape is on a non-root cable (`fluid_store_at`,
`network_energy_at`, `saved_player`) and whether the fake player's shared record makes a sum wrong
before choosing the player rule.

## Slice 28: the other channels adopted across a join (0.2.26)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.26`.

**Gap line.** The previous `## Next slice`: *"the **other channels' adoption across a join**: the
fluid channel, the energy channel and the simulated player record keep the root model this slice
left them, so a cable joining below a root still strands their copies (the same defect the item
store had)."*

### The re-gate at the pin (measured 2026-12-20, before any code)

| Channel | Saved shape on a cable (read by the pass) | Verdict |
|---|---|---|
| item store | `store`: a list of `{item, count, stack?}` in the cable's own block-entity compound (`store_at` → `store_from_tag`) | adopted since 0.2.25 |
| fluid channel | `fluids`: a list of `{fluid, amount}` (`fluid_store_at`) | **stranded**: read and written on the root only |
| energy channel | `network_energy`: an int FE (`network_energy_at`) | **stranded**: read and written on the root only |
| simulated player record | `player`: a list of `{slot, item, count, stack?}` (`saved_player`) | **stranded**: read and written on the root only |
| who writes them | `set_stores` writes all four on the root every pass; the clear after adoption wrote **only** `store` (`clear_store`) | the defect: a joined cable's other-channel copies were never read again and never cleared |
| the fake player | one fake player per level and UUID (`simulator_player`), so the saved record **mirrors one shared inventory** | the player merge rule: first non-empty, **never a sum** (two mirrors of one player would restore twice) |

### What the slice does

- **`Channels<D>`** (runtime) - everything one cable saves: `items`, `fluids`, `energy`,
  `player`.
- **`Fluids::merge`** - by fluid id, summing, this channel's order first (the fluid mirror of
  `Store::merge`).
- **`adopt_network_channels`** (runtime) - the family rule, replacing `adopt_network_store`:
  given every cable's saved channels, the merged set is the union in position order (the root's
  first), with items and fluids merged by id and energy summed (saturating); the player record is
  the first non-empty one. It answers every non-root holder as the clear list.
- **The pass** (glue) reads all four channels of every walked cable, works on the merged set, and
  after `set_stores` on the root clears every adopted cable's copies with `clear_channels` (all
  four keys, in the same transaction - a failed clear aborts it, so nothing is counted twice).
- **The in-game phases MC4b-MC7** (`tools/e2e.sh`) - on the multi-cable scene: MC4b fills the
  separate network's fluid channel from a cauldron (World Fluid Importer) and its energy channel
  (the energy command on an Energy Interface face); MC5 joins it to the root and asserts both
  lines on the root and on the far cable; MC6 breaks the bridge and asserts the root keeps both
  while the other piece reads its own zeros; MC7 refills the other piece and asserts the two
  networks stay separate.

### Deliberate deviations (channels across a join)

| Upstream | Here | Why |
|---|---|---|
| the channel is a positioned network over the parts' positions | one channel set per network, kept on its root cable | this port's channel model since slice 1 (the 0.2.25 deviation, extended to every channel) |
| the simulated player's channel is `NetworkPlayerInventory`, a view of the channel | a real fake player mirrored in the root's `player` record; across a join the record is taken once | the record is a mirror of one shared fake player: summing two mirrors would restore the same inventory twice |

### Upstream defects fixed

**None found in this slice's path.** The channels' placement is this port's own model; nothing
in the jar is internally inconsistent here.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| A joining cable's fluid channel is adopted, not stranded | **tested** | MC4b (the far cable's own 1000 mB), MC5 (the root reads 1000 mB and so does the far cable), MC6 (the root keeps it); `runtime::tests::a_network_adopts_every_channels_copy_on_its_root` |
| A joining cable's energy channel is adopted, not stranded | **tested** | MC4b (5000 FE on the far cable), MC5 (the root reads 5000 FE), MC6 (the root keeps it) |
| The adopted copies are cleared, so nothing is counted twice | **tested** | MC6 (the other piece reads 0 mB and 0 FE after the split) and MC7 (its refill reads 1000 mB / 2000 FE while the root still reads 1000 / 5000) |
| The simulated player record's merge rule | **tested by the unit rule; no in-game differential** | `a_network_adopts_every_channels_copy_on_its_root` (first non-empty, never summed); the in-game difference is not observable: the pass rewrites the root's mirror every tick while a simulator is on the network, so only a reload in the window before the first pass after a re-root could read a stale copy - and slice 26's PS7 already proves the record itself across a reload |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.26

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50671345382**, head `1e2335c`, 98 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered the run on the default `ubuntu-24.04` runner (GitHub Actions primary; 18 active hosted jobs at prepare, under the 20 limit) |
| RED first | run **50669619535**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, **15 compile errors** all against the new test (`E0422` x4 `Channels`, `E0425` `Channels`/`adopt_network_channels`, `E0433` x6); the e2e job skipped by the `needs: ladder` gate (the earlier run 50668777331 failed at `fmt` - the fix record) |
| Unit tests (hosted) | **98 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-83be70097fab built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): MC4b-MC7 as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **139,376 B**, sha256 `74409353b23262ecb4915985d016e36117ee4251d0c5725c4d776091368214a3`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=6`; all six read-open (`slice-28-visual-verdict.txt`), PNGs deleted |

Visual: screenshots read-open 6 frame(s), sha256 0490b01aea02e982d87a29b79243a2497a0651992a257ed8225a2d7fe0432988, ba149c3a5962b6cf1f3a835b51a03b65d688004fbe962ee192acee10d2e27ec3, 9f42fc38e65374bc97c041f549869e4d61c272005f4601863c5257493e3a6e92, 33ccbacfa85d2023c7e6bdb9eecdcb653c6cb0dc023a9f32c33e5bd175ada305, df8f00fa21f3976467fd93feeca3e2f4b066b2aa6b99df48daec375ff53c0964, c86195b9f599ea34bd0cf28fc0c000f65298e8c07b56aab0e073126f61c32a5c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50671345382 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.26 changelog (for the registry update):** A network of several tunnel cables now shares every
channel, not only the item store. On a join the pass adopts each cable's saved fluid channel (merged
by fluid id), energy channel (summed) and simulated player record (taken once: it mirrors one shared
fake player) onto the network's root and clears the other copies, so a cable joining below the current
root no longer strands them, and a split leaves each piece with its own. Proven in game: a separate
network's cauldron-filled 1000 mB and 5000 FE were read on the joined root (and from the far cable),
after a break the root kept both while the other piece read its own zeros, and its refill stayed
separate (1000 mB / 2000 FE against the root's 1000 / 5000).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** a **broken root cable**: slice 27 recorded *"breaking a cable keeps the network's
contents | the root cable broken | gap (the store drops with it)"* - the store, the fluid and energy
channels and the player record live in the root's block entity, so `setblock air` (or a player
breaking it) destroys them while the rest of the network survives.
**Why it fits `deep`:** the same store and pass, plus a block-break hook: the contents must move to
the surviving network's next root before the root's block entity is gone (`block_drops` /
`block_break` in the pin's surface), and the readout after the break is the asserted behaviour.
**In-game assertion:** two adjacent cables with 8 items imported and a cauldron's 1000 mB in the
network, then `setblock air` on the ROOT: the surviving cable's readout still reads `store ... 8
items` and `fluids ... 1000 mB`, and an exporter on it hands the 8 to a chest; the differential is
the current behaviour (the store reads 0).
**Re-gate first:** the pin's block-break surface (`block_drops`, `block_break` or a destroy hook) and
whether the block entity's data is readable at the break moment, before any code.

## Slice 29: the broken root cable hands its channels to the surviving network (0.2.27)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.27`.

**Gap line.** Slice 27's coverage row: *"The root cable broken | gap (the store drops with it)"* -
the store, the fluid and energy channels and the player record live in the root's block entity, so
breaking the root destroyed them while the rest of the network survived.

### The re-gate at the pin (measured 2026-12-20, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| a block changing, with the removed block entity's data | `Hooks::block_changed_by` (`BlockChangedByEvent { dimension, pos, old, new, cause, old_block_entity }`): *"old_block_entity is the saved data of the block entity the change removes or replaces ... The world already holds new."* | **stamped** |
| does it fire for `/setblock air` | `cmd_setblock` -> `place_state` -> `place_state_written` uses `UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS`, so `pre_remove_side_effects` does **not** fire for the command path; `place_state` stashes the cleared entity for `block_changed_by` (`block_change_cause.rs` `stash_cleared`/`replaced_block_entity`), dispatched from the setBlock funnel (`level_access.rs:69`) before `remove_block_entity` | **fires, with the data** |
| a player break | the same funnel; the entity is still in the world when `observe_block_changed` runs (`horizon-world/src/level/update.rs` `chunk_set_block_state`) | **fires, with the data** |
| matching the capture to the pass's level | the hook has `Dimension` (`Dimension::key() -> LevelKey`, `LevelKey::id()`); the pass has `LevelRef::dimension()` and the stamped `DimensionKey::id(host) -> Option<String>` | **stamped on both sides** |
| the block the change removed | `LevelHost::state_block(state) -> Option<&str>` | **stamped** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/root-break-regate-2026-12-20.txt`](../_shared/evidence/integratedtunnels/root-break-regate-2026-12-20.txt).

### What the slice does

- **`Removed<D>`** (runtime) - a captured channel set: the level's name, the position it was removed
  from and the channels it held.
- **`merge_channels`** (runtime) - the network's one merge rule, now shared by
  `adopt_network_channels` and the new rule: items and fluids by id (summing), energy summed
  (saturating), the player record only when none is there yet (it mirrors one shared fake player).
- **`adopt_removed_channels`** (runtime) - the family rule: a network adopts a captured set when it
  has a cable touching the removed position and the level's name matches; it answers the merged
  channels and the positions taken, so a set is adopted once and only after a committed pass.
  Unit test `a_removed_root_hands_its_channels_to_the_surviving_network` (the adoption, the
  level filter, the no-touch filter, the taken-once rule, and the merge with the network's own set).
- **`channels_of`** (glue) - reads a saved compound with the shapes `set_stores` writes
  (`store_from_tag`, `fluids_from_tag`, `energy_from_tag`, `player_from_tag`; the first two split
  out of the existing readers).
- **`capture_removed_channels`** (glue, `Hooks::block_changed_by`) - when the changed block was this
  cable and the removed block entity held anything, its channels are pushed into the shared queue,
  bounded to 64 sets (a break whose whole network is gone cannot grow it forever).
- **The pass** (glue) drains the captured sets for the level, adopts the ones touching each
  network after the cables' own copies are adopted, and consumes exactly the rescued positions
  once the pass's transaction committed (an aborted pass leaves them for the next tick).
- **The in-game phases BR0-BR2** (`tools/e2e.sh`) - a two-cable network at z=8 with 8 items imported and a cauldron's 1000 mB; the ROOT is `setblock air`; the survivor reads both back; its exporter hands the 8 to a chest.
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/root-break-store.png"`
  after BR2 (the harness now has seven screenshot calls).

### Deliberate deviations (broken root)

| Upstream | Here | Why |
|---|---|---|
| the contents live on the network object, so a cable break never loses them | the channels are saved on the root cable; a break is captured into the mod's queue and adopted by the surviving network on its next pass | this port's channel model since slice 1 (one store per network on its root cable) |
| a split keeps one network's contents | when two surviving pieces both touch the removed root, the first network the pass reaches (the lowest queued position) adopts the set and the other starts empty | one capture, one adopter: handing it to both would duplicate the items. Recorded as a limitation; the allocation is deterministic. |

### Upstream defects fixed

**None found in this slice's path.** The store's placement is this port's own model, and the
command path's skipped side effects are vanilla's design, not a defect - the `block_changed_by`
hook is the surface it leaves.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The root cable broken: the item store survives | **tested** | BR0 (8 on the root), BR1 (the survivor reads 8 after `setblock air` on the root), BR2 (its exporter hands the 8 to a chest); the in-game RED run 50680857998 read 0 |
| The root cable broken: the fluid channel survives | **tested** | BR0 (1000 mB), BR1 (the survivor reads 1000 mB) |
| The root cable broken: the energy channel and the player record survive | **tested by the unit rule; no in-game differential** | `a_removed_root_hands_its_channels_to_the_surviving_network` merges both; BR0's energy is 0 FE (no producer in this scene) and the player record's restore is slice 26's PS7 |
| The captured set is adopted once, only by a touching network, only in its level | **tested** | the same unit test (the level filter, the no-touch filter, the taken-once rule) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.27

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50686550656**, head `4b346c8`, 99 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered the run on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (0.2.26) | run **50680857998**: BR0 passed; `FAIL: BR1 (the surviving cable keeps the store): the network store holds 0 items, expected 8` + `EXIT:1` (run 50676736915 is the scene-fix record: z=12 collided with slice 26's persistence scene, so BR0 itself failed on a pre-existing chest; moved to z=8) |
| RED (unit) | run **50683387060**: `fmt.log` `EXIT:0`, `unit.log` `EXIT:101`, `E0422` cannot find struct `Removed` + 4x `E0425` cannot find function `adopt_removed_channels`, all against the new test; the e2e job skipped by the `needs: ladder` gate |
| Unit tests (hosted) | **99 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-a75e9a96385b built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): BR0 the root held 8 items and 1000 mB; BR1 after `setblock air` on it the survivor at 201,101,8 read `store 1 stack, 8 items` and `fluids 1 stack, 1000 mB`; BR2 the exporter filled the chest at 202 with 8 and the store read 0; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **143,226 B**, sha256 `a0722036af6c9c2bc76c21d92f0ac1c05c3d247ca9c681928dacbf52d062b9fc`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=7`; all seven read-open (`slice-29-visual-verdict.txt`), PNGs deleted |

The compile-fix record is run **50685036172**: `error: type Patch is private` (the new queue methods exposed the port's private patch type), fixed by making `Patch` `pub(crate)`.

Visual: screenshots read-open 7 frame(s), sha256 5f562b5b9ef723ebbf52dcaa61d9d5930d4ad821b939e6dae2fad2bc5ea39468, cfac239f5ab13314e7af1378e1345ed70a79ff8c4854b74b051b275dd6ea460b, 9559ab5c1fbcf815e520658d709c7d62b2152c3ccd8625a387ca9d1c3d02048a, f7c17a50c816b0807031f9ba95cd5063e8bbfc9c4091c8b56ed5a9ea142d14ac, ec1e435d5b96a03358d1c5b5bd2f326cf872abfdaa2e0caca5011c0068200777, 2e24e6f534a17ffa49f72e66dd7160ca85e05ca7e51d14c73754bd9f95768369, 09e54b529b6b4578208668d9ca14a70d3d0018c77b4f40f26281e14d4ffb538b, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50686550656 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.27 changelog (for the registry update):** Breaking a cable that holds a network's channels no
longer loses them. The block's removal is seen while its block entity's saved data is still
readable, and the channels it held - the item store, the fluid and energy channels and the
simulated player record - are handed to the surviving network touching it, which adopts them on its
next pass (merged by the same rule as a rejoin; the player record taken once). Proven in game: a
two-cable network held 8 items and 1000 mB on its root; after `setblock air` on the root the
surviving cable still read `8 items` and `1000 mB`, and its exporter handed the 8 to a chest.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** a **broken cable drops its parts**: breaking a cable destroys the parts on its faces (the
state's part values and the saved `world_<face>`/`filter_<face>` entries) without returning their
items; upstream's `PartHelpers.removePart` drops each part item. `Hooks::block_drops` is present at
the pin and carries the block entity's saved data through the event.
**Why it fits `deep`:** the same block-removal moment as this slice, but the deliverable is the
drop list (the parts as items) and the state/entity read of both part carriers.
**In-game assertion:** place an Item Importer on a cable face, break the cable with a player
(`ctl break` on the block), and `ctl entities` counts one `integratedtunnels:part_importer_item`
item entity (and the cable item); the differential is a cable with no part, which drops only the
cable.
**Re-gate first:** that `block_drops` fires for a player's break at this pin and that the parts are
readable from the event's block entity data (or the block state) at that moment.

## Slice 30: a broken cable drops its parts (0.2.28)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.28`.

**Gap line.** Slice 1's deviation row: *"Parts drop themselves and keep their state on break | the
cable's state properties hold the parts; the carrier drops itself"*, and the `## Next slice`
quoted at dispatch: breaking a cable destroyed the parts on its faces without returning their
items; upstream's `PartHelpers.removePart` drops each part item.

### The re-gate at the pin (measured 2026-12-21, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| `block_drops` fires for a player's break | survival break path `game.rs:4541` `if !creative {` ... `:4560 player_block_dropped(...)` -> `spill.rs:850 block_drops_ready` -> `native_block_drops` | **stamped, survival only** (a creative break never drops) |
| the broken state is readable | `BlockDropsEvent.state` + `LevelHost::state_property(state, key)` (`world/types.rs:1601`) | **stamped** |
| the removed block entity's saved data is readable | `BlockDropsEvent.block_entity` (`exp_drop.rs:41 drop_event_refs`, `:61 broken_generation`) + `LevelHost::block_entity_data` (`world/types.rs:1581`) | **stamped** |
| a drop can be added | `BlockDropsEvent.drops: &mut Vec<ItemDrop>`, `ItemDrop::new(stack, position, velocity, pickup_delay)` | **stamped** |
| the part item key inside the hook | the host is a `LevelHost` only (no `item_key`); `ItemsRegistrar::item_key` (`parts/items.rs:178`) resolved once in `register()` into a port static (precedent `actuallyadditions` `PICKAXE_ITEM.set(r.item_key(...))`) | **available** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/part-drop-regate-2026-12-21.txt`](../_shared/evidence/integratedtunnels/part-drop-regate-2026-12-21.txt).

### What the slice does

- **`broken_cable_part_items`** (runtime) - the family rule: one part item per occupied face,
  in face order, the state's parts and the saved ones alike; empty for a bare cable. Unit test
  `a_broken_cable_drops_every_part_on_it_in_face_order`.
- **`saved_parts_of`** (glue) - the block entity compound read split out of `saved_parts`, so the
  drop hook reads the same `world_<face>` entries the pass does.
- **`remember_part_items`** (glue, registration) - every part's item key resolved once from
  `Registrar::item_key` (the `block_drops` host is a level and cannot resolve item ids).
- **`drop_cable_parts`** (glue, `Hooks::block_drops`) - when the broken state is this cable, the
  state's `part_<face>` values and the held block entity's saved parts are merged (the state
  wins) and each part item is pushed into the event's drop list at the block centre.
- **The in-game phases DB0-DB1** (`tools/e2e.sh`) - a survival break of a cable carrying a state
  part (Item Importer on `up`) and a saved part (World Item Importer on `north`) leaves one item
  entity of each part plus the cable; the differential cable with no part adds only a cable.
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/broken-cable-parts.png"`
  after DB1 (the harness now has eight screenshot calls).

### Deliberate deviations (part drops)

| Upstream | Here | Why |
|---|---|---|
| the part item carries its state (aspects, filter, priority) when dropped | the part items are plain: a filtering interface's saved filter is not carried on the returned item | the part items carry no state anywhere in this port (slice 12's recorded deviation) |
| a creative player's part removal drops nothing (`dropMainElement = false`) | no creative rule is added | a creative break never fires `block_drops` at this pin (the game's own `if !creative` gate), so there is nothing to decide |

### Upstream defects fixed

**None found in this slice's path.** The drop rule is upstream's own main element per part; no
id/unit/off-by-one mismatch was found.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| A broken cable drops each state part's item | **tested** | DB0: the break reply `{"drops":{"integratedtunnels:part_importer_item":1,...,"integratedtunnels:tunnel_cable":1}}` and one item entity on the ground; `a_broken_cable_drops_every_part_on_it_in_face_order` |
| A broken cable drops each block-entity-saved part's item | **tested** | DB0 (`world_north=importer_world_item` read from the held block entity; `part_importer_world_item` dropped and counted); the same unit test |
| A cable with no part drops only the cable | **tested** | DB1: the break reply names only `integratedtunnels:tunnel_cable`, the part counts stay 1, the cable count is 2 |
| The part's saved filter travels with the dropped item | **not ported** | the part items carry no state (slice 12's deviation) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.28

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50726472953**, head `ed75527`, 100 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered the run on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (0.2.27 harness-only) | run **50716072334**: the cable broke (90 ticks) and the reply read `"drops":{"integratedtunnels:tunnel_cable":1}` with `part_up=importer_item` in `block_before` - both parts destroyed; `FAIL: DB0: the break reply does not name the importer item` + `EXIT:1`. Run 50712816321 is the scene-fix record: the MC chest at [200,102,6] stood in the line of sight from z=7.5, so the stand moved to z=0.5 |
| RED (unit) | run **50722025277**: `unit.log` `EXIT:101`, 3x `E0425: cannot find function broken_cable_part_items` (all in the new test); `fmt.log` `EXIT:0`; e2e skipped by the `needs: ladder` gate |
| fmt fix record | run **50725502508**: `fmt.log` `EXIT:1` with 3 rustfmt diffs (two import wraps and one method chain) - applied verbatim, no behaviour change |
| Unit tests (hosted) | **100 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-e64edab19e25 built and selected for its instance.`, `EXIT:0` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB0 the survival break of the cable carrying `up=importer_item` and a saved `north=importer_world_item` replied `{"drops":{"integratedtunnels:part_importer_item":1,"integratedtunnels:part_importer_world_item":1,"integratedtunnels:tunnel_cable":1},"picked_up":{},"items_left_on_ground":3}`; DB1 the bare cable replied `{"drops":{"integratedtunnels:tunnel_cable":1}}` and the part counts stayed 1 with 2 cables; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **145,289 B**, sha256 `fb10447f3f92eaa0884d607d77f06651e2215aa1d057229a06c3d5284576dbc4`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=8`; all eight read-open (`slice-30-visual-verdict.txt`), PNGs deleted |

Visual: screenshots read-open 8 frame(s), sha256 aeb77b80a97b619e83df38ba60dca0ddaa85ae2ed1a477bec8d874dbe3e033d0, a927f95ffd713ce5e311ad4c9035acf4ca4db3156e7dfa2852041000271ed6bd, 48f87fd5df3081dbac63eefb557be1b2b40f16f5218233a30cffeae4a38e6a21, bccc1cd98b054cf06e073e90c60737975ddacf0818632ea9cc3eccc0c350e205, 398a751e90b093d5a6c177a087c84c68a813ab79429fd915c1547582681f8b0a, 5bc2760f29bb7bdc2abfa4b1a4b6f26ae173a432f46526696609fc9fc3616602, 4c401b1666ecbfe7afee30a8a41cc3bc627af22d3afa85ae22c83913301fe61e, 2077e9e1827ca99ba82139499e57f041bee5d310b27992525c335b14f489e032, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50726472953 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.28 changelog (for the registry update):** Breaking a cable now drops every part on it as its
item - the parts held in its block state and the ones saved in its block entity alike - beside the
cable's own drop. A cable with no part drops only the cable, and a creative break drops nothing (the
game's own rule). 

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **World Block Exporter's tool rule**: a block placed back from the store is placed as
the fake player with no held tool, while upstream's `ExtendedFakePlayer` holds the part's configured
item (a machine's pickaxe). On a block whose placement state depends on the held stack (a slab's
half, stairs' facing), the placed state is the default one today.
**Why it fits `deep`:** the same world-part moment, with the placement's state selection and the
player's held stack.
**In-game assertion:** place a World Block Exporter with an oak stairs item in the store, `ctl
command "execute in minecraft:the_end run setblock <x> <y> <z> integratedtunnels:tunnel_cable"`,
read the placed block with `ctl block`, and assert its `facing`/`half` matches what a player holding
the stack would place; the differential is the same export with an empty hand (the default state).
**Re-gate first:** that `PlayerRef` exposes a held-stack write (or that `place_block` takes a stack),
and that `block_placement_state` is stamped for the exporter's position.

## Slice 31: the World Block Exporter's placement-state re-gate (blocked, evidence-only, 0.2.28 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.28`
(unchanged: the slice changes no product bytes).

**Gap line.** The previous `## Next slice`: *"the **World Block Exporter's tool rule**: a block placed
back from the store is placed as the fake player with no held tool ... On a block whose placement
state depends on the held stack (a slab's half, stairs' facing), the placed state is the default one
today. ... Re-gate first: that `PlayerRef` exposes a held-stack write (or that `place_block` takes a
stack), and that `block_placement_state` is stamped for the exporter's position."*

### The surface gate at the pin (measured 2026-12-21, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| `block_placement_state` | 0 hits in the SDK (`grep -rn "block_placement_state" ports/_shared/sdk/7ec3f5b/crates --include=*.rs`) | **absent** |
| the placement-state hook | `BlockPart::state_for_placement` (`mod_api_generated.rs:9702`), dispatched only to parts attached to the placed block (`:12562`, `block_value(state)`); the port's only part is on its own `integratedtunnels:tunnel_cable` (`src/lib.rs:56`) | **not reachable for a vanilla block** |
| a placement-state helper | `HostBlockStates` (`block_states.rs:116-224`) has no such method; `PlacementContext` (`world/snapshots.rs:9`) is data only, consumed by that hook | **absent** |
| a held-stack write on `PlayerRef` | `set_inventory_slot` (`mod_api_generated_host.rs:5549`), `set_selected_slot` (`:5343`), read back with `inventory_slot`/`selected_slot` (`:4523`/`:4614`) | **stamped** (composed) |
| `place_block` taking a stack | `PlayerRef::place_block(host, level, pos, state, update_neighbour_shapes)` (`:5535`); its `setPlacedBy` runs `set_placed_by_state(level, ticks, at, state)` with no stack and no player (`native_player_place.rs:66`) | **not stamped** (state only) |
| the real placement path | `LevelRef::use_item_on_block(host, pos, item, face)` (`:3023`) runs `PlayerAction::UseOn` with the stack in hand (`native_level_use_item.rs:74-88`) | **stamped, but refused where the exporter runs** |

The last row is the decisive one: `use_item_on_block` goes through `player_perform_action_scoped`,
and `fake_action_actor` refuses with `ActionRefused::Busy` while a transaction is open
(`native_server.rs:696-700`, `!self.transactions.is_empty()`). The exporter runs inside the
network pass's transaction (`cable.rs:2150`, call at `:2285`), so the one path that computes
`getStateForPlacement` from the held stack answers `Fail` there. Running it outside would split the
block write from the store write (duplication or loss when the store write is refused) - an invented
workaround, not a supported route.

Verdict: **`blocked(block_placement_state)`**. The held-stack half exists, but no stamped surface
consumes it for a placement's state, and the only real-placement path cannot run in the pass's
transaction. No product bytes changed and no workaround was added.

### Evidence

[`ports/_shared/evidence/integratedtunnels/placement-state-regate-2026-12-21.txt`](../_shared/evidence/integratedtunnels/placement-state-regate-2026-12-21.txt)
holds the exact commands and their output (the zero-hit greps, the hook and its dispatch filter, the
`HostBlockStates` method list, `place_block` and its `setPlacedBy`, the held-stack methods, the use
path, the `Busy` refusal and the pass transaction lines).

### Coverage

| Family (jar) | State | Proof |
|---|---|---|
| The World Block Exporter's placement state (context/held-stack selection) | **blocked(block_placement_state)** | the re-gate above: no state-selection surface reachable from the pass |
| The World Block Exporter's default-state placement (as shipped) | **tested** | slice 6's e2e B3/B4 on 0.2.7 and every later run, unchanged |
| The held-stack write on the fake player | **stamped, unused** | `set_inventory_slot` + `set_selected_slot`; `place_block` ignores the hand |

### Package

No re-cut: the delivered package stays `integratedtunnels.hmod` 145,289 B, sha256
`fb10447f3f92eaa0884d607d77f06651e2215aa1d057229a06c3d5284576dbc4`, manifest 0.2.28. It is not on the
registry `main` yet (main head 0.2.25; open PR #3439 carries 0.2.26/0.2.27) - publishing stays the
orchestrator's.

### Upstream defects fixed

**None in this slice's path** (no code changed).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(block_placement_state): no in-game leg ran for this evidence-only re-gate), no frames, no visual claim
CI: backend=none (no CI dispatch: evidence-only slice, no code changed, no pipeline run); no other backend tried

## Next slice

**Family:** the **dropped part item carries its saved state**: a part dropped from a broken cable
currently comes back plain, so a filtering interface's saved filter is lost (the slice-30 coverage row
*"The part's saved filter travels with the dropped item | not ported"*). Upstream's part item carries
its part state; the pin has item components and `block_drops` already builds the drop list.
**Why it fits `deep`:** the same part-carrier read (block state + block entity saved data) twice - on
the drop and on the placement - with the filter's NBT travelling between them.
**In-game assertion:** set a filter on a Filtering Item Interface (`/integratedtunnels filter <pos>
<face> minecraft:cobblestone`), break the cable in survival, pick the dropped part item up, place it on
another cable's face, and `/integratedtunnels info` reads the filter back; the differential is a
freshly given part item, whose filter reads none.
**Re-gate first:** that the filter is written into a component the placement path can read back
(`minecraft:custom_data` in the item component schema), and that the harness can pick up and re-place
the dropped item.

## Slice 32: the dropped part item carries its saved filter (0.2.29)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.29`.

**Gap line.** Slice 30's coverage row: *"The part's saved filter travels with the dropped item |
not ported | the part items carry no state (slice 12's deviation)"*, and the `## Next slice`
quoted at dispatch: a part dropped from a broken cable comes back plain, so a Filtering Item
Interface's saved filter is lost; upstream's part item carries its part state.

### The re-gate at the pin (measured 2026-12-21, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the filter is saved beside the part | this port's own block-entity keys `filter_<face>` (an id) and `filter_min_<face>`/`filter_max_<face>` (a range), read by `filter_at`/`saved_energy_filter` | **port-carried** |
| the broken block entity's saved data is readable in the drop | `BlockDropsEvent.block_entity` + `LevelHost::block_entity_data` (proven by slice 30's `world_<face>` read) | **stamped** |
| a stack component can be written and read | `ItemStack::{get,set,components,set_components}` (`item_stack.rs:324`,`:338`,`:401`,`:454`) and `Components::as_nbt` (`:32`) | **stamped** |
| `minecraft:custom_data` keeps a nested compound as given | `RAW_NBT` (`content/resource.rs:385-392`): custom data compares type for type, not through a codec | **stamped** |
| the placement path sees the held stack's components | `RightClickBlockEvent.click.stack: Option<&ItemStack>` (`src/lib.rs:112`), the full stack in hand | **stamped** |
| a picked-up drop keeps its components | the item entity carries the drop's `ItemStack` (`item/types.rs:195`); the pickup moves the whole stack; `horizon-ctl inventory` prints each stack's `components` SNBT (`agent/mod.rs:432-434`) | **stamped** |
| the harness can pick up and re-place | `ctl break` mines the block and reports `picked_up` as an inventory delta (`agent/mod.rs:2369`); `/item replace entity @s hotbar.0 from entity @s <slot>` moves a whole stack (`items.rs:115-118` slot table; its own tests move `stick[custom_data={{audit:7}}]`); `ctl interact` right-clicks the held stack | **stamped** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/part-state-regate-2026-12-21.txt`](../_shared/evidence/integratedtunnels/part-state-regate-2026-12-21.txt).

### What the slice does

- **`PartState` + `part_state`/`restored_filter`/`restored_energy_filter`** (runtime) - the family
  rule: a part hands its item only the filter that belongs to it (an id for the item and fluid
  filtering interfaces, a range for the energy one), and a placement takes it back only on the
  part that carried it. Unit tests
  `a_dropped_part_carries_its_saved_filter_and_only_its_own_kind` and
  `a_broken_cable_names_every_part_with_its_face_in_order`.
- **`broken_cable_parts`** (runtime) - the face-aware drop list `broken_cable_part_items` now
  delegates to.
- **`filter_of`/`energy_filter_of`** (glue) - the compound read split out of `filter_at` and
  `saved_energy_filter`, so the drop reads the same keys the pass does.
- **`carried_state_tag`/`state_from_tag`/`carried_state_of`/`part_stack`** (glue) - the part state
  in `minecraft:custom_data` under `integratedtunnels`, written on the dropped stack and read back
  from the held one; a foreign or malformed compound reads as no state. Unit test
  `a_part_state_round_trips_through_its_custom_data` (it caught the writer/reader mismatch on its
  first run: run 50759039136, `102 passed; 1 failed`).
- **`drop_cable_parts`** (glue) - each part's drop carries the filter saved on its face.
- **`place_part_from_item`** (glue) - the filter (and range) a part restores comes from the held
  stack; a plain item restores none.
- **The in-game phases DB2-DB3** (`tools/e2e.sh`) - a survival break of a cable carrying a
  filtered item interface and a ranged energy interface; the items picked up and placed on
  another cable; the readout names `west=minecraft:cobblestone` and `east=100..200`; a freshly
  given item restores none (the differential). The scene sits at z=2 and clears its volume first
  (the first attempt at z=6 collided with the MC scene's cauldron at a stand position and the aim
  ray failed: run 50762243455).
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/part-state-carrier.png"`
  after DB3 (the harness now has nine screenshot calls).

### Deliberate deviations (part state)

| Upstream | Here | Why |
|---|---|---|
| the removed (sneak-click) part item also carries its state | the sneak-click return is still a plain item | this slice's family is the cable break's drop; the carrier exists now, so the removal path can adopt it at its next touch |
| the part item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | this port has no aspect layer; the player simulator's inventory is the network's saved player record, not a filter |

### Upstream defects fixed

**None found in this slice's path.** The filter is written and read through the same keys on both
sides; no id/unit/off-by-one mismatch was found.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The part's saved filter travels with the dropped item | **tested** | DB2: the picked-up items carried `integratedtunnels`/`filter_min` components and the readout on the placement cable named `west=minecraft:cobblestone,east=100..200`; `a_dropped_part_carries_its_saved_filter_and_only_its_own_kind` |
| A freshly given part item restores no filter | **tested** | DB3: the readout had no filters line; `a_part_state_round_trips_through_its_custom_data` |
| The removed (sneak-click) part item carries its state | **not ported** | the deviation above (slice 12's path, unchanged) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.29

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50766988946**, head `063302a`, 103 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered the run on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (0.2.28 package, new harness) | run **50738392517**: ladder green; e2e `FAIL: DB2: the picked-up filtering item interface carries no filter 'minecraft:cobblestone'` + `EXIT:1` - the old package's drops came back plain |
| fmt-fix record | run **50746557325**: `fmt.log` `EXIT:1` (one long line in the new runtime test) |
| RED (unit) | run **50749969933**: `fmt.log` `EXIT:0`; `unit.log` `EXIT:101`, 34 errors, all `E0425`/`E0433` in the new tests (runtime.rs:2118-2184, cable.rs:3816-3823); e2e skipped by the `needs: ladder` gate |
| fmt-fix record | run **50756420094**: `fmt.log` `EXIT:1` (five rustfmt diffs in the new cable.rs glue) |
| RED (the new glue test against the first implementation) | run **50759039136**: `fmt.log` `EXIT:0`; `unit.log` `102 passed; 1 failed` - `a_part_state_round_trips_through_its_custom_data` (the writer emitted the inner compound, the reader expected the wrapped one) |
| scene-fix record | run **50762243455**: ladder green (103 tests, clippy 0 warnings), package deployed; e2e `FAIL: DB2: cannot aim at the placement cable's west face` + `EXIT:1` (the stand position sat in the MC scene's water cauldron) |
| Unit tests (hosted) | **103 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-95917210e1bc built and selected for its instance.` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB2's break replied `{"drops":{"integratedtunnels:part_interface_filter_energy":1,"integratedtunnels:part_interface_filter_item":1,"integratedtunnels:tunnel_cable":1},"picked_up":{"integratedtunnels:part_interface_filter_energy":1,"integratedtunnels:part_interface_filter_item":1,"integratedtunnels:tunnel_cable":1},"items_left_on_ground":0}` and the readout on the placement cable named `filters west=minecraft:cobblestone,east=100..200`; DB3's fresh item named no filters line; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,192 B**, sha256 `94cbb4e11f54bccb25bd922a1bc6388826e73750a87a68637eb17f1d74aa3518`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=9`; all nine read-open (`slice-32-visual-verdict.txt`), PNGs deleted |

Visual: screenshots read-open 9 frame(s), sha256 701f1ac51357d6c88fd0b7bbf5274210c324c7b65e11274be05997e39fcaee58, 7f22c284e835d5b0cebe196432019d069716d0a89e4c550829cf1454631ac2a8, 144a101630192dcad8502ec8067ff23e272fea262c30f98fa8abbb41cee19d6b, 4cdaef4fe75865457cf6ce2a97357c465ad200f48b8a9d1bd78d0f3d40f6d3a6, 7afc46758d9ff321038097d80f23cdaaf1c295baf079d89fe36c5a25107ef038, e320535d70273ee7859d5629c1f5227edd660a4e9ee94caab8c60513dd5bb42e, 8eaca54bff0ee848084378c71844b16b9ed7e10363af6435b715392a934731bd, f1bfdb42d7a06f7c08cca18e4653eae7395bdae523dff34266582aae74cf6a86, d3c12f16d6372ceac3e39740de961d0478454d7293f0be85a02feb4075ef1aeb, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50766988946 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.29 changelog (for the registry update):** A dropped part item now carries its saved filter -
the filter id of a filtering item or fluid interface, or the min/max range of a filtering energy
interface - in its custom data, so picking it up after a cable break and placing it on another
cable restores the filter on the new face. A plain part item restores no filter.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **removed part's item carries its saved state**: a part taken off a face by the
sneak-click return path still comes back plain and clears the face's filter, while slice 32's
carrier now exists on the break path and the same `PartState` NBT can travel through
`return_part_to_player` (slice 12's deviation row: *"the removed item carries the part's state
(`saveState = true`) | the part item comes back plain and the face's filter is cleared"*).
**Why it fits `deep`:** the same part-carrier read once more, on the removal path instead of the
break.
**In-game assertion:** set a filter on a Filtering Item Interface (`/integratedtunnels filter <pos>
<face> minecraft:cobblestone`), sneak-click the face with an empty hand, read the returned stack's
`components` in `ctl inventory`, place it on another cable's face, and `/integratedtunnels info`
reads the filter back; the differential is a freshly given part item, whose filter reads none.
**Re-gate first:** that the returned stack is the hotbar/main slot the inventory readout names
(it goes through `ItemPlace`, so it can land in any free slot), and that the sneak-click path can
read the filter before it clears it.

## Slice 33: the removed part's item carries its saved state (0.2.30)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`.

**Gap line.** Slice 32's coverage row: *"The removed (sneak-click) part item carries its state |
not ported | the deviation above (slice 12's path, unchanged)"*, and the `## Next slice` quoted at
dispatch: a part taken off a face by the sneak-click return path still comes back plain, while
slice 32's carrier exists on the break path and the same `PartState` NBT can travel through
`return_part_to_player`.

### The re-gate at the pin (measured 2026-12-21, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| where the returned stack lands | `ItemPlace::PlayerSlot`, slots 0..36 (0..9 hotbar, `ItemAccess.forPlayerSlot`), inserted through `ItemsBackendMut::game_insert` (`host/items.rs:470`); the harness reads it back by scanning `ctl inventory`'s hotbar/main slots (`part_slot`) | **stamped** (any free slot, never a fixed one) |
| the stack's components are readable | `ctl inventory` prints each stack's `components` SNBT (`agent/mod.rs:432-434`) | **stamped** |
| the sneak gesture | `PlayerRef::is_secondary_use_active` (`mod_api_generated_host.rs:4694`); `ctl interact … --sneak` (docs/horizon-ctl-commands.md:69) | **stamped** |
| the filter is readable before it is cleared | `BlockEntityRef::data` is a read (`mod_api_generated_host.rs:50`), `merge_data` the write (`:87`); the filter keys are this port's own (`filter_<face>`, `filter_min_<face>`/`filter_max_<face>`) | **stamped** (plain call order) |
| the carried stack moves to the hand | `/item replace entity @s hotbar.N from entity @s <slot>` (`items.rs:115-118`) | **stamped** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/removal-state-regate-2026-12-21.txt`](../_shared/evidence/integratedtunnels/removal-state-regate-2026-12-21.txt).

### What the slice does

- **`removal_state`** (glue) - the part state read from the compound saved beside the part on
  its face, through the same `part_state` rule the drop uses; a part that owns no filter gets an
  empty state even when a filter sits beside it.
- **`remove_part_from_face`** - reads that state **before** clearing anything, then clears the
  part and its saved filter (id and range for every part kind: before this slice the filtering
  interfaces kept their filter on the face, which contradicted slice 12's recorded deviation and
  upstream's `onRemovingPositionFromNetwork`), and hands the item to the return path.
- **`return_part_to_player`** - builds the returned stack through `part_stack`, so the
  `minecraft:custom_data` carrier travels with it (a plain part is still a plain stack).
- **Unit test `a_removed_part_carries_the_filter_saved_beside_it`** - the id goes to the item and
  fluid filtering interfaces, the range to the energy one, none to a part that owns none, and a
  cleared (`none`) filter reads as none.
- **The in-game phase DB4** (`tools/e2e.sh`) - a filtered item interface and a ranged energy
  interface are set on two faces, removed by an empty-hand sneak click, the returned items are
  read in `ctl inventory`, the faces are asserted clean, the carried item is placed on another
  cable through the real click and the filter reads back there; a freshly given item on the same
  cable restores none (the differential).
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/removal-state-carrier.png"`
  after DB4 (the harness now has ten screenshot calls).

### Deliberate deviations (removal state)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | this port has no aspect layer; the player simulator's inventory is the network's saved player record, not a filter |
| a wrench-tagged item in a sneak click removes the part | an empty-hand sneak click | slice 12's deviation, kept: no wrench item exists in this pack |

### Upstream defects fixed

**None found in this slice's path.** The state is written and read through the same keys on both
sides, and the clear-after-read is upstream's own order (`saveState` on the item, the position
and filter removed from the network).

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The removed (sneak-click) part item carries its state | **tested** | DB4: the returned item carried `minecraft:cobblestone` in its components and the energy one its `filter_min`; the readout on the placement cable named `filters west=minecraft:cobblestone`; `a_removed_part_carries_the_filter_saved_beside_it` |
| The removed part's face is left clean | **tested** | DB4: after the first removal `west=none` with only `filters north=100..200` (the mounted energy part's own), after the second no filters line at all |
| A freshly given part item restores no filter (the differential) | **tested** | DB4's east face: `east=interface_filter_item`, no `east=` in the filters line |
| The removed energy interface's range restores in game | **not ported** | DB4 carries it and DB2 restores it on the break path; the removal path's restore of the range is unit-covered only - proposed as the next slice |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50810086713**, head `98fb63c`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50810086713 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| RED (unit) | run **50773657753**: `fmt.log` `EXIT:0`; `unit.log` `EXIT:101`, 4x `E0425: cannot find function removal_state` (all in the new test); e2e skipped by the `needs: ladder` gate |
| fmt-fix record | run **50778288379**: `fmt.log` `EXIT:1` (one signature wrap); applied verbatim, no behaviour change |
| In-game fix records | run **50781098869**: attempt 1 failed at the existing DB0 (`no face of block [200,101,4] is visible from here`, the known aim flake), attempt 2 reached DB4 and failed on the harness assertion that read the whole filters line empty while the energy interface was still mounted (`filters north=100..200`); run **50801375712**: DB4's placement step cleared `hotbar.0` while it held the returned item, so nothing was placed |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB4's first removal left `parts …west=none…` and `filters north=100..200`, the second left every face `none` with no filters line; the carried item placed on another cable read `filters west=minecraft:cobblestone`, and a freshly given item on its east face added no filter; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=10`; all ten read-open (`slice-33-visual-verdict.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 10 frame(s), sha256 2819834b30028e3c8f67019e73a043cb5288d48150beef4026db98f22f818e40, 661d23f88917ba6e5f14575ae1d8db98667ab65aa1e15e3e46389e1a845f2642, 00d068559e6e90dc49e62850cb1ef92803c66c58e6d0ba1ff3bef34a9440767f, 8a4a069214b0c7267cd462c4fe78179df09509bff2c7dc8c321c4d968b885078, 29d94b7e51972a6a1d867127384a39ca6a410c9664c521e420d6a68bf719af84, 74253a9ab02f57e3b4da95271b3154c32a055b1403c72f9f80ed682f364afbfc, a2c63d6bf423df8b9c211f105ec9a9cbf1a4b88f19b69dc0560ae0936a631e6a, 5f5eb2fd1525b0cc63fb57caeb231e20d5014515964f5770bfa24f48bcc3eae1, f46faa00a7f61f4aff609cc45a9f3bc8e1578bec01fbb591a68404fe6fdc4258, e8dee187e4b15a335840786135ca1c322650685cf2f35c479905ee7939c3cb5d, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50810086713 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog (for the registry update):** A part taken off a cable face by a sneak click now
returns its item carrying the saved filter - the filter id of a filtering item or fluid
interface, or the min/max range of a filtering energy interface - in its custom data, and the
face is left clean, so placing the item on another cable restores the filter there. A plain part
item restores no filter.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **removed energy interface's range restores in game**: DB4 carries the range on
the returned item and asserts it in the inventory, and DB2 restores it after a cable break, but
the removal path's re-placement of the range has no in-game assertion yet (this slice's coverage
row *"The removed energy interface's range restores in game | not ported"*).
**Why it fits `deep`:** the same part-carrier moment, the one sub-kind left unproven in game.
**In-game assertion:** set `100:200` on a Filtering Energy Interface, sneak-click it off, move the
returned item to the hand, place it on another cable's face, and `/integratedtunnels info` reads
`filters <face>=100..200`; the differential is a freshly given energy interface item, whose range
reads none.
**Re-gate first:** that the energy handler's face target exists on the placement cable (the
readout prints the range from the saved keys whether or not a target does), and that the returned
stack's `filter_min`/`filter_max` components survive `/item replace` between slots.

## Slice 34: the removed energy interface's range restores in game (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 33's coverage row: *"The removed energy interface's range restores in game |
not ported | DB4 carries it and DB2 restores it on the break path; the removal path's restore of
the range is unit-covered only - proposed as the next slice"*, and the `## Next slice` quoted at
dispatch.

### The re-gate at the pin (measured 2026-12-21, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the filters line proves only saved keys | `saved_energy_filter` reads `filter_min_<face>`/`filter_max_<face>` (`cable.rs:487`), the readout prints them without asking for a target (`cable.rs:2829-2837`); `status_with_targets` is the only target check: a target-channel part facing none is `Error` (`runtime.rs:1351-1366`) | **measured** (the phase asserts the status on a cable holding only the interface, and gives the face a real target after the click) |
| the face target | `energy_container` -> `level.capability(&ENERGY, neighbours(cable)[face], touching_side)`; the `tunnel_cable` block entity registers `ENERGY` (`lib.rs:95`) | **stamped** |
| the returned stack's `filter_min`/`filter_max` survive `/item replace` between slots | `/item replace … hotbar.N / inventory.N` moves the whole stack (`items.rs:115-118`); `ctl inventory` prints each stack's components (`agent/mod.rs:432-434`); DB2 already restored `east=100..200` after such a move (run 50810086713) | **stamped / measured** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/energy-removal-regate-2026-12-21.txt`](../_shared/evidence/integratedtunnels/energy-removal-regate-2026-12-21.txt).

### What the slice does

- **The in-game phase DB5** (`tools/e2e.sh`) - the energy interface removed in DB4 is moved to the
  hand through `/item replace` (its `filter_min:100`/`filter_max:200` asserted on `hotbar.0`
  afterwards: `{"minecraft:custom_data":{integratedtunnels:{filter_max:200,filter_min:100,part:"interface_filter_energy"}}}`),
  placed on another cable's south face through the real click, and the readout names
  `south=interface_filter_energy` and `filters south=100..200`. A neighbour cable is then placed
  where the player stood and its 5000 FE terminal charged: the restored range keeps it blocked
  (`status inactive`, channel `0 FE`, terminal `5000 FE`), and clearing the range drains the same
  terminal into the channel (`energy 5000 FE`, `status active`, terminal `0 FE`) - the restored
  range is operative, not just printed. A freshly given energy interface restores no range (the
  differential).
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/energy-removal-restore.png"`
  after DB5 (the harness now has eleven screenshot calls).
- **No product code changed.** The family rule (`part_state`/`restored_energy_filter`, slice 33) was
  already implemented and unit-tested (`a_removed_part_carries_the_filter_saved_beside_it`,
  `a_part_state_round_trips_through_its_custom_data`); this slice adds the in-game leg only.

### Deliberate deviations (energy removal)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |

### Upstream defects fixed

**None found in this slice's path.** The range is written and read through the same keys on both
sides, and the in-game leg (blocked under the restored range, drained after the clear) found no
inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The removed energy interface's range restores in game | **tested** | DB5: `filters south=100..200` after the click placement; the 5000 FE terminal stayed put under it (`status inactive`, channel 0) and drained after the clear (`energy 5000 FE`, `status active`); a fresh energy interface restored none |
| The removed part's item carries its saved state | **tested** | slice 33's DB4, unchanged |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 50823877864)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50823877864**, head `1d713d3`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50823877864 on the default `ubuntu-24.04` runner (GitHub Actions primary; `gh-slice.sh route` at the time: GH queued fallback - Cloudflare platform-ineligible, Sengi credits-exhausted, Groundbox quota-exhausted, Circle token invalid) |
| New in-game assertion, first run | run **50823877864**: DB5 green on its first run - no red run exists for it, because the family rule was already product code (slice 33's red 50773657753 -> green 50810086713 proved it at the unit level); the assertion's fail-capability is the phase's own differential (a fresh item restores none) and the operative check (the 5000 FE terminal stays put only under 100..200) |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB5's readout `filters south=100..200`, then `status inactive` with `energy 0 FE` while the faced terminal read `5000 FE`, then `energy 5000 FE` + `status active` after the clear, and a fresh energy interface restored none; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=11`; all eleven read-open (`slice-34-visual-verdict.txt`), PNGs deleted |

Visual: screenshots read-open 11 frame(s), sha256 1cda3f6176f1f7840f085df26c27cce10c1ea8932cd088624ff85dba23c526bd, f3693fce3757bd532ae72fce85c0114e44c57aa3ded80fe602ed7b4e76527d2c, 6b4f17362d46acf09399ac23bf6294dc41f2dc530ee4a665ded1245c032fae7a, fa2def5dd0e72a1a23837afd3c35fc1ac8686db4bfa2d1f18d05e94153fe1256, 441cd7e0dff7255cc962e45bb9cbef5e0e81c1cdcfe5ff5395b125b050d55db4, 2efa1e793d877ccd0be9dfc3bcea79891ce3d2c7120f42b23bd341d73f610987, a9e02e71b6a108647e90879e0f38a61f79695d6a189df1d4a6651b99a469d4e4, 164efddc4a658a997d95657866dd772fea1937a85554479850008fdb60f6b9c9, 58ce29a4c48f158c2636ba792d4f3d498093b900676749cd6c6a9e07b890b9ec, 591b36aba6ec688925465cbac067ab58aea371c1023884de06984ca62a8ce1ab, 1de9bdbfc6e482b4968faea86c80210bbf4b34e6b44257e0163c15e120b8a7c0, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50823877864 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **removed Filtering Fluid Interface's saved filter restores in game** - the same
`PartState` carrier, third variant: the fluid filtering interface's filter is an id saved beside
the part, but no in-game leg has carried or restored it yet (DB2/DB4 covered the item and energy
variants only).
**Why it fits `deep`:** the same part-carrier moment on the fluid channel's filtering interface,
read through the same keys.
**In-game assertion:** set a fluid filter on a Filtering Fluid Interface
(`/integratedtunnels filter <pos> <face> minecraft:water`), sneak-click it off, move the returned
item to the hand, place it on another cable's face, and `/integratedtunnels info` reads
`filters <face>=minecraft:water`; the differential is a freshly given fluid interface item, whose
filter reads none.
**Re-gate first:** that the returned stack's `filter` component survives `/item replace` (the item
variant proved it, the fluid variant is the same carrier), and that the placement face can be given
a `FLUIDS` target (a cauldron) so the interface's status is not `error` when asserted.

## Slice 35: the removed Filtering Fluid Interface's filter restores in game (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 34's `## Next slice`: *"the **removed Filtering Fluid Interface's saved filter
restores in game** - the same `PartState` carrier, third variant: the fluid filtering interface's
filter is an id saved beside the part, but no in-game leg has carried or restored it yet (DB2/DB4
covered the item and energy variants only)"*.

### The re-gate at the pin (measured 2026-12-21, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the returned stack's `filter` component survives `/item replace` | `/item replace entity @s hotbar.N from entity @s <slot>` moves the whole stack (`items.rs:115-118`); `ctl inventory` prints each stack's `components` SNBT (`agent/mod.rs:432-434`); DB2's item filter and DB5's `filter_min`/`filter_max` already survived such a move (runs 50810086713, 50823877864) | **stamped / measured** (the same `minecraft:custom_data` carrier for the fluid id) |
| the placement face can be given a `FLUIDS` target | the cauldron is registered for the fluid capability (`horizon-mod-vocab/src/block/cauldron_fluid_content.rs`); this port's cauldron phases (I/J/K, WF*, IF*, FFF*) already answer `FLUIDS` in game | **stamped** (the phase asserts `status error` without it and `inactive` with it) |
| the fluid filter is the same carrier | `part_state` accepts `Part::InterfaceFilterFluid` (`runtime.rs:1405`), `restored_filter` the same (`:1416`); `removal_state`/`filter_of` share the `filter_<face>` key with the block-entity read | **port-carried** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/fluid-removal-regate-2026-12-21.txt`](../_shared/evidence/integratedtunnels/fluid-removal-regate-2026-12-21.txt).

### What the slice does

- **The in-game phase DB6** (`tools/e2e.sh`) - a Filtering Fluid Interface on a cable's west face
  gets `minecraft:water` through `/integratedtunnels filter`; a survival empty-hand sneak click
  removes it; the face reads `none` with no filter; the returned item carries `minecraft:water` in
  its `minecraft:custom_data` (`integratedtunnels:{filter:"minecraft:water",part:"interface_filter_fluid"}`)
  and the same component is asserted on the hand after `/item replace` (the re-gate). The item is
  placed on another cable's west face through the real click: the readout names
  `filters west=minecraft:water` and `status error` while the face is air, then a water cauldron on
  that face turns it `inactive` (a target exists and nothing moves). The differential is a freshly
  given fluid interface on the east face, which adds no `east=` filter.
- **A screenshot in the same default e2e leg** - `ctl screenshot "$SHOT_DIR/fluid-removal-restore.png"`
  after DB6 (the harness now has twelve screenshot calls).
- **No product code changed.** The family rule (`part_state`/`restored_filter`, slices 32/33) was
  already implemented and unit-tested; this slice adds the in-game leg for the fluid id only.

### Deliberate deviations (fluid removal)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |
| the filter is a full `FluidStack` predicate (check NBT true) | fluid-id equality | the channel stores an id and an amount (slice 11's deviation) |

### Upstream defects fixed

**None found in this slice's path.** The id is written and read through the same `filter` key on
both sides; the in-game leg (error without a target, inactive with the cauldron) found no
inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The removed Filtering Fluid Interface's filter restores in game | **tested** | DB6: the returned item kept `minecraft:water` through `/item replace`; the placement cable read `filters west=minecraft:water` with `status error` on air and `inactive` once a water cauldron stood there; a freshly given fluid interface restored no filter |
| The removed (sneak-click) part item carries its state | **tested** | DB4 (item id), DB5 (energy range), DB6 (fluid id) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 50855860984)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50855860984**, head `682d382`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50855860984 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (run 50844454008, head `9b6923b`) | DB6 reached the cauldron and failed on the status expectation: `FAIL: DB6: status is 'inactive', expected active (the cauldron is a fluid target)` + `EXIT:1`; its 11 frames were read-open and recorded (`slice-35-failed-run-50844454008-visual-verdict.txt`) before deletion. The assertion is not vacuous. |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `Compiling integratedtunnels (1 of 1)`; `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB6's hand read `{"minecraft:custom_data":{integratedtunnels:{filter:"minecraft:water",part:"interface_filter_fluid"}}}`; the readout at 204,102,14 named `west=interface_filter_fluid`, `filters west=minecraft:water`, `status error` then `inactive` after the cauldron; the fresh east interface added no filter; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`; the second mirrored copy `e2e-selftest-1.log` is byte-identical) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=12`; all twelve read-open (`slice-35-visual-verdict.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

The queue record: the watcher marked 50855860984 `queued-stalled` at 1,825 s queued (the queue-age
watchdog opened the backend circuit), but the run itself later started and passed - a watch
observation, not a run failure. Run 50850294873 (head `78c701b`) was cancelled before starting and
is not evidence.

Visual: screenshots read-open 12 frame(s), sha256 9c53dba6dbc12e4b1acca20409174c5cc571983bffacd8e8ecf786170c0f9bd4, 780cbb7c4e83eef17298c4200ec1f286cccf77b4ae6837d97fc68ff3ec9a8fe6, 732939002e699c7e7459cbbe782d752066123df0e4120772a042f07413977e18, 35e3e99639d38023339b9d6d0414257b63e8922ee5829eeb185c86deaab9d17f, 56fc72b30aa5a7ed55617ef67b2b321efb26456df16e8354a8c78356b32eb6af, 8e36aa795ceaa43b8457fabf74101424d20745b6681f1a2e48881b9ff97385cb, 43dba38bc670f633657172211844741d26fad4cf77c2c09d8252b82259651258, 0468b7fa1f90d41f48ab220cab09379505592dde9bc2f2e9b60a6e4641794771, 9aa1b27d199a0ca0163b7d3403ec8b921dfdbef1cbcb28301917f9385bad66ae, 7c7c68a7b773fa153e8dbe576bde23d8e86a65e69e10deb167ae80cefe2d0374, a8d59f8a9cfdd71690d504e1f86091485072856c02fa6a0a78110fd317b4d44e, 2ec3aa2bde1189f15e267e6dee11d627f0f76195abf5a304f3b8e5f52f8e79f1, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50855860984 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**Family:** the **restored fluid filter is operative**: DB6 proves the carried filter is printed and
that the face resolves a target, but not that the restored filter gates a fluid move - the same
weakness DB5 closed for energy by draining a terminal. After the filter is carried back onto a
cable, a Fluid Exporter on that network should take only the matching fluid from the face cauldron
while a non-matching one stays; clearing the filter should let the other through.
**Why it fits `deep`:** the same part-carrier moment, now exercised through the channel's fluid
move (`export_fluid_from_interfaces` with the filter predicate), not only the readout.
**In-game assertion:** in The End's arena, a Filtering Fluid Interface with `minecraft:water` on a
face over a water cauldron, a Fluid Importer filling the channel and a Fluid Exporter on the
network: `/integratedtunnels info` shows the water in the channel while a `minecraft:lava` filter
keeps a lava cauldron on the same face untouched; after `/integratedtunnels filter <pos> <face>
none` the lava enters too. Exact `ctl` checks: `ctl chat "/integratedtunnels info <x> <y> <z>"` and
the exporter's sink cauldron contents.
**Re-gate first:** that a cauldron can hold two fluids for the differential (or use two faces), and
that the filter predicate is consulted on the exporter's take path (slice 11's
`export_fluid_from_interfaces`).

## Slice 36: the restored fluid filter is operative (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 35's `## Next slice`: *"the **restored fluid filter is operative**: DB6 proves
the carried filter is printed and that the face resolves a target, but not that the restored
filter gates a fluid move - the same weakness DB5 closed for energy by draining a terminal."*

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the filter is consulted on the exporter's take path | `export_fluid_from_interfaces` (`cable.rs:1918-1936`) passes each interface's filter as the `allowed` predicate to `move_resources`; the position list is built at `cable.rs:2457-2490` from `filter_at` -> `host.fluid_key` -> `FluidIdentity` | **stamped** |
| what `move_resources` does with the predicate | `content/resource.rs:603`: `from.resource(host, index).filter(|r| filter(r))` runs before `from.extract(...)` | read, not guessed |
| the exposed handler's filter | `cable.rs:1135`/`:1164` apply `fluid_filter_matches` on insert/extract | **stamped** (0.2.12) |
| two fluids staged without mixing | a cauldron is one tank of whole levels (`fluid_capability.rs:236`): one fluid at a time; the phase stages water in the cauldron and lava only as a filter id, so nothing can mix (two world fluids would need two faces/two cauldrons) | measured |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/fluid-filter-operative-regate-2026-12-22.txt`](../_shared/evidence/integratedtunnels/fluid-filter-operative-regate-2026-12-22.txt).

### What the slice does

- **The in-game phases DB7/DB7b** (`tools/e2e.sh`) - a Filtering Fluid Interface is set to
  `minecraft:lava`, removed by a survival empty-hand sneak click, its item moved to the hand and
  placed on another cable's west face (the restored filter reads `filters west=minecraft:lava`).
  A full water cauldron stands on that face and a Fluid Exporter on the cable faces a sink
  cauldron: for 60 ticks the exporter moves nothing (`block(203,102,18)
  minecraft:water_cauldron[level=3]: ok`, `block(205,102,18) minecraft:cauldron: ok`, the channel
  `0 mB`). After `/integratedtunnels filter <pos> <face> none` the water leaves for the sink
  (`block(203,102,18) minecraft:cauldron: ok`, the sink `minecraft:water_cauldron[level=3]`):
  the restored filter was the restriction. The channel reads `0 mB` in both legs: an exporter
  draws an interface position straight to its target, not through the channel.
- **The arena extends to z=20** (two fill lines) so the DB7 scene at z=18 stands on the same
  stone floor as every other scene.
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/fluid-filter-operative.png"` after DB7b (the harness now has thirteen screenshot
  calls).
- **The S-block re-grounding guard** - after S0 opens the menu, a player an earlier phase left
  falling (or dead) is respawned and teleported back to the stand position before the click
  phases: the first run of this slice (50937100261) died in the void at S13 and its `ctl screen`
  readout was null. The guard is a harness fix, not a product one.

### Deliberate deviations (filter operative)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |

### Upstream defects fixed

**None found in this slice's path.** The predicate is applied on the position's extraction
exactly as the default aspect's `testExtraction` applies it; the port's id-only filter
comparison is the 0.2.12 deviation (check NBT is true upstream), unchanged.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The restored fluid filter is operative on the exporter position | **tested** | DB7: under the restored lava filter the exporter moved no water from a full cauldron (the sink stayed empty, the channel 0 mB); DB7b: cleared, the water left and the sink read `minecraft:water_cauldron[level=3]` |
| The filter predicate on the take path | **stamped** | `export_fluid_from_interfaces` -> `move_resources` (the re-gate table) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 50941269076)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50941269076**, head `86e5660`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50941269076 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| First run (50937100261) | ladder green; e2e failed at the pre-existing S13 (`jq` over a null `ctl screen`; the player died in the void). The S-block re-grounding guard was added and the run repeated |
| Queue record | the watcher marked 50941269076 `queued-stalled` at 1,808 s queued (the queue-age watchdog opened the GH circuit), but the run itself then started and passed - a watch observation, not a run failure |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `EXIT:0` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB7/DB7b as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`, `e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=13`; all thirteen read-open (`slice-36-visual-verdict-50941269076.txt`), PNGs deleted |

Visual: screenshots read-open 13 frame(s), sha256 34df466e4728432a25f7a41673a6f8f08b6bbb0873bc3b302c17f08632536744, 7f6bcdb1743a2f12e5e78730d6abd128e305b224f04afae63399f2dafb59c7ac, c9f969b1cb4386142deb6e70b37aba7a0c94ef75580f532b2929fd6d7efd97a6, 288c4ba8d3dbc4d502c94afc2cf79b7e5593d5d77186ff6e1bda45d182c7574e, abdd808a0693204cef23f8d7b8547e1a2337ab4ac142d797e9fdaf672013eb0d, 766b3b65737b1c44cba6dbaa0512b1f22165e454c6cd703f393aa6ca4278d954, 72f4b37bc039f6f1f508bb4e0c9a594fe4d42754b9d7587de08366a401ff06e3, 111b9db361e0ccc7db105cb7b366e620678fddcf99588808625127dd24eaadf1, 3b08c277b6b27cadfda8556a4eaecff2ba4c08daf644c33bcd3ae775a2afa79e, 8f31f21cd109637b1fd5fefae8bc97515c68906fe77c2212860db069555036fb, 3ca6ff4729cdcc410040ffcf4f3d01004ca6bb358748c39b967b20a0484198a3, 6bbe2969ae96b5578c950f12d4ea28a85d029860ac5999afc8887d0bc02934ee, b7e36d7da60cacb8b34af44c784e70aa4eec4e157b3990f4ab8c6eb57a575cd7, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50941269076 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **restored fluid filter on the exposed handler**: DB7 closed the exporter
position; the `FLUIDS` handler the cable exposes on a filtering interface's face applies the same
saved filter (`cable.rs:1135`/`:1164`), and with the filter restored from a carried item no in-game
leg has driven a bucket click against it (FFF3-FFF5 used a command-set filter). A bucket click at
the re-placed interface should be refused for a non-matching fluid and accepted for a matching
one; clearing the filter should let the first one in.
**Why it fits `deep`:** the same part-carrier moment and the same saved key, now on the handler's
insert path with the vanilla bucket as the driver.
**In-game assertion:** after DB7's restore (a lava filter on the placed interface), `ctl interact`
a water bucket at its face: `/integratedtunnels info` reads the channel unchanged and the bucket
stays a water bucket; a lava bucket then reads 1000 mB more, and after `/integratedtunnels filter
<pos> <face> none` the water bucket is accepted too. Exact `ctl` checks: the `bucket_click`
helper and `ctl chat "/integratedtunnels info <x> <y> <z>"`.
**Re-gate first:** that a refused bucket click leaves the held bucket unchanged at the pin, and
that the handler's filter is read from the same `filter_<face>` key the restore writes.

## Slice 37: the restored filter on the exposed FLUIDS handler (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 36's `## Next slice`: *"the **restored fluid filter on the exposed handler**:
DB7 closed the exporter position; the `FLUIDS` handler the cable exposes on a filtering
interface's face applies the same saved filter (`cable.rs:1135`/`:1164`), and with the filter
restored from a carried item no in-game leg has driven a bucket click against it (FFF3-FFF5 used a
command-set filter)"*.

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the handler reads the same `filter_<face>` key the restore writes | one `filter_tag()` key function: `save_filter` writes it (`cable.rs:462-483`), `removal_state` reads it before the clear (`:513`, `:2660-2673`), `filter_at`/`filter_of` read it (`:444-459`), and `interface_fluid_handler` gives it to the handler for `InterfaceFilterFluid` (`:1193-1196`); `insert`/`extract` apply `fluid_filter_matches` (`:1135`, `:1164`) | **port-carried** |
| the bucket click reaches the handler | `lib.rs:146` `right_click_block` (held stack) -> `cable.rs:1319` `interface_fluid_interact` -> `fluid_util::interact_with_fluid_handler` at the clicked face -> the `FLUIDS` capability provider (`lib.rs:73`) | **stamped** (FFF3-FFF5 already drove it) |
| a refused bucket click leaves the held bucket unchanged | `fluid_util::interact_with_handler` returns false when nothing moves either way (`fluid_util.rs:91-96`), so the click is not consumed and falls through to vanilla; in creative the hand's stack is kept on either answer (`bucket_empty.rs:52-55`) | **measured in game**: DB8's refused water click left `minecraft:water_bucket` in hotbar.8 and the channel at `0 mB` |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/bucket-handler-regate-2026-12-22.txt`](../_shared/evidence/integratedtunnels/bucket-handler-regate-2026-12-22.txt).

### What the slice does

- **The in-game phase DB8** (`tools/e2e.sh`) - a Filtering Fluid Interface with `minecraft:lava` is
  removed by a survival empty-hand sneak click, its item placed on another cable's west face (the
  restored filter reads `filters west=minecraft:lava` on a fresh `0 mB` channel). The vanilla
  bucket then drives the handler: a water bucket click is refused (the channel stayed `0 mB`,
  `the held bucket is minecraft:water_bucket`), a lava bucket adds `1000 mB`
  (`fluids 1 stack, 1000 mB (minecraft:lava x1000 mB)`), and after
  `/integratedtunnels filter <pos> <face> none` the water bucket is accepted too
  (`fluids 2 stacks, 2000 mB (minecraft:lava x1000 mB, minecraft:water x1000 mB)`): the restored
  filter was the restriction. The refused click's pour is cleared before each click (the FFF3
  helper's rule, re-implemented for this scene).
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/restored-handler-filter.png"` after DB8 (the harness now has fourteen screenshot calls).
- **An S-block re-ground guard** (`s_reground`, called before every S phase after S0) - the
  pre-existing S phases are menu clicks on the arena floor; a player that leaves it falls into the
  void, dies and closes the menu (run 50956884773 fell at S17, after the S0 guard had passed, and
  read `FAIL: the screen draws no slot-2`). The guard respawns a dead player, teleports an airborne
  one back and verifies `on_ground`, and reports a missing floor block under the stand position. A
  harness fix, not a product one; the fall's exact trigger was not reproducible from the log.
- **The FFF5 pour cleanup** - the fluid left by refused bucket clicks around the FFF handler is
  cleared once, so the S phases do not stand in it.
- **No product code changed.** The handler's filter path was already implemented
  (`InterfaceFluidHandler`, slices 2/11) and this slice adds the in-game leg only.

### Deliberate deviations (restored handler filter)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |
| the filter is a full `FluidStack` predicate (check NBT true) | fluid-id equality | the channel stores an id and an amount (slice 11's deviation) |

### Upstream defects fixed

**None found in this slice's path.** The filter is written, read and applied through the same
`filter_tag()` key on all three sides; the in-game leg (refused under the restored filter, accepted
after the clear) found no inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The restored filter gates the exposed `FLUIDS` handler | **tested** | DB8: under the restored lava filter the water bucket click left the channel `0 mB` and the bucket `minecraft:water_bucket`; the lava bucket entered (`1000 mB`); after the clear the water entered (`2000 mB`) |
| The handler reads the same saved key the restore writes | **tested** | DB8's refusal/accepted pair is only possible if the restored `filter_west` reached the handler; the code path shares `filter_tag()` |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 50963427001)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50963427001**, head `b45bff5`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50963427001 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| First run (50956884773, head `361eddb`) | ladder green; e2e failed in the pre-existing S block at S17 (`FAIL: the screen draws no slot-2` after `Player77657 fell out of the world` - the player left the arena floor and the menu closed). DB8 never ran. The S-block guard and the FFF5 cleanup were added and the run repeated |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB8 as above; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=14`; all fourteen read-open (`slice-37-visual-verdict-50963427001.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 14 frame(s), sha256 1f7e55761f53a1d47798edd8fda031c0d7c48a472463cff1ca5b5c4665dac223, ae24179c5c646bf0916b6b74b72f7e7756626db1e6ff71cba8fb5c77fbbb7184, e9fe8d1ae7b97a179dc5972d6df04b41e71189df5869accb6be114b07f3acc6f, cc0e3d87915681793da47cd990c936ada49bbcc5f39877bb62a7d68b5659435f, c80bea6ff5ee7a09960c1cc32b8f39c9384fc5b90cdcd6a5bbdac9f8b084aba6, a754f8bf880eee06e3cdf77224af4b4925015f9e58609029786612341aa9ec11, bbdef6ffd82fef1c426bfe66ffcf1fb0f928896f47c429734f146d276604d246, 80eeb6c782dcaaefd1e2fa9c786d07733c909da6981a560ce205e2ab68ff8781, 782bbe72d5ff14ccda12110bafd5aeded579f8bd184f3f07652bfdb01cf78489, 5ab0a55ad4b9ddc9e48516f99d22ad4c38eac2bc3a5ac5dc3ba8abf395905e04, e404f6e7cb4a0cccac9902224e43e0a8a8a472b76c184166759d5b6dfb728b7b, 706269e3701694912b801c46025dc029f7d6037701d24fe3137059d5d858cef6, 76dd064ec7cf88eda26c5e7f2c5740f8415c4f4d1817cbf0bf4b69b9c323e5a7, 47cc8cf44e717f7274c5fa8cbb1dae05508e6db418421fc6d783f567fb8829fc, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50963427001 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**Family:** the **restored item filter on the exposed ITEMS handler**: the item mirror of this
slice. FF5 drove a hopper against a command-set filter on a Filtering Item Interface's exposed
handler (`filter_matches` on insert, `cable.rs:971`), but no in-game leg has driven a hopper
against a filter *restored* from a carried item.
**Why it fits `deep`:** the same part-carrier moment and the same saved key, on the item
handler's insert path with a hopper as the driver.
**In-game assertion:** after a `minecraft:cobblestone` filter is carried back onto
a cable's face, a hopper above that face inserting `minecraft:dirt` leaves the store unchanged
while `minecraft:cobblestone` raises it; after `/integratedtunnels filter <pos> <face> none` the
dirt is accepted too. Exact `ctl` checks: `ctl container` into the hopper and
`ctl chat "/integratedtunnels info <x> <y> <z>"` reading `store N items`.
**Re-gate first:** that a hopper can insert into the exposed handler at the pin (FF5 proved it
against a command-set filter) and that the restored item id reaches `filter_matches` through the
same `filter_<face>` key.

## Slice 38: the restored item filter is operative on the exposed ITEMS handler (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 37's `## Next slice`: *"the **restored item filter on the exposed ITEMS
handler**: the item mirror of this slice. FF5 drove a hopper against a command-set filter on a
Filtering Item Interface's exposed handler (`filter_matches` on insert, `cable.rs:971`), but no
in-game leg has driven a hopper against a filter *restored* from a carried item"*.

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the restored item id reaches `filter_matches` through the same `filter_<face>` key | one `filter_tag()` key function: `save_filter` writes it (`cable.rs:462-483`), `removal_state` reads it before the clear (`:513`, `:2660-2673`), `filter_at`/`filter_of` read it (`:444-459`), and `interface_handler` gives it to the handler for `InterfaceFilterItem` (`:1024-1043`); `insert`/`extract` apply `filter_matches` (`:971`, `:999`) | **port-carried** |
| a hopper can insert into the exposed handler | N2/N2b (hopper above an Item Interface) and FF3-FF5 (hopper above a Filtering Item Interface: the command-set filter gated it) | **stamped + measured in game** |
| the removed part's item carries its filter and restores it on placement | DB2/DB4 (dropped and sneak-removed filtering item interface carried `minecraft:cobblestone`; placement on another cable restored `filters west=minecraft:cobblestone`; a fresh item restored none) | **measured in game** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/item-handler-regate-2026-12-22.txt`](../_shared/evidence/integratedtunnels/item-handler-regate-2026-12-22.txt).

### What the slice does

- **The in-game phase DB9** (`tools/e2e.sh`) - a Filtering Item Interface with `minecraft:cobblestone`
  is removed by a survival empty-hand sneak click, its item placed on another cable's west face (the
  restored filter reads `filters west=minecraft:cobblestone`), and a hopper beside that face
  (`facing=east`, pushing into the interface face exactly as FF3's hopper above pushed into the `up`
  one) drives the exposed `ITEMS` handler: `minecraft:dirt` was refused (the store stayed `0 items`,
  the hopper kept its 8), `minecraft:cobblestone` entered (the store read `8 items`, the hopper
  emptied), and after `/integratedtunnels filter <pos> west none` the dirt was accepted too (the
  store read `16 items`): the restored filter was the restriction.
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/restored-item-handler-filter.png"` after DB9 (the harness now has fifteen screenshot
  calls).
- **No product code changed.** The handler's filter path was already implemented
  (`InterfaceHandler`, slices 2/11) and this slice adds the in-game leg only.

### Deliberate deviations (restored handler filter)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |
| the filter is a full `ItemStack` predicate (check NBT, count) | item-id equality | the channel stores an id (slice 2's deviation) |
| the hopper above the interface's `up` face | the hopper beside the interface's `west` face | a hopper pushes only into the block it faces; the handler path is the same, and the west face is the click geometry DB4/DB8 prove |

### Upstream defects fixed

**None found in this slice's path.** The filter is written, read and applied through the same
`filter_tag()` key on all three sides; the in-game leg (refused under the restored filter, accepted
after the clear) found no inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The restored filter gates the exposed `ITEMS` handler | **tested** | DB9: under the restored cobblestone filter the hopper's dirt was refused (store `0`, hopper kept 8); the cobblestone entered (store `8`); after the clear the dirt entered too (store `16`) |
| The handler reads the same saved key the restore writes | **tested** | DB9's refusal/accepted pair is only possible if the restored `filter_west` reached the handler; the code path shares `filter_tag()` |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 50976419929)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50976419929**, head `862b47c`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | `backend=sengi kind=full run=50976419929 runner_label=sengi-basic-4-ubuntu-2404` (availability-aware least-utilization: GitHub 16/20, Sengi 5/8; Groundbox quota-exhausted, Circle token invalid) |
| First run (50974413784, head `a017e0e`) | ladder green; e2e failed in the new phase at a harness bug: `tools/e2e.sh: line 3640: DB9T: unbound variable` (bash expands every word of a `local` before assigning any of them, and `DB9HX=$((DB9T - 1))` sat in the same `local` as `DB9T` under `set -u`). Split into two `local` statements and re-run |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB9 as above; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=15`; all fifteen read-open (`slice-38-visual-verdict-50976419929.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 15 frame(s), sha256 5c2a7c94061f17d5836639a5ee0962880904814bfbb564a8211ce63cf7b77980, 3641c79064ecb4134c7b598667dcac8d95e7bf307be00e9332cd7efb1eed97ed, d06005652f393182f3ed14457e786951a2c6cf1d0d515c6ad1ca496e4f60de35, b5ad8918e8f8fc8d20489591cd1d838b7b1e40797ca6f940c16654aaadb23c2d, 96174b6be2e806c991b0cca3c694953feefd83e91030e2822729284bc9c0d187, 1e110d0aaf7fed5780b3cf30512124a4ce745a740db678bebf98a518093b1341, acaa00244adce1f40041dc16314a812a565b4f0ae8b4fe4df3680833fd6a5c45, 3fbf81200c089e0d1fdfb5248f5ca009d92fd2396606b93357fc6716d079f36f, bba1a85893bbdb352f872718f52b88b3919f22382c1c2b7de0d4fa54f1294bf3, 71ab51ea1db06a77af515e9f4197f92b6fce0cb533e7edf0074e9b2c416b5190, 618614490651c86c421237403784604dbc98a88be3d6eedf5479367b381f1aa1, 31209b2a8c4fbdb7439bf17614f151526e7b48924e7c1ca765af87b3ae775c22, 9bdb35d3a144c815dede2bbe1715277a69c95f4339dd6dfdc496f4eec5d12b9e, 3372bac31242472ec3ca190bc73da42bccd1ace5ff3a39133a7d2820450274c5, eef3eb8846062748f0f93fd6fc5632042735f3b717863c86b0b4e12bfb271df8, verdict recorded, PNGs deleted
CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full run=50976419929 runner_label=sengi-basic-4-ubuntu-2404); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**Family:** the **restored energy range on the exposed ENERGY handler**: DB5 exercised the restored
range through the interface's target position, and FC1 reached the `ENERGY` handler the cable
exposes on an interface face with no range set; no in-game leg has driven that handler under a
range restored from a carried item.
**Why it fits `deep`:** the same part-carrier moment and the same saved keys on the third channel's
insert path.
**In-game assertion:** after a Filtering Energy Interface with `/integratedtunnels filter <pos>
<face> 100:200` is carried back onto another cable's face, `/integratedtunnels energy <pos> <face>
50` leaves the channel at 0 FE (the insert would land below the restored range) while the same
command after `/integratedtunnels filter <pos> <face> none` raises it by 50 FE; the differential is a
freshly given energy interface, whose range reads none.
**Re-gate first:** that the face-aware energy command reads the range from `energy_filter_at` on
the same `filter_min_<face>`/`filter_max_<face>` keys the restore writes, and that
`plan_filtered_energy_insert` refuses a resulting level below the range (a unit fact).

## Slice 39: the restored energy range gates the exposed ENERGY handler (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 38's `## Next slice`: *"the **restored energy range on the exposed ENERGY
handler**: DB5 exercised the restored range through the interface's target position, and FC1
reached the `ENERGY` handler the cable exposes on an interface face with no range set; no in-game
leg has driven that handler under a range restored from a carried item"*.

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the face-aware energy command reads the range from `energy_filter_at`, on the same `filter_min_<face>`/`filter_max_<face>` keys the restore writes | `set_energy` (`cable.rs:3106`) asks the face's `ENERGY` capability (`:3149`) -> the cable provider (`lib.rs:91-97`) -> `interface_energy_handler` (`cable.rs:1295`), which for `InterfaceFilterEnergy` reads `energy_filter_at` (`:523`) -> `saved_energy_filter` (`:487`) -> `energy_filter_of` (`:500`, the two tags + `FACE_NAMES[face]`); `save_energy_filter` (`:529`) writes the same tags, and the placement restore calls it with `restored_energy_filter` (`:2616-2620`, `runtime.rs:1425`) | **port-carried** |
| `plan_filtered_energy_insert` refuses a resulting level below the range | `runtime.rs:1293` checks `filter.passes(accepted)` (`EnergyFilter::passes` = `min..=max`, `:1251`); the unit test asserts `(0, 10_000, 5000, 6000..7000) = 0` and `(0, 10_000, 6500, 6000..7000) = 6500` (`runtime.rs:4898-4902`). With the channel empty the accepted amount is the resulting level, so 50 FE under 100..200 is refused | **unit fact (already product code)** |
| the removed part's item carries its range and re-places it | DB2/DB4/DB5: the returned filtering energy interface carried `filter_min:100`/`filter_max:200` through `/item replace`, and placement restored `filters south=100..200` | **measured in game** |
| the exposed handler is reachable through the face | FC1: `/integratedtunnels energy` on an Energy Interface face inserted into the channel while the cable's own terminal stayed 0 | **measured in game** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/energy-handler-regate-2026-12-22.txt`](../_shared/evidence/integratedtunnels/energy-handler-regate-2026-12-22.txt).

### What the slice does

- **The in-game phase DB10** (`tools/e2e.sh`) - a Filtering Energy Interface on a cable's west face
  gets `100:200` through `/integratedtunnels filter` (`filter 100..200 on the west side`), is removed
  by a survival empty-hand sneak click (the face reads `west=none`, no filter left), and its returned
  item (carrying `filter_min:100`/`filter_max:200`) is placed on another cable's west face through
  the real click: `filters west=100..200`. The exposed `ENERGY` handler is then driven by
  `/integratedtunnels energy <pos> west 50`: the reply and the readout stay `energy 0 FE` (the insert
  would land below the restored range). After `/integratedtunnels filter <pos> west none` the same
  command reads `energy 50 FE (inserted 50)` and the channel reads `50 FE`. The differential is a
  freshly given energy interface on the east face (no `east=` range): its 50 FE insert raises the
  channel to `100 FE`.
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/restored-energy-handler-range.png"` after DB10 (the harness now has sixteen screenshot
  calls).
- **No product code changed.** The range read on the handler and the insert planner were already
  implemented and unit-tested (`a_filtered_energy_handler_moves_only_amounts_in_its_range`, slice
  33's carrier test); this slice adds the in-game leg only.

### Deliberate deviations (energy handler range)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |
| the filter is a full `EnergyStorage` predicate | a min/max range over the moved amount | the channel stores one FE integer (slice 2's shape), unchanged |

### Upstream defects fixed

**None found in this slice's path.** The range is written and read through the same two keys on the
restore and the handler side, and the in-game leg (refused under the restored range, accepted after
the clear and on a fresh interface) found no inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The restored energy range gates the exposed `ENERGY` handler | **tested** | DB10: under the restored 100..200 a 50 FE insert left the channel `0 FE`; after the clear the same insert read `50 FE`; a fresh range-less interface accepted another 50 (`100 FE`) |
| The face-aware energy command reads the range from the same saved keys the restore writes | **tested** | DB10's refusal/accepted pair is only possible if the restored range reached the handler; the code path shares `energy_filter_of` |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 50980865199)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **50980865199**, head `c36bb67`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 50980865199 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| New in-game assertion, first run | run **50980865199**: DB10 green on its first run - no red run exists for it, because the family rule was already product code (slice 33's red -> green proved it at the unit level); the assertion's fail-capability is the phase's own differential (a fresh interface accepts what the restored range refused) and the cleared-range positive control |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB10's `filters west=100..200`, then `energy 0 FE` after the refused insert, `energy 50 FE` after the clear, `energy 100 FE` after the fresh interface; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=16`; all sixteen read-open (`slice-39-visual-verdict-50980865199.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 16 frame(s), sha256 a5d907f34dd1b5b68cc744609ef6c323cea051acebe70f52333d36f320c48522, 27ff9aefefd766f8eb753c819a54c049b80f34f3dde6eef29f04a9d9efd9346c, 08b12b6530285114a6bcb5cedce81b9c7ac6abb7b212b3961d6de9162fc09ef3, cc6ea5f64faa3cee4beb136f8429ff94c878fa626fadb41a4a0d1a95dae51d9e, 08e8173ad185816c40237ee399270200f44db105df7fcb3a107226d681702f20, c77109119d121c3e1f33570e76124dc8f51d003a548a2c9fd4f836f7c0849e65, 30685eb539a99ade8e44924113a257fa409c80e2c5b064ac5a96f62f40bb4daa, f32348ea8a931c17720b730616d9c4ced055b008777c551676cd3cae1bc56d9f, a6e352a4a3191207159d8aa9f369009d27f9bdac58b4d1e9a4aa54451d9d3e24, d80ba0e35714f5fdd338c31ff77db673b0ee5d541de0fdecae0018634111da36, 959f05332f8525dc3d58b678c34043f211d87c109204e9596c8d045b2525ec39, cead3c38768820f70f89834453837c7c1e5fb900345112f60980f3fcdc439bcb, 651ce87a1b93619bdf01c3b7774c3acdd391783ab1ae23c06047ea487e1a1e94, 9b6a6e511ee0ac0281b07e8ebf996dd9bd45d9a524c423e2402f477c173110e4, 63d66e809352fc880b008eb9564e474bee8347834e347423bef68cd10cb0b794, 036bc511d1df47aa5c84cad30c021ba4e33591bdc506dd88e240bfd77827822e, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 50980865199 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**Family:** the **restored range on the extract side of the exposed ENERGY handler** - DB10 drove
the handler's insert; its extract path (`plan_filtered_energy_extract`, `cable.rs` `EnergyHandler::
extract`) has no in-game leg under a restored range either. After a 100..200 range is carried back
onto a cable's face and the channel holds 150 FE, an energy exporter on that network should take
only 150 FE through the handler when the range passes it while a range of 100..120 should leave it;
clearing the range should let it out.
**Why it fits `deep`:** the same part-carrier moment and the same saved keys on the handler's other
direction.
**In-game assertion:** after the restore, `/integratedtunnels energy <pos> <face> 150` fills the
channel, a neighbour's terminal drains through the face's `ENERGY` handler under `100:200` (terminal
150 FE) but stays empty under `100:120`, and after `/integratedtunnels filter <pos> <face> none` it
drains again. Exact `ctl` checks: `ctl chat "/integratedtunnels info <x> <y> <z>"` reading
`energy N FE` and the neighbour terminal's readout.
**Re-gate first:** that `plan_filtered_energy_extract` is consulted by the handler's `extract` on
this face and that an exporter on the same network reaches it (a terminal on the face is a
simpler driver if the exporter draws through the channel instead).

## Slice 40: the restored range's boundary on the energy interface face, and the handler extract re-gate (top-up, evidence-only, 0.2.30 kept)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.30`:
no bump, because no product byte changed (the only change is the harness `tools/e2e.sh`, which the
package does not carry).

**Gap line.** Slice 39's `## Next slice`: *"the **restored range on the extract side of the exposed
ENERGY handler** - DB10 drove the handler's insert; its extract path
(`plan_filtered_energy_extract`, `cable.rs` `EnergyHandler::extract`) has no in-game leg under a
restored range either … **Re-gate first:** that `plan_filtered_energy_extract` is consulted by the
handler's `extract` on this face and that an exporter on the same network reaches it (a terminal on
the face is a simpler driver if the exporter draws through the channel instead)"*.

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the handler's `extract` consults `plan_filtered_energy_extract` on this face | `InterfaceEnergyHandler::extract` (`cable.rs:1273-1287`, the call at `:1278`) computes the channel from the network root and `taken = plan_filtered_energy_extract(energy, amount, self.filter)`; `interface_energy_handler` (`:1295-1312`) gives `InterfaceFilterEnergy` the face's `energy_filter_at`, and `block_capability_before_game` exposes it on the face (`lib.rs:91-97`) | **port-carried** |
| `plan_filtered_energy_extract` filters what leaves | `runtime.rs:1305-1308`: `taken = want.min(channel)`, returned only when `filter.passes(taken)`; unit test `a_filtered_energy_handler_moves_only_amounts_in_its_range` (`runtime.rs:4905-4921`): `(5000,1000,ANY)=1000`, `(500,1000,ANY)=500`, `(5000,1000,6000..7000)=0`, `(5000,1000,0..5000)=1000` | **unit fact (already product code)** |
| an **exporter** reaches it | `export_energy_once` (`cable.rs:1634-1655`) reads the pass's local channel directly (`plan_energy_move`, `:1646`) and calls only `sink.insert`; no exporter path queries the face handler | **NO** |
| a **face terminal** reaches it | the only product caller of an energy handler's `extract` is `import_energy_once` (`cable.rs:1601-1629`, the call at `:1624`). An importer on a cable adjacent to the interface cable does reach the handler, but adjacent cables are one network (`collect_network` walks orthogonally adjacent cable blocks, `runtime.rs:459-475`; `network_root`, `cable.rs:887-891`), and the handler's channel is that network's root channel (`cable.rs:1219-1221`): the pull debits the root (`:1282`) and the same pass re-saves its local copy (`:2291`, `:2498-2505`), a round trip rather than a drain. `/integratedtunnels energy` inserts only (`cable.rs:3106-3160`) and the pin's `horizon-ctl` reference has no energy command (0 matches) | **blocked(no-external-extract-driver)** |

So the handler extract side is recorded `blocked(no-external-extract-driver)`: no version bump, no
invented workaround. Evidence:
[`../_shared/evidence/integratedtunnels/energy-handler-extract-regate-2026-12-22.txt`](../_shared/evidence/integratedtunnels/energy-handler-extract-regate-2026-12-22.txt).

What **is** provable on the same restored range and face is its boundary on the interface's source
path (the driver that exists: the terminal on the face, drained by `import_energy_once` ->
`plan_filtered_energy_move`). DB5 proved only the refusing side (5000 FE stayed under 100..200 and
drained after the clear).

### What the slice does

- **The in-game phase DB11** (`tools/e2e.sh`) - a Filtering Energy Interface gets `100:200` on a
  cable's west face, is removed by a survival empty-hand sneak click (the face reads `west=none`,
  no filter left), and its returned item (carrying `filter_min:100`/`filter_max:200`) is placed on
  another cable's west face through the real click: `filters west=100..200`. A terminal cable is
  set on that face and charged 150 FE: the restored range passes the amount, so the interface
  drains it (channel `150 FE`, the terminal `0`). An Energy Exporter on the cable's east face
  empties the channel again. The range is narrowed to `100:120` and the terminal re-charged 150 FE:
  the same amount is now refused (channel `0`, the terminal `150`). `/integratedtunnels filter <pos>
  west none` drains it again (channel `150`, the terminal `0`): the range is the restriction.
- **Two harness defects the runs exposed, fixed in the same slice**: the DB11 stand position at
  z=24 was outside the arena floor (the player fell into the void; the floor now covers z=24), and
  an Enderman spawned during a survival segment and killed the player at DB4 (run 50995895740;
  the arena now sets `gamerule spawn_monsters false`).
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/restored-energy-range-boundary.png"` after DB11 (the harness now has seventeen
  screenshot calls).
- **No product code changed.** The range read on the interface's source path and the planner were
  already implemented and unit-tested; this slice adds the in-game leg only.

### Deliberate deviations (range boundary)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |
| the filter is a full `EnergyStorage` predicate | a min/max range over the moved amount | the channel stores one FE integer (slice 2's shape), unchanged |

### Upstream defects fixed

**None found in this slice's path.** The range is written and read through the same two keys on the
restore and the source path, and the in-game leg (150 FE drained under 100..200, held under
100..120, drained after the clear) found no inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The restored range passes an in-range amount on the interface's energy source path | **tested** | DB11: a 150 FE face terminal drained into the channel under 100..200 |
| The restored range refuses an out-of-range amount (the boundary) | **tested** | DB11: the same 150 FE terminal stayed under 100..120 (`energy 0 FE`, terminal 150), and drained after the clear |
| The exposed ENERGY handler's **extract** side driven from outside its network | **blocked(no-external-extract-driver)** | the export path never queries the handler; the only extract caller shares the network (the re-gate above) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.30 (run 51000866355)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; final green run **51000866355**, head `e07a9af`, 104 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: each `prepare` push triggered its run on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| First run (50991009232, head `54b0c51`) | ladder + e2e green, but the DB11 frame showed the player had fallen into the void: the stand position z=24 was outside the arena floor. The floor was extended to z=24 and the slice re-cut |
| Second run (50995895740, head `4849538`) | e2e failed at DB4: `Player84895 was slain by Enderman` (a monster spawned during a survival segment). The arena now sets `gamerule spawn_monsters false` and the slice was re-cut |
| Unit tests (hosted) | **104 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB11's `filters west=100..200`, then `energy 150 FE (terminal 0 FE)`, then `energy 0 FE` with the face terminal `150 FE` under `100:120`, then `150 FE` after the clear; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **148,860 B**, sha256 `4f9e93ecc91b74d30a4fad6fbf6c0efcd63a3150bb36b9f1f237bf2707e9b903` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=17`; all seventeen read-open (`slice-40-visual-verdict-51000866355.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 17 frame(s), sha256 c918d3e8ab73db1f17a8b411ee80396d9bf88c1569e72d7ea85585b9e63db185, bf23711fde720759d8ddc190ddfb3104734a9346e103af602131b7157bde22ac, a152fdddf8e9cf814ff062f765636ad2384c52d8612c9214089e97fe478b2ec5, 975e16b0fbcda2b787c668f4be64e9a3e519238eff6cbab1973167f10dd222d8, 5c9d2d12c5e1a588811ca3ca1f5ee1a2dd16b9639ca179d941250d3ec785f17c, a1fe124647437ae20addae1d5004b529d502674a4c535434ddd6b50dc3542a41, 9b89c569da893e62a32ad53999a14e78541d1ef8c1de6cf0651bee8d1328d223, 9ee27aebdc686f1ceb6dc01d0c57fcb0708104e01fc2869541d9d3e51456b27d, 14fec5f9c9d9d6fe15a7ab5381f69cce09a9245dc8fd124bd493acceaefce1eb, ac23eec8b3049cd30f087f215857b0d29239a043fe062bc40f7d6c281911b25d, 975858156ef737d4b369754d7444894ad5bda74d310e829df0aa20a5216108f4, 9767a6cbad42f885677a5b4a6a62d74591ee396757ebd34c055ddf74a30fbd5d, b40259772621f3d7ad5debc932e90b9adfc2f15d9e32000285d4534b206372ab, e9ba281affb5d985011c3b883bf6bd28951484115804640204dcf12305c8452c, 0c642fe05a5c63b92d271b36e654483f2b8e4a31fe49501f077236a2ffa6206f, fa65526ace2dd9035f6a025c73459fb0dd7eeff64f3786e7c1adfc033e2d5036, cdba626c3f27294e859e174fe360326b2269baac67de7efb5611c2d8ecdfa166, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 51000866355 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.30 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**Family:** the **importer pull through an interface handler must not create FE** - the round trip the
extract re-gate found: an Energy Importer on a cable adjacent to a filtering interface calls the
handler's `extract` (the root is debited) while the same network pass re-saves its local channel copy
(the debit is credited again), so one pull turns 150 FE into 300. Upstream's network energy storage
is one object, so the same build nets zero there.
**Why it fits `deep`:** the same handler moment, now a product rule (conservation) rather than a
readout.
**In-game assertion:** after a 100..200 range is restored on a cable's face and the channel holds
150 FE, an Energy Importer on the adjacent cable facing that face leaves the channel at exactly
150 FE (`/integratedtunnels info` reads `energy 150 FE`), not 300; with the range cleared the same
pull still reads 150. Exact `ctl` checks: `ctl chat "/integratedtunnels info <x> <y> <z>"` reading
`energy N FE`.
**Re-gate first:** that the pass re-saves its local channel over the handler's debit
(`cable.rs:2291`, `:2498-2505`) and that the importer is the only extract caller (`cable.rs:1624`);
the red run is the assertion `expect_energy 150` failing at the measured 300.

## Slice 41: an importer pull through the interface handler creates no FE (0.2.31)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.31`
(the next unused version: registry `main` carried 0.2.30 and no open submission PR existed at the
gate).

**Gap line.** Slice 40's `## Next slice`: *"the **importer pull through an interface handler must not
create FE** - the round trip the extract re-gate found: an Energy Importer on a cable adjacent to a
filtering interface calls the handler's `extract` (the root is debited) while the same network pass
re-saves its local channel copy (the debit credited again), so one pull turns 150 FE into 300.
Upstream's network energy storage is one object, so the same build nets zero there."*

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the pass holds a local channel copy and saves it at the end | `let mut energy = channels.energy;` (`cable.rs:2291`) and `set_stores(..., energy, ...)` (`cable.rs:2498-2505`) | **port-carried** |
| the interface handler debits the same root | `InterfaceEnergyHandler::extract` (`cable.rs:1273-1287`): `energy = network_energy_at(root)`, `taken = plan_filtered_energy_extract(...)`, `self.save(host, pos, energy - taken)` through `merge_data` in the caller's transaction | **port-carried** |
| the importer is the only `EnergyHandler::extract` caller | grep `\.extract(`: the energy-buffer call is `import_energy_once` (`cable.rs:1624`, inside the pass's transaction); the others are item/fluid containers and test helpers | **measured** |
| adjacent cables are one network | `collect_network` walks orthogonal cable neighbours (`runtime.rs:459-475`), `network_root` (`cable.rs:887-891`) | **port-carried** |

The root cause: the pass's local copy and the handler's root write are two writers of one value in
one transaction. The handler debits the root, the importer credits the local copy, and the final
`set_stores` writes the local copy back over the debit. The measured effect in game: one pull of
150 FE left the channel at **300 FE**.

### What the slice does

- **The pure rule** (`runtime.rs`): `EnergyEnd { External, OwnChannel }` and
  `credit_energy_import(channel, taken, source)` - an external buffer's FE joins the channel (bounded
  by its capacity), while a pull through the network's own handler leaves it unchanged, because the
  handler already debited that same channel (upstream's network energy storage is one object).
- **The detector** (`cable.rs`): `own_energy_channel(host, level, cable, face)` - the block on the
  face is a cable of the same network (adjacent cable blocks are one network) carrying an energy
  interface on the face that touches this one. `import_energy_once` records it before the extract and
  keeps `credit_energy_import`'s answer as the pass's channel.
- **The in-game phase DB12** (`tools/e2e.sh`): a 100..200 range is restored on another cable's west
  face from the carried item (the DB10/DB11 pattern), the channel is filled with 150 FE through that
  handler (`/integratedtunnels energy`), an Energy Importer is placed on the adjacent cable's east
  face, and `/integratedtunnels info` must read `energy 150 FE` - not the 300 the stale-copy round
  trip produced. The range is cleared and the same pull must still read 150.
- **The version**: 0.2.31 (a product change - the delivered 0.2.30 package had the stale-copy rule).

### Deliberate deviations (energy conservation)

| Upstream | Here | Why |
|---|---|---|
| the network energy storage is one object shared by the parts and the interface handler | the channel lives in the root cable's block entity and the pass keeps a tick-local copy | the port's channel has always been saved data; this slice makes the round trip explicit instead of sharing the object |

### Upstream defects fixed

**None.** This was the port's own bug, not the Java mod's: upstream's single storage nets zero.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| An importer's pull through the network's own interface handler | **tested** | DB12: the channel held 150 FE before and after the pull, with the range set and after it was cleared; `runtime::tests::a_pull_through_the_networks_own_handler_nets_zero` |
| The handler's extract from outside the network | **blocked(no-external-extract-driver)** | slice 40's re-gate, unchanged: no exporter or terminal reaches the handler's extract |
| The item and fluid mirrors of the same round trip | **not ported** | the next slice: an Item/Fluid Importer facing an interface handler writes the same root the pass re-saves |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.31 (run 51014871951)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **51014871951**, head `164a720`, 105 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 51014871951 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (run 51008197716, head `051cd31`, harness only) | DB12 reached the pull and failed: `FAIL: DB12 (the importer pull through the restored handler must net zero): the energy channel holds 300 FE, expected 150` + `EXIT:1` (ladder success, e2e failure; 17 frames, DB12's never reached) |
| Unit RED | none: the rule landed with the fix. A compile-red ladder (`credit_energy_import` missing) would have skipped the e2e red the dispatch required, so the in-game 300 FE run is the family's red evidence; the unit test pins the rule after it |
| Fix record (run 51013441716, head `fd95877`) | ladder failure at `cargo fmt --check` (the import list wrapping in `cable.rs:41`), e2e skipped - the formatting was fixed by hand from the diff; no behaviour changed |
| Unit tests (hosted) | **105 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance.` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB12 filled the channel to `energy 150 FE`, the importer's pull read `energy 150 FE`, and after the range was cleared it still read `energy 150 FE`; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **150,013 B**, sha256 `cad3245e69979c71ee0b8ef830fc53f7f0d7859d1ba2b8bb43019cb58851256d`, 138 files, deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=18`; all eighteen read-open (`slice-41-visual-verdict-51014871951.txt`), PNGs deleted |

Visual: screenshots read-open 18 frame(s), sha256 9a070905211c776ead642fcfac9c0b2365d29e86cce8a27c3794169111a1db8a, b0483317d592b3f28dbff04606574dec00b855b803e1c00e886e2776ae3583a0, 0c276a778578ed1b443e6cbb44c307937bc20b07985db2a6c6a066dd9a7a8a4c, 08a20f545c415a93955ff05ba2b1d9dc9f7d9b6f716a39e9f64cc19b31b5e276, a5a5e7e57c03d57d45e8c7a2163ddbbd41d8d3f814a21d78451540956fc4853c, b507bda13ba321c15e82b9eaab5e58231674173418c8ed29d1696464e75dc171, ef6a44a553b07d30de3765195d9f01449839789615869b0bac6090179d8d7d33, 817964d6f2961b9f687f4600dd91b8d3e3ad5feb26cd54efdd879a4a2b59da8c, 65f58664af761af3ab6b48798ee0c0cda3a9a3dec06877bf7ef172ac9b90fd39, 2a32b27cf761439495e802fa48e94b813f8694bbfcb4070e0a76baf2790fbb10, fa2154b4986b9c98eed70c7b22f071c19be3e3c047f208fa5a62b1a568dee362, fafc2c22871a2bd8157d35c286d3f84a5f2f861b85399c4939e78b40c45e88cb, 8c51db8470d9073802e06aeb6b67253b70c266fef672f120406918cc92646cb4, e517540f5bc4878dc24d5688f35f5e1863ec5235571a329273c46b13b2d3d281, 5a771661aafd9beba4c46b9226a4c5977daca9a8982240f41fd6a2c648928347, 4788e0af1fcb90fde678eddacd72d4181861fc1ee0d94e6ee4d09ff2ad90132d, 4e4ec55a421e6588f086ee1e8a5ea47a3e86e8f8ea8ac09006f6bcc73d4bcc63, 66d2cf50370485e8021298c07382608154e832743c8394683e2571abd9bbe9a2, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 51014871951 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.31 changelog:** The network's energy channel is no longer doubled when a part pulls energy
through the interface handler the cable exposes. The handler and the importer were touching the same
channel - the handler debited the saved channel while the tick's pass re-saved its own copy plus the
pulled amount - so an Energy Importer facing a restored energy interface turned 150 FE into 300.
The pass now recognises the network's own handler and keeps its copy unchanged for that round trip,
as upstream's single energy storage nets zero. Proven in game: with a 100..200 range restored from a
carried interface item and 150 FE in the channel, the importer's pull left the channel at 150 FE,
before and after the range was cleared.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **item mirror of the energy round trip**: an Item Importer on a cable adjacent to an
item interface calls the exposed `ITEMS` handler's `extract` (which saves the root store) while the
pass re-saves its local store plus the imported stack, so the network gains the pulled items twice -
the same two-writers shape this slice fixed for energy.
**Why it fits `deep`:** the same handler moment and the same pass-local copy, on the item channel.
**In-game assertion:** with an Item Interface on a cable's west face and 8 cobblestone in the
network store, an Item Importer on the adjacent cable's east face pulling from that handler leaves
`/integratedtunnels info` reading `store 8 items`, not 16; the differential is the same rig with the
importer's face set to `none`, where the store stays 8.
**Re-gate first:** that `import_once` credits the local store after the handler's `extract` saved the
root (`cable.rs` `commit_import` + `InterfaceHandler::extract`), and that an Item Importer facing an
item interface's handler is reachable in game (the hopper phases prove the handler, not the
importer). The fluid mirror (`import_fluid_once` + the `FLUIDS` handler) is the same shape and follows.

## Slice 42: the item mirror of the energy round trip (0.2.32)

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, `package_format` 6,
`content_api` 0.2 (ARCHITECTURE.md §5). `horizon-mod.toml` and `Cargo.toml` both read `0.2.32`
(the next unused version: registry `main` carried 0.2.30 and no open submission PR existed; the
queued 0.2.31 snapshot/changelog awaiting publication was not touched).

**Gap line.** Slice 41's `## Next slice`: *"the **item mirror of the energy round trip**: an Item
Importer on a cable adjacent to an item interface calls the exposed `ITEMS` handler's `extract`
(which saves the root store) while the pass re-saves its local store plus the imported stack, so the
network gains the pulled items twice - the same two-writers shape this slice fixed for energy."*

### The re-gate at the pin (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the pass holds a local store copy and saves it at the end | `let mut store = channels.items;` (`cable.rs:2325`) and `set_stores(..., &store, ...)` (`cable.rs:2534-2542`) | **port-carried** |
| `import_once` credits the local store after the extract | `container.extract(...)` inside `host.transaction` (`cable.rs:1483-1488`), then `commit_import(store, ...)` (`cable.rs:1494-1502`) | **port-carried** |
| the interface handler's `extract` saves the root | `InterfaceHandler::extract` (`cable.rs:987-1017`): `store = store_at(root)`, `taken = store.remove(...)`, then `self.save(host, pos, &store)` through `merge_data` in the caller's transaction | **port-carried** |
| adjacent cables are one network | `collect_network` walks orthogonal cable neighbours (`runtime.rs`), `network_root` (`cable.rs:887-891`) | **port-carried** |
| an Item Importer facing an item interface's handler is reachable in game | the in-game RED run `51023325624`: the store grew from 8 to 2,816 items | **measured** |

Root cause: the pass's local copy and the handler's root write are two writers of one value inside
one transaction; the handler saves the store's debit, then the importer's `commit_import` adds the
same items to the local copy, and the final `set_stores` writes that copy over the debit.

### What the slice does

- **The pure rule** (`runtime.rs`): `ItemEnd { External, OwnChannel }` and
  `credit_item_import(store, moved, source)` - an external container's items join the store, while a
  pull through the network's own handler leaves it unchanged, because that handler already saved the
  same store's debit (upstream's network item store is one object).
- **The detector** (`cable.rs`): `own_item_channel` shares `own_interface_channel` with
  `own_energy_channel` (the block on the face is a cable of the same network carrying an interface on
  the face touching this one); `import_once` records it before the extract and hands it to
  `credit_item_import`.
- **The in-game phase DB13** (`tools/e2e.sh`): a hopper pushes 8 cobblestone into an Item Interface's
  exposed ITEMS handler, the hopper's place becomes an adjacent cable carrying an Item Importer on
  the face pointing at that handler, and `/integratedtunnels info` must read `store 8 items`, not the
  doubled store the stale copy produced; the importer's face is then set to `none` as the
  differential.
- **The version**: 0.2.32 (a product change - the delivered 0.2.31 package had the stale-copy rule).

### Deliberate deviations (item conservation)

| Upstream | Here | Why |
|---|---|---|
| the network item store is one object shared by the parts and the interface handler | the channel lives in the root cable's block entity and the pass keeps a tick-local copy | the port's channel has always been saved data; this slice makes the round trip explicit instead of sharing the object |

### Upstream defects fixed

**None.** This was the port's own bug, not the Java mod's: upstream's single store nets zero.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| An importer's pull through the network's own ITEMS handler | **tested** | DB13: the store held 8 before and after the pull, and after the importer's face was set to `none`; `runtime::tests::an_item_pull_through_the_networks_own_handler_nets_zero` |
| The handler's extract from outside the network | **blocked(no-external-extract-driver)** | slice 40's re-gate, unchanged: no exporter or terminal reaches the handler's extract |
| The fluid mirror of the same round trip | **not ported** | the next slice: a Fluid Importer facing an interface's `FLUIDS` handler writes the same root the pass re-saves |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.32 (run 51033488565)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **51033488565**, head `e4cc35a`, 106 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 51033488565 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (run 51023325624, head 20ffce0, harness only) | ladder green (105 tests) and the e2e failed at DB13: `FAIL: DB13 (the importer pull through the interface handler must net zero): the network store holds 2816 items, expected 8` + `EXIT:1`; the readout before the pull read `store 1 stack, 8 items (minecraft:cobblestone x8); status active`, after it `store 1 stack, 2816 items (minecraft:cobblestone x2816); status error` - the importer facing the interface handler is reachable and the stale copy doubles the store |
| Unit RED | none: the rule landed with the fix. A compile-red ladder would have skipped the e2e red the dispatch required, so the in-game 2,816-item run is the family's red evidence; the unit test pins the rule after it |
| Fix record (run 51030179847, head e9d8201) | ladder failure at `cargo fmt --check` (two `assert_eq!` calls the formatter keeps on one line), e2e skipped - formatting only, no behaviour changed |
| Unit tests (hosted) | **106 passed**, 0 failed (`unit.log`, `EXIT:0`; the new `an_item_pull_through_the_networks_own_handler_nets_zero ... ok`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `native-7ec3f5b-e9f319ac5ea3 built and selected for its instance.` (`native-build.log`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB13 filled the handler with the hopper's 8, the importer's pull read `store 8 items`, and with the importer's face `none` it still read 8; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **150,834 B**, sha256 `80b951538f1d9a45016a5cd933dbfd626fbfee2cc114f81c1a19092ce106f212`, deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `7ec3f5b  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=19`; all nineteen read-open (`slice-42-visual-verdict-51033488565.txt`), PNGs deleted |

Visual: screenshots read-open 19 frame(s), sha256 8e14da14513c728d3d144bc253d46d3d1669780de7434d27c9ba164e0db1c434, 98b03fe46cab0e6e9ac8a8145fdfd621f90339e1aaaa730d67441be7e793c52f, 2e84a8fc498928ab8f56b5c6a4b13dc48dc40e0979e04a9e4337ff7b96f9bdde, 8dbfd67591e2f139e99772efa0b6ba11f46566bd59a7ff20facbc8521396cef7, 04ce4a86a1842c411433ab571153946d4eab231241cd1c68cf7eac21b4d5393c, 9f3ecc0a4726e36734ac31fea721f7de96079529ce37dde884485acdc459231f, be9d0f59f388e679b6cf519deece9d96635195a81fb7e353beaebaa6e6078193, 9adc6e95159974e5f0025795f30f4960e5c061ed04838e544df4418f51cb9b6a, 81ee685737433ecc95d8ff9a87d64542a31b2ae28effa2515208e1acb9635bc0, 31f6a4c3fd210cc92feb8b0950959359112bd40b124d2e89ff49e22911dbd9aa, d9f61ddd14bc48c1befc23359bfea029629b975c9bce956b05eb6ac9472d66af, 7e984235240047e6c705287ff8683dc430601ea55c924e0bbc038a69d25b1c4a, f681190d21936d5a29c6c335c6c93665321ae202f73b63dd67d6c8d4d9e9ed23, b27c9ee35a8c17873a6d043cdf65ebfc610c369ad661e4137e076469caef37d4, 5d8e5d1c6afc481b74f252d2bceef2b1567da3a934048fea684a892435f98645, 3ff708853f58e63409b5d136a90dece5048a40c1435ccbeafe0f11dabdbcb4eb, 33d3b2ff6ea3c4442c6702439f8ad1a92881def9cc81fe059fbdef09ef4c8e42, 92361a32766a407f7274c8ecafaaa781f9f183d8cbb9b4176f17016a222da8f9, 451ab0fa149eb875e9d5b70b406db3e6e47a0b073e34d32bece28f1ff7886bd7, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 51033488565 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.32 changelog:** The network's item store is no longer doubled when a part pulls items
through the interface handler the cable exposes. The handler and the importer were touching the
same store - the handler saved the store's debit while the tick's pass re-saved its own copy plus
the pulled stack - so an Item Importer facing an item interface turned 8 cobblestone into a growing
store. The pass now recognises the network's own handler and keeps its copy unchanged for that
round trip, as upstream's single item store nets zero. Proven in game: with 8 cobblestone in the
store of an interface's exposed handler, the importer's pull left the store at 8 items, and with the
importer's face set to none it stayed 8.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **fluid mirror of the round trip**: a Fluid Importer on a cable adjacent to a fluid
interface calls the exposed `FLUIDS` handler's `extract` (which saves the root fluid channel) while
the pass re-saves its local copy plus the imported amount, so the network gains the pulled fluid
twice - the same two-writers shape this slice fixed for items and slice 41 for energy.
**Why it fits `deep`:** the same handler moment and the same pass-local copy, on the fluid channel.
**In-game assertion:** with a Fluid Interface on a cable's west face and 1000 mB in the fluid
channel, a Fluid Importer on the adjacent cable's east face pulling from that handler leaves
`/integratedtunnels info` reading `fluids 1000 mB`, not 2000; the differential is the same rig with
the importer's face set to `none`, where the channel stays 1000 mB.
**Re-gate first:** that `import_fluid_once` credits the local channel after the handler's `extract`
saved the root (`commit_fluid_import` + `InterfaceFluidHandler::extract`), and that a Fluid Importer
facing a fluid interface's handler is reachable in game (the bucket phases prove the handler, not
the importer).

## Slice 43: the fluid mirror of the round trip (0.2.33, re-cut at c666da0)

**Pin.** Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.114, `package_format` 6,
`content_api` 0.2, game 26.3 (ARCHITECTURE.md §5, adopted 2026-12-23). The package was re-cut with
`ports/tools/repin-port.sh integratedtunnels --apply` (the version kept at **0.2.33**, no double
bump), `.horizon/sdk` staged from `ports/_shared/sdk/c666da0/`, and `tools/e2e.sh`'s `PIN_BIN`
re-pointed from the retired `horizon-11cd443` folder to `ports/_shared/bin/horizon-c666da0`.
`horizon-mod.toml` and `Cargo.toml` both read `0.2.33`.

**Gap line.** Slice 42's `## Next slice`: *"the **fluid mirror of the round trip**: a Fluid
Importer on a cable adjacent to a fluid interface calls the exposed `FLUIDS` handler's `extract`
(which saves the root fluid channel) while the pass re-saves its local copy plus the imported
amount, so the network gains the pulled fluid twice - the same two-writers shape this slice fixed
for items and slice 41 for energy."*

### The re-gate at the pin (measured 2026-12-23, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the pass holds a local fluid copy and saves it at the end | `let mut fluids = channels.fluids;` and `set_stores(..., &fluids, ...)` | **port-carried** |
| `import_fluid_once` credits the local channel after the extract | `container.extract(...)` inside `host.transaction`, then `credit_fluid_import(fluids, ...)` | **port-carried** |
| the fluid interface handler's `extract` saves the root | `InterfaceFluidHandler::extract`: `fluids = fluid_store_at(root)`, `taken = fluids.remove(...)`, `self.save(host, pos, &fluids)` through `merge_data` in the caller's transaction | **port-carried** |
| adjacent cables are one network | `collect_network` walks orthogonal cable neighbours (`runtime.rs`), `network_root` (`cable.rs`) | **port-carried** |
| a Fluid Importer facing a fluid interface's handler is reachable in game | the in-game RED run `51229768478`: the channel grew from 1000 to 47000 mB | **measured** |

Root cause: the pass's local copy and the handler's root write are two writers of one value inside
one transaction; the handler saved the channel's debit, the importer credited the local copy, and
the final `set_stores` wrote that copy over the debit.

### What the slice does

- **`FluidEnd { External, OwnChannel }`** and **`credit_fluid_import`** (`runtime.rs`) - the pure
  rule: an external tank's fluid joins the channel, while a pull through the network's own handler
  leaves it unchanged, because that handler already saved the same channel's debit (upstream's
  network fluid channel is one object). Unit test
  `a_fluid_pull_through_the_networks_own_handler_nets_zero` pins it (the own channel at 1000
  stays 1000, an external one goes to 2000, a zero move changes nothing).
- **`own_fluid_channel`** (`cable.rs`) - the face block is a cable of the same network carrying a
  fluid interface on the face that touches this one; it shares `own_interface_channel` with
  `own_energy_channel`/`own_item_channel`.
- **`import_fluid_once`** - records the far end before the extract and keeps
  `credit_fluid_import`'s answer as the pass's channel.
- **The in-game phase DB14** (`tools/e2e.sh`) - a water bucket fills a Fluid Interface's exposed
  handler (1000 mB), the lane is rebuilt as two adjacent cables (interface west on one, Fluid
  Importer east on the other), and the readout must stay at `fluids 1 stack, 1000 mB
  (minecraft:water x1000 mB)` - not the doubled channel the stale copy produced; the importer's
  face is then set to `none` as the differential; the SELFTEST leg asks for growth.
- **A screenshot in the same default e2e leg** - `fluid-import-round-trip.png` (the harness has
  twenty screenshot calls).

### The c666da0 re-cut (the pin's breaking surface this port used)

The campaign pin is an identity field, so the port was re-cut before compiling. Three breaking
entries touched this port's code:

| Breaking entry | What changed | The port's fix |
|---|---|---|
| `Registrar::block_capability` / `block_capability_before_game` | the provider is now `Fn(&dyn LevelHost, [i32; 3], Option<Direction>, BlockState, Option<BlockEntityRef>, &mut CapabilityOffer<'_, T>)` - a read-only discovery call that offers a lazily built handler - instead of a `ServerHost` closure returning the handler | `readonly_interface` (`cable.rs`) reads the effective parts (block state's `part_<face>` + saved `world_<face>`) and the saved compound through `LevelHost::{state_property, block_entity_data}`; `item_interface_at`/`fluid_interface_at`/`energy_interface_at` decide presence with the same rules the pass uses; the handlers now take the decided filter (`interface_handler(level, cable, filter)`, …) and are offered from that decision, so the presence answer and the handler agree |
| `ModEnergyBuffer` gained `facing` | the field turns the insert/extract faces with a block-state property | the cable's faces are fixed to the world: `facing: None` |
| types `BlockProviderOf` etc. | the provider adapter's type changed | not named by this port (only through `block_capability`) |

The other hash-changed hooks/handles/types (`can_survive`, `living_breathe`,
`state_for_placement`, `use_animation`, `ChunkAccess`, `GuiDraw`, …) are not used by this port.
The green run below proves the whole interface family still works through the new provider shape.

### Deliberate deviations (fluid round trip)

| Upstream | Here | Why |
|---|---|---|
| the network fluid channel is one object shared by the parts and the interface handler | the channel lives in the root cable's block entity and the pass keeps a tick-local copy | the port's channel has always been saved data; this slice makes the round trip explicit instead of sharing the object |
| the capability provider answers from a full server host | it answers from the read-only view (state + saved compound) and offers a lazily built handler | the pin's provider shape; the green run's interface and hopper phases prove it |

The packed `README.md` was not edited for this rule: it already documents the fluid tunnel
(without claiming anything the slice changes), and README is packed, so a doc-only edit would
re-cut the verified package and re-run the whole pipeline; the rule is recorded here and in
`VALIDATION.md` instead.

### Upstream defects fixed

**None.** This was the port's own bug, not the Java mod's: upstream's single fluid channel nets
zero.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| A Fluid Importer's pull through the network's own `FLUIDS` handler | **tested** | DB14: the channel read 1000 mB before the pull, 1000 after it and 1000 after the face-none differential (the RED run `51229768478` read 47000); `runtime::tests::a_fluid_pull_through_the_networks_own_handler_nets_zero` |
| The item and energy mirrors | **tested** | DB13 (0.2.32), DB12 (0.2.31), every phase re-proven in this run |
| The handler's extract driven from outside the network | **blocked(no-external-extract-driver)** | slice 40's re-gate, unchanged |
| The capability provider's presence answer (state + saved parts from the read-only view) | **tested** | every interface and hopper phase in this run passes through it (the hopper's `has_block_capability` pre-check included) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.33 (run 51347597822, c666da0)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **51347597822**, head `92f483c`, 107 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 51347597822 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| In-game RED first (run 51229768478, head adcd4713, at 7ec3f5b, harness only) | ladder green; e2e `FAIL: DB14 (the importer pull through the interface handler must net zero): the fluid channel holds 47000 mB, expected 1000` + `EXIT:1` |
| Re-cut/compile records | run 51343773425 (`fmt` diffs: one provider chain and three `assert_eq!` layouts), run 51344974762 (`E0308` in `energy_interface_at`; `E0063` `ModEnergyBuffer` missing `facing`), run 51346008139 (clippy `needless_borrow` on the state property value) - all fixed from their logs, no behaviour change |
| Unit tests (hosted) | **107 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | `Compiling integratedtunnels (1 of 1)`; `native-c666da0-b221d0b74cca built and selected for its instance.` |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB14 as above, every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **152,575 B**, sha256 `2cfee618d3a05a2964a45cf126fae6093d1deed69ace8ddd6c5bcaa92f0cec3b`, deployed at `ports/integratedtunnels/integratedtunnels.hmod` (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `c666da0  made for`, `EXIT:0` (`package-fits.log`) |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |
| Screenshots | `SHOT_GATE=PASS frames=20`; all twenty read-open (`slice-43-visual-verdict-51347597822.txt`), PNGs deleted |

Visual: screenshots read-open 20 frame(s), sha256 95bed1b6e549028c968c725c72d34127bc8bd1f1cd64e9461aa3b7db17d609a4, 75d45304033f3b63a6802fdcc72a042f2229f639fc09ba720e5ee4219285d6c4, f1de64b3910619f1b41d605c521dcbb770dfe482f685de3e72cadae1e88f6328, 3c3a0bea4fad2ffd93fab213351190fb137ecb4e324d8d4aad2db55972404a0f, 9bf029f15f8f0952a9525f3e1ca6dc601f759c164e3675ac82bbe853dec7d148, 76a3065a212b4b84493f9d097eae70f06e3d002811d390cddf7fafa1f163b606, 3d47e45e48226629da5624e79ff187c545dcd89477b95bd68a2f9ddea926c619, eac112988e405eb5b93d3b27e130e6d655acca05957a06a5204cf8676643dfd3, 153b35eca76338c8203d1d70b9180ef218cb7bfeeeed58494990bb8509ae5477, d3141978a7e7c5d83d275d951078097712bfc1f3536c701d7b645eb43384c39c, 1b4133b4bd2ecbe70bad800bca66e97e2b8451a21879e5d07a4c1afb34a3dfe0, 50f44b4f4ffba95ec123114d6d71b3ed6987f94175990b2545fc5b0064a85ba1, 7b0d0895279d4929b5c4cae44f1dbbd2e48083b5ec29aaf0fbe80d15def8bf14, a3c9275333d7967aefe5256256147b218c1787d4b64882d02a67c91a85d99ba0, c7c6aac9fe474ebacb733e5458e031184d25bb302e64fe15eb45038e079d1e41, c8cb35eec90719f17f8ec72f8102dcbebaa2b9a07290462d9320d30b09494f25, ba236879dec7122adf9469ff1fae4d47f78fedf865d370d126f90a0e567cb858, de21ab5cacd73f84ee057724e1f5e8f93af2a971be364757905bd49025642220, 6210ff45a8195a318cee792a1af59b9fa15eda08e5f30718cb89465bbfc436b1, 1a90e0829ee473eb21f89bfc90959dd1e7a96072691479c62987ce410c0bebde, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 51347597822 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.33 changelog:** The network's fluid channel is no longer doubled when a part pulls fluid
through the interface handler the cable exposes. The handler and the importer were touching the
same channel - the handler saved the channel's debit while the tick's pass re-saved its own copy
plus the pulled amount - so a Fluid Importer facing a fluid interface grew the channel from 1000
to 47000 mB. The pass now recognises the network's own handler and keeps its copy unchanged for
that round trip, as upstream's single fluid channel nets zero. Also re-cut at Horizon `c666da0`
(mixins `4b21053b`, launcher 0.2.114): the capability providers were adapted to the pin's new
discovery shape (a read-only view offering a lazily built handler) and the cable's energy terminal
declares `facing: None`. Proven in game: with 1000 mB in the channel of a fluid interface's
exposed handler, the importer's pull left the channel at 1000 mB, and with the importer's face set
to none it stayed 1000.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the restored item filter on the **extract** side of the exposed `ITEMS` handler:
DB9 drove a hopper *inserting* under a restored filter; the handler's `extract`
(`InterfaceHandler::extract`, the hopper N3 proved as an external driver) has no in-game leg
under a restored filter yet.
**Why it fits `deep`:** the same part-carrier moment and the same saved key, on the handler's
other direction, with the hopper as the driver.
**In-game assertion:** after a `minecraft:cobblestone` filter is carried back onto a cable's
face and the store holds 8 cobblestone + 8 dirt, a hopper below that face pulls only the
cobblestone (`/integratedtunnels info` reads `store 8 items (minecraft:dirt x8)` and the hopper
holds 8 cobblestone); after `/integratedtunnels filter <pos> <face> none` the dirt leaves too.
Exact `ctl` checks: `ctl container` on the hopper and `ctl chat "/integratedtunnels info <x> <y>
<z>"` reading the store line.
**Re-gate first:** that a hopper below the face reaches the handler's `extract` at the pin (N3
proved it against an unfiltered interface) and that `filter_matches` gates `extract` on the same
`filter_<face>` key the restore writes.

## Slice 44: the restored item filter on the extract side of the exposed ITEMS handler (top-up, evidence-only, 0.2.33 kept)

**Pin.** Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.114, `package_format` 6,
`content_api` 0.2, game 26.3 (ARCHITECTURE.md §5, adopted 2026-12-23). `horizon-mod.toml`
and `Cargo.toml` both read `0.2.33`: no bump, because no product byte changed (the only
change is the harness `tools/e2e.sh`, which the package does not carry).

**Gap line.** Slice 43's `## Next slice`: *"the restored item filter on the **extract** side of
the exposed `ITEMS` handler: DB9 drove a hopper *inserting* under a restored filter; the
handler's `extract` (`InterfaceHandler::extract`, the hopper N3 proved as an external driver)
has no in-game leg under a restored filter yet."*

### The re-gate at the pin (measured 2026-12-23, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the restored item id reaches the handler's `extract` through the same `filter_<face>` key | one key function: `save_filter` writes `filter_tag(face)` (`cable.rs:463-484`), `removal_state` reads it before the clear (`:514-520`), `item_interface_at` reads it for the handler (`:1050-1062`), and `place_part_from_item` restores it from the carried item on the clicked face (`:2769-2778`, `face_of_normal` at `:2725`) | **port-carried** |
| `filter_matches` gates `extract` | `InterfaceHandler::extract` (`cable.rs:988-1018`): the item check at `:1000`, the filtered-view slot check at `:1009` (`filtered_stack`, `runtime.rs:2067`), then the store debit and save at `:1013-1014`; `size`/`resource`/`amount` list the same filtered view (`filtered_slots`, `runtime.rs:2056`) | **unit fact (already product code)** |
| a hopper below the face reaches the handler's extract | `hopper_suck` pulls from the block above (`machines/mod.rs:1761`) and `suck_from_container` queries the part above on `Direction::Down` (`:1809`); N3/N3b drove exactly this against an unfiltered Item Interface (the store emptied into the hopper, and the no-handler rig moved nothing) | **stamped + measured in game** |
| the removed part's item carries its filter and restores it | DB2/DB4 (slices 32/33), DB9 (slice 38) | **measured in game** |

Nothing is `blocked(<symbol>)`, and no product gap was found: the extract side is gated by
the same filter the restore writes. Evidence:
[`../_shared/evidence/integratedtunnels/item-handler-extract-regate-2026-12-23.txt`](../_shared/evidence/integratedtunnels/item-handler-extract-regate-2026-12-23.txt).

### What the slice does

- **The in-game phase DB15** (`tools/e2e.sh`) - a Filtering Item Interface with
  `minecraft:cobblestone` is removed by a survival empty-hand sneak click, its item clicked
  onto another cable's **down** face (the readout reads `filters down=minecraft:cobblestone`),
  an Item Importer on that cable's west face fills the store from a chest with 8 cobblestone +
  8 dirt, and a hopper directly below the face pulls from the exposed handler: only the
  cobblestone left (the readout read `store 1 stack, 8 items (minecraft:dirt x8)`, the hopper
  held exactly its 8 cobblestone). After `/integratedtunnels filter <pos> down none` the dirt
  left too (the store read 0, the hopper held the 8 dirt): the restored filter was the
  restriction.
- **The arena floor extended to z=26** - DB15's stand position was outside the old floor
  (z<=24) and the first run's frame was the death screen (`Player48369 fell out of the world`,
  run 51383742704); the floor is the root fix, as in slice 40.
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/restored-item-handler-extract.png"` after DB15 (the harness now has twenty-one
  screenshot calls).
- **No product code changed.** The extract filter was already implemented
  (`InterfaceHandler`, slice 11) and this slice adds the in-game leg only.

### Deliberate deviations (extract handler filter)

| Upstream | Here | Why |
|---|---|---|
| the removed part's item carries aspects, priority and the simulated player's inventory | only the filter (id or range) travels | slices 32/33's deviation, unchanged |
| the filter is a full `ItemStack` predicate (check NBT, count) | item-id equality | the channel stores an id (slice 2's deviation) |
| the hopper above the interface's face | the hopper directly below the interface's down face | a hopper pulls only from the block above it; the down face is the only geometry where a hopper can drive the handler's extract |

### Upstream defects fixed

**None found in this slice's path.** The filter is written, read and applied through the same
`filter_tag()` key on the restore, the slot view and both handler directions; the in-game leg
(the hopper taking only the cobblestone under the restored filter, then the dirt after the
clear) found no inconsistency.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The restored filter gates the exposed `ITEMS` handler's **extract** | **tested** | DB15: under the restored cobblestone filter the hopper below pulled only the cobblestone (store `8` dirt, hopper `8` cobblestone); after the clear the dirt left too (store `0`, hopper `8` dirt) |
| A hopper below the face as the handler's external extract driver | **tested** | N3 (unfiltered) and DB15 (restored filter) |
| The handler's extract filter is the same saved key the restore writes | **tested** | DB15's refusal/accept pair plus the shared `filter_tag()`; the re-gate table above |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.33 (run 51392563569)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **51392563569**, head `acfb4dd`, 107 tests). The first
run of the new phase, **51383742704** (head `a0dc35d`), was green too but its DB15 frame was the
death screen; the floor fix is the re-cut above.

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 51392563569 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| Unit tests (hosted) | **107 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | the workflow's native build step succeeded (e2e job green) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB15 as above; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **152,575 B**, sha256 `2cfee618d3a05a2964a45cf126fae6093d1deed69ace8ddd6c5bcaa92f0cec3b` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `c666da0  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=21`; all twenty-one read-open (`slice-44-visual-verdict-51392563569.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 21 frame(s), sha256 f0e6238728d961629e7163747f3f276e9a39c0d1e87ee88c5d8c24e38a056a0d, 14fc8316884cf876d8c84d0ac247763a15a0af452535a79c98fdb64d972908ab, a7b87f5826df9fd3fdcaeebc9663d82fbf367621f6a07ffdd1d92244c6a2a8b1, 2fbfc013bae806a6c909edf66a04e6f7345282439058c2c155b7c82f0a2601ae, 082b5b99af8a23ecad9b53ccbf1e5e509a01395879cb99e6e434a2907cf734c8, 4a70c43091fa1f9cea8882cb415aef788901cd5a236140c361b2215cada42b72, 81688cd29f1c1aeaeb5d8eeabe34a901397386fde98e82b8254f236fe79d8f4f, ce51d360d127d6805c6df0a46eff1324b810828d8aebc69c1c526c843a6f378f, 944cc412f1bce4ef9ed8cb7c1cb337321dc7de3174ae08d541addb830f9b9899, 41c23af4d8096803835f9c6fd56228831bd9e3739a631eaadc5970e67c697603, 1672e3fb2735376bfec155b54a15557bb95ca8b8ca3b1c6e1389f8fc6c53801b, 4618990ffb474b1e8d1fb8fa4d52c20a6522a674c9158c5f060e371dc449ab0b, d0f6f0f518249cad19d56018c3e6ee8c5adca5d8daa3ced2e2311185174474e8, 13da6667ca64ce958049ef70575e8bee12d28d5995d8f885f36c1e51be941227, 5a125198b5e77ca862914dd6834b3676cbbc3d6081994995caf9c19f32be876c, 43ecbc52c5549177f38627f6fb06fa4da92e3a1936be020bb1e88b9ca8d96f14, 0d0e7854ca34e27500156e76aedbcf599d4016ae04abdc2ccc5e6b563b3b076b, b9546443bdac5bad0d134a038bf5671b3a587d6cc400cd01f17ac8b46987ee78, 8cbfba659c3f2e3de0c427e1a6fa297e7d8f974c0cc3a07b39978a3e336f9b34, cd70c6f149ce3ed62791f1947499b7eecd7801ea99c8fae56549e03b398c2528, dfb46016427289d3541e568db3404fd66549603700547017a2b643ec9e94d2de, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 51392563569 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.33 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the exposed handler's **insert** side under a restored filter from a *hopper below the
face* is proven (DB9, west face), but the **filtered slot view while the filter matches nothing
and the store is non-empty** has no in-game leg: N2/DB9 always had at least one matching entry.
**Why it fits `deep`:** the same part-carrier moment and the same saved key, read through
`filtered_slots`' `max(1)` empty-slot rule.
**In-game assertion:** with a `minecraft:cobblestone` filter restored on a cable face whose store
holds 8 dirt only, a hopper above the face inserts 8 cobblestone into the empty slot the view
lists (the store reads 16: cobblestone 8 + dirt 8), while a hopper above the same face with no
filter inserts into the dirt entry instead; exact checks with `ctl container` on the hopper and
`ctl chat "/integratedtunnels info <x> <y> <z>"`.
**Re-gate first:** that `insert` accepts an index the filtered view lists as empty (it ignores
`index` and checks only `filter_matches`, `cable.rs:958-986`) and that the hopper above the face
is the insert driver N2 proved.

## Slice 45: the filtered slot view while the filter matches nothing (top-up, evidence-only, 0.2.33 kept)

**Pin.** Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.114, `package_format` 6,
`content_api` 0.2, game 26.3 (ARCHITECTURE.md §5, adopted 2026-12-23). `horizon-mod.toml`
and `Cargo.toml` both read `0.2.33`: no bump, because no product byte changed (the only
change is the harness `tools/e2e.sh`, which the package does not carry). The registry main
newest was 0.2.33 with no open merge request before the slice, so 0.2.34 would have been
the next unused version had a bump been needed.

**Gap line.** Slice 44's `## Next slice`: *"the exposed handler's **insert** side under a
restored filter from a *hopper below the face* is proven (DB9, west face), but the
**filtered slot view while the filter matches nothing and the store is non-empty** has no
in-game leg: N2/DB9 always had at least one matching entry."*

### The re-gate at the pin (measured 2026-12-24, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| `insert` accepts an index the filtered view lists as empty | `InterfaceHandler::insert` (`cable.rs:958-986`): `_index` is unused, the only gate is `filter_matches(self.filter.as_deref(), &item)` at `:972`, then `store.add` and the root save at `:981` | **port-carried** |
| the filtered view lists one empty slot when nothing matches | `filtered_slots` (`runtime.rs:2056-2063`) counts the passing entries and takes `.max(1)`; `filtered_stack` (`:2067-2077`) is `nth(slot)` over them, `None` for the empty slot | **unit fact**, already pinned by `a_filtered_interface_lists_only_the_stacks_the_filter_passes` (`runtime.rs:3869`, a diamond filter over a cobble+stick store) |
| a hopper above the face drives the handler's insert | `hopper_eject` → `item_part_at(front, Up)` → `eject_into_part` (`machines/mod.rs:1557-1601`) calls `insert_any`, which loops `0..size` and calls `insert` (`resource.rs:590-605`); N2 proved it in game (the hopper's 8 reached the store; with no interface it kept them) | **stamped + measured in game** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../_shared/evidence/integratedtunnels/filtered-view-regate-2026-12-24.txt`](../_shared/evidence/integratedtunnels/filtered-view-regate-2026-12-24.txt).

### What the slice does

- **The in-game phase DB16** (`tools/e2e.sh`) - a hopper beside the work cable's west face
  seeds its store with 8 dirt through a plain Item Interface (DB9's driver). A
  `minecraft:cobblestone` filter is set on a second cable's up-face Filtering Item
  Interface, that part is removed by a survival empty-hand sneak click, and its item is
  clicked onto the work cable's **up** face (the readout reads `filters up=minecraft:cobblestone`
  while the store still reads 8 dirt). A hopper above the up face inserts 8 cobblestone:
  the view passes no stored entry, so it lists **one empty slot**, and the insert lands
  there because it ignores the index (`store 2 stacks, 16 items (minecraft:dirt x8,
  minecraft:cobblestone x8)`). The differential clears the filter and loads the hopper
  with dirt: the view then lists the dirt entry and the dirt merges into it (`store 2
  stacks, 24 items (minecraft:dirt x16, minecraft:cobblestone x8)`).
- **The arena floor extended from z=26 to z=30** - DB16's hopper stand at z=28.5 was
  outside the old floor and the first green run's frame was the death screen
  (`Player61997 fell out of the world`, run 51440286332); the floor is the root fix, as in
  slices 40 and 44.
- **A screenshot in the same default e2e leg** - `ctl screenshot
  "$SHOT_DIR/restored-filter-empty-slot.png"` after DB16 (the harness now has twenty-two
  screenshot calls).
- **No product code changed.** The index-blind insert and the `max(1)` view were already
  implemented; this slice adds the in-game leg and no unit test, because the pure rule is
  already pinned and a duplicate test would pass immediately and prove nothing.

### Deliberate deviations (filtered slot view)

| Upstream | Here | Why |
|---|---|---|
| the interface's handler is one network-wide inventory | the view is the saved filter over the root cable's store, one part per face | slices 10-11's shape |
| the store is seeded through the same face that is later filtered | seeded through a plain interface on the west face, because the up face must stay free for the restore clicks | the store lives on the cable, shared by every face |
| the filter is set by the settings GUI | set by the harness command on the source cable, then carried by the real removal/placement | the restore path is DB9/DB15's proven family; this slice reads the same saved key |

### Upstream defects fixed

**None found in this slice's path.** The view, the insert gate and the hopper driver agree
with each other: the empty slot the view lists is exactly the slot an index-blind insert
takes, and the no-filter differential inserts into the listed entry.

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The filtered slot view while the filter matches nothing and the store is non-empty | **tested** | DB16: under the restored cobblestone filter (store 8 dirt only) the hopper's 8 cobblestone entered, the readout reading `store 2 stacks, 16 items (minecraft:dirt x8, minecraft:cobblestone x8)` |
| `insert` accepts an index the view lists as empty (the index is ignored) | **tested** | DB16's filter leg plus the `cable.rs:958-986` re-gate; the alternative (`filtered_slots` without `max(1)`) would leave the hopper full and the store at 8 |
| The no-filter view lists the stored entry and the insert lands there | **tested** | DB16's differential: after the clear the hopper's dirt merged into the dirt entry (`minecraft:dirt x16`) |
| A hopper above the up face as the insert driver | **tested** | N2 (unfiltered) and DB16 (restored filter) |
| Every other row | unchanged | the slice tables above |

### Ladder measured for 0.2.33 (run 51449617905)

Hosted (Tier G primary, `gh-slice.sh` on `test/github-actions-integratedtunnels`, author repo
`AdLf0208/integrated_tunnels`; green run **51449617905**, head `a03cd8d`, 107 tests).

| Step | Result |
|---|---|
| ROUTE_DECISION | no dispatch: the `prepare` push triggered run 51449617905 on the default `ubuntu-24.04` runner (GitHub Actions primary) |
| First run of the new phase (RED) | run 51434212770 (head e73a335): ladder green; e2e `FAIL: DB16: the item filter did not travel through the removal: no filters line` + `EXIT:1` (the seed part still held the up face: `this cable face already holds a part (up)`) |
| Second run (superseded) | run 51440286332 (head 5bada91): ladder and e2e green, but its DB16 frame was the death screen (the stand was off the floor); the floor fix above is the re-cut |
| Unit tests (hosted) | **107 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | the workflow's native build step succeeded (e2e job green) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB16 as above; every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **152,575 B**, sha256 `2cfee618d3a05a2964a45cf126fae6093d1deed69ace8ddd6c5bcaa92f0cec3b` - the same bytes as before the slice, re-deployed by the mirror (`package-deployed.txt`) |
| Registry check | `CHECK_EXIT=0` (`package-check.log`) |
| Fits the pin | `c666da0  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=22`; all twenty-two read-open (`slice-45-visual-verdict-51449617905.txt`), PNGs deleted |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

Visual: screenshots read-open 22 frame(s), sha256 823511ff79187e7105a5bddd84315ca90110998b27dc027c88db3f4dd95718c5, c193eb99fbd7e82ffdf19a024812c2e9576aa6e05d724549888761978e1825d3, 1c472710f2b7697afee6e7972ed18431868c4a17e7dbdb97776e0737a5f86a88, 4dfa8f77798411fe9461f036f10ff2601d3b34da30d47b833af0e6ab5249b95d, c5b1e60ab64992e8ed4586896905478a3702e19221d5885188c391e93befade5, 3866265b0b58720a094ce4ce0ecf83a54d4936aa10ecc48ad2d68880ea0529ab, 49468056abc8a8fd928b516e2d6d2f2cbbc57a616b60d3c5436354ac54ed2d3b, 68970a117edabe41725ffcb3a570dc6f9cd3966d99da5238325ede84803dca27, b2797c357431fa69d2e41f29c4f8215b2528a034a2dfca7fe1faed1b41ea9507, 1d80d77b49d46674596478109a9e884291aee0cf31827e363ea76fa408eb81f4, da60d3a78f429619fe4d4d954da673e8580fa4a86f3c98e5e71d86fedebeb524, dabc9d7c7a88b54af2b7e56385d061a93764610175cc874c3f3c3fe50f5cbfc3, e786b85d5a611ec93e49635c1444caaf3f4ef67ee2a2a1e0d93b8f21ebb5992c, 9613cccb0311c9e14a100c3dc9b645c7722ee86c45a8c74f05caf1fc6a6b0e83, e5bd5c8b3b1ed6f98c5f1c4446d4ed500dabda49c84967a1ae7df2725e6c4703, 917e292f3f28983e9a3f27091b79670905641af62848e0fbd5c7027945c1b0f4, e0c98fa0dde3f9adc749454a36b704319f0509ce7d1d63ec762849fda5dc786b, 161d57544384ff03e1187f518af86a4378bf6230a66b032df348bd1306b7f170, e40a07eb0167805f3844ceefa0489bfe710e33c7b5362b28f66d1db1ce28a36f, d8c0c5c7a7ef7f4b8cd6b20243ed5c3c9c97fe18e73f0cee5349fc2004f8be79, e3f740c0afe7adda542ecdb8e5183048f9a6971c97dbfde92f2bf372385e0a83, 304c57d94b9a1710c2b200c8909aece9dda806f768be566b66698d1c96bc61c7, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; the prepare push triggered run 51449617905 on the default ubuntu-24.04 runner); single backend: no other backend tried

**0.2.33 changelog:** unchanged - no product bytes changed in this slice.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the exposed handler's filtered view on the **extract** side while the filter
matches nothing: DB15 pulled the matching cobblestone under a restored filter; the case
where the view lists an **empty** slot has no extract leg.
**Why it fits `deep`:** the same part-carrier moment and the same saved key, read through
`filtered_stack`'s `None` in `InterfaceHandler::extract` (`cable.rs:1009-1012`).
**In-game assertion:** with a `minecraft:cobblestone` filter restored on a cable's down
face whose store holds 8 dirt only, a hopper below the face pulls nothing (the store
stays 8 dirt, the hopper empty); after `/integratedtunnels filter <pos> <face> none` the
hopper pulls the 8 dirt (the store 0, the hopper 8 dirt). Exact `ctl` checks:
`ctl container` on the hopper and `ctl chat "/integratedtunnels info <x> <y> <z>"` reading
the store line.
**Re-gate first:** that `extract` refuses the empty listed slot at the pin (it reads
`filtered_stack(&store, index, filter)` and returns 0 when it is `None`, `cable.rs:1009-1012`)
and that the hopper below the face is the extract driver N3/DB15 proved.

## Slice 46: the ee172b7 pin re-cut and the DB16 re-proof (0.2.34)

**Pin.** Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.123, `package_format` 6,
`content_api` 0.2, game 26.4.1 (ARCHITECTURE.md §5, new campaign pin 2026-12-24).
**Port:** `ports/integratedtunnels` - class `content`, tier `deep`, licence MIT (rank 0), status
`ported`. **Package:** `integratedtunnels.hmod` **152,663 B**, sha256
`f0ce705259bdc7e16feaf64e7f206e0ffc9bf9ce16a83c15b72f0eaa6f558916`, manifest **0.2.34**.

Registry state at the gate: `main` carries **0.2.33** (PR #3745) and no open submission PR;
`licence-gate.py integratedtunnels` -> MIT `status=ported -> dispatchable` exit 0;
`dispatch-gate.py integratedtunnels` -> OURS on main (publish an Update, never an Add) exit 0.
Nothing was published from this slice.

### What changed (re-cut + pin adaptation only)

- `ports/tools/repin-port.sh integratedtunnels --bump patch --apply` (exit 0): `horizon-mod.toml`
  0.2.33 -> **0.2.34**, game 26.3 -> **26.4.1**, horizon `c666da0...` -> `ee172b7...`, mixins
  unchanged `4b21053b...`; `.horizon/sdk` staged from `ports/_shared/sdk/ee172b7/`.
- `Cargo.toml` version aligned to **0.2.34**; `tools/e2e.sh` pin paths re-pointed to
  `ports/_shared/bin/horizon-ee172b7` and `.../horizon-client/26.4.1`.
- `src/lib.rs` pin adaptation of the three capability registrations and the cable energy buffer:
  `Registrar::block_capability` (4-arg closure at this pin) -> `block_capability_offer` for the
  `ITEMS` and `FLUIDS` providers and `block_capability_before_game` ->
  `block_capability_offer_before_game` for `ENERGY`, each using the 6-arg discovery closure
  `|level, _pos, side, state, entity, offer|` offering a lazily built handler (`offer.offer`); the
  removed `ModEnergyBuffer.facing` field dropped from the cable terminal registration.
- No product logic changed beyond the pin adaptation; the DB16 filtered-slot-view behaviour from
  slice 45 is unchanged in `cable.rs`/`runtime.rs` and is re-proved in game on the new pin.

### Red / green hosted evidence (Tier G primary, author repo `AdLf0208/integrated_tunnels`)

The shared template was still at launcher 0.2.114 / game 26.3 at dispatch time; `prepare` copied
the port bytes to `test/github-actions-integratedtunnels`, the copied branch workflow was adapted
to `LAUNCHER_VERSION 0.2.123` (tarball sha `abbc5336...10f1e5`) and `horizon-client/26.4.1`
(recorded in `ports/_shared/evidence/integratedtunnels/regate-ee172b7/branch-workflow-patch.diff`),
and the hosted runs were dispatched/mirrored with `gh-slice.sh`.

| Step | Result |
|---|---|
| ROUTE_DECISION | `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (availability-aware routing: github active 11/20; sengi backlog, groundbox quota-exhausted, circle token invalid/suspended, cloudflare platform-ineligible) |
| RED run **51605117021** (head `28407cf`, un-adapted `lib.rs` at ee172b7) | ladder failure: `error[E0593]` x3 (`block_capability*` expected a 4-argument closure, closure took 6) and `error[E0560]` (`ModEnergyBuffer` has no field `facing`), `EXIT:101`; e2e skipped by `needs: ladder` |
| GREEN run **51606431833** (head `f2ecc87`, adapted `lib.rs`) | ladder success; e2e success; `PASS` + `EXIT:0` |
| Unit tests (hosted) | **107 passed**, 0 failed (`unit.log`, `EXIT:0`) |
| fmt / clippy (hosted) | `EXIT:0`; clippy `EXIT:0`, 0 warnings |
| Native build (hosted) | succeeded (`native-build.log`, `EXIT:0`) |
| In game (hosted) | `PASS` + `EXIT:0` (`e2e-human.log`): DB16 re-proved (`store 2 stacks, 16 items (minecraft:dirt x8, minecraft:cobblestone x8)` under the restored cobblestone filter while store held 8 dirt; after the clear `store 2 stacks, 24 items (minecraft:dirt x16, minecraft:cobblestone x8)`); every earlier phase unchanged |
| Inverted SELFTEST | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` (`e2e-selftest-1.log`) |
| Package | two builds byte-identical (`BUILD_CMP=identical`), **152,663 B**, sha256 `f0ce705259bdc7e16feaf64e7f206e0ffc9bf9ce16a83c15b72f0eaa6f558916`; mirrored/deployed from `hmod-package-51606431833` (`package-deployed.txt`) |
| Registry check | `integratedtunnels 0.2.34 (native-mod, format native-1/ee172b7b.../4b21053b..., for 26.4.1)`, `CHECK_EXIT=0` |
| Fits the pin | `ee172b7  made for`, `FITS_EXIT=0` (`package-fits.log`) |
| Screenshots | `SHOT_GATE=PASS frames=22`; all twenty-two read-open (`slice-46-visual-verdict-51606431833.txt`), PNGs deleted; manifest kept at `shots-51606431833/shots-manifest.txt` |
| Package verification | `verify-sdk-package.py integratedtunnels` -> 1/1 |

### Coverage (supersedes the earlier tables for the rows below)

| Family (jar) | State | Proof |
|---|---|---|
| The filtered slot view while the filter matches nothing and the store is non-empty | **tested** | DB16 re-proved on ee172b7 in run 51606431833 (store 16 after the cobblestone insert; 24 after the clear differential) |
| `insert` accepts an index the view lists as empty (the index is ignored) | **tested** | DB16 filter leg; unchanged at the pin |
| The no-filter view lists the stored entry and the insert lands there | **tested** | DB16 differential (dirt x16 + cobblestone x8) |
| A hopper above the up face as the insert driver | **tested** | N2 (unfiltered) and DB16 (restored filter) |
| Every other row | unchanged | the slice tables above |

### Upstream defects fixed

**None found in this slice's path.** The pin adaptation is API-shape only.

### Final gates

`check-slice.py integratedtunnels --strict --shots`, `check-e2e-logs.py integratedtunnels --strict --shots`,
`check-skills.py --notes ports/integratedtunnels --strict`, `check-skills.py --vision <report-or-notes>`,
`check-skills.py --ci <report-or-notes>`, `verify-sdk-package.py integratedtunnels` - all exit 0.

Visual: screenshots read-open 22 frame(s), sha256 c2a9ca5a1da97a9c9a786c5d35554eb2ff94167389dffa6e6c5f0f6928a7438a, 2b677fb4c50b475a96430eb22fae35712287a937f062b93f27a2a0d788af3ff7, 49ca4b9cc6ce3a5d3a32b6cfd6a9df5618c04bfdb8925d4bc8491cb8ce8b32ee, 08be84ad308ca8fd301933c898bd8b637325ca8f0745d31d50a92dcce68a17fe, fbf171201800c1d9f0d67f6d7a9af4b8a815e2aa4b1552d0a604a70a1c58c9d5, 8f80267d56f0c1da5da4e6b08a148adf29a28421fd4041274b4b3f952768aea7, c34f27f61387ff3a37aa33342fecaa7377e42a25e099a9c0fa21204f4438a173, 9dca5c94bbae5e2ec4c8242c23020b54a5993923339680166e0aa65663b5eab1, d698f1fea7728a06e3b60978cee08e040b15924af3aaa10f9d3d400d62508777, a3b6c67dafba43dc42f9150638bbc7b297dea875a97eb6e00d527063663613b3, af10f8080c518198053f8785ef823999da99a1a3968ea57256d770e4003dea5e, 294ef5890d3159bebb3e3db604179f0dd1fdba82321124276d82f4bb9b5076eb, b3f1b84feeaeeba306e0fd877abc40862e3c1931532eea70c5c4beeb42fe17c6, 4152fd3420bb9fe2c9dfe01a1f9d8aca5955d07add25a68571e5a3b0a0409c4e, 1545c5c72fb37068b7ad5ccb330a73b3fe2b934bdb4e266b68ebf3c1c580dde6, 6835c8174d717b9f6e63d4b6d097a4ab12122069abb5afb7a5ed636cd54ac405, 0a331f9006ba88ac3a1a2dc19289498c650d740abce03168740401b190f14f16, 14ae2d4304e047cfd5168e10b914dac0fa31b86f3100efa71cc9fd4d0c49a37e, f412360fe3fe955885b5267dffb912fff7c5c6286184c64d5c67d9e60e1fe179, c81da8b536dfff30edfb1536110629e74b8e9712976498dfec51dde6c0ce8579, 17173fa08abe0dd502e9f048b43798aceb04185fbbb26aa57b6628a079061a60, ab21762944d41044fe9763e8f730d0de3cb3c378840f385e20df6ed8bc3f3d68, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the exposed handler's filtered view on the **extract** side while the filter
matches nothing: DB15 pulled the matching cobblestone under a restored filter; the case
where the view lists an **empty** slot has no extract leg.
**Why it fits `deep`:** the same part-carrier moment and the same saved key, read through
`filtered_stack`'s `None` in `InterfaceHandler::extract` (`cable.rs:1009-1012`).
**In-game assertion:** with a `minecraft:cobblestone` filter restored on a cable's down
face whose store holds 8 dirt only, a hopper below the face pulls nothing (the store
stays 8 dirt, the hopper empty); after `/integratedtunnels filter <pos> <face> none` the
hopper pulls the 8 dirt (the store 0, the hopper 8 dirt). Exact `ctl` checks:
`ctl container` on the hopper and `ctl chat "/integratedtunnels info <x> <y> <z>"` reading
the store line.
**Re-gate first:** that `extract` refuses the empty listed slot at the pin (it reads
`filtered_stack(&store, index, filter)` and returns 0 when it is `None`, `cable.rs:1009-1012`)
and that the hopper below the face is the extract driver N3/DB15 proved.
