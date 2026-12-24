# Validation record — Integrated Tunnels

One entry per delivered version, newest first. Every claim here has its log under
`ports/_shared/evidence/integratedtunnels*/`; the log's header prints the package sha256 and size it
ran against (or, for the red run, the tree it compiled).

## 0.2.33 — slice 43, the fluid mirror of the round trip, re-cut at c666da0

**Pin:** Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29`, horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.114, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **152,575 B**, sha256
`2cfee618d3a05a2964a45cf126fae6093d1deed69ace8ddd6c5bcaa92f0cec3b`, deployed by
`gh-slice.sh mirror` from run `51347597822`'s `hmod-package-51347597822` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| in-game red first | hosted `tools/e2e.sh` on the 0.2.32 harness at 7ec3f5b (run `51229768478`) | `FAIL: DB14 (the importer pull through the interface handler must net zero): the fluid channel holds 47000 mB, expected 1000` + `EXIT:1` (ladder green) | `github-actions-probes/integratedtunnels/run-51229768478/` |
| re-cut fix records | hosted runs `51343773425`, `51344974762`, `51346008139` | fmt diffs; `E0308` + `E0063` (the pin's new provider shape, `ModEnergyBuffer.facing`); clippy `needless_borrow` — all fixed from their logs | the matching `run-*` folders |
| unit tests | hosted `cargo test` (run `51347597822`) | **107 passed**, 0 failed (the new `a_fluid_pull_through_the_networks_own_handler_nets_zero`) | `run-51347597822/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-51347597822/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-51347597822/fmt.log` |
| native build | launcher `native-build` | `native-c666da0-b221d0b74cca built and selected for its instance` | `run-51347597822/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (DB14: the channel 1000 mB before the pull, after it, and after the face-none differential; every earlier phase) | `run-51347597822/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 20 frames (full hashes in `notes.md` and `slice-43-visual-verdict-51347597822.txt`), verdict recorded, PNGs deleted | `integratedtunnels/slice-43-visual-verdict-51347597822.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-51347597822/e2e-selftest-1.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 152,575 B, same sha256 | `run-51347597822/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-51347597822/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build c666da0` | `c666da0  made for`, `EXIT:0` | `run-51347597822/package-fits.log` |

The in-game leg: a water bucket fills the fluid channel through the exposed handler of a Fluid Interface on one cable's west face; an adjacent cable carries a Fluid Importer on its east face, pulling through that handler. The pull must leave the channel at 1000 mB (the handler's saved debit and the pull's credit are one channel - the stale-copy pass wrote 47,000), and the same rig with the importer's face set to `none` must stay at 1000.

## 0.2.32 — slice 42, an importer pull through the item interface handler nets zero

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **150,834 B**, sha256
`80b951538f1d9a45016a5cd933dbfd626fbfee2cc114f81c1a19092ce106f212`, deployed by
`gh-slice.sh mirror` from run `51033488565`'s `hmod-package-51033488565` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| in-game red first | hosted `tools/e2e.sh` on the 0.2.31 harness (run `51023325624`) | `FAIL: DB13 (the importer pull through the interface handler must net zero): the network store holds 2816 items, expected 8` + `EXIT:1` (ladder green, 105 tests; the store read 8 before the pull) | `github-actions-probes/integratedtunnels/run-51023325624/` |
| fix record | hosted run `51030179847` | ladder failure at `cargo fmt --check` (two `assert_eq!` calls collapsed to one line), e2e skipped | `run-51030179847/ladder.log` |
| unit tests | hosted `cargo test` (run `51033488565`) | **106 passed**, 0 failed (the new `an_item_pull_through_the_networks_own_handler_nets_zero`) | `run-51033488565/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-51033488565/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-51033488565/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-e9f319ac5ea3 built and selected for its instance` | `run-51033488565/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (DB13: the hopper's 8 filled the handler, the importer's pull read `store 8 items`, the face-none differential still 8; every earlier phase) | `run-51033488565/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 19 frames (full hashes in `notes.md` and `slice-42-visual-verdict-51033488565.txt`), verdict recorded, PNGs deleted | `integratedtunnels/slice-42-visual-verdict-51033488565.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-51033488565/e2e-selftest-1.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 150,834 B, same sha256 | `run-51033488565/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-51033488565/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-51033488565/package-fits.log` |

The in-game leg: an Item Interface sits on a cable's west face; a hopper pushes 8 cobblestone into
the handler the cable exposes; the hopper's place becomes an adjacent cable carrying an Item
Importer on the face pointing at the handler. The importer's pull must leave the network store at 8
items (the handler's saved debit and the pull's credit are one store - the stale-copy pass wrote
2,816), and the same rig with the importer's face set to `none` must stay at 8.

## 0.2.31 — slice 41, an importer pull through the interface handler creates no FE

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **150,013 B**, sha256
`cad3245e69979c71ee0b8ef830fc53f7f0d7859d1ba2b8bb43019cb58851256d`, deployed by
`gh-slice.sh mirror` from run `51014871951`'s `hmod-package-51014871951` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| in-game red first | hosted `tools/e2e.sh` on the 0.2.30 sources (run `51008197716`) | `FAIL: DB12 (the importer pull through the restored handler must net zero): the energy channel holds 300 FE, expected 150` + `EXIT:1` (ladder green) | `github-actions-probes/integratedtunnels/run-51008197716/` |
| fix record | hosted run `51013441716` | ladder failure at `cargo fmt --check` (import list wrapping), e2e skipped | `run-51013441716/fmt.log` |
| unit tests | hosted `cargo test` (run `51014871951`) | **105 passed**, 0 failed (the new `a_pull_through_the_networks_own_handler_nets_zero`) | `run-51014871951/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-51014871951/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-51014871951/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-f2c3a887bb57 built and selected for its instance` | `run-51014871951/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (DB12: the restored 100..200 handler filled to `energy 150 FE`, the importer's pull read `energy 150 FE`, and after the clear it still read 150; every earlier phase) | `run-51014871951/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 18 frames, sha256 `9a070905…a1db8a`, `b0483317…3583a0`, `0c276a77…a7a8a4c`, `08a20f54…35b5e276`, `a5a5e7e5…fc4853c`, `b507bda1…5dc171`, `ef6a44a5…d8d7d33`, `817964d6…9da8c`, `65f58664…90fd39`, `2a32b27c…0fbb10`, `fa2154b4…8dee362`, `fafc2c22…45e88cb`, `8c51db84…2646cb4`, `e517540f…d3d281`, `5a771661…928347`, `4788e0af…d90132d`, `4e4ec55a…4bcc63`, `66d2cf50…bbe9a2` (full hashes in `notes.md` and `slice-41-visual-verdict-51014871951.txt`), verdict recorded, PNGs deleted | `integratedtunnels/slice-41-visual-verdict-51014871951.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-51014871951/e2e-selftest-1.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 150,013 B, same sha256 | `run-51014871951/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-51014871951/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-51014871951/package-fits.log` |

The in-game leg: a Filtering Energy Interface with `100:200` is sneak-removed in survival, its
carried item (keeping `filter_min`/`filter_max`) is placed on another cable's west face through the
real click, and the channel is filled with 150 FE through that handler. An Energy Importer on the
adjacent cable's east face then pulls from the same handler; the channel must stay 150 FE (the
handler's debit and the pull's credit are one channel - the stale-copy pass wrote 300), with the
range set and after `/integratedtunnels filter … none`.

