# Swingers Edition RC4 (R45): VISE state-aware input recovery

Parent RC3 (R44) commit: `22fb3077c777b2a99f786f0d1f095562f30f977d`.
Baseline 7 remains frozen at RC2. RC3 manual installer verification passed
all 12 scheduled checks across VODKA, LMB and shared verification. Additional
defect: Backspace navigates to parent menus, exits VISE at its top level, but
Trukey's manual F4 handoff remains active and gameplay input stays suppressed.

## Design
Use the documented read-only VISE menu extension query instead of inferring
menu depth or closure from Backspace. In VISE v0.9.10,
`vise-menu.asi` exports the append-only `vise_menu_get_ext_v1` table;
extension ABI 1.1 adds a thread-safe `is_menu_open` function. Sources:
- https://github.com/letilav0/VISE/blob/v0.9.10/sdk/examples/custom_menu_plugin.cpp
- https://github.com/letilav0/VISE/blob/v0.9.10/plugins/vise-menu/src/plugin_entry.cpp
- https://github.com/letilav0/VISE/blob/v0.9.10/plugins/vise-menu/src/plugin_menu_registry.hpp

Trukey resolves only an already-loaded VISE module, holds a temporary loader
reference during the query, checks ABI version/table size and the query pointer,
and releases the module reference. It does not install, load or modify VISE,
register its own menu, or write VISE/controller state. No new mappings are
added: F4 remains the configured overlay key; Backspace is unchanged.
RC3 installer recognition and safeguards are untouched.

The configured opening key immediately gates input while VISE's UI thread
acknowledges the open (bounded 250 ms provisional window). The observed open
state holds the gate through submenu navigation. On actual closure the gate
remains active until the overlay key and mapped physical inputs are released and
game focus is present. A missing or incompatible query keeps RC2 manual F4
handoff; in that fallback Backspace closure cannot be synchronized. Use F4 for
both opening and closing, or restart with menu closed if fallback loses sync.
Do not claim compatibility with every VISE version/runner until live testing.

The R45 INI has the same mapping body as RC2/R43 (Baseline 7) and RC3/R44;
only its first-line version header differs. Automated tests cover opening
acknowledgment, nested Backspace, top-level closure and release, subsequent F4
cycles, focus loss, missing ABI fallback and version/size/pointer validation.

## Manual acceptance (both runner modes)
- Repeat F4 open/close five times; check cursor, aim, camera, movement and clicks.
- Open a submenu, use Backspace to return to parent, then repeat in a deeper menu.
  Gameplay must not react until VISE actually closes.
- At root press Backspace to close. On release, verify movement, aiming, camera,
  mouse click and wheel recovery. Repeat root Backspace closure five times,
  alternating with F4 closures. Verify no stuck input or unintended gameplay action.
- Verify F2/F3/F7 remain inactive; confirm RC3 installer recognition before launch.
- Record runner and VISE version if the query appears unavailable.
