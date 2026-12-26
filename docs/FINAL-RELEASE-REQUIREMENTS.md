# Swingers Edition — current objectives and development roadmap

**Stable release:** [v1.0.0 — Baseline 15 (R53)](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0).  
**Current development:** RC13 (R54), post-release Bindings Editor and Contextual Labeling Overhaul. Not yet compiled, accepted or published as a Windows package.

## Original release objectives

12 of 13 original milestones accepted (92% by milestone count, not an effort or total game-coverage estimate). One remains explicitly deferred.

| Objective | Status |
|---|---|
| Native keyboard/mouse gameplay and approved mappings | Accepted for baseline scope |
| Unified VODKA/LMB/Both installation and shared settings | Accepted |
| Recognition before game launch | Accepted |
| F4 VISE and Backspace gameplay input recovery | Accepted |
| Production diagnostic suppression | Accepted |
| Approved Swingers Edition branding | Accepted |
| Obsolete backup cleanup + safe restoration | Accepted |
| Verified optimized Windows x64 build pipeline | Complete |
| Initial public test releases | Complete |
| Modular runner adapters for current supported runners | Accepted |
| Context-rich editor descriptions and search | Accepted |
| V door kick with melee weapons | Deferred; R49 did not pass |
| Final release validation/publication | Complete |

See [changelog](CHANGELOG.md), [R53 acceptance record](BASELINE-15.md) and [original release download](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0). All earlier baseline records, releases and the [full historical requirements and evidence](https://github.com/bencrow7-cpu/truekeys/blob/b42f7ef8089d47085adff2d06724d2e0ee63f8fc/docs/FINAL-RELEASE-REQUIREMENTS.md) are retained.

## Current candidate — RC13 / R54 (manual acceptance pending)

The overhaul should let users remap a recognizable **gameplay function** rather than manually locating every required native action or alias.

| Objective | Status |
|---|---|
| Review stock contextual layers and unnamed action table | Initial research complete: all 41 conditional layers and 73 unnamed entries reviewed |
| Context search and readable labels | Implemented; automated Windows tests passed, manual acceptance pending |
| Research evidence indicators and raw ID reference | Implemented; 38 externally matched action names + 2 hash-derived candidates, 6 contextual IDs identified from project/external evidence; no guessed bindings |
| Function dependency preview | Implemented; current configured routes and shared dependencies |
| Redesigned function-first screen and complete state/action/group coverage | Partial: current keyboard editor enhanced with function dependency details; full selective-function view remains future work |
| Atomic coordinated remapping | Implemented for moving an entire physical-key bundle with preview, unused-destination checking, native alias retargeting and one undo step. Selective moves of runtime-owned shared combat functions remain unverified/deferred. |
| Full stock/custom INI regression coverage and Windows test | All 19 CI steps passed; owner gameplay validation pending |


### RC13 build verification

- Candidate source: `6265bbd830c4b1aee538e73d678503e920127e8f` on `trukey-rc13-r54`; [run 51889408930](https://github.com/bencrow7-cpu/truekeys/actions/runs/51889408930), [Windows artifact](https://github.com/bencrow7-cpu/truekeys/actions/runs/51889408930/artifacts/17889376605).
- Warm dependency cache hit; from checkout to artifact upload approximately 3m55s. Cache step ~29s, runtime tests ~32s, runtime compile/icons ~38s, layered editor tests ~25s, candidate UI test ~9s, optimized UI compilation ~54s, packaging ~10s, final verification ~6s. All 19 steps passed, including 44 layered editor tests and the 3 targeted bundle tests. Earlier runs stopped at UTF-8 and renamed-label assertions; those were corrected without bypassing gates. Only the successful run produced a release package.
- ZIP SHA-256 `bae5f5e1f44a330f4f41ab6ff68e26e727b7e9824ae46187f1a1be74340d6de9`; ten files, all nine internal checksums verified locally and exact R53 mapping body confirmed. Baseline 15 stable ZIP and tag remain unchanged.
- [Complete Baseline 15 mapping cheat sheet](BINDINGS-CHEAT-SHEET.md) is also attached to the official stable release separately from the ZIP.

### Remapping principles

- Keep verified native names/IDs, user customizations, comments, unknown entries and existing INI compatibility. Provenance/uncertainty must be visible; a hash-matched name is not proof of gameplay behavior.
- Display actual current keys, active contexts, linked native inputs, modifiers and timing. Separate true conflicts from legitimate state-specific shared inputs.
- Move only the required function routes, preserving unrelated actions on the original key, context/timing guards and blocked overrides. No guesses, no new controller emulation, no duplicate physical bindings for a function.
- Keep low-level editing available and preserve profile/settings and save/runtime reload behavior. Advanced editing requires parsing/round-trip and conflict regression tests.
- New third runner support requires a named, compatible target and verified ownership/discovery/install/restore behavior. Both runners is not a third runner.

## Deferred and unverified

Retain accepted V firearm / LMB melee-equipped and unarmed door kicks. Do not resurrect R49's failed preference without reliable context evidence and explicit approval. Dedicated grapple-turn and other unverified behaviors remain unverified. No measured FPS increase is claimed.

## Development and release standards

- Protect immutable baselines, exact published packages, source provenance and previous release history.
- Consolidate substantive changes before a single optimized candidate build; no wasted rebuilds for documentation changes.
- Run retained and new targeted tests, verify exact package contents and checksums, and use one focused interactive acceptance pass before promotion.
- Keep production logs suppressed; preserve essential settings, profiles, restore receipts and user-facing errors.
- Release stable packages only after explicit owner approval. Keep Windows package documentation concise; historical material belongs in repository history and dedicated records.
