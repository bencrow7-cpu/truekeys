# Swingers Edition — current objectives and development roadmap

**Stable:** [1.1 / Baseline 17](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.1.0). **Active runner:** VODKA. **Next development milestone (proposed):** 1.2 RC1, function-first Bindings and safe selective remapping. No candidate or build authorized by this roadmap alone.

## Completed or accepted

| Area | Status |
|---|---|
| Original release goals | 1.0 / Baseline 15 published; original 12 of 13 milestone count is historical, not a total completion metric for 1.1. |
| Native gameplay, contextual household controls | Baseline 16 mappings retained; standing TV entry exception below. |
| F4 VISE, Backspace recovery, installer recognition, profiles, safe restore | Prior owner acceptance retained; no recurring manual retest absent a relevant change. |
| Bindings context labels, search, dependency previews, whole-key bundle moves | Implemented and inherited from RC13 onward; context, search and remapping owner-tested in 1.1 RC1. |
| VODKA active binding lookup, native menu directional conversion, editor save and external-edit safety | Seven RC6 focused checks passed; upstream #299, #319, #322, #325 relevant improvements incorporated. |
| Non-logging production release and optimized CI | Baseline 17 published with all CI gates passed. 7 pass / 2 fail / 4 skip on RC6; final production binary not separately gameplay-tested. |

## Remaining objectives and disposition

| Priority | Objective | Evidence and success criteria |
|---|---|---|
| 1 | Function-first Bindings browser | Existing key-first screen and family previews are not a complete function catalogue. Group by gameplay context; expose actual configured key, activation/tap/hold and native dependencies, evidence level, blocked routes and clear labels. Preserve expert/raw view. |
| 1 | Safe selective remapping | Existing `bundle_move::plan` moves entire physical-key bundles only and rejects runtime-owned shared routes. Build a dependency model of native inputs, aliases, groups, inheritance, overrides and runtime ownership; preview exactly what would change and keep unrelated functions unchanged. Support only proven separable functions; refuse ambiguous routes, occupied/reserved destinations and unsafe changes. One atomic undo/redo, cancel, reversible save/reload, custom INI round trip. Preserve default mapping bytes unless expressly approved. |
| 1 | Consolidated action catalogue and conflict explanation | Use recorded evidence, 38 external name matches, two hash-derived candidates and six contextual identifications; distinguish observed gameplay, reported names, hypotheses and unknown raw IDs. Show legitimate mutually exclusive contexts separately from actual conflicts. Never invent labels or promote unknown behavior from key co-location alone. |
| 2 | Upstream editor compatibility | Assess #306 and #318 shortcut aliases and #329 pending-edit isolation proposal against our current safeguards only as part of editor milestone. Integrate only exact, relevant source changes with stock/custom fixtures and tests. #314 invariant already retained; no gratuitous merges. |
| Evidence blocked | Standing TV initial LMB entry | Failed RC3 through RC6 despite existing six-action ownership gate; RC5 other TV functions passed. No verified uniquely attributable entry action. Controller entry workaround where available. Reopen only with same-state, timestamp-aligned physical-controller versus KBM capture showing specific native action/read site and prompt; no speculative fallback, no controller emulation, no repeat of RC6 experiment. |
| Closed / excluded | Aimed firearm strikes; melee-equipped V door kick | Aimed strikes failed even with controller; native availability unproven. Door-kick preference failed R49. Owner removed both from objectives. Retain current accepted behavior. |
| Known regression / repair required | LMB (Larp More Better) runner compatibility | Recent changes have left the LMB side non-functional. VODKA remains the active runner. LMB/Both legacy installer and restore paths remain; diagnose the regression, apply a compatibility fix and verify LMB gameplay before marking it supported again. Root cause is not yet confirmed. |
| Deferred | Additional runners, unsupported functions | No new runner work or unverified grapple-turn or other native behavior promoted. |

## Proposed consolidated next build

Start from Baseline 17. First implement and cheaply validate the function catalogue, contextual labels, dependency explanation and a selective move planner for demonstrably safe functions, with stock/custom fixtures. Include only upstream fixes demonstrably applicable to these mechanisms. Keep actual default gameplay mappings, native-only rules, F4/Backspace, profile/restore protection and production logging behavior intact. No generic remapping of uncertain runtime-owned combat functions. No TV work unless the evidence gate is satisfied before build.

One optimized Windows candidate only after substantive implementation, preflight and approved public publication. Run all existing automated gates plus native/alias/group inheritance, shared-route preservation, unknown action round-trip, conflict rejection, undo, external edit/save failure and pending target regression tests. Focus manual verification on function search, contextual clarity, selective move and whole-key fallback, safe refusal, cancel/undo, reversible save/reload and affected function behavior; no routine combat, TV or legacy runner regression matrix if untouched. If LMB repair is undertaken, explicitly verify the affected runner and retained VODKA behavior before announcing restored compatibility. Stable 1.1 remains immutable until explicit promotion. Diagnostic builds only when a specific unresolved runtime question warrants capture.

## Reference and historical records

- [Baseline 17](BASELINE-17.md), [Baseline 16](BASELINE-16.md), [Baseline 15](BASELINE-15.md), [changelog](CHANGELOG.md)
- [1.1 mapping reference](BINDINGS-1.1-REFERENCE.md), [historical R53 cheat sheet](BINDINGS-CHEAT-SHEET.md), [R54 research](RC13-ACTION-RESEARCH.md), [1.1 control evidence](V1.1-CONTROL-EVIDENCE.md)
- [Historical original release requirements and RC13 build record](https://github.com/bencrow7-cpu/truekeys/blob/57f28527c165e6cba4e43b0c55fd8f6c227cca0e/docs/FINAL-RELEASE-REQUIREMENTS.md)
- [Released source](https://github.com/bencrow7-cpu/truekeys/tree/e87fa484054c50651e910f75de3585098d862758), [Actions](https://github.com/bencrow7-cpu/truekeys/actions/runs/52041103577), [development standard](../AGENTS.md).

No percentage is assigned to whole-game control coverage or future development: the remaining scope is not a fixed count of known game functions.

## Upstream handoff

[FiveNine/truekeys #333](https://github.com/FiveNine/truekeys/issues/333) received the mapping-neutral native evidence, verified downstream upstream-fix results, and standing TV limitation. The [sanitized exact action hash table and handoff record](UPSTREAM-NATIVE-FINDINGS.md) excludes personal mapping preferences and private logs. Monitor substantive upstream responses before reopening any evidence-blocked item.
