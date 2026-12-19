# Slice 14 plan — the energy channel and the energy parts

> Brief: `var/migration/brief-slice-integratedtunnels-topup.md`. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.
> Executed inline by this subagent (no subagent tool for the slice's own work).

**Goal:** an Energy Importer moves FE from the block on its face into the network's energy
channel and an Energy Exporter moves it back out, proven in game with a differential.

**Architecture:** Two energy pools, because one block type must be both the source and the sink
in a one-package game:
- the **network energy channel**: an `int` saved at the network root cable's block entity
  (`network_energy`), beside the item store and fluid channel, capacity `i32::MAX`;
- the **cable's energy terminal**: the pin's `block_energy` buffer on the tunnel cable
  (`energy` in the block entity, capacity 1,000,000 FE, max insert 1,000,000, max extract 2,000,
  every face both ways), the FE-holding block a part can face and the harness can charge.

Upstream's model (parent `EnergyNetwork`): the channel is a positioned addons network over
battery positions; parts move FE between a target's `EnergyStorage` and the channel. This port
has no parent battery to install, so the cable carries the terminal (the pin's stamped energy
capability) and the channel lives in the network root store, exactly as items and fluids do.

**Tech stack:** Rust (SDK layout, `horizon-mod-api` only), the pin's `ENERGY` capability,
`horizon-ctl` e2e through the hosted pipeline.

**Spec:** `ports/integratedtunnels/notes.md` (tail `## Next slice`), upstream at
`CyclopsMC/IntegratedTunnels` `1.21.1-1.13.0` (`dd9ade6`), `FINDINGS.md`.

## Global constraints

- Hosted only: no host-side cargo/rustc/rustfmt/test/e2e (owner ruling 2026-12-17).
- Never publish, never open a PR, never touch another port.
- The package is reproducible (same size and sha256 on a rebuild) and the delivered copy is the
  built one (`gh-slice.sh mirror` deploys it).
- Every assertion able to fail: a differential or an inverted `SELFTEST=1` leg.

## Review focus

- The terminal and the channel are distinct pools: an importer draining a terminal must not be
  a self-move even when the terminal sits on the network's root cable.
- A part with no ENERGY handler on its face is `error`, not silently inactive.
- The energy rate (1000/tick) and the buffer limits clamp; conservation across the two pools.
- Saved parts (state cap): the energy parts must leave `part_<face>=none`.
- `network_energy` must survive a pass that writes the store, and a refused merge must abort.

## Task 1: runtime rules (red first)

**Files:** `src/runtime.rs`

- [ ] Add the failing tests: energy part names round-trip and item ids; both parts are saved and
      target `Channel::Energy`; `plan_energy_move` is bounded by source, room and rate;
      `status_for` with an energy part is active only with energy in the channel; an energy part
      facing no handler is `error`; `describe_energy` reads `N FE`.
- [ ] Hosted red run: the new tests fail to compile against the missing API (the rest of the
      suite is untouched).
- [ ] Implement `Channel::Energy`, `Part::ImporterEnergy`/`ExporterEnergy`, `ENERGY_RATE`,
      `NETWORK_ENERGY_CAPACITY`, `plan_energy_move`, `describe_energy`, the `energy` parameter of
      `status_for`, and update the existing call sites.
- [ ] Hosted green run: all unit tests pass.

## Task 2: cable glue

**Files:** `src/cable.rs`, `src/lib.rs`

- [ ] `network_energy_at` / save it in `set_stores` (`network_energy` tag).
- [ ] `energy_container(host, level, cable, face)`: the `ENERGY` capability on the face block.
- [ ] `import_energy_once` / `export_energy_once` in the network pass, in the same transaction.
- [ ] `info`: `energy <channel> FE (terminal <pos> FE)`, energy target presence, status.
- [ ] `/integratedtunnels energy <pos> <amount>` (level 2) inserting through the terminal in a
      transaction; `usages()` gains it; `lib.rs` dispatches it.
- [ ] `registrar.block_energy(&cable_block, ModEnergyBuffer { … })`.

## Task 3: assets

**Files:** `assets/…`, `data/integratedtunnels/horizon/item/…`

- [ ] Energy Importer / Exporter item definitions, item models, active block models, the
      active/inactive/error textures, item declarations and lang lines, from the jar.

## Task 4: in-game phases

**Files:** `tools/e2e.sh`

- [ ] NB0 both ids real and saved (blockstate stays none);
- [ ] NB1 no part: a charged terminal stays charged, the channel stays 0 (differential);
- [ ] NB2 an importer drains the charged terminal into the channel (`energy 5000 FE`, active);
- [ ] NB3 no exporter: the channel keeps it and the sink terminal stays 0 (differential);
- [ ] NB4 an exporter fills the sink terminal from the channel (channel 0, sink 5000);
- [ ] NB5 the energy command refuses a non-cable position and a non-numeric amount;
- [ ] `SELFTEST=1` inverts the NB4 sink expectation (coded; the run stops at the first flip).

## Task 5: record

- [ ] `notes.md` slice section (coverage table, Skills, Visual, CI, changelog, package facts).
- [ ] README / RECEIPT / CONTENT / VALIDATION.
- [ ] `var/migration/slice-integratedtunnels-topup.md` report with `## Next slice`.
