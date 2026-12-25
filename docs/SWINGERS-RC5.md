# Swingers Edition RC5 (R46): production diagnostic overhead candidate

Parent: frozen Baseline 8, RC4 (R45), commit
`68e20251218a506600b15ca48ccbaae98941aee3`.
No mapping changes except the candidate version header. No VISE overlay,
installer/editor, runner ownership, restoration, or game action behavior
changes are intended. Final release branding remains deferred.

Previous production builds already suppressed host log files and run logs,
disabled diagnostic hotkeys, and skipped the input trace collection. However
some call arguments still formatted messages, camera telemetry still
performed atomic updates, and periodic mouse statistics still ran.

RC5 compiles out the diagnostic-only camera counters and periodic reporting,
hand/loadout reports, direct diagnostic formatting, and extra diagnostic
option values in production. The camera's actual mouse counts, use-device
tracking, focus, camera request and state cleanup remain intact. Gameplay
action-read sensing is not a diagnostic-only facility and is not removed.
Development builds retain the existing diagnostic behavior. The exact INI
body (including a legacy log option) remains unchanged; production ignores
those diagnostic options at runtime.

The small `truekeys-status.txt` file is **functional status**, not an event
log. It supplies live editor reload acknowledgment, parser problems and recent
runtime activity. Its existing heartbeat and reload handling are preserved,
along with settings, backups, receipts and installer on-screen feedback.
No independently generated runner/VISE logs are modified. Existing diagnostic
files from prior builds are not deleted or rewritten by RC5 in normal operation.

CI tests both runtime feature sets, checks selected diagnostic strings are
absent from the optimized DLL and verifies exact configuration preservation.
These are targeted checks, not a performance benchmark or proof that all
normal operation generates no diagnostic files. Manual acceptance:

1. Note existing Trukey diagnostic files and modification times before launch.
2. Install with game and runners closed, then launch each runner individually.
   Exercise camera/aim/movement, F4 and Backspace, and relevant gameplay inputs.
3. Inspect changes to Trukey-specific logs/dumps after normal play and exit;
   verify no new/updated diagnostic files. Do not count functional status,
   configuration, backups, receipts or unrelated runner logs.
4. Verify live editor save/reload confirmation and retained settings. Use an
   approved disposable preset or revert edits. Check both-runners recognition.
5. Compare input responsiveness with RC4, recording concrete observations
   without claiming a measured FPS improvement absent a controlled benchmark.
