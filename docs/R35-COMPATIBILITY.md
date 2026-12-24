# R35: native-first compatibility

Parent: Trukey R34 / accepted Baseline 3. The candidate configuration has identical bindings, timing, and options apart from its version header. No combat or other gameplay route has been altered.

## Implemented

- Read-only runtime diagnostics for the five runner input-ownership settings documented by JF PC Native Controls for Larp-more-better 0.8. Unset variables mean unknown, not unsupported or incompatible. The check is not a loader test.
- `tools/lmb_preflight.py`: Python 3.11+ preparation/verification for modern LMB `lmb.toml` and older `env.ini`. Dry run is default, explicit `--apply` requires closing the runner, makes a backup of the previous file, and validates changes. This does NOT install or initialize a DLL. Never use JF and TrueKeys as two active input owners.
- Tests for ownership reporting, exact configuration preservation, and preflight edits.

## JF PC Native Controls 1.4.1 findings / integration disposition

Reference: https://git.gtahub.st/jfmmm/jf-pc-native-controls (GPL-3.0-or-later). Independently implemented runtime diagnostics and preflight; no JF source copied into the candidate. The project uses a different loader/input architecture, so whole modules are not drop-in patches.

| Finding | Baseline 3 / R35 disposition |
|---|---|
| Native melee category independent of fire metadata | Integrated and gameplay-tested in R34. Preserve. |
| Full trigger amplitude, native tap / hold | R32 native gym pair and R31 activity paths are already tested; preserve. No new synthetic pulse. |
| Door kick follows attack | Existing tested LMB prompt and action; preserve. |
| Aim vs NPC interaction masking | R34 category-aware melee/throw separation passed; keep RMB hold and N fine-aim toggle. Do not use JF's alternative bindings. |
| Shared action masks in binoculars, phone calls, pool and wheel | Candidate ideas for targeted validation when actual conflict is observed; preserve current tested routing. |
| Weapon wheel category shortcuts | TrueKeys 1–6 shortcut scheme retained; do not collapse native storage slots or infer throwability from category alone. |
| Trigger simulator | Existing P pressure meter and full-power default cover core need; future independent left/right input on demand, not a new default key. |
| Variable throttle and cruise | Existing pressure level supports variable W; JF's speed limiting is experimental and not the same as engine throttle. Study only as optional setting, never remap established keys. |
| Phone trackball and mod-specific app fallback | TrueKeys already has optional phone focus stepping and wheel/controller-style navigation. Touchscreen layout and overlay fallback require separate validation with installed mods. |
| Direct menu clicks, scrolling, photo mode | Existing mouse hover/map and movement support retained. Additional page-specific handling needs UI state evidence. |
| LMB modern/legacy runner ownership | R35 read-only diagnostics and standalone config preflight. Runtime attachment remains unverified. |
| Overlay input isolation | TrueKeys upstream PR #240 offers manual overlay mode; not merged here. Needs isolated testing including cursor restore and all key release. |

## Previously failed trials

- Mixed light/heavy sequences and separate heavy grapple strike / turn: native comparisons did not establish these as supported moves. Named action IDs alone are not proof. Do not revive.
- Armed block/dodge: native results depend on enemy and combat state. Keep native behavior. Revisit only with controlled native comparison and trace evidence.
- Grenade/drop and carried item throwing: keep native LMB / B and RMB+LMB respectively. The tested R34 V release applies to identified melee, not every object.
- Non-storable melee disposal: native DROP_WEAPON and wheel drop actions exist, but native test did not show a usable discard prompt. JF's native bag drop is a different action. Do not bind T globally to DROP_WEAPON.
- Unnecessary attack delay/automatic buffering: R17 failed; R31/R34 attack responsiveness is confirmed. Do not restore buffering.

## Larp-more-better feasibility

JF's mod loads from the runner's mods folder and watches the title image being mapped, including when mapped before the mod loads. It installs hooks at a different lifecycle stage. TrueKeys currently uses a patched entry or a forwarding DLL whose entry uses the host's mapped game image. The ordinary unpatched runtime has no entry point for an arbitrary mods directory. Do not rename it to an LMB mod DLL and assume it works.

A dedicated loader adapter needs to (1) recognize the supported title/build; (2) wait for bound imports without installing hooks on a live title; (3) detect competing camera/input/prompt hooks; (4) preserve file paths and avoid duplicate runtime instances; (5) test overlay/menu isolation and controller coexistence; (6) build a reversible installer target. Requires the exact runner version and a separate clean test installation.

Documented modern profile from JF README: `[overrides]` keys LARP_CONTROLS=pad, LARP_MAP_MOUSE=0, LARP_MOUSE_CAMERA=off, LARP_PROMPTS=xbox, LARP_VEHICLE_AUTO_CENTER=on. Older 0.5–0.7 use env.ini without the camera setting. These are prerequisites, not proof of TrueKeys compatibility.

References:
- https://git.gtahub.st/jfmmm/jf-pc-native-controls/
- https://github.com/FiveNine/truekeys/issues/189
- https://github.com/FiveNine/truekeys/pull/240
