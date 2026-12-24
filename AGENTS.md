# AGENTS.md — Local Utils

Everyday utilities, 100% local and offline, part of João's Local suite.
Pure Rust + egui, single-crate app: language (`src/i18n.rs`), preferences (`src/prefs.rs`) and theme
(`src/theme.rs`) live in the app itself. No account, no
telemetry, no dependency on third-party servers.

## How work reaches `main` (common to every Local app)

This repository is one of the Local apps. The suite-wide rules live in the maintainer's private
`dev-notes` repository (`AGENTS.md`, `MEMORY.md`, `docs/git-protocol.md`, `docs/planos/padrao-craft.md`).
**If you are an agent and that repository is not on this machine, stop and ask the maintainer before
changing anything:** the rules below are the summary, not the whole.

- **Never in the main checkout.** Work in a worktree `<root>/worktree-claude/<repo>-<topic>` on a
  branch `claude/<topic>`, created from an up-to-date `origin/main`; push the branch. The main
  checkout stays clean on `main`. Nothing is committed directly to `main`.
- **Commits:** in Portuguese, one intent per commit, no `Co-Authored-By`. Everything published in the
  repository (README, ROADMAP, docs, code comments, this file) is in English.
- **Local gate before every push:** `cargo xtask ci` (format, clippy with `-D warnings` over the whole
  workspace, build, the layering gate, unit and kittest tests, the app's own checks, `cargo deny`,
  the `local-libs` mirror check). Never
  `cargo fmt --all`: it reformats the vendored code in `libs/`. Changed `packaging/`? The gate still
  runs: tests read the `.wxs`, `.desktop` and metainfo files.
- **Release only through `release.sh`** (`Styx-Studios-Crates/scripts/release.sh <app> <branch> <X.Y.Z>`
  in `dev-notes`): it merges the green branch, bumps the version, waits for CI on `main` and pushes
  the tag; GitHub Actions builds and publishes. Never create a tag or a release by hand. Changes that
  do not alter the binary (docs, this file, README, workflows, `deny.toml`) need no release: open a
  pull request from the `claude/<topic>` branch, wait for green CI and merge it; no version bump, no tag.
- **Delivery standard** for code and UI:
  - a clean-context review of each unit before the next one;
  - a test that fails without the change for every bug, and a test for every new function;
    `cargo test` never reads or writes the user's real settings, files or AI connections;
  - UI: a visual pass in light and dark, at the window's minimum width and at about 1100 px, using
    mouse **and** keyboard;
  - accessibility: every new or touched control has a name, the right role and works from the
    keyboard (visible focus, Tab order, Enter/Space, Esc), with an automatic kittest check on the
    AccessKit tree;
  - docs that the change made false (README, ROADMAP, this file) fixed in the same change.
- **Dependencies:** every added, removed or updated dependency needs the committed `Cargo.lock` and a
  line in the suite's dependency inventory (kept in a private repository of the organization). No git dependencies.
- **Shared code** (`craft-a11y`, `craft-desktop-theme`, `craft-i18n`, `craft-icons`, `craft-palette`,
  `craft-platform`, `craft-tray`, `craft-update`, under `libs/craft-libs/crates/`): these are mirrors
  of `Styx-Studios/local-libs`. Change them at the source and sync; `scripts/check-mirror.sh` fails
  otherwise.
- **Secrets:** never read, copy or print keys, keystores, passphrases or `.env` files.

## Rules
- **No git sources:** no dependency may point to `git+` (CI checks this).
  Everything comes from crates.io (pinned by the lock).
- **Disk:** on the maintainer's workstation the `target/` policy of `dev-notes` (`MEMORY.md` §4) applies; elsewhere, `cargo clean` when done.

## Structure
- `src/` — app (boot, tabs, updater; `src/pickers.rs`: async native picker via
  rfd + pollster, XDG portal on Linux)
