# Slice 27 plan - the multi-cable network

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.24 at the
gate. Hosted pipeline only (`gh-slice.sh`, `test/github-actions-integratedtunnels`).

## Family

A network of more than one cable shares one store: every cable's readout names the
same store, items imported on one cable leave through an exporter on another, and
after the link breaks each piece keeps its own. The traversal is
`collect_network`/`root` (`runtime.rs`) and `walk_component` (`cable.rs`); the
store is saved on the root cable (the lowest position).

## Re-gate first (measured before any code)

- `root` is `min` of the collected set, and `info`/the pass/`InterfaceHandler`
  all resolve the same root from any cable of the network: read, not guessed.
- The defect the re-gate finds: a cable **joining below** an old root re-roots
  the network, so the pass reads an empty store on the new root and writes it
  back there; the old root's items are never read again (stranded). The split
  direction (break the non-root) already keeps the store on the surviving root.

## TDD red -> green

1. **In-game red first** (harness MC0-MC5 only, no src change, no bump):
   - MC0 one cable B holds its own store (importer + chest 8).
   - MC1 a cable A joins below B: A's readout must read 8 and B's the same
     store line. **Expected red on 0.2.24: both read 0.**
   - MC2 an exporter on A hands the shared 8 to a sink (the items crossed).
   - MC3 source refilled, exporter off: store 8; `setblock air B`; A keeps 8.
   - MC3b a new cable D two blocks away is its own network, store 0.
   - MC4 D imports 5: D reads 5, A still reads 8 (separate stores).
   - MC5 a bridging cable rejoins them: both read 13 (the stores merged).
2. **Unit red (hosted ladder):** `runtime.rs`
   `a_network_adopts_every_cables_store_on_its_root` against a new
   `adopt_network_store(network, store_at) -> (Store<D>, Vec<Pos>)`:
   the merged store is the union by (item, state) in root-first position order,
   and every non-root holder is answered for clearing. Plus
   `a_broken_cable_splits_the_network_and_each_piece_keeps_its_own_root`
   (a pin of `collect_network` + `root`).
3. **Green:** `Store::merge` + `adopt_network_store` in `runtime.rs`; the pass in
   `cable.rs` reads every cable's store through it, works on the merged store,
   writes it on the root with `set_stores` and clears the other holders in the
   same transaction. Version 0.2.25 in `horizon-mod.toml` + `Cargo.toml`.

## Scope

- The item store only. The fluid, energy and simulated-player channels keep the
  same root model and the same join limitation: recorded as a gap row, not
  silently claimed.
- Breaking the **root** cable still drops the store with its block entity
  (upstream keeps the contents in the network object). Recorded as a deviation;
  not fixed in this slice.

## In-game assertion

`read_info` on both cables of a joined network reads the same `store 8 items`
line; the exporter on the far cable empties it into a sink; after the break each
piece's readout shows only its own store, and a rejoin merges them (13).

## Stop conditions

- A pin API missing: `blocked(<symbol>)` with the gate evidence, no invented
  workaround.
- The re-gate shows the join already adopts the store: evidence-only, keep 0.2.24.
- A hosted run fails for a reason outside this slice's files: record and report.