## 0.2.28 — slice 30, a broken cable drops its parts

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **145,289 B**, sha256
`fb10447f3f92eaa0884d607d77f06651e2215aa1d057229a06c3d5284576dbc4`, deployed by
`gh-slice.sh mirror` from run `50726472953`'s `hmod-package-50726472953` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| in-game red first | hosted `tools/e2e.sh` on the 0.2.27 harness | `FAIL: DB0: the break reply does not name the importer item` + `EXIT:1` (the cable broke, only it dropped; both parts destroyed) | `github-actions-probes/integratedtunnels/run-50716072334/` |
| unit tests (red first) | hosted run `50722025277` before the rule existed | 3x `E0425: cannot find function broken_cable_part_items`, `EXIT:101` | `run-50722025277/` |
| unit tests | hosted `cargo test` (run `50726472953`) | **100 passed**, 0 failed | `run-50726472953/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50726472953/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 (the wrap fixes from run `50725502508` applied) | `run-50726472953/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-e64edab19e25 built and selected for its instance` | `run-50726472953/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (DB0 the survival break dropped `part_importer_item`, `part_importer_world_item` and the cable; DB1 the bare cable dropped only the cable; every earlier phase) | `run-50726472953/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 8 frames, sha256 `aeb77b80a97b619e83df38ba60dca0ddaa85ae2ed1a477bec8d874dbe3e033d0`, `a927f95ffd713ce5e311ad4c9035acf4ca4db3156e7dfa2852041000271ed6bd`, `48f87fd5df3081dbac63eefb557be1b2b40f16f5218233a30cffeae4a38e6a21`, `bccc1cd98b054cf06e073e90c60737975ddacf0818632ea9cc3eccc0c350e205`, `398a751e90b093d5a6c177a087c84c68a813ab79429fd915c1547582681f8b0a`, `5bc2760f29bb7bdc2abfa4b1a4b6f26ae173a432f46526696609fc9fc3616602`, `4c401b1666ecbfe7afee30a8a41cc3bc627af22d3afa85ae22c83913301fe61e`, `2077e9e1827ca99ba82139499e57f041bee5d310b27992525c335b14f489e032`, verdict recorded, PNGs deleted | `integratedtunnels/slice-30-visual-verdict.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50726472953/e2e-selftest-1.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 145,289 B, same sha256 | `run-50726472953/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50726472953/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50726472953/package-fits.log` |

Visual: screenshots read-open 8 frame(s), sha256 aeb77b80a97b619e83df38ba60dca0ddaa85ae2ed1a477bec8d874dbe3e033d0, a927f95ffd713ce5e311ad4c9035acf4ca4db3156e7dfa2852041000271ed6bd, 48f87fd5df3081dbac63eefb557be1b2b40f16f5218233a30cffeae4a38e6a21, bccc1cd98b054cf06e073e90c60737975ddacf0818632ea9cc3eccc0c350e205, 398a751e90b093d5a6c177a087c84c68a813ab79429fd915c1547582681f8b0a, 5bc2760f29bb7bdc2abfa4b1a4b6f26ae173a432f46526696609fc9fc3616602, 4c401b1666ecbfe7afee30a8a41cc3bc627af22d3afa85ae22c83913301fe61e, 2077e9e1827ca99ba82139499e57f041bee5d310b27992525c335b14f489e032, verdict recorded, PNGs deleted

