# Slice 16 plan — the World Energy Importer/Exporter and the face-aware energy command

**Goal:** close gap 3's energy rows: two saved world parts that move FE between the
`ENERGY` handler on their face and the network's energy channel, and a face-aware
`/integratedtunnels energy <pos> <face> <amount>` that proves the Energy Interface's
exposed `ENERGY` handler in game.

**Architecture:** the pure rules (part names, world/saved flags, channel, status) live in
`src/runtime.rs` with unit tests; the game glue (part item ids, the pass moves, the
face-aware command) lives in `src/cable.rs`; the `ENERGY` capability is already
registered in `src/lib.rs` (slices 14/15).

**Spec:** `var/migration/brief-slice-integratedtunnels-topup.md` and the port's own
`notes.md` `## Next slice` (quoted there).

## Global constraints

- Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
- Saved parts only (`world_<face>` in the block entity): a seventh blockstate value on
  six faces is 7^6 = 117,649 > the pin's 65,536 state cap.
- One write per network per tick, inside the pass's transaction.
- Hosted pipeline only (`gh-slice.sh`); no host-side cargo.

## Review focus

- A world energy part must never move FE the engine refused: the channel records what
  `extract`/`insert` answered, not what was planned.
- The face-aware energy command must reach the interface handler on an interface face
  and the cable's own terminal elsewhere; the unsided read must stay the terminal.
- Both new parts are saved parts, so placement/removal go through `world_<face>` and a
  stale saved entry must never shadow a new state part.
- The importer must drain before the exporter in one pass so a same-tick handoff works,
  as the item/fluid families do.

## Tasks

### Task 1: pure rules + unit tests (RED first)

**Files:** Modify `src/runtime.rs`, `src/cable.rs` (test only).

- [ ] Add `Part::ImporterWorldEnergy`, `Part::ExporterWorldEnergy` with
      `from_name`/`name`/`display_name` ("World Energy Importer", "World Energy
      Exporter"), `is_world`, `is_saved` (through `is_world`), `target_channel`
      (`Channel::Energy`) and `status_for`'s energy part set.
- [ ] Tests: names round-trip and item ids; world/saved flags; the energy channel
      target; the status follows the channel; the older tests that asserted the world
      energy names are unknown now name the parts.
- [ ] `cable::tests`: the energy usage declares a face.

**Verification:** the hosted red run fails to compile exactly against the new tests.

### Task 2: glue (GREEN)

**Files:** Modify `src/lib.rs` (doc only), `src/cable.rs`, `horizon-mod.toml`,
`Cargo.toml`, assets/data, `tools/e2e.sh`.

- [ ] `cable.rs`: the two part constants, `PART_NAMES`, the placement match, the pass
      moves (`import_energy_once` for the importer before the exporters;
      `export_energy_once` for the exporter), and `set_energy` reading a face:
      `level.capability(host, &ENERGY, pos, Some(touching_side(face)))`.
- [ ] `usages()`: `integratedtunnels energy <pos:block_pos> <face:word> <amount:integer>`.
- [ ] Assets/data: item definitions, item models, block models, two jar textures, lang
      lines and creative-tab entries for `part_importer_world_energy` /
      `part_exporter_world_energy`.
- [ ] `horizon-mod.toml` + `Cargo.toml`: 0.2.17 (main is at 0.2.11; the open
      `submit/integratedtunnels-0.2.12` PR carries 0.2.16).
- [ ] e2e: `energy_reply` takes a face; the existing NB/EB call sites pass one; the new
      world energy phases (ids real + saved; importer drains a terminal into the
      channel; exporter fills a second terminal; the no-importer differential) and the
      face-aware command phases (interface face → channel rises, terminal unchanged;
      no interface → the terminal is charged instead).
- [ ] Docs: README, notes.md (coverage table, Skills/Visual/CI lines), RECEIPT, CONTENT,
      VALIDATION.

**Verification:** hosted green run: fmt/clippy/test, package x2 identical, check/fits,
e2e PASS + `EXIT:0`, inverted SELFTEST `EXIT:1`; then `gh-slice.sh mirror` and the final
gates.

## Interfaces

- `runtime::Part::ImporterWorldEnergy`, `runtime::Part::ExporterWorldEnergy`.
- `cable::set_energy` reads `pos`, `face`, `amount`.
