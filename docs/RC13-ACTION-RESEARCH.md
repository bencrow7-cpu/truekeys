# RC13 / R54 — unnamed action research and function-based remapping

Historical R54 research record; editor research and whole-key relocation carried forward through 1.1. Individual researched action identities are not gameplay acceptance. See [Baseline 17](BASELINE-17.md) and the [current roadmap](FINAL-RELEASE-REQUIREMENTS.md). Frozen Baseline 15 source and stock configuration remain unchanged.

## Findings

The R53 action table has 73 blank-name entries. Every one was compared with the external SDK catalogue by index and script hash; the 40 matching names were also independently validated by recomputing the lowercase and uppercase JOAAT hashes against the SDK script and enum hash columns. 38 are candidate action names, two are table markers and must not be offered as gameplay bindings. The 38 are display-only research labels, not validated functions or newly enabled native IDs. 22 blank-name IDs appear in the active R53 INI. Six have useful contextual identifications (three project-evidenced and three external reports); one more is paired with the weapon wheel but its exact purpose remains unknown. 15 others configured remain unidentified. Two further unconfigured entries were matched by testing plausible action-name variants against both script and enum hashes: ID_16B (alternate next camera) and ID_2B (alternate character switch). They are independently hash-derived labels, not external named records or gameplay validation. Other unconfigured IDs remain reference-only. No speculative name changes to the raw game table.

## Source references

- R53 exact frozen action table and INI: https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-15
- SDK controls and name/hash method: https://github.com/liam-mcelhaney122/gta6-modding-sdk/blob/main/docs/api/controls.md
- TrueKeys bin/drop and hand-holding report: https://github.com/FiveNine/truekeys/pull/214 ; mirror https://git.gtahub.st/github/FiveNine--truekeys/pulls/214
- PengVIn witnessed smoking hash: https://git.jotalea.com.ar/jotalea/PengVIn/src/commit/16fff0ce458391dc9c9d507a431cf50530640db3/config/key-binds.rdr2.txt
- SixM trunk storage: https://docs.sixm.cc/modding/reference
- Slim Jim prompt: https://git.gtahub.st/gamingwithhomie69/larpcity/pulls/2368
- More GXT identifiers, no missing hash resolution by themselves: https://git.gtahub.st/github/FiveNine--truekeys/issues/113
- Upstream FiveNine current raw action table: same blob SHA as frozen R53, does not itself resolve the 73 names.
- RDR2 undefined-input marker cross-title: https://github.com/Ked29/rdr2-scripting-environment/commit/main (not evidence for gameplay behavior).

## Full inventory (current stock native sources, not necessarily physical user keys)

