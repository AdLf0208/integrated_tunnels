# Slice 43 plan - an importer pull through the fluid interface handler must net zero

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.32 at the
gate (manifest 0.2.32, delivered `integratedtunnels.hmod` 150,834 B
`80b95153…06f212`; registry `main` now carries **0.2.32** - PR #3673 merged
2026-12-22T11:07:09Z - and no open submission PR exists). This slice is a
**product** change (conservation), so it takes the next unused version
**0.2.33**. Hosted pipeline only (`gh-slice.sh`,
`test/github-actions-integratedtunnels`).

## Family

The **fluid mirror of the round trip** (slice 41 fixed energy, slice 42 items):
a Fluid Importer on a cable adjacent to a fluid interface calls the exposed
`FLUIDS` handler's `extract`, which saves the root fluid channel; the same
network pass then re-saves its local copy plus the imported amount, so the
network gains the pulled fluid twice. Upstream's network fluid channel is one
object, so the same build nets zero there.

## Re-gate first (before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the pass holds a local fluid copy and saves it at the end | `let mut fluids = channels.fluids;` (`cable.rs:2362`) and `set_stores(..., &fluids, ...)` (`cable.rs:2570-2578`) | **port-carried** |
| `import_fluid_once` credits the local channel after the extract | `container.extract(...)` inside `host.transaction` (`cable.rs:1607-1612`), then `commit_fluid_import(fluids, ...)` (`cable.rs:1618-1625`) | **port-carried** |
| the interface fluid handler's `extract` saves the root | `InterfaceFluidHandler::extract` (`cable.rs:1147-1178`): `fluids = fluid_store_at(root)`, `taken = fluids.remove(...)`, `self.save(host, pos, &fluids)` through `merge_data` in the caller's transaction (`:1174`) | **port-carried** |
| adjacent cables are one network | `collect_network` walks orthogonal cable neighbours (`runtime.rs`), `network_root` (`cable.rs:887-891`) | **port-carried** |
| a Fluid Importer facing a fluid interface's handler is reachable in game | the in-game RED run: the channel grows past 1000 mB (the bucket phases prove the handler, not the importer) | **measured by the RED** |

Root cause: the pass's local copy and the handler's root write are two writers
of one value inside one transaction; the final `set_stores` writes the local
copy (old channel + taken) over the handler's debit.

## Fix (product, TDD)

1. **In-game red first (hosted, harness-only push):** the new DB14 phase against
   the 0.2.32 sources - a water bucket click fills the interface's exposed
   handler with 1000 mB, the lane is rebuilt as two adjacent cables (interface
   west on one, Fluid Importer east on the other), and `expect_fluid 1000`
   fails at the grown channel (the doubling). The ladder stays green (106
   tests), so the e2e leg runs: this is the reachability re-gate. No unit red: a
   compile-red ladder would skip the e2e red the dispatch requires (the
   0.2.31/0.2.32 precedent).
2. **Green:** `FluidEnd { External, OwnChannel }` and `credit_fluid_import` in
   `runtime.rs` (with its unit test), `own_fluid_channel` in `cable.rs` (the
   shared `own_interface_channel` detector with `own_energy_channel` /
   `own_item_channel`), and `import_fluid_once` keeps the local channel
   unchanged for a round trip. Version 0.2.33 in both manifests; README,
   RECEIPT, CONTENT, VALIDATION and notes updated.

## In-game assertion (DB14)

With a Fluid Interface on cable A's west face and 1000 mB in the fluid channel
(a water bucket clicked through the exposed handler), a Fluid Importer on the
adjacent cable B's east face pulls from that handler and
`/integratedtunnels info` must read `fluids 1000 mB`, not the doubled value the
stale-copy code produces. The differential is the same rig with the importer's
face set to `none`, where the channel stays 1000 mB. `SELFTEST=1` inverts the
check to "the channel grew", so the phase must fail on the fixed code.

## Scope

- `src/runtime.rs` (the rule + its test), `src/cable.rs` (the detector + its
  use), `tools/e2e.sh` (DB14), `horizon-mod.toml`/`Cargo.toml` (0.2.33),
  README, RECEIPT, CONTENT, VALIDATION, notes, the slice report.
- No publish, no PR, no `main`; the delivered `.hmod` is re-deployed by
  `gh-slice.sh mirror` from the hosted package artifact.
