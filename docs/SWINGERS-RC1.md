# TrueKeYs Swingers Edition RC1 preparation

Derived from the documented Baseline 6 source. Existing baselines and the R35 mapping body are unchanged. Candidate only; not final release.

- Initial branding: installer title, Windows product metadata and package artifact name. Existing executable, DLL, config, app ID, loader names and R42 candidate INI header retained for compatibility.
- Explicit production Cargo feature disables the host log sink, run-log creation/writes, legacy log and dev-tool options, trace startup and diagnostic-only per-press capture. Development builds retain their previous behavior. Critical action-read counters used for actual mappings and the editor's functional status file remain enabled.
- Installer mode registry preserves IDs 0/1/2 and current VODKA/LMB/Both routing. This is a first extension seam, not a complete generic runner adapter API. New runner discovery, validation, ownership and migration adapters still require implementation and focused tests.
- CI builds the production stand-in, tests both feature sets, validates existing editor and helper behavior, and packages the candidate. Manual validation of no diagnostic files, remaining diagnostic overhead, runner paths, editor access/persistence and installation recognition is still required. No gameplay result is claimed.
- The known Baseline 6 installation recognition delay remains deferred. The functional status file and backup/restore receipts remain in place. No independently generated runner logs are modified.
