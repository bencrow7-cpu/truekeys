# TrueKeYs Swingers Edition RC10 (R51) — verified runner target registration

Start from approved Baseline 12 / RC9 R50 (9677fcc1c7655df0f37618004da505cd5ad90a31). The R51 INI mapping body is identical to R50 and R48. No runtime, bindings editor, runner-helper or asset changes.

## Modular runner target boundary

- VODKA and shared LMB/Both operations now pass an owned, trimmed target snapshot through the worker and back with its verification result. Registration no longer reads mutable UI path text after asynchronous checks.
- Verified target registration updates the shared game and the corresponding runner-specific paths together, before the existing shared settings save and status refresh. A rejected registration leaves the original game, launcher, runner path, profiles and pending changes unmodified. A VODKA registration retains the LMB folder.
- Shared directory readiness and pending-target compatibility are centralized. The existing helper preflight, supported-game checks, ownership checks, install/restore/cleanup behavior, disk verification and non-registering operations remain unchanged.
- In the VODKA page, read-only Check remains available; install/uninstall targeting a different game is blocked while queued native binding edits belong to the old game. Resolve or discard pending changes before switching. This matches the existing shared ownership safeguard. This is a targeted installer safety change, not a new runner or new launch mechanism.
- Mode IDs, settings file format, shared runtime, editor, profile persistence and path labels remain compatible. No auto-discovery of alternate legal game folders is added and no additional runner is claimed.

## Acceptance
Check saved VODKA launcher/game paths and LMB/Both runner/game paths, reopening and switching modes; read-only disk recognition; registration and settings persistence; check, install and restoration on disposable folders. If safely available, verify pending native changes prevent switching mutation targets without altering saved paths, while read-only VODKA check can still inspect. Do not disrupt a real pending edit merely to test this; mark Skip if unavailable. Check contextual bindings, save/reload, gameplay and F4/Backspace regression.

All frozen R50 CI gates remain, with added R51 target snapshot, atomic registration, legacy settings roundtrip and exact INI mapping body tests. Candidate pending manual acceptance.
