# TrueKeYs Swingers Edition RC12 (R53) — release readiness

Approved Baseline 14 (R52, 6f4afc9434d3425dabbb614a3640ba40b3cea669) is the exact parent. User authorized one substantive candidate build. Gameplay runtime, approved INI body, mode IDs, helper/profile/backup format, branding, contextual editor and production feature settings remain unchanged.

## Evidence-driven installer corrections

- VODKA operation sequencing now uses the typed runner adapter; inspect is read-only, install must pass ownership preflight, uninstall does not require ownership preflight and never registers a new editor target. Registration requires supported/current disk status as applicable. A failed registration/preflight is shown as Stopped, not a successful install status. Changing either editable target path invalidates previous check status and mutation readiness; successful recheck is required.
- Shared LMB/Both backend creates a fresh helper command for each operation. A helper failure after successful shared runtime setup explicitly reports partial completion and preserves errors. It does not silently roll back the runtime or discard restoration data.
- Added five Rust tests for VODKA preflight sequencing, registration outcomes, stale path checks and shared helper failure reporting; four Python tests verify mapping, wiring, guide and candidate identity. Retain all earlier tests, exact lean package manifest and optimized Windows build.

## Acceptance and limitations

Test changed VODKA behavior on a disposable target and both normal runners; shared installation/restore and path guards; regression smoke checks for approved normal mappings, F4/Backspace, binding reload, branding and production diagnostic suppression. Skip deliberately unavailable fixtures. No new independent runner, no change to deferred melee V door kicks. Full Bindings overhaul is post-release. CI does not establish gameplay acceptance; owner approval is required before promotion or final release.