- `src/main.rs`: the first statement of `main` is `let opengl = craft_platform::graphics::answer_opengl_probe();`,
  and nothing goes before it: to try the OpenGL driver, the app starts a copy of itself, and that copy runs
  whatever comes first (the single-instance lock would call the window of the open app).
  `main_answers_the_opengl_probe_first` refuses anything else there, and `tests/opengl_probe_copy.rs` (Windows)
  runs the program as that copy. The window opens through `craft_platform::graphics::Launch` (`launch()`), never
  `eframe::run_native`: backends, second start, translated message when nothing opens, and `graphics.log` in the
  settings folder. The interface language is set there, before the window exists
- `src/app.rs`, closing: the updater closes the app without asking, so it is drawn with
  `show_if(ctx, !self.holds_unsaved_work())`, through `update_step`, which the tests call with a card of their own.
  A new form, draft or running job that a close would lose goes into
  `holds_unsaved_work`, with its line in the test of that function. `on_session_end` (Windows signing out or
  shutting down) writes the scratchpad text the autosave still holds; it opens no dialog, waits for no thread and
  must not panic (release builds abort). The two Exits (tray, palette) write with `save_before_exit`, and `on_exit`
  writes the note when the window's X closes the app (no tray). A note that can't be written keeps the app open when
  an update asks for the close, not when the person does. What each close still loses is in `ROADMAP.md`, Decisions
- `config.json` and `history.json` are written with `prefs::write_replacing` (temporary file and rename), never in
  place. Only `config.json` waits for the disk before the rename: the history is rewritten whole at each copy
- `src/main.rs`, `single_instance` (Windows): tested as a function. No test runs the program without an argument: with
  the guard broken it would open its window
- `src/i18n.rs` (craft-i18n, `tr("English")`, language per thread), `src/prefs.rs` (config.json: language, theme, shortcuts,
  alarms, notes) and `src/theme.rs` (tokens + `craft_icons::ThemeMode`)
- Suite shell = `src/app/shell.rs` + craft-icons + craft-palette + craft-desktop-theme
  (mirrors of local-libs)
- `src/tray.rs` (the tray icon, Windows only: the app lives in the tray by hiding its window, which Wayland
  does not allow) and `src/autostart.rs` (start at sign-in: the `Run` key on Windows, `~/.config/autostart`
  on Linux), both over craft-tray (mirror of local-libs); the glyph is in `icons/tray/`
- `i18n/locales/<code>/localutils.tsv` — TSV catalogs (EN is the source)
- `icons/` — app icons (1024 PNG master)
- `assets/app-icon/hicolor/` — committed icon tree (generated by `packaging/icons.sh`)
- `packaging/windows/package.ps1` + `local-utils.wxs` — per-machine MSI (WiX v5,
  Program Files\Local Utils) and portable zip
- `packaging/linux/` — `package.sh` (AppImage + FHS tar + install.sh + deb/rpm),
  `local-utils.desktop`, `local-utils.metainfo.xml.in`, `nfpm.yaml`, `postinst.sh`
- `packaging/arch/PKGBUILD` — Arch package built from the release's FHS tarball

## Build
```
cargo build --locked                       # debug
cargo test --locked                        # tests
cargo xtask ci                             # the local gate: the same as CI (fmt, clippy, build, assets, layers, tests, cargo-deny,
                                           # local-libs mirrors)
cargo xtask assets                         # every image/icon/font file is attributed in assets/ATTRIBUTION.md; no Adobe assets
cargo xtask layers                         # the crate layering rule (xtask/src/layers.rs)
cargo xtask version set X.Y.Z              # bump (Cargo.toml + lock); release.sh runs it
cargo xtask check                          # checks that the versions are in sync
```


## Upstream and the `<root>/storytold` folder

Mentions of `storytold/*` in code, docs and attributions (NOTICE/ATTRIBUTION) are historical reference and
a license obligation — nothing is read from that folder at build, test or release.
