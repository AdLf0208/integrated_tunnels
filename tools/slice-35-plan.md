# Slice 35 plan - the removed fluid filtering interface's filter restores in game

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.30 at
the gate (registry `main` head 0.2.25; open PR #3439 carries 0.2.29 and 0.2.30 is
queued on it, so a product change would need 0.2.31 - this slice makes none).
Hosted pipeline only (`gh-slice.sh`, `test/github-actions-integratedtunnels`).

## Family

The **removed Filtering Fluid Interface's saved filter restores in game**: the
third variant of the `PartState` carrier (an id on the fluid channel's
filtering interface). DB2/DB4 carried the item variant's id, DB5 the energy
variant's range; the fluid variant has never been carried or restored in game,
though `part_state`/`restored_filter` name it (`runtime.rs:1405`,`:1416`).

## Re-gate first (measured before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the returned stack's `filter` component survives `/item replace` | `/item replace entity @s hotbar.N from entity @s <slot>` moves the whole stack (`items.rs:115-118`); `ctl inventory` prints each stack's `components` SNBT (`agent/mod.rs:432-434`); DB2's item filter and DB5's `filter_min`/`filter_max` already survived such a move (runs 50810086713, 50823877864) | **stamped / measured** (the same `minecraft:custom_data` carrier for the fluid id) |
| the placement face can be given a `FLUIDS` target | the cauldron is registered for the fluid capability (`horizon-mod-vocab/src/block/cauldron_fluid_content.rs`); this port's cauldron phases (I/J/K, WF*, IF*, FFF*) already answer `FLUIDS` in game | **stamped** (the phase asserts `status error` without it and `active` with it) |
| the fluid filter is the same carrier | `part_state` accepts `Part::InterfaceFilterFluid` (`runtime.rs:1405`), `restored_filter` the same (`:1416`); `removal_state`/`filter_of` share the `filter_<face>` key with the block-entity read | **port-carried** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../../_shared/evidence/integratedtunnels/fluid-removal-regate-2026-12-21.txt`](../../_shared/evidence/integratedtunnels/fluid-removal-regate-2026-12-21.txt).

## TDD red -> green

1. **No unit red exists for this family.** The family rule is already product
   code and unit-covered on its shared branches (slice 32's
   `a_dropped_part_carries_its_saved_filter_and_only_its_own_kind` asserts the
   fluid filter is refused to other parts; the fluid branch is the same match
   arm as the item one). Writing a new passing unit test would be test-after,
   and it would change the delivered package bytes for no behaviour - an
   evidence-only slice is not a version (ARCHITECTURE ruling 2026-11-21).
   The fail-capability comes from the phase's own differential and the
   `SELFTEST=1` flip of its expected id (as DB5's did).
2. **In-game phase DB6** (`tools/e2e.sh`), harness only, no `src/` change:
   - a Filtering Fluid Interface on a cable's west face gets `minecraft:water`
     through `/integratedtunnels filter`;
   - a survival empty-hand sneak click removes it; the face reads `none` with
     no filter, the returned item carries `minecraft:water` in its components;
   - the item is moved into the hand with `/item replace` and the hand's
     components are asserted (the re-gate);
   - it is placed on another cable's west face through the real click; with no
     target the readout is `status error`, then a water cauldron is set on that
     face and the readout becomes `filters west=minecraft:water` + `active`;
   - the differential: a freshly given fluid interface on the east face
     restores no filter;
   - a screenshot is captured in the same default leg.
3. **Green:** the phase passes; the delivered 0.2.30 package is unchanged and
   re-deployed by the mirror.

## Scope

- Harness `tools/e2e.sh` only. No `src/`, manifest, asset or data change; no
  version bump; no publication.
- The cauldron is the pin's fluid tank, as in every earlier fluid phase.

## In-game assertion

`ctl chat "/integratedtunnels info <T> 102 14"` after the click placement reads
`parts ... west=interface_filter_fluid`, `filters west=minecraft:water`, and
`status error` before the cauldron / `status active` after it; the freshly
given interface's east face adds no `east=` filter.
