# AGENTS.md

Instructions for AI coding agents working on truekeys. People should read
[CONTRIBUTING.md](CONTRIBUTING.md). The rules are the same in both.

truekeys is a plug-in that gives one console build of a game native keyboard & mouse controls:
each key sends the game's own control actions. The README covers how it works and where the code is.

## Hard rules

Don't break these, even when asked to "just make it work":

1. **Never controller input.** Don't add `pad:` targets to `config/truekeys.ini`. Don't write the
   game's pad state, imitate a controller or pass the host's pad through while the keyboard and
   mouse are in use (`host_pad = auto` hands the game to a real controller only while it is the
   device in use; don't widen that). When the game only reacts
   to a pad button, hook that check so it reads the game action (see `HIDDEN_BY_BINDING` in
   `crates/controls/src/lib.rs`). If you can't find a native path, stop and report what you found.
   Don't fall back to a pad mapping. The existing `Num8` / `Num5 = pad:LS_*` lean lines are a known
   gap, not a pattern to copy.
2. **One function, one key.** Before you bind anything, search `config/truekeys.ini` for both the
   action and the key. If the function already has a key in that state, move it: remove the old
   binding in the same change. Never add a second key, whether a `key:` alias or a duplicate action
   line. One key may carry several actions only when they are the same function in different
   contexts. The only exception is `[menu]` / `[map]`, which keep the usual PC extras (back on
   Esc / Backspace / right-click, accept on Enter / Space / left-click, wheel for up / down). Don't
   add other second keys there either.

## Working in this repo

- Layout: `crates/host` (Windows plumbing, `no_std`), `crates/controls` (the controls),
  `crates/runtime` (the DLL), `installer/`, `tools/`, `config/truekeys.ini` (the default bindings;
  its header documents the format). Keep this layout. Don't move or duplicate crates.
- Tests:
  `cargo test --target x86_64-unknown-linux-gnu -p truekeys-host -p truekeys-controls -p truekeys-runtime`,
  `cargo test --target x86_64-unknown-linux-gnu` in `installer/`,
  `python3 -m unittest discover -s patcher`.
- After a committed change to `config/truekeys.ini`, run `tools/previous_defaults.py` and commit
  `config/previous/`.
- Game addresses are for the supported build only (README). Check any new hook target against its
  first bytes, the way the existing hooks do.
- Never commit game files, extracted assets or decompiled code.
- **Keyboard layouts.** Keys are read by virtual-key code, which follows the label printed on the
  key, so WASD is ZQSD on AZERTY. Don't hard-code keys in the code (`b'W'`, `0x51` for Q, ...) for
  something a player presses. Every such key comes from `truekeys.ini`. If a feature follows
  another function's key (the map's panning, the ATM amount keys and walking), resolve that key from
  the config (`Config::walk_keys`, `Config::shop_prev_tab_key`). An action that should move with a
  stick direction goes in its `@` group, not only on the key's line. Add a test with a remapped
  layout (see `shop_and_atm_keys_follow_the_layout`).

## Reporting

You can't verify a controls change without someone playing the game. Say what you changed, what the
tests covered and what still needs an in-game check. Don't call a key fixed until a person has
confirmed it in game. One working try isn't enough for taps and holds.

## Mandatory Trukey build standard

Applies to every new custom candidate and release (including Swingers Edition).
The original upstream controls rules and regression requirements above still apply.

- Start from the latest user-approved baseline or candidate as appropriate. Preserve all
  existing candidate branches, artifacts, mappings, compatibility, and production features.
  Do not promote an untested candidate or publish private source without authorization.
- Use the existing `trukey-build-optimized` rolling build branch for authorized public
  Windows builds, retaining immutable candidate snapshots by commit/tag. For private source,
  use an authorized private rolling branch/repository instead; never copy private source
  to the public branch. Integrate the correct current source before building; do not regress
  to the older R42 code just because that was the cache validation baseline.
- Before the next necessary build, adopt the [optimized RC1 workflow template](https://github.com/bencrow7-cpu/truekeys/blob/trukey-build-optimized/docs/ci/optimized-windows.yml)
  or its later descendant. Keep exactly one active candidate build workflow on the rolling
  ref; update candidate identity, config, docs and artifact provenance together.
- Cache installer **dependencies only** using the validated Rust cache step, with compiler,
  lockfile, and Windows/MSVC environment compatibility. Never reuse first-party release
  executables, generated payloads, or test outcomes as substitutes for fresh builds/tests.
  A cold cache or failed restore must continue with a clean normal build. Save only on
  successful builds; keep dependency locks and use `--locked` for all `cargo test` and `cargo build` invocations.
- Keep the same release optimization settings, target, production feature set, license
  files, one shared INI, checksums, artifact contents and runtime behavior. Do not change
  gameplay or installer code for build speed.
- **Required CI gates:** carry forward every existing automated regression gate, including
  Python migration/preflight/patcher tests, Rust runtime/controls tests (both development
  and production feature sets where applicable), layered editor and custom fixture tests,
  registration/persistence, candidate replacement and runner-mode compatibility tests,
  mapping-body and package integrity checks, frozen helper dry-run/install/restore and
  conflict detection. Add tests for new functionality. Do not skip or weaken existing
  tests to save time. No release artifact may be promoted without successful gates.
- Batch targeted edits and cheap preflight checks before starting one necessary Windows
  build. Cancel superseded runs on the rolling ref; never cancel unrelated builds.
  Documentation-only commits may skip CI only if they cannot affect the package or build;
  never skip CI for source, dependency, workflow, mapping or package changes being released.
- Record run/commit, cold versus warm cache, elapsed stage times, test outcomes and
  artifact integrity. Evaluate cache savings on the next necessary candidate, not on
  redundant benchmark builds. If caching is slower or invalid, retain every gate and
  fix/disable the cache rather than sacrificing correctness.
- Deliver the minimal verified precompiled Windows package and focused interactive
  gameplay tests with Pass/Fail/Partial/Skip for each test and a Submit test results
  button. Clearly distinguish CI success from manual gameplay verification.
