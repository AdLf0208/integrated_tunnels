# Slice 42 plan - an importer pull through the item interface handler must net zero

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.31 at the
gate (manifest 0.2.31, delivered `integratedtunnels.hmod` 150,013 B
`cad3245e…1256d`; registry `main` carries 0.2.30, no open PR, the 0.2.31
snapshot/changelog is queued for publication and is never touched). This slice
is a **product** change (conservation), so it takes the next unused version
**0.2.32**. Hosted pipeline only (`gh-slice.sh`,
`test/github-actions-integratedtunnels`).

## Family

The **item mirror of the energy round trip** (slice 41 fixed the energy one): an
Item Importer on a cable adjacent to an item interface calls the exposed `ITEMS`
handler's `extract`, which saves the root store; the same network pass then
re-saves its local store plus the imported stack, so the network gains the
pulled items twice. Upstream's network item store is one object, so the same
build nets zero there.

## Re-gate first (before any code)

| Upstream dependency | Pin surface | Verdict |
|---|---|---|
| the pass holds a local store copy and saves it at the end | `let mut store = channels.items;` (`cable.rs:2325`) and `set_stores(..., &store, ...)` (`cable.rs:2534-2542`) | **port-carried** |
| `import_once` credits the local store after the extract | `container.extract(...)` inside `host.transaction` (`cable.rs:1483-1488`), then `commit_import(store, ...)` (`cable.rs:1494-1502`) | **port-carried** |
| the interface handler's `extract` saves the root | `InterfaceHandler::extract` (`cable.rs:987-1017`): `store = store_at(root)`, `taken = store.remove(...)`, `self.save(host, pos, &store)` through `merge_data` in the caller's transaction | **port-carried** |
| adjacent cables are one network | `collect_network` walks orthogonal cable neighbours (`runtime.rs`), `network_root` (`cable.rs:887-891`) | **port-carried** |
| an Item Importer facing an item interface's handler is reachable in game | the in-game RED run (the store grows past 8); the hopper phases prove the handler, not the importer | **measured by the RED** |

Root cause: the pass's local copy and the handler's root write are two writers
of one value inside one transaction; the final `set_stores` writes the local
copy (old store + taken) over the handler's debit.

## Fix (product, TDD)

1. **In-game red first (hosted, harness-only push):** the new DB13 phase against
   the 0.2.31 sources - a hopper fills the interface's exposed handler with 8
   cobblestone, the lane is rebuilt as two adjacent cables (interface west on
   one, Item Importer east on the other), and `expect_store 8` fails at the
   grown store (the doubling). The ladder stays green (105 tests), so the e2e
   leg runs: this is the reachability re-gate. No unit red: a compile-red
   ladder would skip the e2e red the dispatch requires (the 0.2.31 precedent).
2. **Green:** `ItemEnd { External, OwnChannel }` and `credit_item_import` in
   `runtime.rs` (with its unit test), `own_item_channel` in `cable.rs` (the
   shared `own_interface_channel` detector with `own_energy_channel`), and
   `import_once` keeps the local store unchanged for a round trip. Version
   0.2.32 in both manifests; README, RECEIPT, CONTENT, VALIDATION and notes
   updated.

## In-game assertion (DB13)

With an Item Interface on cable A's west face and 8 cobblestone in the network
store (a hopper pushed them through the exposed handler), an Item Importer on
the adjacent cable B's east face pulls from that handler and
`/integratedtunnels info` must read `store 8 items`, not the doubled value the
stale-copy code produces. The differential is the same rig with the importer's
face set to `none`, where the store stays 8. `SELFTEST=1` inverts the check to
"the store grew", so the phase must fail on the fixed code.

## Scope

- `src/runtime.rs` (the rule + its test), `src/cable.rs` (the detector + its
  use), `tools/e2e.sh` (DB13), `horizon-mod.toml`/`Cargo.toml` (0.2.32), README,
  RECEIPT, CONTENT, VALIDATION, notes, the slice report.
- No publish, no PR, no `main`; the delivered `.hmod` is re-deployed by
  `gh-slice.sh mirror` from the hosted package artifact.
