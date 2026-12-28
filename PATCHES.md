# Changes from upstream

This is the Asciiverse packaging of [Lapin](https://github.com/Canop/lapin) by
Denys Séguret (dystroy), a turn by turn puzzle game in Rust (MIT, `LICENSE`).
Upstream is the `upstream` remote and has no tags; this build is `master` at
a6b34c9 (July 30, 2020), version 1.0.7. The `asciiverse` branch carries the
changes below. The rules, the animals and the sixteen levels are upstream's.

## Code

- **Dependencies** (`Cargo.lock`): updated to the newest versions that
  `Cargo.toml` allows, for macOS on ARM and Windows on ARM; `rmp` stays at
  0.8.9 because `rmp-serde` 0.14 doesn't build with newer ones. A test checks
  that a level keeps the signature by which wins are remembered.
- **Drawing on stdout** (`src/main.rs`, `src/display/mod.rs`) instead of
  stderr, which is for the log. An error ends the program with exit code 1.
- **Session log** (`src/main.rs`, `src/app/task_sync.rs`, `src/play/state.rs`):
  `LOG_LEVEL=info lapin 2>lapin.log` has the levels played and how they ended;
  `debug` adds keys. It replaces `LAP_LOG` and its `dev.log` in the current
  folder.
- **State folder** (`src/files.rs`, new; `src/win_db/win_file.rs`): the wins are
  in `$XDG_STATE_HOME/lapin` (default `~/.local/state/lapin`; Windows
  `%LOCALAPPDATA%\lapin`) instead of the data folder. An old file of wins is
  copied over once.
- **Levels by name** (`src/files.rs`, `src/edit/state.rs`,
  `src/app/initial_state.rs`, `src/campaign/mod.rs`, `src/persist/write.rs`): a
  name without a folder means a file in `levels` in the state folder, unless
  the current folder has it, because av starts a title in its install folder,
  which an update replaces. Paths work as before. The editor and the campaign
  commands say where they wrote.
- **Names without extension** (`src/files.rs`): `lapin edit mine` saved
  `mine.mpack`, but the next `lapin edit mine` started empty and saving then
  overwrote the level. It now opens `mine.mpack`.
- **Small terminals** (`src/display/layout.rs`, `src/edit/`): sizes that don't
  fit no longer wrap around.
- **Letters mode** (`src/display/skin.rs`): with `-c` the wine was a `c`, like
  the carrots; it is a `w`.
- **Help** (`src/help/help_text.rs`): "how dangerous there are" is "they are".

## Packaging

- `.github/workflows/asciiverse-release.yml` (new): av archives for Linux
  (static), macOS and Windows, on x86-64 and ARM64, plus SHA256SUMS, on a
  `*-av.*` tag.
- `.github/workflows/asciiverse-smoke.yml`, `asciiverse/smoke-local.py` (new):
  hub's smoke test against this repo's own release, for the time before the
  title is in the public catalog.
- `asciiverse/record-preview.sh`, `asciiverse/drive.py`,
  `asciiverse/castend.py` (new): the catalog preview, two levels played by
  script.
- `asciiverse/lapin.toml`, `.md`, `.cast` (new): the catalog manifest, store
  page and preview.
- `README.md`: how to get this edition, where files are, letters mode; the
  command for a new campaign is `campaign new`.
- `CLAUDE.md`, `PATCHES.md`, `UPSTREAM.md` (new): notes.
