# TrueKeYs development roadmap after 1.2 RC4

The published release is [1.1, Baseline 17](BASELINE-17.md). The [stable source profile](STABLE.md) carries accepted changes forward. RC4 testing is closed. No build is scheduled.

## Recommended next milestone

Finish the Bindings editor as a single milestone with no default gameplay changes.

1. Let players find a function by name or context. Show its current key, tap or hold behavior, inherited overrides, native dependencies and evidence. Keep raw IDs and expert editing available.
2. Extend existing contextual labels, search and family previews into one catalogue. Separate real overlaps from intentional context sharing. Keep hypotheses and unknown IDs distinct from observed gameplay. Reconcile the 38 external names, two hash candidates and six contextual identifications with the existing evidence before relabeling.
3. Support moving one proven separable function while keeping unrelated actions on a shared key. Preview affected aliases, groups, layers and runtime ownership. Preserve coordinated whole-key moves. Reject reserved, occupied or ambiguous destinations. Preserve on-foot V, the Tab wheel E action, and R cover, conceal and weapon sub-actions.
4. Check older saved layouts and aliases offline. Exercise stock and custom INIs, unknown actions and comments, undo and redo, cancellation, save and reload, pending edits on target changes, forward migration, external edits, failed writes and restoration.
5. Review editor shortcut aliases (#306, #318), pending-edit isolation (#329) and the upstream #354 WEAPON_SUB_ACTION label. Reconcile candidate-only work on selected-page move and clear (#378), executable identification (#383) and safe uninstall (#375) against stable before adopting it. Preserve #314 safeguards. Avoid unrelated merges.

## Separate work
- Larp More Better runner compatibility is broken. Diagnose the regression separately, preserve rollback and verify affected runner behavior before claiming support. VODKA remains the supported runner. No additional runners are planned.
- Keep an explicit decision list for the candidate-only pressure meter, vehicle replies, roof, surrender, pocket and photo shortcuts, motorcycle lean, radio and bicycle exceptions. Keep the earlier accepted H tap and hold behavior, talk and navigation as reference when reconciling differences from 1.1. Check aliases and hidden input dependencies before any transfer. These are not a new manual test list.
- At the next authorized release, align the profile, embedded defaults, version, guide, change history and provenance. Run the full automated checks, including the new stable regression checks. Publish a single flat Windows x64 ZIP with checksums and a rollback path. Keep ordinary production diagnostics off.

## Closed or deferred
- Standalone camera switching failed in RC4. The requested candidate layout reserves right bracket for cycling settings while Down is held and leaves both brackets and backslash unassigned otherwise. The revised shortcut is unverified. Ping remains unresolved and multiplayer dependence is unconfirmed. No further camera or Ping testing is planned.
- Hook attachment is automatic and held C detachment is accepted. Further grapple, train and special vehicle testing is closed. Do not infer a pass from a skip.
- Standing TV entry in the Chapter 2 motel remains blocked pending precise native input evidence. Seated and bed use are separate. Leave the failed entry experiment out. See [upstream discussion](https://github.com/FiveNine/truekeys/issues/333).
- Aimed firearm strikes and melee-equipped V door kicks are excluded. Unverified grapple turning, experimental melee strafe, MMB reassignment and additional runners remain deferred.

## Acceptance policy

Carry forward confirmed results. Repeat manual checks only for changed behavior or credible regression evidence. Preserve F4, Backspace recovery, editor persistence, profiles and safe restore. Use automation for unchanged paths. Keep diagnostic logs private.

[Historical 1.1 roadmap](https://github.com/bencrow7-cpu/truekeys/blob/9639b10b9ac24d611fc263213460cbfc1a4ff8e0/docs/FINAL-RELEASE-REQUIREMENTS.md) · [Control evidence](V1.1-CONTROL-EVIDENCE.md) · [Action research](RC13-ACTION-RESEARCH.md) · [Changelog](CHANGELOG.md)
