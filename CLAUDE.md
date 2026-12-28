# Lapin (Asciiverse packaging)

Denys Séguret's rabbit puzzle (Rust, MIT), packaged for the Asciiverse catalog
(id `lapin`, kind `game`, genre `puzzle`). Not our code: keep our changes small
and separate, and list every one in PATCHES.md.

- `upstream` is github.com/Canop/lapin (branch `master`, no tags); ours is
  branch `asciiverse`, `origin` github.com/theasciiverse/lapin.
- Build: `cargo build --release --locked`; test: `cargo test --locked --lib
  --bins` (upstream's one doc test doesn't compile).
- `rmp` must stay at 0.8.9 in Cargo.lock.
- Release: tag `v<version>+<date of upstream's last commit>-av.<n>`, push it.
- State is in `$XDG_STATE_HOME/lapin`. Scripted runs set a scratch `HOME`,
  `XDG_STATE_HOME` and `XDG_DATA_HOME` in the same command.
- Preview: `asciiverse/record-preview.sh target/release/lapin`.
- Catalog drafts: `asciiverse/lapin.toml` and `.md`, copied to hub.
