# TrueKeYs stable branch
This branch builds the production profile from config/truekeys-stable.ini. The frozen 1.1 release remains available for rollback. Use VODKA only. The LMB runner is unsupported.
Extract the full package separately. Close the game and launcher, back up the active INI, select the correct folder and VODKA executable, run the read-only check, then install. VODKA control suppression is automatic. Restore the previous package and backed-up settings to roll back.

## Accepted controls

- RC4 confirmed one headlight step per Y press through a complete cycle, independent indicators, no seat change on Left Arrow, and shoulder switching with Y while aiming. Preserve the direct F5 alias and the separate F16 aim pulse. The hidden standard headlight mapping follows NumAdd to keep it off Right Arrow.
- RC3 confirmed G horn and V boost under throttle, Z look-behind, held C detachment after automatic attachment, and E item cycling inside the Tab wheel. The source now includes the vehicle input routing required for horn and boost separation. The previous stable build had the assignments alone.
- Preserve automatic VODKA suppression, F4 persistence, Backspace recovery, safe profile handling and production logging off. Six-minute rotation belongs to diagnostic candidates only.

## Scope

The packaged stable build predates this source update. No replacement release or new manual test cycle is implied. The stable branch retains legacy camera, Ping and special vehicle mappings outside the accepted changes. The proposed Down-held camera shortcut, experimental Ping routing and tap-C special vehicle behavior are outside this promotion.

See the [remaining objectives](FINAL-RELEASE-REQUIREMENTS.md).