The in-game leg: a survival player breaks a cable carrying an Item Importer on its block state and a World
Item Importer saved in its block entity; the break's drop list names both part items beside the
cable, and the bare cable beside it drops only itself. A creative break drops nothing at this pin
(the game's own rule), so the harness switches to survival for the break and stands 3.5 blocks off.

## 0.2.26 — slice 28, the other channels adopted across a join

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **139,376 B**, sha256
`74409353b23262ecb4915985d016e36117ee4251d0c5725c4d776091368214a3`, deployed by
`gh-slice.sh mirror` from run `50671345382`'s `hmod-package-50671345382` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50669619535` before the rule existed | **15 errors** against the new test (`E0422`/`E0425`/`E0433`: no `Channels`, no `adopt_network_channels`), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50669619535/` |
| unit tests | hosted `cargo test` (run `50671345382`) | **98 passed**, 0 failed | `run-50671345382/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50671345382/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50671345382/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-83be70097fab built and selected for its instance` | `run-50671345382/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (MC4b the separate network's 1000 mB and 5000 FE; MC5 both lines on the joined root and the far cable; MC6 the root keeps them while the other piece reads 0; MC7 its refill stays separate; every earlier phase) | `run-50671345382/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 6 frames, sha256 `0490b01aea02e982d87a29b79243a2497a0651992a257ed8225a2d7fe0432988`, `ba149c3a5962b6cf1f3a835b51a03b65d688004fbe962ee192acee10d2e27ec3`, `9f42fc38e65374bc97c041f549869e4d61c272005f4601863c5257493e3a6e92`, `33ccbacfa85d2023c7e6bdb9eecdcb653c6cb0dc023a9f32c33e5bd175ada305`, `df8f00fa21f3976467fd93feeca3e2f4b066b2aa6b99df48daec375ff53c0964`, `c86195b9f599ea34bd0cf28fc0c000f65298e8c07b56aab0e073126f61c32a5c`, verdict recorded, PNGs deleted | `integratedtunnels/slice-28-visual-verdict.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50671345382/e2e-selftest-1.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 139,376 B, same sha256 | `run-50671345382/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50671345382/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50671345382/package-fits.log` |

Visual: screenshots read-open 6 frame(s), sha256 0490b01aea02e982d87a29b79243a2497a0651992a257ed8225a2d7fe0432988, ba149c3a5962b6cf1f3a835b51a03b65d688004fbe962ee192acee10d2e27ec3, 9f42fc38e65374bc97c041f549869e4d61c272005f4601863c5257493e3a6e92, 33ccbacfa85d2023c7e6bdb9eecdcb653c6cb0dc023a9f32c33e5bd175ada305, df8f00fa21f3976467fd93feeca3e2f4b066b2aa6b99df48daec375ff53c0964, c86195b9f599ea34bd0cf28fc0c000f65298e8c07b56aab0e073126f61c32a5c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full; push-triggered run 50671345382); single backend: no other backend tried

The other channels of a joined network: a separate network's fluid channel (a cauldron behind a
World Fluid Importer) and energy channel (the energy command on an Energy Interface face) were
adopted on the root at the join, survived the split on the root, and the other piece's own refill
stayed separate. The simulated player record is merged by the unit rule (first non-empty, never
summed: it mirrors one shared fake player) - no in-game differential exists for it.

## 0.2.21 — slice 21, the offhand swap click kind

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **134,237 B**, sha256
`c682a26d52f4c26dbb0edbe645059ef1ff919221bf903476d97b37172bba738a`, deployed by
`gh-slice.sh mirror` from run `50611772732`'s `hmod-package-50611772732` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50604738037` before the rule existed | **10 errors** against the new test (`E0425` `OFFHAND_BUTTON`/`OFFHAND_INVENTORY_SLOT`, `E0560` `offhand_stack`, `E0599` `SwapWithOffhand`), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50604738037/` |
| unit tests | hosted `cargo test` (run `50611772732`) | **93 passed**, 0 failed | `run-50611772732/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50611772732/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50611772732/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-6560dae1e75b built and selected for its instance` | `run-50611772732/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (S14 the F swap with the off hand, S15 its inert-slot differential, every earlier phase) | `run-50611772732/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 3 frames, sha256 `571850edae155d838084e02c91353984f2e09a18ba293ad9080b63bec0e3ad38`, `b02ff1dd8cf5095813cf140772db43b6de160d010b7b5ed1295104a880eda291`, `1a7bdce5abc9d19f8caf34d6dc6118065441ab3827a7c31d1f2eeffc7335dd72`, verdict recorded, PNGs deleted | `integratedtunnels/slice-21-visual-verdict.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50611772732/e2e-selftest-1.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 134,237 B, same sha256 | `run-50611772732/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50611772732/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50611772732/package-fits.log` |

Visual: screenshots read-open 3 frame(s), sha256 571850edae155d838084e02c91353984f2e09a18ba293ad9080b63bec0e3ad38, b02ff1dd8cf5095813cf140772db43b6de160d010b7b5ed1295104a880eda291, 1a7bdce5abc9d19f8caf34d6dc6118065441ab3827a7c31d1f2eeffc7335dd72, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50611772732); single backend: no other backend tried

