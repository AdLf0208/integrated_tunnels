# Slice 39 plan - the restored energy range on the exposed ENERGY handler

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.30 at the
gate (GitHub registry `main` carries 0.2.30, no open submission PR; the test
branch head is `862b47c`). This slice makes no product change, so it needs no
new version. Hosted pipeline only (`gh-slice.sh`,
`test/github-actions-integratedtunnels`).

## Family

The **restored energy range on the exposed ENERGY handler**: DB5 exercised a
restored range through the interface's target position (a terminal on the face
stayed put under 100..200 and drained after the clear), and FC1 reached the
`ENERGY` handler the cable exposes on an interface face with no range set. No
in-game leg has driven that handler under a range *restored* from a carried
item.

## Re-gate first (measured before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the face-aware energy command reads the range from `energy_filter_at`, on the same `filter_min_<face>`/`filter_max_<face>` keys the restore writes | `set_energy` (`cable.rs:3106`) asks the face's `ENERGY` capability -> the cable provider (`lib.rs:91-97`) -> `interface_energy_handler` (`cable.rs:1295`), which for `InterfaceFilterEnergy` reads `energy_filter_at` (`:523`) -> `saved_energy_filter` (`:487`) -> `energy_filter_of` (`:500`, `FILTER_MIN_TAG`/`FILTER_MAX_TAG` + `FACE_NAMES[face]`). `save_energy_filter` (`:529`) writes the same two tags, and the placement restore calls it with `restored_energy_filter` (`cable.rs:2616-2620`; `runtime.rs:1425`) | **port-carried** |
| `plan_filtered_energy_insert` refuses a resulting level below the range | `runtime.rs:1293`: `accepted = want.min(capacity - channel)`, then `filter.passes(accepted)` (`EnergyFilter::passes` = `min..=max`, `runtime.rs:1251`). Unit test `a_filtered_energy_handler_moves_only_amounts_in_its_range` (`runtime.rs:4890-4902`): `(0, 10_000, 5000, ANY) = 5000`, `(0, 10_000, 5000, 6000..7000) = 0`, `(0, 10_000, 6500, 6000..7000) = 6500`. With the channel empty the accepted amount *is* the resulting level, so a 50 FE insert under 100..200 is refused | **unit fact (already product code)** |
| the removed part's item carries its range and re-places it | DB2/DB4/DB5: the returned filtering energy interface carried `filter_min:100`/`filter_max:200` through `/item replace`, and placement on another cable restored `filters south=100..200` | **measured in game** |
| the exposed handler is reachable through the face | FC1: `/integratedtunnels energy` on an Energy Interface face inserted into the channel while the cable's own terminal stayed 0 | **measured in game** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../../_shared/evidence/integratedtunnels/energy-handler-regate-2026-12-22.txt`](../../_shared/evidence/integratedtunnels/energy-handler-regate-2026-12-22.txt).

## TDD red -> green

1. **No unit red exists for this family.** The family rule is already product
   code and unit-covered on its shared branches (`plan_filtered_energy_insert`,
   `EnergyFilter::passes`, and slice 33's carrier test). Writing a new passing
   unit test would be test-after and would change the delivered package bytes
   (`src/runtime.rs` is packed) for no behaviour - an evidence-only slice is
   not a version (ARCHITECTURE ruling 2026-11-21). The fail-capability comes
   from the phase's own differential (the same command accepted after the
   range is cleared and on a freshly given range-less interface) and the
   `SELFTEST=1` flips of its expected range and channel.
2. **In-game phase DB10** (`tools/e2e.sh`), harness only, no `src/` change:
   - a Filtering Energy Interface on a cable's `west` face gets `100:200`
     through `/integratedtunnels filter` (the reply reads `filter 100..200`);
   - a survival empty-hand sneak click removes it; the face reads `west=none`
     with no filter left, and the returned item carries
     `filter_min:100`/`filter_max:200`;
   - the item is placed on another cable's `west` face through the real
     click; the readout names `filters west=100..200`;
   - `/integratedtunnels energy <T> <Y+1> <Z> west 50` reads
     `energy 0 FE (inserted 0)` and the readout's channel stays 0: the insert
     would land below the restored range;
   - `/integratedtunnels filter <T> <Y+1> <Z> west none` then lets the same
     command read `energy 50 FE (inserted 50)`: the restored range was the
     restriction;
   - the differential: a freshly given energy interface on the `east` face
     reads no `east=` range, and its 50 FE insert raises the channel to 100;
   - a screenshot is captured in the same default leg.
3. **Green:** the phase passes; the delivered 0.2.30 package is unchanged and
   re-deployed by the mirror.

## Scope

- Harness `tools/e2e.sh` only. No `src/`, manifest, asset or data change; no
  version bump; no publication.
- The `energy` command is the pin's own `ENERGY` driver; the channel is read
  through `/integratedtunnels info`.

## In-game assertion

`ctl chat "/integratedtunnels energy <T> 101 20 west 50"` replies
`energy 0 FE (inserted 0)` under the restored 100..200 and
`energy 50 FE (inserted 50)` after the clear; `ctl chat "/integratedtunnels
info <T> 101 20"` reads `energy 0 FE` then `energy 50 FE`, and `100 FE` after
the fresh interface's insert.
