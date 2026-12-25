# Swingers Edition RC3 (R44) — installer recognition candidate

Based on the frozen Baseline 7, RC2 (R43). The candidate INI differs only in its
first-line version header. No gameplay mappings, overlay behavior, runner mode
IDs, native action assignments or production log settings are changed.

## Scope
R42 testing reported one runner acknowledging installation only after game launch.
The affected runner and cause were not identified. RC3 introduces a shared
on-disk recognition state for VODKA and LMB instead of relying on a live runtime
heartbeat. It checks supported game evidence, the existing hash-checked loader
and original backup, a readable nonempty bindings INI and nonempty icon library.
It distinguishes current, older, incomplete, unknown and absent installations.
This is installation evidence, not proof of runtime activation, exact user INI
contents or icon library integrity.

VODKA reports the evidence through its existing folder inspection flow. LMB
automatically inspects a valid selected game folder and offers a read-only
Refresh disk status button; this inspection does not invoke the runner helper,
register the game folder or edit files. Successful install reporting requires
current package evidence. Existing runner preflight, restoration and explicit
editor registration safeguards remain in place.

## Manual acceptance
Test with the game closed, in VODKA and LMB separately: open the installer against
an existing supported game folder, verify disk status before launch, install or
update RC3 and confirm current package recognition before launch, reopen the
installer and check status again, and verify editor access. Test read-only
inspection against a disposable incomplete install; avoid deleting files from a
live game installation. Confirm F4 overlay handoff and input recovery in both
runners after launch. Record any actual runtime or UI failures, including the
runner and precise circumstances. RC3 does not establish the root cause of the
original R42 observation.