The offhand half of the menu leg: F over hotbar slot 1 exchanged it with the off hand (the frame shows the cobblestone in the hovered slot with its tooltip), and the same key over an inert native slot left the off hand and the hotbar slot untouched (counted on the server with `/clear 0`, because the client's off hand copy is not resynced after its own prediction).

## 0.2.20 — slice 20, the pickup-all click kind

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **133,434 B**, sha256
`87d4dd15d54fbff0d9c1de593e2c30a54ee14518c1239ee67ba9f9baafba01f4`, deployed by
`gh-slice.sh mirror` from run `50599886190`'s `hmod-package-50599886190` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50593030233` before the rules existed | **6 errors** against the new test (`E0425` `CLICK_PICKUP_ALL`, `E0599` `PickupAll` x4, `E0560` `player_slots`), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50593030233/` |
| unit tests | hosted `cargo test` (run `50599886190`) | **92 passed**, 0 failed | `run-50599886190/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50599886190/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50599886190/fmt.log` |
| native build | launcher `native-build` | built and selected for its instance | `run-50599886190/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (S12 the pickup-all gather, S13 its inert-slot differential, every earlier phase) | `run-50599886190/e2e-human.log` |
| visual | `ctl screenshot` in the same leg, read-open | 2 frames, sha256 `51a76d2e4afbb19def7a3ee1abe1ae4c18bc1c095b091f1688d846586bdb7145`, `0a8358de2566d452c41df3616649f7b730d37438edaa4bf0ffd83a413b364a86`, verdict recorded, PNGs deleted | `integratedtunnels/slice-20-visual-verdict.txt` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50599886190/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 133,434 B, same sha256 | `run-50599886190/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50599886190/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50599886190/package-fits.log` |

Visual: screenshots read-open 2 frame(s), sha256 51a76d2e4afbb19def7a3ee1abe1ae4c18bc1c095b091f1688d846586bdb7145, 0a8358de2566d452c41df3616649f7b730d37438edaa4bf0ffd83a413b364a86, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50599886190); single backend: no other backend tried

The pickup-all half of the game leg: carrying hotbar 0's stack and double-clicking an empty slot (two real clicks back to back) left 6 on the cursor - the stack taken back plus hotbar 1's matching stack gathered - with slots 0/1/2 empty (S12); the same pair on an inert native slot gathered nothing, hotbar 1 keeping its stack (S13). `ctl click-slot` drives one plain menu click and never a `PICKUP_ALL`, so the phases click through `click-at`.

## 0.2.18 — slice 18, the settings-menu click kinds: quick-move and right-click

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **126,388 B**, sha256
`74dea6ac0a55612eb5151fcf6d03e020a42bd490d4d136223e12b654db1ada85`, deployed by
`gh-slice.sh mirror` from run `50542595950`'s `hmod-package-50542595950` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50540900468` before the rules existed | **5 errors** against the new tests (4 `E0425` `CLICK_QUICK_MOVE`, 1 `E0599` `SetFilterAndReturn`), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50540900468/` |
| unit tests | hosted `cargo test` (run `50542595950`) | **85 passed**, 0 failed | `run-50542595950/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50542595950/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50542595950/fmt.log` |
| native build | launcher `native-build` | built and selected for its instance | `run-50542595950/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (S5-S7 included) | `run-50542595950/e2e-human.log` |
| visual | `ctl screenshot` of the opened menu, read-open | 1 frame, sha256 `f8e5f301a6b402de44fef01bf2a3561d026911f260f48816bac0569144be990c`, verdict recorded, PNG deleted | `integratedtunnels/shots-50542595950/` (PNG deleted, `shot-verdict.txt` kept) |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50542595950/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 126,388 B, same sha256 | `run-50542595950/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50542595950/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50542595950/package-fits.log` |

Visual: screenshots read-open 1 frame(s), sha256 f8e5f301a6b402de44fef01bf2a3561d026911f260f48816bac0569144be990c, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, run 50542595950); single backend: no other backend tried

The click half of the game leg: a right-click left 4 of an 8-stack in its slot and the next click placed the taken 4 (S5); a shift-click on the filter slot set it from the carried stick and returned the stack to the inventory, and a click with the now-empty cursor cleared it (S6); and a shift-click on an inert native slot wrote nothing and left the cursor carried (S7).

## 0.2.17 — slice 16, the World Energy Importer/Exporter and the face-aware energy command

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **125,508 B**, sha256
`eca02cb458437f8f0f7190e2ab81588ef967927baa100b814657137f90da7192`, deployed by
`gh-slice.sh mirror` from run `50499512727`'s `hmod-package-50499512727` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50487272983` before the rules existed | **16 errors**, all `E0599` on the missing `ImporterWorldEnergy`/`ExporterWorldEnergy` variants, `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50487272983/` |
| unit tests | hosted `cargo test` (run `50499512727`) | **83 passed**, 0 failed | `run-50499512727/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50499512727/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50499512727/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-… built and selected for its instance.` | `run-50499512727/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (WE0-WE3 and FC1-FC3 included) | `run-50499512727/e2e-human.log` |
| visual | `ctl screenshot` of the opened menu, read-open | 1 frame, sha256 `e7c9288c6515e9fcf121b2191dcbcd43b787b7fc9b99fe4eb0489d4b497852aa`, verdict recorded, PNG deleted | `shots-50499512727/` (deleted) |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50499512727/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 125,508 B, same sha256 | `run-50499512727/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50499512727/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50499512727/package-fits.log` |

Visual: screenshots read-open 1 frame(s), sha256 e7c9288c6515e9fcf121b2191dcbcd43b787b7fc9b99fe4eb0489d4b497852aa, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; push-triggered run 50499512727; the dispatch admission refused on the open GH circuit, so the prepare push's run carried the slice); single backend: no other backend tried

## 0.2.16 — slice 15, the Energy Interface and Filtering Energy Interface

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **120,612 B**, sha256
`1a85af0698b8dbe74d1a5548810e1df89b973b54eb1272cdb72db2699c22a2a1`, deployed by
`gh-slice.sh mirror` from run `50482994947`'s `hmod-package-50482994947` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50473443854` before the rules existed | **68 compile errors** against the new tests and glue (`E0425` x23, `E0433` x22, `E0599` x23), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50473443854/` |
| unit tests | hosted `cargo test` (run `50482994947`) | **82 passed**, 0 failed | `run-50482994947/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50482994947/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50482994947/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-e2cfd3606fdb built and selected for its instance.` | `run-50482994947/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (EB0-EB6 included) | `run-50482994947/e2e-human.log` |
| visual | `ctl screenshot` of the opened menu, read-open | 1 frame, sha256 `9c80d8dc1b28e5841ed97c96a8dd5f0ffb4b5ceb8284f1b36976ebf9a786fdd0`, verdict recorded, PNG deleted | `shots-50482994947/` (deleted) |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50482994947/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 120,612 B, same sha256 | `run-50482994947/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50482994947/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50482994947/package-fits.log` |

Visual: screenshots read-open 1 frame(s), sha256 9c80d8dc1b28e5841ed97c96a8dd5f0ffb4b5ceb8284f1b36976ebf9a786fdd0, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, push-triggered run 50482994947); github circuit-open/queue-backlog -> dispatched with GHSLICE_ADMISSION_BYPASS=1, circle -> failed: HTTP 403 pipeline dispatch; fallback github

