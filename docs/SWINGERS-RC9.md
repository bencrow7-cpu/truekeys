# TrueKeYs Swingers Edition RC9 (R50) — modular runner foundation and binding context

Start from approved Baseline 11 / RC7 R48 (`11d30378e6b80e31782ec754ff133c2f627b27d4`). The R49 SHOVE trial failed the survival-knife V door-kick test and is excluded. V with firearms, LMB when unarmed or melee-equipped as in R48; the preferred melee V mapping is deferred. No gameplay/runtime/INI mapping-body change.

## Runner adapter foundation

The installer now routes bundled Windows helper calls through one adapter module: game-only VODKA preflight, shared LMB/Both check, install, restore and cleanup, disk-only recognition, and the shared acceptance/registration policy. Stable stored mode IDs (0 VODKA, 1 LMB, 2 Both) now use explicit typed routes. Existing argument order, OS-native paths, process flags, UTF-8 output, install sequencing, messages and registration rules are retained. No additional runner is introduced, and this is only the first modularization step; runner-specific helper internals and future adapters remain separate work.

## Bindings context

The action picker and action hover details now add learned Swingers Edition context for shared attack/SHOVE, light/heavy/combo, grapple/defense, aiming, throwing, carried objects, reload, lights and menu functions. Search in the action picker includes these descriptions. Descriptions distinguish confirmed behavior from deferred door/turn features and do not rename native actions or change bindings.

When an on-foot, aiming, or no-firearm key is selected, expand **Conditional gameplay mappings** to see the actual matching lines in the loaded INI, with descriptive layer names and explanations. Empty overrides are shown explicitly as blocked. This is a read-only reference, not a live state detector or a new advanced-layer editor. It follows remapped keys rather than displaying hard-coded default assignment names; existing Add/Move/Remove/Edit/Save semantics remain unchanged. The VISE runtime key help documents Backspace parent/root behavior.

## Acceptance

Check VODKA, LMB and Both mode selection/persistence, read-only recognition, safe check/install/restore/cleanup on a disposable fixture, editor and settings save/runtime reload, contextual picker search and conditional route references for current/custom keys, gameplay including F4/Backspace and the existing LMB survival-knife door kick. Production diagnostic suppression and existing logo/backup policy are retained. Candidate is not a promoted baseline.

All prior R48 automated gates continue; add adapter unit tests for helper args, allowed operations and registration matrix, binding-context tests and R50 exact mapping-body checks. The intentionally retired R49-only trial is not part of RC9; its source and artifact remain preserved on the immutable RC8 candidate branch.
