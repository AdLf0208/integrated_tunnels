# Slice 41 plan - an importer pull through the interface handler must not create FE

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.30 at the
gate (manifest 0.2.30, delivered `integratedtunnels.hmod` 148,860 B
`4f9e93ec…e9b903`; registry `main` carries 0.2.30, no open PR). This slice is a
**product** change (conservation), so it takes the next unused version
**0.2.31**. Hosted pipeline only (`gh-slice.sh`,
`test/github-actions-integratedtunnels`).

## Family

The **importer pull through an interface handler must not create FE** - the
round trip slice 40's extract re-gate found: an Energy Importer on a cable
adjacent to a filtering interface calls the handler's `extract` (the root is
debited) while the same network pass re-saves its local channel copy (the debit
is credited again), so one pull turns 150 FE into 300. Upstream's network
energy storage is one object, so the same build nets zero there.

## Re-gate first (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the pass holds a local channel copy and saves it at the end | `let mut energy = channels.energy;` (`cable.rs:2291`) and `set_stores(..., energy, ...)` (`cable.rs:2498-2505`) | **port-carried** (the root block entity is the channel's home) |
| the interface handler debits the same root | `InterfaceEnergyHandler::extract` (`cable.rs:1273-1287`): `energy = network_energy_at(root)`, `taken = plan_filtered_energy_extract(...)`, `self.save(host, pos, energy - taken)` via `merge_data` in the caller's transaction | **port-carried** |
| the importer is the only `EnergyHandler::extract` caller | grep `\.extract(` in `cable.rs`: the energy-buffer call is `import_energy_once` (`:1624`, inside the pass's transaction); the others are item/fluid containers and test helpers | **measured** |
| adjacent cables are one network | `collect_network` walks orthogonal cable neighbours (`runtime.rs:459-475`), `network_root` (`cable.rs:887-891`) | **port-carried** |

Root cause: the pass's local copy and the handler's root write are two writers
of one value inside one transaction; the final `set_stores` overwrites the
handler's debit, and the importer's `energy + taken` credits the same FE a
second time.

## Fix (product, TDD)

1. **Unit red first (hosted):** a new `runtime.rs` rule and its test -
   `credit_energy_import(150, 150, EnergyEnd::OwnChannel) == 150` (the old
   `channel + taken` gives 300), `(150, 150, External) == 300`, the capacity
   bound and the zero cases. Pushed without the rule, the ladder fails to
   compile and the e2e job is skipped by `needs: ladder`.
2. **In-game red:** the new DB12 phase added to `tools/e2e.sh` against the
   0.2.30 sources (harness-only push): the channel is filled with 150 FE through
   the restored 100..200 handler, an Energy Importer on the adjacent cable
   facing it pulls, and `expect_energy 150` fails at the measured 300.
3. **Green:** `credit_energy_import` implemented, `own_energy_channel` in
   `cable.rs` tells the pass whether the far end is the network's own handler
   (a cable of the same network with an energy interface on the touching face),
   and `import_energy_once` keeps its copy unchanged for a round trip. Version
   0.2.31 in both manifests; README, RECEIPT, VALIDATION and notes updated.

## In-game assertion (DB12)

After a 100..200 range is restored on a cable's west face and the channel holds
150 FE (filled through that handler), an Energy Importer on the adjacent cable
facing that face leaves the channel at exactly 150 FE
(`/integratedtunnels info` reads `energy 150 FE`), not 300; after
`/integratedtunnels filter <pos> <face> none` the same pull still reads 150.
`SELFTEST=1` flips the expectation to 300 so the phase must fail.

## Scope

- `src/runtime.rs` (the rule + its test), `src/cable.rs` (the detector + its
  use), `tools/e2e.sh` (DB12), `horizon-mod.toml`/`Cargo.toml` (0.2.31), README,
  RECEIPT, VALIDATION, notes, the slice report.
- No publish, no PR, no `main`; the delivered `.hmod` is re-deployed by
  `gh-slice.sh mirror` from the hosted package artifact.