## 0.2.15 — slice 14, the energy channel and the energy parts

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **112,987 B**, sha256
`f0484d56223c6c1377bfe31be84f4a936be91acba522bb2382ae6ced9f173f97`, deployed by
`gh-slice.sh mirror` from run `50468166620`'s `hmod-package-50468166620` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50466714462` before the rules existed | **35 compile errors** against the new tests and glue (`E0061` x6, `E0425` x17, `E0599` x12), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50466714462/` |
| unit tests | hosted `cargo test` (run `50468166620`) | **76 passed**, 0 failed | `run-50468166620/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50468166620/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50468166620/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-9b2a753bcfea built and selected for its instance.` | `run-50468166620/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (NB0-NB5 included) | `run-50468166620/e2e-human.log` |
| visual | `ctl screenshot` of the opened menu, read-open | 1 frame, sha256 `873cbe7072bda6260b3addeaabcae7d92b74fc9d184ff0639564ab5849559c77`, verdict recorded, PNG deleted | `shots-50468166620/` (deleted) |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50468166620/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 112,987 B, same sha256 | `run-50468166620/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50468166620/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50468166620/package-fits.log` |

Visual: screenshots read-open 1 frame(s), sha256 873cbe7072bda6260b3addeaabcae7d92b74fc9d184ff0639564ab5849559c77, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50468166620 runner_label=groundbox-2vcpu-ubuntu-2404 override=--backend); first tried github -> failed: queue backlog at cap, no queued job created; fallback groundbox

## 0.2.14 — slice 13, the part settings screen

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **103,723 B**, sha256
`c227e720a4408fc0ae8ae208d709459b48670c81cc6e017685f0a7b653106c1a`, deployed by
`gh-slice.sh mirror` from run `50457581494`'s `hmod-package-50457581494` artifact (two builds
byte-identical, `BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50441499347` before the rules existed | **80 compile errors** against the new tests and glue (`E0425`/`E0433`/`E0432`/`E0599`), `EXIT:101`, `fmt.log` `EXIT:0` | `github-actions-probes/integratedtunnels/run-50441499347/` |
| unit tests | hosted `cargo test` (run `50457581494`) | **70 passed**, 0 failed | `run-50457581494/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50457581494/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50457581494/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-3d22567d352e built and selected for its instance.` | `run-50457581494/native-build.log` |
| in game | hosted `tools/e2e.sh --offscreen` | `PASS` + `EXIT:0` (S0-S4 included) | `run-50457581494/e2e-human.log` |
| visual | `ctl screenshot` of the opened menu, read-open | 1 frame, sha256 `9129e2e623c7d4fb101e72028bbfa14387deac3950102867c07e4f03f53e9a65`, verdict recorded, PNG deleted | `shots-50457581494/` (deleted) |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50457581494/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 103,723 B, same sha256 | `run-50457581494/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0` | `run-50457581494/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50457581494/package-fits.log` |

Visual: screenshots read-open 1 frame(s), sha256 9129e2e623c7d4fb101e72028bbfa14387deac3950102867c07e4f03f53e9a65, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50457581494 runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

## 0.2.13 — slice 12, the part removal path and the part `error` state

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **96,925 B**, sha256
`ecdf2ef707a9f00d804553f00b4374a4b7516ca8db038b5d0fd0c7a0c18e17c6`, deployed by
`gh-slice.sh mirror` from the `hmod-package-50436256824` artifact (two builds byte-identical,
`BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50430885384` before the rules existed | **37 compile errors** (`E0425`/`E0433`/`E0599`: no `status_with_targets`, `Channel`, `Part::target_channel`, `removed_part_item`), `EXIT:101`, `fmt.log` clean | `github-actions-probes/integratedtunnels/run-50430885384/` |
| unit tests | hosted `cargo test` (run `50436256824`) | **66 passed**, 0 failed | `run-50436256824/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50436256824/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50436256824/fmt.log` |
| native build | launcher `native-build` | built and selected for its instance | `run-50436256824/native-build.log` |
| in game | hosted `tools/e2e.sh` | `PASS` + `EXIT:0` (R0–R3, E1–E3 included) | `run-50436256824/e2e-human.log` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50436256824/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 96,925 B, same sha256 | `run-50436256824/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0`, `integratedtunnels 0.2.13 (native-mod, …)` | `run-50436256824/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50436256824/package-fits.log` |

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full run=50436256824 runner_label=groundbox-2vcpu-ubuntu-2404 override=--backend); first tried github -> failed: queue backlog at cap (running 18/20 queued 24/20; ROUTE_ADMISSION refused); fallback groundbox

## 0.2.12 — slice 11, the Filtering Fluid Interface

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **94,075 B**, sha256
`c2195c73267d623df3ae8fb900a535b9f486ce1851a2b258180e086e8d50aa3d`, deployed by
`gh-slice.sh mirror` from the `hmod-package-50278969517` artifact (two builds byte-identical,
`BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50196664573` before the rules existed | **13 `E0599`** errors (no `Part::InterfaceFilterFluid`), `EXIT:101` | `github-actions-probes/integratedtunnels/run-50196664573/` |
| unit tests | hosted `cargo test` (run `50278969517`) | **62 passed**, 0 failed | `run-50278969517/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50278969517/clippy.log` |
| format | hosted `cargo fmt --check` | exit 0 | `run-50278969517/fmt.log` |
| native build | launcher `native-build` | `native-7ec3f5b-35d2b5349c6e built and selected for its instance.` | `run-50278969517/native-build.log` |
| in game | hosted `tools/e2e.sh` | `PASS` + `EXIT:0` (FFF0–FFF5) | `run-50278969517/e2e-human.log` |
| inverted selftest | hosted `SELFTEST=1 tools/e2e.sh` | `FAIL: B: store + sink = 6400, expected 6401 (nothing may be lost) (selftest, must fail)` + `EXIT:1` | `run-50278969517/e2e-selftest.log` |
| package | `cargo horizon-mod build` twice | byte-identical, 94,075 B, same sha256 | `run-50278969517/package-manifest.txt` |
| registry check | `cargo horizon-mod check` | `CHECK_EXIT=0`, `integratedtunnels 0.2.12 (native-mod, …)` | `run-50278969517/package-check.log` |
| fits the pin | `cargo horizon-mod fits --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50278969517/package-fits.log` |

Visual: headless (the harness launches `--headless` and takes no screenshot), no frames, no visual claim
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

## 0.2.11 — slice 10, the Filtering Item Interface

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **90,792 B**, sha256
`38e6ffb105fdc5699a2090645125bb4134c915599d4bc58bd406bcf2fa2b3936`, deployed by
`gh-slice.sh mirror` from the `hmod-package-50171640435` artifact (two builds byte-identical,
`BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50146398894` before the rules existed | **21 compile errors** (`E0425` x14, `E0599` x7), `EXIT:101` | `github-actions-probes/integratedtunnels/run-50146398894/` |
| unit tests | hosted `cargo test` (run `50171640435`) | **59 passed**, 0 failed | `run-50171640435/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50171640435/clippy.log` |
| formatting | hosted `cargo fmt --check` | clean | `run-50171640435/fmt.log` |
| package | hosted `cargo horizon-mod build` twice | `BUILD_CMP=identical`, same size and sha | `run-50171640435/package-manifest.txt` |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `integratedtunnels 0.2.11 (native-mod, …)`, `CHECK_EXIT=0` | `run-50171640435/package-check.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `7ec3f5b  made for`, `FITS_EXIT=0` | `run-50171640435/package-fits.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `50171640435`) | `PASS` + `EXIT:0` (FF0–FF5) | `run-50171640435/e2e-human.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401 … (selftest, must fail)` + `EXIT:1` | `run-50171640435/e2e-selftest.log` |
| routing | capacity-aware 2026-12-17 queue (GH queued: active 69 ≥ 20; Sengi 8/8; Groundbox 4/4; BuildPulse probe 403; CircleCI token invalid) | `ROUTE_DECISION backend=github kind=full run=50171640435 runner_label=ubuntu-24.04` | `run-50171640435/route-decision.txt` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The filter half of the game leg: with `minecraft:stick` on the filtering interface's east face,
an exporter on the same cable took the 32 sticks from the chest on that face while its 16
cobblestone stayed; clearing the filter let the same rig take the cobblestone too; and on the
face-up scene a hopper's 8 cobblestone were refused (the hopper kept them) while the same
hopper emptied once the filter was cleared, and 8 sticks passed while the filter was set.

## 0.2.10 — slice 9, the Fluid Interface

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **86,609 B**, sha256
`e3e2acf18eddc4f91d6227ff990e024f6dbe3a8a2459f88911d8902abaa1e2f5`, deployed by
`gh-slice.sh mirror` from the `hmod-package-50140022056` artifact (two builds byte-identical,
`BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50094425153` before the rules existed | **`E0599`** (no `Part::InterfaceFluid`), **`E0425`** (no `interface_fluid_tanks`); the new e2e phase `Unknown item 'integratedtunnels:part_interface_fluid'` + `EXIT:1` | `github-actions-probes/integratedtunnels/run-50094425153/` |
| unit tests | hosted `cargo test` (run `50140022056`) | **56 passed**, 0 failed | `run-50140022056/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `run-50140022056/clippy.log` |
| formatting | hosted `cargo fmt --check` | clean | `run-50140022056/fmt.log` |
| package | hosted `cargo horizon-mod build` twice | `BUILD_CMP=identical`, same size and sha | `run-50140022056/package-manifest.txt` |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `CHECK_EXIT=0` | `run-50140022056/package-check.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `FITS_EXIT=0` | `run-50140022056/package-fits.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `50140022056`) | `PASS` + `EXIT:0` (IF0–IF2, HF0–HF3) | `run-50140022056/e2e-human.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401 … (selftest, must fail)` + `EXIT:1` | `run-50140022056/e2e-selftest.log` |
| routing | capacity-aware 2026-12-17 queue (GitHub-hosted active 27 ≥ 20; Sengi 9/8; Groundbox 3/4) | `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404` | `run-50140022056/route-decision.txt` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The interface half of the game leg: a fluid exporter hands the cauldron on the Fluid Interface's
face to a sink cauldron (`water_cauldron[level=3]`, the source empty; with no interface both
cauldrons and the channel stay), while the `FLUIDS` handler the cable exposes on that face takes a
water bucket's 1000 mB into the channel (an exporter then pours it into a cauldron). A drain from
the channel into a player's bucket is refused: the pin does not keep that held-stack write
(measured; the channel emptied and the bucket stayed empty), recorded as
`blocked(held-stack-write-not-kept)`.

