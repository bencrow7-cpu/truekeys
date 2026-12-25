# TrueKeYs Swingers Edition — RC7 (R48)

Based on frozen Baseline 10 (RC6/R47). The gameplay mapping body and runtime
sources are unchanged. The approved visual uses cyan/pink keyboard and car keyring,
truekeys, the requested singular "Swinger Edition" subtitle, and a heart on the
briefs hanging diagonally downward, directly from the y (approved angled revision). The product name and internal filenames remain
compatible. The installer artwork is a transparent standalone rendering of the
approved reference; the existing Windows/taskbar icon is unchanged.

**Acceptance:** RC7/R48 was approved as Baseline 11 after 13/13 manual checks passed. See [the acceptance record](BASELINE-11.md) for the tested artifact and ongoing gameplay verification.

## Windows testing
Extract the entire package and open truekeys.exe. Follow the previous RC6 Windows
guide for installation. Close both runners and the game before install/restore.
Candidate installation still replaces the active INI with the approved candidate
default; save any custom bindings before updating.

## Explicit obsolete backup cleanup (LMB / Both runners)
After installing, check disk status and select "The runner and game are closed".
Use **Remove obsolete installation backups** only if you no longer need historical
installation snapshots. The operation removes verified superseded R38/R39 and
older R40 backup folders containing only a matching receipt and settings snapshot.
It requires a valid latest R40 receipt, original settings checksum and matching
current settings. It retains that restore point, all native archives, unknown
files, redirected paths, invalid or missing receipts and profiles. It never
modifies the shared game files, original loader, active runner settings or VODKA
settings. No removal happens on install or read-only Check. An old snapshot
may not qualify and will be listed as skipped. If cleanup encounters an I/O failure,
inspect the skipped-path notice and any .trukey-cleanup-* staging directory.
Historical snapshots removed by cleanup are not recoverable through this installer;
back up any still-needed older settings separately before using the action.

Verify restoration remains available on a disposable test installation; avoid
removing your only working runtime. Production diagnostic suppression is unchanged.
CI verified the asset, mappings, migration regressions, cleanup safeguards and
frozen helper behavior. RC7 manual acceptance confirmed display, installation,
editor access, mapped input recovery and cleanup/restore within the scheduled scope;
broader gameplay validation remains in progress.
