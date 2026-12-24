# Slice 40 plan - the restored range's boundary on the energy interface face (and the handler extract re-gate)

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.30 at the
gate (manifest 0.2.30, delivered `integratedtunnels.hmod` 148,860 B
`4f9e93ec…e9b903`). This slice makes no product change (harness only), so it
needs no new version. Hosted pipeline only (`gh-slice.sh`,
`test/github-actions-integratedtunnels`).

## Family

The **restored energy range on the exposed ENERGY handler's extract side** -
the gap line from slice 39's `## Next slice`. DB10 drove the handler's insert;
the extract path (`InterfaceEnergyHandler::extract` -> `plan_filtered_energy_extract`)
has no in-game leg under a restored range.

## Re-gate first (measured 2026-12-22, before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the handler's `extract` consults `plan_filtered_energy_extract` on this face | `InterfaceEnergyHandler::extract` (`cable.rs:1273-1287`) computes `energy = network_energy_at(root)` and `taken = plan_filtered_energy_extract(energy, amount, self.filter)`; `interface_energy_handler` (`cable.rs:1295-1312`) gives `InterfaceFilterEnergy` the face's `energy_filter_at`; `block_capability_before_game` exposes it on the face (`lib.rs:91-97`) | **port-carried** |
| `plan_filtered_energy_extract` filters what leaves | `runtime.rs:1305-1308`: `taken = want.min(channel)`, returned only when `filter.passes(taken)`; unit test `a_filtered_energy_handler_moves_only_amounts_in_its_range` (`runtime.rs:4905-4921`): `(5000, 1000, ANY) = 1000`, `(5000, 1000, 6000..7000) = 0`, `(5000, 1000, 0..5000) = 1000` | **unit fact (already product code)** |
| an **exporter** reaches the handler | `export_energy_once` (`cable.rs:1634-1655`) reads the network channel directly (`plan_energy_move` on the pass's local `energy`) and calls only `sink.insert`; no energy exporter path queries the face handler | **NO** |
| a **face terminal** reaches it | the only product caller of `EnergyHandler::extract` is `import_energy_once` (`cable.rs:1601-1629`), i.e. an Energy Importer / World Energy Importer / energy interface import. An importer on a cable adjacent to the interface cable does reach the handler, but adjacent cables are one network (`collect_network` walks orthogonally adjacent cable blocks, `runtime.rs:459-475`; `network_root`, `cable.rs:887-891`), and the handler's channel is that network's root channel (`cable.rs:1219-1221`): the extract debits the channel the same pass re-saves from its local copy (`cable.rs:2291`, `2498-2505`), so it is a self-move, not a drain. No `ctl` command extracts energy (`set_energy` inserts only, `cable.rs:3106-3160`). | **blocked(no-external-extract-driver)** |

So the family as specified (an exporter or an outside terminal draining the
handler) has no clean in-game assertion at this pin. The record is
evidence-only: no version bump and no invented workaround.

What **is** provable on the same restored range and face is its *boundary* on
the interface's source path (the driver that does exist: the terminal on the
face, drained by `import_energy_once` -> `plan_filtered_energy_move`):
DB5 only proved that 5000 FE is refused under 100..200 and drains after the
clear. DB11 proves the accepting side: 150 FE passes 100..200, the same 150
is refused once the range narrows to 100..120, and passes again after the
clear.

## TDD red -> green

1. **No unit red exists for this family.** The family rule is already product
   code and unit-covered (`plan_filtered_energy_extract`,
   `plan_filtered_energy_move`, `EnergyFilter::passes`); a new passing unit
   test would be test-after and would change the delivered package bytes
   (`src/runtime.rs` is packed) for no behaviour - an evidence-only slice is
   not a version (ARCHITECTURE ruling 2026-11-21). The fail-capability comes
   from the phase's own differential (the same 150 refused under 100..120 and
   accepted under 100..200/none) and the `SELFTEST=1` flip.
2. **In-game phase DB11** (`tools/e2e.sh`), harness only, no `src/` change:
   - a Filtering Energy Interface is given `100:200` on a cable's west face,
     removed by a survival empty-hand sneak click, and re-placed on another
     cable's west face through the real click (`filters west=100..200`);
   - the neighbour cable's terminal (the face target) is charged 150 FE:
     under 100..200 the interface drains it (`energy 150 FE`, the target's
     terminal 0);
   - the channel is emptied again by an Energy Exporter on the cable's east
     face into a sink cable's terminal;
   - the range is narrowed to `100:120` and the target re-charged 150 FE: it
     stays (the channel 0, the terminal 150);
   - `/integratedtunnels filter … none` lets it drain again (150, terminal 0).
   - a screenshot is captured in the same default leg.
3. **Green:** the phase passes; the delivered 0.2.30 package is unchanged and
   re-deployed by the mirror.

## Scope

- Harness `tools/e2e.sh` only. No `src/`, manifest, asset or data change; no
  version bump; no publication.

## In-game assertion

`ctl chat "/integratedtunnels info <T> 101 22"` reads `energy 150 FE` after the
first drain and `energy 0 FE` under `100:120`, and `ctl chat
"/integratedtunnels info <N> 101 22"` reads `terminal 0 FE` then `terminal 150 FE`.
