# Upstream TrueKeys handoff — native action evidence (no personal preset data)

Submitted upstream: [FiveNine/truekeys #333](https://github.com/FiveNine/truekeys/issues/333). Downstream findings are not stock upstream gameplay validation. Complete reproducible catalogue match table below; no personal key assignments, branding, logs, game files or presets included.

### Purpose
Independent action-name research for TrueKeys, without proposing any preset or physical-key changes. These are **candidate reference labels, not gameplay-verified behaviors**. The current upstream `data/actions.tsv` was checked again: 40 of 40 external catalogue rows match the index/hash and remain unnamed.

### Reproducible catalogue match
Source: [public SDK action catalogue](https://github.com/liam-mcelhaney122/gta6-modding-sdk/blob/main/docs/api/controls.md), reviewed blob `a54d76762500ffa4bf421e0a3cd6394681360545`. Current upstream action table blob `5380704c28bb790a723c8899fb6275ab0e33eeef`. Match index plus lowercase script JOAAT; independently recompute uppercase enum JOAAT against the SDK. The first 38 rows are research names; the last two are table markers and should not become bindable actions.

| External identifier | Index | Lowercase JOAAT | Uppercase JOAAT |
|---|---|---|---|
| `INPUT_RADIAL_MENU_SPECIAL` | `0x017` | `0x6333af34` | `0x32D65AE0` |
| `INPUT_VEHICLE_MENU_RUP` | `0x0cc` | `0x107eb417` | `0xC0595AA0` |
| `INPUT_VEHICLE_MENU_RDOWN` | `0x0cd` | `0x043aa3b7` | `0x88C50553` |
| `INPUT_VEHICLE_MENU_RLEFT` | `0x0ce` | `0x83bf2f8d` | `0x6BB27E05` |
| `INPUT_VEHICLE_MENU_RRIGHT` | `0x0cf` | `0xda1c059e` | `0xF77785F6` |
| `INPUT_VEH_HELI_AIM` | `0x0f1` | `0x5dba410b` | `0xD5BF01AE` |
| `INPUT_REPLAY_ACTION_REPLAY_START` | `0x1fb` | `0xd9961107` | `0x31D411B5` |
| `INPUT_REPLAY_ACTION_REPLAY_CANCEL` | `0x1fc` | `0x93776cae` | `0xD250955A` |
| `INPUT_REPLAY_RECORDING_START` | `0x1fd` | `0xfd28d0f4` | `0x1281A99C` |
| `INPUT_REPLAY_RECORDING_STOP` | `0x1fe` | `0xdb16e702` | `0x76A58CDC` |
| `INPUT_REPLAY_SAVE_SNAPSHOT` | `0x1ff` | `0xefec8fde` | `0xE57DC9E3` |
| `INPUT_INTERACT_LOCKON_TOGGLE` | `0x211` | `0x2c94f83e` | `0xF0FA7BD6` |
| `INPUT_INTERACT_LOCKON_CONTEXT_TOGGLE` | `0x212` | `0xc8a381c5` | `0x2AD9351A` |
| `INPUT_INTERACT_LOCKON_POS_ALTERNATE` | `0x217` | `0x1b52e5fd` | `0x741B3404` |
| `INPUT_INTERACT_LOCKON_NEXT_TARGET` | `0x21b` | `0x1ab89562` | `0x6035023B` |
| `INPUT_INTERACT_LOCKON_PREV_TARGET` | `0x21c` | `0xe0c80020` | `0xCC3472A6` |
| `INPUT_LOOT_AMMO` | `0x25a` | `0xc23d7b9e` | `0xD11003F5` |
| `INPUT_FRONTEND_TOUCH_ZOOM_FACTOR` | `0x267` | `0xe7f89c38` | `0xE1A5CFC1` |
| `INPUT_FRONTEND_TOUCH_ZOOM_X` | `0x268` | `0x16661ad0` | `0xB5E3F9B1` |
| `INPUT_FRONTEND_TOUCH_ZOOM_Y` | `0x269` | `0x253db87f` | `0x832C9443` |
| `INPUT_FRONTEND_TOUCH_DRAG_X` | `0x26a` | `0xec93548e` | `0xB625F96C` |
| `INPUT_FRONTEND_TOUCH_DRAG_Y` | `0x26b` | `0x9ac130eb` | `0x5BF5450C` |
| `INPUT_FRONTEND_TOUCH_TAP_X` | `0x26c` | `0xc10e180a` | `0x16A88E9E` |
| `INPUT_FRONTEND_TOUCH_TAP_Y` | `0x26d` | `0xcf4b3484` | `0x00F6633A` |
| `INPUT_FRONTEND_TOUCH_DOUBLE_TAP_X` | `0x26e` | `0x1661fab0` | `0x8F5D1A5E` |
| `INPUT_FRONTEND_TOUCH_DOUBLE_TAP_Y` | `0x26f` | `0x96e87bbf` | `0xC11BFDDB` |
| `INPUT_FRONTEND_TOUCH_HOLD_X` | `0x270` | `0x0ff17f1d` | `0x5CF17C57` |
| `INPUT_FRONTEND_TOUCH_HOLD_Y` | `0x271` | `0x398ed257` | `0x2DD79E24` |
| `INPUT_FRONTEND_TOUCH_SWIPE_UP_X` | `0x272` | `0x0b71d439` | `0x36E5124E` |
| `INPUT_FRONTEND_TOUCH_SWIPE_UP_Y` | `0x273` | `0x19ca70ea` | `0x4908B695` |
| `INPUT_FRONTEND_TOUCH_SWIPE_DOWN_X` | `0x274` | `0xe3b30955` | `0x350F27D2` |
| `INPUT_FRONTEND_TOUCH_SWIPE_DOWN_Y` | `0x275` | `0xbdff3dea` | `0x71149FDC` |
| `INPUT_FRONTEND_TOUCH_SWIPE_LEFT_X` | `0x276` | `0x2545b0de` | `0xC4AE114C` |
| `INPUT_FRONTEND_TOUCH_SWIPE_LEFT_Y` | `0x277` | `0xd43d0ece` | `0x7E580441` |
| `INPUT_FRONTEND_TOUCH_SWIPE_RIGHT_X` | `0x278` | `0xeab68397` | `0x728670FE` |
| `INPUT_FRONTEND_TOUCH_SWIPE_RIGHT_Y` | `0x279` | `0x675b7ce3` | `0x4444947B` |
| `INPUT_MULTIPLAYER_RACE_QUIT` | `0x27e` | `0x5184d4de` | `0xB5862B98` |
| `INPUT_HUD_SHOW_CONTROLS` | `0x2e3` | `0x4a0a61b0` | `0xC6B09FE1` |
| `INPUT_DEPRECATED_ABOVE` | `0x358` | `0xc1d24f92` | `0x0DA25995` |
| `INPUT_COUNT` | `0x359` | `0x8edffb30` | `0x84A0D8EE` |

Two additional bounded vocabulary searches yielded dual-hash candidates **not named by the SDK**: INPUT_NEXT_CAMERA_ALT (0x16b, 0x744aedd7 / 0x547804B4) and INPUT_SWITCH_CHARACTER_ALT (0x02b, 0x4cb3bbdf / 0x6A5BE888). Do not infer their contexts or enable them without verification.

### Contextual findings (not exclusive action identities)
- ID_2AB (0xa9f2f468): observed held-item put-down/drop context, but no independent isolation from companion actions. #214 is related.
- ID_2B1 (0x0d1cac3e): bin disposal reported in #214. 
- ID_2A5 (0xf2bb78bb): wardrobe context noted; not an exclusive identity or verified door action.
- ID_2B4 (0x7e29e406): external controller-watch report of smoking; ID_2B5 did not smoke in that report. Neither independently validated here.
- ID_2B6 (0x47496305): vehicle/trunk-entry context reported; ID_2B7 (0x28ca46bf): external trunk storage report; ID_34B appears with weapon-wheel actions but exact purpose unresolved. Do not rename on co-location alone.
- MELEE_ATTACK_HOLD_ON (0x134 / 0xc70bfbb8), stationary door prompt: existing upstream #282 provides stronger action/read-gate evidence than an unknown ID association.
- WEAPON_SUB_ACTION should not be expanded to “weapon submarine action”; use neutral “weapon secondary action (unverified)” pending identification.

### Editor implications
Where a game function requires multiple native inputs, show the current context, timing, dependency/alias and evidence level before moving anything; keep unrelated same-key routes in place. Whole-key moves can be safe with preview, reserved/occupied guard, alias retargeting and atomic undo, but shared runtime-owned routes should be blocked until isolated. Hash/name matching does not establish gameplay behavior. No change to upstream presets, bindings, or raw action tables is requested by this report.

### Standing television and other native observations
Across multiple downstream tests, standing TV initial keyboard/mouse prompt and execution failed while controller entry and power passed. Later power, channel and volume in both directions, all four directional prompts, viewing/exit and recovery passed; initial entry remained unresolved. Bed TV, furniture, household consumables, radio, phone and collectables passed in later testing. Native name scan corroborated SCRIPT_LT 0x2c3, SCRIPT_RT 0x2c4 and SCRIPT_PAD_UP/DOWN/LEFT/RIGHT 0x2c7..0x2ca. Ownership transitions observed but no attributable entry action/read site. Seek same-state paired controller and KBM capture; no speculative routing, broad gate or controller emulation. Aimed pistol and long-gun strikes failed even on physical controller; native availability unproven. Unaimed strike worked. No new mapping preference requested.

### General downstream verification
Upstream [#299](https://github.com/FiveNine/truekeys/pull/299) active profile lookup under alternate launcher; [#319](https://github.com/FiveNine/truekeys/pull/319) menu Up/Left plus existing directions/controller; [#322](https://github.com/FiveNine/truekeys/pull/322) own save/external edits; [#325](https://github.com/FiveNine/truekeys/pull/325) save and close / failed save protection: downstream checks passed. These are confirmations of existing upstream fixes, not new upstream patches. #318 shortcut aliases and #329 target isolation merit custom fixture coverage when editing those systems.
