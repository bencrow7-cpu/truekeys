# Baseline 17 / 1.1 mapping reference

The [exact published stock INI](https://github.com/bencrow7-cpu/truekeys/blob/e87fa484054c50651e910f75de3585098d862758/config/truekeys-swingers-1.1.ini) is the complete authoritative mapping, not a personal custom profile. The [Baseline 15 mapping cheat sheet](BINDINGS-CHEAT-SHEET.md) remains a historical reference and must not be used as the current mapping database. Use the installed Bindings editor to see actual active custom routes.

| Context | Current baseline behavior |
|---|---|
| Combat | LMB light attack/fire; N heavy melee/fine aim; RMB aim; B reload; Y shoulder switch in aim; V contextual unaimed firearm strike, grapple and throwing; Space block/dodge. Context and timing matter. |
| VISE | F4 toggle; Backspace submenu/back or root exit with input recovery. |
| Door kick | V with firearm, LMB unarmed or melee-equipped; melee V preference excluded. |
| Household | Prior RC5 owner confirmation: standing television power, directions/volume/channel, viewing and exit; initial LMB entry failed. Controller entry where available. Bed TV, household consumables and furniture interactions passed in RC5; not independently retested in production. |
| Script-owned activity | The `[r58_script_activity : -]` layer follows six native sources (Mouse1, Mouse2, Left, Right, Up, Down) only under the validated owner gate. Native aliases must follow corresponding [native] mappings. This is not proof of an entry action. |
| Diagnostics | Off in production; Home/End diagnostic shortcuts disabled. Status and fatal startup errors remain. |

When moving keys, inspect native aliases, groups, conditional layers, inherited bindings and runtime ownership; do not treat all actions listed on one key as one gameplay function. The existing coordinated whole-key move is intentionally blocked for runtime-owned routes. Unknown IDs remain unchanged with evidence status where available. See the [roadmap](FINAL-RELEASE-REQUIREMENTS.md).