| Raw ID | Script hash | R53 configured source | Display interpretation | Evidence |
|---|---|---|---|---|
| `ID_0` | `0x2417f471` | Not configured | Undefined-input marker (cross-title report) | RDR2 enum hash match only; never expose as remappable |
| `ID_4` | `0xb354ed77` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_17` | `0x6333af34` | Not configured | Radial menu special action | SDK INPUT_RADIAL_MENU_SPECIAL; matching index, script hash and enum hash; gameplay unverified |
| `ID_2B` | `0x4cb3bbdf` | Not configured | Alternate character switch | Hash-derived INPUT_SWITCH_CHARACTER_ALT; dual hash match, behavior unverified |
| `ID_5E` | `0xa7df1d3f` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_CC` | `0x107eb417` | Not configured | Vehicle menu upper option | SDK INPUT_VEHICLE_MENU_RUP; matching index, script hash and enum hash; gameplay unverified |
| `ID_CD` | `0x043aa3b7` | Not configured | Vehicle menu lower option | SDK INPUT_VEHICLE_MENU_RDOWN; matching index, script hash and enum hash; gameplay unverified |
| `ID_CE` | `0x83bf2f8d` | Not configured | Vehicle menu left option | SDK INPUT_VEHICLE_MENU_RLEFT; matching index, script hash and enum hash; gameplay unverified |
| `ID_CF` | `0xda1c059e` | Not configured | Vehicle menu right option | SDK INPUT_VEHICLE_MENU_RRIGHT; matching index, script hash and enum hash; gameplay unverified |
| `ID_F1` | `0x5dba410b` | Not configured | Helicopter aim | SDK INPUT_VEH_HELI_AIM; matching index, script hash and enum hash; gameplay unverified |
| `ID_15D` | `0xf13835fb` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_15E` | `0x24f7989f` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_16B` | `0x744aedd7` | Not configured | Alternate next camera | Hash-derived INPUT_NEXT_CAMERA_ALT; dual hash match, behavior unverified |
| `ID_1FB` | `0xd9961107` | Not configured | Start action replay | SDK INPUT_REPLAY_ACTION_REPLAY_START; matching index, script hash and enum hash; gameplay unverified |
| `ID_1FC` | `0x93776cae` | Not configured | Cancel action replay | SDK INPUT_REPLAY_ACTION_REPLAY_CANCEL; matching index, script hash and enum hash; gameplay unverified |
| `ID_1FD` | `0xfd28d0f4` | Not configured | Start replay recording | SDK INPUT_REPLAY_RECORDING_START; matching index, script hash and enum hash; gameplay unverified |
| `ID_1FE` | `0xdb16e702` | Not configured | Stop replay recording | SDK INPUT_REPLAY_RECORDING_STOP; matching index, script hash and enum hash; gameplay unverified |
| `ID_1FF` | `0xefec8fde` | Not configured | Save replay snapshot | SDK INPUT_REPLAY_SAVE_SNAPSHOT; matching index, script hash and enum hash; gameplay unverified |
| `ID_211` | `0x2c94f83e` | Not configured | Toggle interaction lock-on | SDK INPUT_INTERACT_LOCKON_TOGGLE; matching index, script hash and enum hash; gameplay unverified |
| `ID_212` | `0xc8a381c5` | Not configured | Toggle lock-on context | SDK INPUT_INTERACT_LOCKON_CONTEXT_TOGGLE; matching index, script hash and enum hash; gameplay unverified |
| `ID_217` | `0x1b52e5fd` | Not configured | Alternate positive lock-on interaction | SDK INPUT_INTERACT_LOCKON_POS_ALTERNATE; matching index, script hash and enum hash; gameplay unverified |
| `ID_21B` | `0x1ab89562` | Not configured | Next lock-on target | SDK INPUT_INTERACT_LOCKON_NEXT_TARGET; matching index, script hash and enum hash; gameplay unverified |
| `ID_21C` | `0xe0c80020` | Not configured | Previous lock-on target | SDK INPUT_INTERACT_LOCKON_PREV_TARGET; matching index, script hash and enum hash; gameplay unverified |
| `ID_231` | `0x3da2ec10` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_232` | `0x37e37fb3` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_25A` | `0xc23d7b9e` | Not configured | Loot ammunition | SDK INPUT_LOOT_AMMO; matching index, script hash and enum hash; gameplay unverified |
| `ID_267` | `0xe7f89c38` | Not configured | Menu touch zoom factor | SDK INPUT_FRONTEND_TOUCH_ZOOM_FACTOR; matching index, script hash and enum hash; gameplay unverified |
| `ID_268` | `0x16661ad0` | Not configured | Menu touch zoom x | SDK INPUT_FRONTEND_TOUCH_ZOOM_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_269` | `0x253db87f` | Not configured | Menu touch zoom y | SDK INPUT_FRONTEND_TOUCH_ZOOM_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_26A` | `0xec93548e` | Not configured | Menu touch drag x | SDK INPUT_FRONTEND_TOUCH_DRAG_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_26B` | `0x9ac130eb` | Not configured | Menu touch drag y | SDK INPUT_FRONTEND_TOUCH_DRAG_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_26C` | `0xc10e180a` | Not configured | Menu touch tap x | SDK INPUT_FRONTEND_TOUCH_TAP_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_26D` | `0xcf4b3484` | Not configured | Menu touch tap y | SDK INPUT_FRONTEND_TOUCH_TAP_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_26E` | `0x1661fab0` | Not configured | Menu touch double tap x | SDK INPUT_FRONTEND_TOUCH_DOUBLE_TAP_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_26F` | `0x96e87bbf` | Not configured | Menu touch double tap y | SDK INPUT_FRONTEND_TOUCH_DOUBLE_TAP_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_270` | `0x0ff17f1d` | Not configured | Menu touch hold x | SDK INPUT_FRONTEND_TOUCH_HOLD_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_271` | `0x398ed257` | Not configured | Menu touch hold y | SDK INPUT_FRONTEND_TOUCH_HOLD_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_272` | `0x0b71d439` | Not configured | Menu touch swipe up x | SDK INPUT_FRONTEND_TOUCH_SWIPE_UP_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_273` | `0x19ca70ea` | Not configured | Menu touch swipe up y | SDK INPUT_FRONTEND_TOUCH_SWIPE_UP_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_274` | `0xe3b30955` | Not configured | Menu touch swipe down x | SDK INPUT_FRONTEND_TOUCH_SWIPE_DOWN_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_275` | `0xbdff3dea` | Not configured | Menu touch swipe down y | SDK INPUT_FRONTEND_TOUCH_SWIPE_DOWN_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_276` | `0x2545b0de` | Not configured | Menu touch swipe left x | SDK INPUT_FRONTEND_TOUCH_SWIPE_LEFT_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_277` | `0xd43d0ece` | Not configured | Menu touch swipe left y | SDK INPUT_FRONTEND_TOUCH_SWIPE_LEFT_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_278` | `0xeab68397` | Not configured | Menu touch swipe right x | SDK INPUT_FRONTEND_TOUCH_SWIPE_RIGHT_X; matching index, script hash and enum hash; gameplay unverified |
| `ID_279` | `0x675b7ce3` | Not configured | Menu touch swipe right y | SDK INPUT_FRONTEND_TOUCH_SWIPE_RIGHT_Y; matching index, script hash and enum hash; gameplay unverified |
| `ID_27E` | `0x5184d4de` | Not configured | Quit multiplayer race | SDK INPUT_MULTIPLAYER_RACE_QUIT; matching index, script hash and enum hash; gameplay unverified |
| `ID_2A5` | `0xf2bb78bb` | [native] F22 | Wardrobe interaction | Project R53 INI comment |
| `ID_2A6` | `0x4dadd5c3` | [native] Space | Unidentified | Source group only; no reliable function found |
| `ID_2A7` | `0x71d60860` | [native] V | Unidentified | Source group only; no reliable function found |
| `ID_2A8` | `0xf4d1b1f8` | [native] F22 | Unidentified | Source group only; no reliable function found |
| `ID_2A9` | `0x841ef93b` | [native] Space | Unidentified | Source group only; no reliable function found |
| `ID_2AA` | `0x11263883` | [native] Space | Unidentified | Source group only; no reliable function found |
| `ID_2AB` | `0xa9f2f468` | [native] T | Drop / put down held item | Project gameplay tests and PR #214 |
| `ID_2AC` | `0x37d1e1cc` | [native] Mouse2 | Unidentified | Source group only; no reliable function found |
| `ID_2AD` | `0x2d184891` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_2AE` | `0xdd4d5a04` | Not configured | Unidentified | Source group only; no reliable function found |
| `ID_2AF` | `0xb2336a91` | [native] M | Unidentified | Source group only; no reliable function found |
| `ID_2B0` | `0x60d39471` | [native] Space | Unidentified | Source group only; no reliable function found |
| `ID_2B1` | `0x0d1cac3e` | [native] Mouse1 | Dispose at bin | External upstream PR #214 |
| `ID_2B2` | `0xce432e49` | [native] Mouse2 | Unidentified | Source group only; no reliable function found |
| `ID_2B3` | `0xd2c95f49` | [native] Space | Unidentified | Source group only; no reliable function found |
| `ID_2B4` | `0x7e29e406` | [native] R | Smoke cigarette | External PengVIn controller watch; ID_2B5 did not smoke |
| `ID_2B5` | `0xb3faec5a` | [native] R | Unidentified | Source group only; no reliable function found |
| `ID_2B6` | `0x47496305` | [native] F22 | Trunk / vehicle-entry prompt | Project R53 INI comment; LARP PR #2368 reports Slim Jim prompt too |
| `ID_2B7` | `0x28ca46bf` | [native] V | Trunk storage interaction | External SixM docs |
| `ID_2B8` | `0xc231bb0f` | [native] F22 | Unidentified | Source group only; no reliable function found |
| `ID_2D1` | `0x6951805b` | [native] R | Unidentified | Source group only; no reliable function found |
| `ID_2D2` | `0x3c99ca5c` | [native] Left | Unidentified | Source group only; no reliable function found |
| `ID_2D3` | `0x23b3bdba` | [native] Right | Unidentified | Source group only; no reliable function found |
| `ID_2E3` | `0x4a0a61b0` | Not configured | Show HUD controls | SDK INPUT_HUD_SHOW_CONTROLS; matching index, script hash and enum hash; gameplay unverified |
| `ID_34B` | `0xb81a7688` | [native] Tab | Weapon wheel companion | Stock INI pairing; exact action unverified |
| `ID_358` | `0xc1d24f92` | Not configured | Deprecated-above marker | SDK table; not a normal gameplay function |
| `ID_359` | `0x8edffb30` | Not configured | Input count sentinel | SDK table; not a gameplay function |

## Function-based remapping design

- Main editor: plain-language function categories, state, actual physical key and conditions. Advanced view retains raw IDs and exact expressions, source hashes and provenance. Unidentified entries are visible, protected from silent moves or removal.
- Treat a function recipe as explicit native members + physical routes + states/timing + guards. Never group solely on shared physical key / original controller source. R53 light and heavy melee, for example, both use a nine-action native family with different timed pulses (F23 in stock); firearm strike also uses that family. Change a selected physical route, not the native source globally. Aim requires separate firearm / NPC / melee routes. Grapple initiation, release and strikes are distinct.
- Initial read-only related-function preview follows current INI native action definitions, group expansion and references, including custom assignments. It does not yet model all guards, option references or runtime state ownership; do not treat it as a complete impact analysis or a transaction recipe.
- For coordinated move: collect only evidence-backed recipe member references of selected function; preview exact old/new expressions, relevant guards/empty overrides, conflicts and changes to prompts. Fail closed if partial overlaps, duplicate destination, runtime-owned state or unknown dependency cannot be safely resolved. Keep unrelated contextual actions and unknown ID assignments on original key. Preserve timing, modifiers, options, aliases, contexts and generated-line boundaries; transaction must be all-or-nothing, undoable, validated using existing native change staging. No controller emulation.
- First coordinated recipes to validate: fire/draw pair, weapon-wheel pair and tab navigation, grapple-initiation family, light/heavy timed melee routes, block/dodge/counter, focus multi-source recipe and aim/focus/strafe separation. Do not reunite reload with grapple or cover with unrelated emotes/gesture/unknown actions just because a legacy editor grouped them.
- Evidence capture for still-unknown prompts: on a development-only disposable profile, record visible prompt wording/ID/hash, state, item/equipment, tap vs hold, result and repeatability. Isolate one unknown at a time, preserve original assignments, test both runners if promoting behavior, avoid logging in production. No separate builds just to rename entries.
- All 11 inherited preflights passed; added Rust tests staged but not compiled locally (no Rust toolchain / full checkout). Do not claim RC13 package ready or source published. Finish UI and atomic recipe edits before next optimized Windows build and focused acceptance.

## Reproducible exact-name cross-check (40 matches)

SDK catalogue blob SHA `a54d76762500ffa4bf421e0a3cd6394681360545`; R53 data/actions.tsv blob SHA `5380704c28bb790a723c8899fb6275ab0e33eeef`. All rows below passed index equality and both JOAAT comparisons. The first 38 are only reference labels; INPUT_DEPRECATED_ABOVE and INPUT_COUNT are markers.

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

## Additional hash-derived names (not reported as named by the SDK)

A bounded search against plausible names from the existing action vocabulary (word substitutions, prefixes, suffixes, and contextual terms) yielded two dual-hash matches:

| Candidate identifier | Index | Lowercase JOAAT | Uppercase JOAAT |
|---|---|---|---|
| `INPUT_NEXT_CAMERA_ALT` | `0x16b` | `0x744aedd7` | `0x547804B4` |
| `INPUT_SWITCH_CHARACTER_ALT` | `0x02b` | `0x4cb3bbdf` | `0x6A5BE888` |

The actual state, availability, and function are not validated; do not enable or move either by inference.