## 0.2.9 — slice 8, the World Fluid Importer/Exporter

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **81,611 B**, sha256
`0514132e2c64d3a67db1371f732fc49fe8328844d86e48777f410077e3b79376`, deployed by
`gh-slice.sh mirror` from the `hmod-package-50068703390` artifact (two builds byte-identical,
`BUILD_CMP=identical`), no packed `Cargo.lock`.

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50040561173` before the rules existed | **6 `E0599` errors** (no `Part::ImporterWorldFluid`/`ExporterWorldFluid`), `EXIT:101`; the new e2e phase `FAIL: the World Fluid Importer item id is not in the inventory` + `EXIT:1` | `repin-7ec3f5b/sdk-test-red-worldfluid.log`, `e2e-red-worldfluid-0.2.9.log` |
| unit tests | hosted `cargo test` (run `50068703390`) | **53 passed**, 0 failed | `repin-7ec3f5b/sdk-test-0.2.9.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `repin-7ec3f5b/hosted-clippy-0.2.9.log` |
| formatting | hosted `cargo fmt --check` | clean | `repin-7ec3f5b/hosted-fmt-0.2.9.log` |
| package | hosted `cargo horizon-mod build` twice | `BUILD_CMP=identical`, same size and sha | `repin-7ec3f5b/package-manifest-0.2.9.txt` |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `0.2.9 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, EXIT 0 | `repin-7ec3f5b/sdk-check-0.2.9.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `7ec3f5b  made for` | `repin-7ec3f5b/sdk-fits-0.2.9.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `50068703390`) | `PASS` + `EXIT:0` | `repin-7ec3f5b/e2e-human-0.2.9.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401 … (selftest, must fail)` + `EXIT:1` | `repin-7ec3f5b/e2e-selftest-0.2.9.log` |
| routing | capacity-aware 2026-12-17 queue (22 active jobs ≥ 20; Sengi 8/8) | `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-4vcpu-ubuntu-2404` | `repin-7ec3f5b/route-decision-0.2.9.txt` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The world fluid half of the game leg: a full water cauldron on the World Fluid Importer's face
drained into the fluid channel (1000 mB, cauldron empty, WF2), while with no parts the cauldron
stayed full and the channel empty (WF1); the channel kept the 1000 mB with no exporter (WF3), and a
World Fluid Exporter filled the sink cauldron back to level 3 with the channel at 0 (WF4); both part
ids are real items and the command places them (WF0).

## 0.2.8 — slice 7, the Player Simulator part

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **76,951 B**, sha256
`b978bbb7a7121e4023d196c2b5e1824b0536aded1b31b720778a31963bb5cfcc`, **79 entries**, no packed
`Cargo.lock`, `src/runtime.rs` identical in the tree and the package (`4c3cd9f4ab8c`).

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted run `50011084465` before the rules existed | **42 compile errors** (`E0422`/`E0425`/`E0599`), `EXIT:101`; the new e2e phase `FAIL: P0: the player simulator is not on the west face` + `EXIT:1` | `repin-7ec3f5b/sdk-test-red-player.log`, `e2e-red-player-0.2.8.log` |
| unit tests | hosted `cargo test` (run `50025609708`) | **51 passed**, 0 failed | `repin-7ec3f5b/sdk-test-0.2.8.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `repin-7ec3f5b/hosted-clippy-0.2.8.log` |
| formatting | hosted `cargo fmt --check` | clean | `repin-7ec3f5b/hosted-fmt-0.2.8.log` |
| package | `rm -f Cargo.lock; cargo horizon-mod build` twice | `cmp` identical, same size and sha | — |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `0.2.8 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, EXIT 0 | `sdk-check.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `7ec3f5b  made for` | `sdk-fits.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `50025609708`) | `PASS` + `EXIT:0` | `repin-7ec3f5b/e2e-human-0.2.8.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401 … (selftest, must fail)` + `EXIT:1` | `repin-7ec3f5b/e2e-selftest-0.2.8.log` |
| first full run | run `50016566299` | P0 failed (`the readout has no player line`): `fake_player` refuses inside a command turn → the pass saves the simulated inventory and the readout prints it | `run-50016566299/e2e-human.log` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The player simulator half of the game leg: the part id is real and the command places it, the
player line reads 0 (P0); an importer's 8 items reached the simulated player while the store and
the source chest read empty (P1); with the part removed the sink chest moved nothing (P2); and with
it back the exporter took the player's 8 into the chest (P3). Upstream's click itself is
`blocked(no-player-interaction-api)` at the pin.

## 0.2.7 — slice 6, the World Block Importer/Exporter

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **70,575 B**, sha256
`cc9f34039809b32c57d338e3f8ba92c3d20cb8f93610d46fda421b3b94684dc0`, **74 entries**, no packed
`Cargo.lock`, `src/runtime.rs` identical in the tree and the package (`a8063deef451`).

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | hosted ladder (run `49981592215`) before the rules existed | **30 compile errors** (`E0422`/`E0425`/`E0599`), `EXIT:101` | `block-0.2.7` + `run-49981592215/unit.log` |
| unit tests | hosted `cargo test` | **43 passed**, 0 failed | `block-0.2.7/unit.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `block-0.2.7/clippy.log` |
| formatting | hosted `cargo fmt --check` | clean | `block-0.2.7/fmt.log` |
| package | `rm -f Cargo.lock; cargo horizon-mod build` twice | `cmp` identical, same size and sha | — |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `0.2.7 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, EXIT 0 | — |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `7ec3f5b  made for` | — |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `49994859096`) | `PASS` + `EXIT:0` | `block-0.2.7/e2e-human.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401 … (selftest, must fail)` + `EXIT:1` | `block-0.2.7/e2e-selftest.log` |
| first full run | run `49986556311` | B4 failed (`store holds 1 items, expected 0`): the fake player name was 19 chars, the pin caps it at 16 → renamed `[Integrated]` | `run-49986556311/e2e-human.log` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The world block half of the game leg: a cobblestone on the World Block Importer's face became air
and the store read its drop (B2), with no part the block and the store stayed (B1); the store kept
the drop with no exporter (B3), and a World Block Exporter placed the block on its face with the
store back at 0 (B4); both part ids are real items and the command places them (B0).

## 0.2.6 — slice 5, the World Item Importer/Exporter

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **62,404 B**, sha256
`85bd14b598f9d8f7be757deaaf15594664d26b1c05078bc47963fdecf955e44d`, **61 entries**, no packed
`Cargo.lock`, `src/runtime.rs` identical in the tree and the package (`17aea052…`).

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | `cargo test` on the branch before the rules existed | 28 compile errors | `sdk-test-red-world.log` |
| unit tests | hosted `cargo test` | **37 passed**, 0 failed | `sdk-test.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| formatting | hosted `cargo fmt --check` | clean | `sdk-fmt.log` |
| package | `cargo horizon-mod build` twice | `cmp` identical, same size and sha | `sdk-sha256.txt` |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `0.2.6 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, EXIT 0 | `sdk-check.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `7ec3f5b  made for` | `sdk-fits.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `49970021409`) | `PASS` + `EXIT:0` | `e2e-hosted-0.2.6.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401 … (selftest, must fail)` + `EXIT:1` | `e2e-selftest-0.2.6.log` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The world item half of the game leg: a dropped cobblestone summoned on the importer's face
leaves the world and the store reads 1 item (W1), the exporter drops it back with the store at
0 (W2), and with no world part the entity stays and the store stays empty (W3); both part ids
are real items and the command places them (W0).

## 0.2.5 — slice 4, the Item Interface part

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **54,353 B**, sha256
`b61ffd8b22cadb1e7e19ad0a3df637925d9c60b041601fee72b1be7e05cb5021`, **51 entries**, no packed
`Cargo.lock`, `src/runtime.rs` identical in the tree and the package (`543bbd71…`).

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | `cargo test` on the branch before the rules existed | 14 compile errors | `evidence/integratedtunnels/sdk-test-red-interface.log` |
| unit tests | hosted `cargo test` | **31 passed**, 0 failed | `sdk-test.log` |
| lints | hosted `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| formatting | hosted `cargo fmt --check` | clean | `sdk-fmt.log` |
| package | `rm -f Cargo.lock; cargo horizon-mod build` twice | `cmp` identical, same size and sha | `sdk-check.log` |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `0.2.5 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, EXIT 0 | `sdk-check.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 7ec3f5b` | `7ec3f5b  made for` | `sdk-fits.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | hosted `tools/e2e.sh` (run `49901594445`) | `PASS` + `EXIT:0` | `evidence/integratedtunnels/topup-e2e.log` |
| selftest | hosted `SELFTEST=1` (phase B expects 6401) | `FAIL: B: store + sink = 6400, expected 6401` + `EXIT:1` | `topup-e2e-selftest.log` |
| first hosted run | run `49896550210` | `block integratedtunnels:tunnel_cable: TooManyStates` → the `status` state property was removed (the engine's u16 cap) | `evidence/github-actions-probes/integratedtunnels/run-49896550210/e2e-human.log` |
| skills gate | `check-skills.py --notes/--vision/--ci` | PASS | — |

The interface half of the game leg: a chest of 64 behind an Item Interface is handed by an
exporter to a sink (N1) and nothing moves without the interface (N1b); a hopper pushes 8 items
into the interface's exposed handler and they reach the store (N2), while without it the hopper
keeps its 8 (N2b); a hopper pulls the channel back out through the handler (N3), while with the
handler face empty the channel keeps its 8 (N3b).

## 0.2.3 — slice 2, the fluid tunnel

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, game 26.3, `api = "0.2"`.
**Artifact:** `integratedtunnels.hmod`, **49,232 B**, sha256
`1dbd235c13792d22c1478643cc79b1b4f09bf418144f74883125d576dc176fa9`, **46 entries**, no packed
`Cargo.lock`, `src/runtime.rs` identical in the tree and the package (`bf298bd7…`).

| Check | Command | Result | Log |
|---|---|---|---|
| unit tests (red first) | `cargo test --offline` | 51 compile errors before the rules existed | `evidence/integratedtunnels/sdk-test-red-fluid.log` |
| unit tests | `cargo test --offline` | **28 passed**, 0 failed | `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| formatting | `cargo fmt --check` | clean | `sdk-fmt.log` |
| reproducibility | `rm -f Cargo.lock; cargo horizon-mod build` twice | `cmp` identical, same size and sha | `sdk-build.log`, `build-a.sha256`, `build-b.sha256` |
| package check | `cargo horizon-mod check integratedtunnels.hmod` | `0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, EXIT 0 | `sdk-check.log` |
| fits the pin | `cargo horizon-mod fits integratedtunnels.hmod --build 0a875da` | `0a875da  made for` | `sdk-fits.log` |
| fits another build | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits` | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py integratedtunnels` | **1/1** | — |
| in game | `launcher-game.sh build` + `tools/e2e.sh` on the built game | `Compiling integratedtunnels (1 of 1)`, `PASS` + `EXIT:0` | `evidence/integratedtunnels-e2e/e2e-launcher.log`, `native-build.log` |
| control | the same Nightly without the package (`CONTROL_GAME`) | `EXIT:1` | `…/e2e-launcher-control.log` |
| selftest | `SELFTEST=1` (phase B expects 6401) | `FAIL` + `EXIT:1` | `…/e2e-launcher-selftest.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py integratedtunnels-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` | — |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/integratedtunnels` | PASS | — |

The fluid half of the game leg: a full water cauldron behind a Fluid Importer drains into the
network's fluid channel (1000 mB, cauldron empty), a Fluid Exporter fills a second cauldron from it
(channel 0 mB, sink `water_cauldron[level=3]`), and removing either part stops its half (K1/K2).
Both fluid part items are given and read back (L), and the cable's carried loot table rolls the
cable through `/loot give` (M) — which also measures that 26.3 accepts its `bonus_rolls`/`rolls`
spelling, the two shapes `check_261_dialect.py` treats as unverified.

## 0.2.1 — review fixes for registry review #1187

21 tests, clippy `-D warnings` 0, `fmt --check` clean, two builds byte-identical, `check` and `fits`
exit 0; launcher e2e `PASS` + `EXIT:0`, control `EXIT:1`. Artifact **39,418 B**, sha256
`87ab0b4b23892527a1c8ba6550a7b084d3fe058384f35ce860c5427e1639bfaa`.

## 0.2.0 — the SDK migration

17 tests, check and fits at `0b14f8a`, two builds byte-identical, `runtime.rs` byte-identical to the
retired `.hnmod`. Artifact **37,602 B**, sha256
`c72e5302004d32f13772d8ba976c75be208e947624fff312b8d60019d0695e0b`. The in-game leg was not
re-runnable at the time (no launcher); it was restored for 0.2.1.
