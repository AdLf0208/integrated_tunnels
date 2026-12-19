# Slice 15 plan — the Energy Interface and Filtering Energy Interface

**Goal:** close gap 4's energy rows: two saved parts that attach the energy buffer
on their face to the network's energy channel and expose that channel back as
the pin's `ENERGY` block capability, with a min/max energy filter on the
filtering variant.

**Architecture:** the pure rules (part names, filter range, filtered move,
filtered handler insert/extract) live in `src/runtime.rs` with unit tests; the
game glue (block capability provider, per-network pass move, filter storage,
command, readout) lives in `src/cable.rs`; the `ENERGY` provider is registered
beside the item/fluid handlers in `src/lib.rs`.

**Spec:** `var/migration/brief-slice-integratedtunnels-topup.md`, and the port's
own `notes.md` `## Next slice` (quoted there).

## Global constraints

- Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094c0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
- Saved parts only (`world_<face>` in the block entity): a seventh blockstate
  value on six faces is 7^6 = 117,649 > the pin's 65,536 state cap.
- One write per network per tick, inside the pass's transaction.
- Hosted pipeline only (`gh-slice.sh`); no host-side cargo.

## Review focus

- A filter range must never make the drain oscillate (the pass only drains the
  interface position into the channel; it never pulls the channel back).
- The `ENERGY` provider must answer ahead of the cable's own terminal only on
  interface faces; `/integratedtunnels energy` (side `None`) must still see the
  terminal.
- Both new parts are saved, so `set_part`/removal must not leave a stale range
  behind on a face that no longer carries a filtering energy interface.
- The filter text `min:max` must reject a reversed or unparsable range.

## Tasks

### Task 1: pure rules + unit tests (RED first)

**Files:** Modify `src/runtime.rs`.

- [ ] Add `Part::InterfaceEnergy`, `Part::InterfaceFilterEnergy` with
      `from_name`/`name`/`display_name` ("Energy Interface", "Filtering Energy
      Interface"), `is_saved`, `target_channel` (`Channel::Energy`),
      `is_filtering_interface`, and `status_for`'s energy part set.
- [ ] Add `EnergyFilter { min, max }` with `ANY`, `new`, `passes`
      (`min <= amount <= max`), `parse_energy_filter("min:max")` and
      `describe_energy_filter` ("min..max").
- [ ] Add `plan_energy_interface_move(from, to, to_capacity, rate, filter)`:
      `0` unless the source amount passes, else `plan_energy_move`.
- [ ] Add `plan_filtered_energy_insert(channel, capacity, want, filter)` and
      `plan_filtered_energy_extract(channel, want, filter)`: the moved amount,
      when it passes the filter.
- [ ] Tests: names round-trip and saved/energy flags; range passes/rejects;
      parse accepts `6000:7000`, rejects `10:5`, `abc`, `1:2:3`; the filtered
      move is bounded by source/room/rate and blocked above the source amount;
      handler insert/extract are range-gated.
- [ ] Update the older tests that asserted the energy interfaces do not exist
      (`energy_part_names_round_trip`, `fluid_part_names_round_trip`).

**Verification:** the hosted red run fails to compile exactly against the new
tests and their missing glue.

### Task 2: glue (GREEN)

**Files:** Modify `src/lib.rs`, `src/cable.rs`, `horizon-mod.toml`,
`Cargo.toml`, assets/data.

- [ ] `lib.rs`: register `block_capability_before_game(&ENERGY, …)` on the cable
      block, answering `cable::interface_energy_handler`.
- [ ] `cable.rs`: the two part constants, `PART_NAMES`, the placement match, the
      `InterfaceEnergyHandler` (channel-backed `EnergyHandler`), the range
      storage (`filter_min_<face>`/`filter_max_<face>` ints), the pass move
      (`import_energy_once` gains a filter; interface faces drain into the
      channel before exporters), the `filter` command's energy branch
      (`min:max`/`none`), the info line, and filter clearing on `set_part`.
- [ ] Assets/data: item definition, item model, block model, two jar textures,
      lang lines, creative-tab entries for `part_interface_energy` and
      `part_interface_filter_energy`.
- [ ] `horizon-mod.toml` + `Cargo.toml`: 0.2.16 (0.2.12–0.2.15 are carried by the
      open `submit/integratedtunnels-0.2.12` PR; `main` is at 0.2.11).
- [ ] e2e phases EB0–EB6 in `tools/e2e.sh`: ids real + placement saved; the
      no-interface differential; the interface drains a charged terminal into
      the channel (status active); an exporter fills a second terminal from the
      channel; the filtering interface with a range above the amount passes
      nothing; clearing the range lets it through; the filter command refuses a
      bad range / a face with no filtering interface.
- [ ] Docs: README, notes.md (coverage table, Skills/Visual/CI lines),
      RECEIPT, CONTENT, VALIDATION.

**Verification:** hosted green run: fmt/clippy/test, package x2 identical,
check/fits, e2e PASS + `EXIT:0`, inverted SELFTEST `EXIT:1`; then
`gh-slice.sh mirror` and the final gates.

## Interfaces

- `runtime::EnergyFilter` — `{ min: u32, max: u32 }`, `ANY`, `passes(u32)`.
- `runtime::plan_energy_interface_move(u32, u32, u32, u32, EnergyFilter) -> u32`.
- `cable::interface_energy_handler(&mut dyn ServerHost, BlockSide) -> Option<Box<dyn EnergyHandler>>`.
