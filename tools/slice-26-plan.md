# Slice 26 plan — the rest of the network's saved state across a world reload

Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. Port 0.2.23 at the
gate. Hosted pipeline only (`gh-slice.sh`, `test/github-actions-integratedtunnels`).

## Family

The fluid channel, the energy channel and the simulated player's inventory survive
save + quit + relaunch of the same world, beside the item store slice 25 proved.
Same `set_stores` compound; `cable.rs` `fluid_store_at` / `network_energy_at` /
`saved_player`.

## Re-gate first (the first hosted run)

Add the harness phases PS3–PS6 only (no src change, no version bump):

- PS3 the differential: cable with a Player Simulator, a full cauldron on its west
  face and a chest of 8 cobblestone behind a not-yet-placed importer; the readout
  reads `fluids 0 mB`, `energy 0 FE`, `player 0 items`.
- PS4 the producers: World Fluid Importer drains the cauldron (`fluids 1 stack,
  1000 mB (minecraft:water x1000 mB)`), `energy <pos> north 5000` on an Energy
  Interface face (`energy 5000 FE`), Item Importer + Player Simulator (`player
  1 stack, 8 items (minecraft:cobblestone x8)`).
- PS5 save + quit + relaunch, teleport back, read: the three lines must keep their
  values. **Hypothesis from the code**: the fake player is a connectionless guest
  recreated empty on relaunch (`native_server.rs` `fake_player` pushes a new
  `Guest`; no playerdata load path), so the pass overwrites the saved `player`
  list with empty on the first tick and the player line reads 0. The e2e run
  measures it; the fluid and energy channels should survive because the pass
  reads and writes them back unchanged.
- PS6 the restored inventory is real: an Item Exporter on the up face hands the
  player's 8 to a chest.

If PS5's player line reads 0, that is the red for the family.

## Then TDD red → green

1. Red (hosted, ladder fails): `runtime::restore_player` unit test in `runtime.rs`
   - a fresh (empty) live player is seeded from a non-empty saved record; a live
   player holding anything is not; nothing saved restores nothing.
2. Green: `restore_player` in `runtime.rs`; `cable.rs` reads `saved_player` in the
   pass and seeds the fake player before the tick's moves; `horizon-mod.toml` +
   `Cargo.toml` 0.2.24 (0.2.23 superseded unpublished: main carries 0.2.22, no
   open PR). Notes/README/coverage rows; report with skills/visual/CI lines.
3. Final gates: `check-slice.py --strict --shots`, `check-e2e-logs.py --strict
   --shots`, `check-skills.py --notes --strict`, `--vision`, `--ci`,
   `verify-sdk-package.py`.

## In-game assertion (the brief's)

`read_info` after the relaunch reads `fluids 1 stack, 1000 mB (minecraft:water
x1000 mB)`, `energy 5000 FE`, `player 1 stack, 8 items (minecraft:cobblestone x8)`;
the differential is PS3's same cable before the producers ran, whose lines read 0.

## Stop conditions

- A pin API missing (e.g. no way to write a fake player's slot): `blocked(<symbol>)`
  with the gate evidence, no invented workaround.
- The re-gate shows the player line already survives: evidence-only, keep 0.2.23.
- The hosted run fails for a reason outside this slice's files: record and report.
