# Trukey R41 — layered bindings editor
Baseline 5 preserves R40 at faa983aed177b2eee7cb258fd08c62e0501ded93.
R41 changes the editor only. Gameplay runtime, mappings, R40 ownership
preflight, migration helper and its schema-40 backup format remain unchanged.
The packaged INI differs only in its header; the R35 mapping body is identical.

Editor fix adapted from GIGIGIGIbaby's open upstream draft PR #258
(https://github.com/FiveNine/truekeys/pull/258, head 2d25e045bda2ac4a370930991ab80876d7d90cfa),
GPL-3.0. Preserves blank masks, resolves overlays before filtering, preserves
dedicated paired routes in supported editor views, and refuses occupied-key
swaps when no safe temporary function key is available. Tests use stock
bindings and additional custom R35 fixtures. The editor still does not
simulate every advanced dynamic combat state; do not remap internal helper
keys or interpret the preview as a complete live action trace.

Overlay PR #240 was investigated, but it changes action reading, focus,
cursor confinement and native input handling. Deferred to a distinct opt-in
runtime candidate. JF phone/menu navigation ideas likewise deferred; no
additional input provider, phone code or overlay binding is introduced.

Install with the same Both runners workflow as R40; R40 backup receipt names
are intentionally retained. Never install a second input mapper to test.
For the editor test, use a disposable local copy/preset, or edit without
saving and discard/undo. Do not change the live confirmed mappings.
