# Slice 38 plan - the restored item filter is operative on the exposed ITEMS handler

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.30 at the
gate (GitHub registry `main` carries 0.2.30, no open submission PR; the GitLab
mirror is behind at 0.2.1/0.2.3). This slice makes no product change, so it
needs no new version. Hosted pipeline only (`gh-slice.sh`,
`test/github-actions-integratedtunnels`).

## Family

The **restored item filter on the exposed ITEMS handler**: the item mirror of
slice 37. FF3-FF5 drove a hopper against a *command-set* filter on a Filtering
Item Interface's exposed handler; DB4 carried a filter back on the item but
read it only. No in-game leg has driven a hopper against a filter *restored*
from a carried item.

## Re-gate first (measured before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the restored item id reaches the handler's `filter_matches` through the same `filter_<face>` key | one key function: `save_filter` writes `filter_<face>` (`cable.rs:462-483`), `removal_state` reads it before the clear (`:513`, `:2660-2673`), `filter_at` reads it (`:444-459`), `interface_handler` gives it to the handler for `InterfaceFilterItem` (`cable.rs:1024-1043`), and `insert`/`extract` apply `filter_matches` (`:971`, `:1003`) | **port-carried** |
| a hopper can insert into the exposed handler | proved by N2/N2b (hopper above an Item Interface) and FF3-FF5 (hopper above a Filtering Item Interface, filter gates it) | **stamped + measured in game** |
| the removed part's item carries its filter and re-places it | DB2/DB4 (dropped and sneak-removed filtering item interface: the item carried `minecraft:cobblestone`, and placement on another cable restored `filters west=minecraft:cobblestone`) | **measured in game** |

Nothing is `blocked(<symbol>)`. Evidence:
[`../../_shared/evidence/integratedtunnels/item-handler-regate-2026-12-22.txt`](../../_shared/evidence/integratedtunnels/item-handler-regate-2026-12-22.txt).

## TDD red -> green

1. **No unit red exists for this family.** The family rule is already product
   code and unit-covered on its shared branches (`filter_matches` and the
   handler's filter are slice 2/11 code; slice 32's carrier test asserts the
   item filter round-trips). Writing a new passing unit test would be
   test-after and would change the delivered package bytes for no behaviour -
   an evidence-only slice is not a version (ARCHITECTURE ruling 2026-11-21).
   The fail-capability comes from the phase's own differential (the same
   hopper stack accepted after the filter is cleared) and the `SELFTEST=1`
   flip of its expected id.
2. **In-game phase DB9** (`tools/e2e.sh`), harness only, no `src/` change:
   - a Filtering Item Interface on a cable's `west` face gets
     `minecraft:cobblestone` through `/integratedtunnels filter`;
   - a survival empty-hand sneak click removes it; the face reads `west=none`
     with no filter, and the returned item carries `minecraft:cobblestone`;
   - the item is placed on another cable's `west` face through the real click;
     the readout names `west=minecraft:cobblestone`;
   - a hopper beside that face (`facing=east`, so it pushes into the interface
     face exactly as FF3's hopper above pushed into the `up` one) is loaded
     with `minecraft:dirt` 8: the store stays 0 and the hopper keeps its 8
     (refused);
   - the hopper is reloaded with `minecraft:cobblestone` 8: the store reads 8
     and the hopper empties (the restored filter passed the match);
   - `/integratedtunnels filter <pos> west none` then lets `minecraft:dirt` 8
     in (the store reads 16): the restored filter was the restriction;
   - a screenshot is captured in the same default leg.
3. **Green:** the phase passes; the delivered 0.2.30 package is unchanged and
   re-deployed by the mirror.

## Scope

- Harness `tools/e2e.sh` only. No `src/`, manifest, asset or data change; no
  version bump; no publication.
- The hopper is the vanilla item driver; the store is read through
  `/integratedtunnels info`.

## In-game assertion

`ctl chat "/integratedtunnels info <T> 101 14"` after each hopper load reads
`store 0 items` (dirt under the restored cobblestone filter), `store 8 items`
(cobblestone), `store 16 items` (dirt after the clear); the hopper's own
`ctl container` read is 8 / 0.
