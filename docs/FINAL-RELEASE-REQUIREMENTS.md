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

## Next milestone — RC13 / R54

The overhaul should let users remap a recognizable **gameplay function** rather than manually locating every required native action or alias.

| Objective | Status |
|---|---|
| Review stock contextual layers and unnamed action table | Initial research complete: all 41 conditional layers and 73 unnamed entries reviewed |
| Context search and readable labels | Initial local implementation; compile/Windows acceptance pending |
| Research evidence indicators and raw ID reference | Initial local implementation; 38 externally matched action names + 2 hash-derived candidates, 6 contextual IDs identified from project/external evidence |
| Function dependency preview | Initial local implementation; current configured routes and shared dependencies |
| Redesigned function-first screen and complete state/action/group coverage | Development |
| Atomic, coordinated remapping with context-specific conflicts, reversible edits and explicit impact preview | Planned/remaining |
| Full stock/custom INI regression coverage and Windows test | Pending |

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
