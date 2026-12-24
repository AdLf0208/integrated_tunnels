# Working on this native Horizon mod

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

This port uses the **SDK layout** of 2026-11-18 (Horizon's mod-API merge, launcher ≥ 0.2.70): one flat
`.hmod` carries the content (`assets/`, `data/`) and the code (`src/`), and there is no
`mixins/<id>/`, no `horizon-mixin.toml`, no `horizon-native.json`, no plan/injection schema and no
`rust-toolchain.toml`. Read the campaign's `../_shared/AGENT_MOD_STRUCTURE.md` **§0** and
`../_shared/sdk/README.md` before editing.

Rules that bite here:

- **Every decision lives in `src/runtime.rs`, with its test.** Slices 0.2.0/0.2.1 shipped it
  byte-identical to the retired `.hnmod`; slice 2 (0.2.2) added the fluid parts, the fluid channel and
  the per-channel status to it, so that byte-identity is history, not a rule — the rule is that game
  access stays in `cable.rs` and the pure rules are unit-tested here. Keep the packaged copy identical
  to the tree (the gate checks it).

- **Only stamped surface**: hooks, host methods and handles that exist in
  `.horizon/sdk/api/crates/horizon-mod-vocab/generated/` — read the generated trait, do not guess.

- Keep the package reproducible (same size and SHA-256 on a rebuild) and record the hash in
  `notes.md`.
