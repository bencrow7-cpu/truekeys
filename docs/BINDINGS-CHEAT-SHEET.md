# TrueKeYs Swingers Edition — Baseline 15 mapping cheat sheet

> Historical Baseline 15 reference. For the current approved 1.1 baseline, use [Baseline 17 mapping reference](BINDINGS-1.1-REFERENCE.md) and its exact released INI.

Reference: official R53 (RC12) Windows x64 package, shared by VODKA and Larpmorebetter. This is the approved stock configuration, not a snapshot of later personal edits.

Verified packaged INI SHA-256: `514d235ce5dc0791c53c6296fe81d54892b9e5cec55ae37f2f93d3d8f9757417`.

## Everyday controls

| Function / context | Physical key |
|---|---|
| Walk / strafe | WASD |
| Sprint | Left Shift |
| Aim / lock-on | RMB |
| Fire / draw; light melee | LMB |
| Heavy melee / fine aim while aiming firearm | N |
| Grapple / firearm strike / precision throw (contextual) | V |
| Block / dodge / counter | Space |
| Reload / throwable cancel native action | B |
| Pick up | Q |
| Interact / loot | E |
| Enter / exit vehicle | F |
| Cover | R |
| Drop carried food or drink | T (hold if prompted) |
| Weapon wheel | Tab |
| Shoulder switch while aiming / headlight cycle in vehicle | Y |
| Scope zoom | Mouse wheel |
| Map | M |
| VISE menu | F4; F4 or top-level Backspace closes |
| Door kick | V with firearm; LMB unarmed or melee-equipped (V with melee deferred) |

## Before moving a mapping

1. Find the physical key below. Review all sections, including empty overrides and internal aliases. A raw native key such as F23 may be shared by several separate functions. Do not move that source globally to change only heavy or light melee.
2. Preserve tap/hold timing, context-specific guards, unknown companions and unrelated functions. An empty value is an intentional block, not an unassigned key.
3. Search the proposed destination in this guide and your current INI. Avoid reserved F4/Backspace, F2/F3/F7 and internal slots; do not add duplicate physical mappings. Use the editor’s preview and undo; save only after reviewing changes.
4. Native edits may require game restart; test the relevant contexts in both runners. This guide is reference material, not a replacement INI. No arbitrary unverified native ID is assigned an invented name.

## Complete key index

Every binding assignment is listed below by physical or internal source key, including generated native companions, conditional layers and empty overrides. Options, mouse settings and groups are listed afterward. Multiple rows for a key reflect alternative contexts, not simultaneous presses.

| Key | Section / native class | Exact expression | INI note |
|---|---|---|---|
| `1` | foot | `weapon:1` |  |
| `2` | foot | `weapon:2` |  |
| `3` | foot | `weapon:3` |  |
| `4` | foot | `weapon:4` |  |
| `5` | foot | `weapon:5` |  |
| `6` | foot | `weapon:6` |  |
| `7` | foot | `weapon:7` |  |
| `8` | foot | `weapon:8` |  |
| `9` | foot | `weapon:9` |  |
| `A` | aim : - | `@LS_LEFT MINIGAME_POOL_ADJUST_AIM_LR*-0.35` |  |
| `A` | boat : vehicle | `LOCKPICK_LEFT_LR*-1 VEH_BOAT_TURN_LR*-1 VEH_BOAT_TURN_LEFT_ONLY VEH_MOVE_LR*-1` |  |
| `A` | foot | `@LS_LEFT GAME_MENU_LEFT_AXIS_X*-1` |  |
| `A` | heli : vehicle | `@ROLL_LEFT` |  |
| `A` | native / In vehicles | `GAME_MENU_STICK_LEFT FRONTEND_NAV_LEFT SHOP_MENU_STICK_LEFT SHOP_MENU_LEFT` |  |
| `A` | passenger : vehicle | **Blocked / empty** |  |
| `A` | plane : vehicle | `@ROLL_LEFT` |  |
| `A` | pool_ball : - | `MINIGAME_POOL_REPOSITION_CUE_BALL_LR*-1 MINIGAME_POOL_REPOSITION_CUE_BALL_UD*0.01` |  |
| `A` | pool_cue : - | **Blocked / empty** |  |
| `A` | vehicle | `@STEER_LEFT` |  |
| `B` | native / In vehicles | `VEH_RELOAD` |  |
| `B` | native / On foot | `RELOAD THROW_CANCEL` | native reload / dedicated throwable drop or cancel |
| `B` | r28_dedicated : - | `key:B` |  |
| `Backspace` | menu : - | `key:C` |  |
| `Backspace` | native / On foot | `DYNAMIC_REST_SCENARIO` | rest: its own key, so crouching never starts the timed rest prompt |
| `C` | grapple_active : - | **Blocked / empty** |  |
| `C` | menu : - | `key:C` | menu cancel/back |
| `C` | native / In vehicles | `FRONTEND_CANCEL GAME_MENU_CANCEL FRONTEND_RRIGHT CELLPHONE_CANCEL` |  |
| `C` | native / On foot | `DUCK DIVE` | DIVE: swimming |
| `C` | native / generated companion | `LOCKPICK_R3` |  |
| `C` | native / generated companion | `SCRIPT_RS MINIGAME_USE_PLUNGER` |  |
| `C` | native / generated companion | `PING_REMOVE_OBJECTIVE DROP_AMMO CONTEXT_B CONTEXT_ACTION QUIT` |  |
| `C` | native / generated companion | `MINIGAME_QUIT` |  |
| `C` | native / generated companion | `INTERACT_LOCKON_A INTERACT_LOCKON_TRACK_ANIMAL INTERACT_HIT_CARRIABLE` |  |
| `C` | native / generated companion | `DANCE_MOVE_E LADDER_SLIDE` |  |
| `C` | native / menu | `MAP_MENU_CANCEL SHOP_BOUNTY FEED_MESSAGE_BACK PHONE_NOTIFICATION_REJECT` |  |
| `C` | native / wheel | `HUD_QUICK_SELECT_AUDIO_PLAY_PAUSE HUD_QUICK_SELECT_TOGGLE_STATS_ALT` |  |
| `CapsLock` | foot | **Blocked / empty** |  |
| `Comma` | vehicle | `tap(0-650):key:F15 tap(350-470):HUD_QUICK_SELECT_AUDIO_SELECTION_PREV` |  |
| `D` | aim : - | `@LS_RIGHT MINIGAME_POOL_ADJUST_AIM_LR*0.35` |  |
| `D` | boat : vehicle | `LOCKPICK_LEFT_LR VEH_BOAT_TURN_LR VEH_BOAT_TURN_RIGHT_ONLY VEH_MOVE_LR` |  |
| `D` | foot | `@LS_RIGHT GAME_MENU_LEFT_AXIS_X` |  |
| `D` | heli : vehicle | `@ROLL_RIGHT` |  |
| `D` | native / In vehicles | `GAME_MENU_STICK_RIGHT FRONTEND_NAV_RIGHT SHOP_MENU_STICK_RIGHT SHOP_MENU_RIGHT` |  |
| `D` | passenger : vehicle | **Blocked / empty** |  |
| `D` | plane : vehicle | `@ROLL_RIGHT` |  |
| `D` | pool_ball : - | `MINIGAME_POOL_REPOSITION_CUE_BALL_LR MINIGAME_POOL_REPOSITION_CUE_BALL_UD*0.01` |  |
| `D` | pool_cue : - | **Blocked / empty** |  |
| `D` | vehicle | `@STEER_RIGHT` |  |
| `Delete` | native / In vehicles | `FRONTEND_DELETE` |  |
| `Down` | foot | `key:Down` | preserve original D-pad down / native drop |
| `Down` | native / On foot | `SELECT_RADAR_MODE MAINTAIN_RADAR_MODE REVEAL_HUD` | the radar (the pad's D-pad down): tap shows the minimap, hold nearby locations |
| `Down` | native / generated companion | `DROP_WEAPON CINEMATIC_CAM_EXIT INTERACT_OPTION2 SCRIPT_PAD_DOWN` |  |
| `Down` | native / menu | `FRONTEND_DOWN FRONTEND_MAP_NAV_DOWN GAME_MENU_DOWN GAME_MENU_DOWN_ALT` |  |
| `Down` | native / wheel | `HUD_QUICK_SELECT_AUDIO_DOWN` |  |
| `E` | common | `key:F22` | interact / loot / carry actions (see F22 in [native]); no weapon pickup |
| `E` | foot | `key:F22 key:F9 INTERACT_LOCKON_POS INTERACT_POS` |  |
| `E` | heli : vehicle | `key:F22` | vertical flight mode (native) + F22; no [talk] in the air |
| `E` | native / In vehicles | `VEH_FLY_YAW_RIGHT VEH_PLANE_YAW_RIGHT` |  |
| `E` | native / In vehicles | `FRONTEND_RB GAME_MENU_TAB_RIGHT` |  |
| `E` | native / menu | `FRONTEND_SOCIAL_CLUB_SECONDARY GAME_MENU_TAB_RIGHT_ALT` |  |
| `E` | native / wheel | `RADIAL_MENU_SLOT_NAV_NEXT HUD_QUICK_SELECT_AUDIO_TRACK_SKIP` |  |
| `E` | plane : vehicle | `key:F22` | vertical flight mode (native) + F22; no [talk] in the air |
| `E` | vehicle | `key:F22` | retain non-D-pad interact/loot aliases |
| `E` | wheel : - | `tap:HUD_QUICK_SELECT_NEXT_ITEM` | next weapon/item in the hovered slot (RT) |
| `Enter` | menu : - | `key:Space` | accept (Space is the native accept key) |
| `Esc` | menu : - | `key:C` | back (C is the native back key) |
| `Esc` | native / In vehicles | `FRONTEND_PAUSE` |  |
| `Esc` | native / generated companion | `CINEMATIC_CAM` |  |
| `Esc` | native / menu | `FEED_MESSAGE_START` |  |
| `F` | menu : - | `key:Y` | car-shop rev when the runtime detects the rev prompt; otherwise menu extra option |
| `F` | native / In vehicles | `VEH_EXIT` |  |
| `F` | native / On foot | `ENTER QUICK_SWAP_WEAPON PARACHUTE_DETACH` |  |
| `F` | native / generated companion | `VEH_RAPPEL VEH_PUBLIC_TRANSPORT_PRY_OPEN_ON_DOOR` |  |
| `F` | native / wheel | `RADIAL_MENU_SHORTCUT_RUP HUD_QUICK_SELECT_AUDIO_VOLUME_CYCLE` |  |
| `F` | wheel : - | `tap:HUD_QUICK_SELECT_QUICK_USE_SECONDARY` | adrenaline (Y) |
| `F1` | native / On foot | `JUMP` | R11 internal jump alias; Space retains jump outside explicit melee defense |
| `F10` | native / In vehicles | `EMOTE_TAUNT INTERACT_LOCKON_NEG_ALTERNATE` |  |
| `F11` | native / On foot | `INTERACT_LOCKON` | social lock-on; strafe is separate in confirmed melee |
| `F12` | native / On foot | `MELEE_FIRE MELEE_FIRE_HOLD_ON MELEE_GRAPPLE MELEE_GRAPPLE_HOLD_ON MELEE_GRAPPLE_AUTO_GRAB` | native initiation; active grapple uses an independent release action |
| `F13` | native / In vehicles | `FRONTEND_LB GAME_MENU_TAB_LEFT` |  |
| `F13` | native / menu | `GAME_MENU_TAB_LEFT_ALT` |  |
| `F14` | native / In vehicles | `SPECIAL_ABILITY` |  |
| `F16` | native / In vehicles | `SWITCH_SHOULDER` |  |
| `F17` | native / In vehicles | `SNIPER_ZOOM_IN_SECONDARY` |  |
| `F18` | native / In vehicles | `SNIPER_ZOOM_OUT_SECONDARY` |  |
| `F19` | native / In vehicles | `ACCURATE_AIM` |  |
| `F20` | native / In vehicles | `NEXT_CAMERA` |  |
| `F21` | native / In vehicles | `VEH_CAR_BOOST` | isolated native boost, invoked only by [car] LCtrl |
| `F22` | native / In vehicles | `CONTEXT_Y DYNAMIC_SCENARIO LOOT LOOT2 LOOT3` |  |
| `F22` | native / generated companion | `SWITCH_CAMERA IGNITE THROWABLE_INCREASE_THROW_SPEED PARACHUTE_BRAKE_RIGHT INTERACT_LOCKON_ROB EMOTE_DANCE MINIGAME_FISHING_QUICK_EQUIP` |  |
| `F22` | native / generated companion | `ID_2A5 ID_2A8 ID_2B6 ID_2B8 SCRIPT_RUP MINIGAME_BARBECUE_FLOURISH MINIGAME_POOL_RESET_SPIN RACE_QUIT` |  |
| `F22` | native / generated companion | `ROBBERY_INSPECT` |  |
| `F23` | native / In vehicles | `MELEE_ATTACK MELEE_ATTACK_HOLD_ON MELEE_ATTACK_LIGHT MELEE_ATTACK_HEAVY MELEE_ATTACK_COMBO MELEE_GRAPPLE_ATTACK MELEE_GRAPPLE_ATTACK_HOLD_ON MELEE_GRAPPLE_ATTACK_LIGHT MELEE_GRAPPLE_ATTACK_HEAVY` |  |
| `F24` | native / In vehicles | `SPECIAL_ABILITY_ACTION` |  |
| `F5` | native / In vehicles | `VEH_HEADLIGHT_NEXT` | [vehicle] press Y: cycle headlights |
| `F6` | native / On foot | `LOOK_BEHIND` | isolated camera input, aliased by LCtrl except in cars and UI layers |
| `F6` | native / generated companion | `FOCUS_CAM FOCUS_CAM_HOLD CINEMATIC_CAM_HOLD CINEMATIC_CAM_CHANGE_SHOT STUNT_JUMP_CANCEL_CINEMATIC_CAMERA` |  |
| `F8` | native / On foot | `MELEE_BLOCK MELEE_COUNTER` | R11 internal defensive alias, Space only |
| `F9` | native / In vehicles | `EMOTE_GREET PICKUP_CARRIABLE PICKUP_CARRIABLE2 REVIVE` |  |
| `G` | native / In vehicles | `VEH_HORN` |  |
| `G` | native / generated companion | `VEH_QUICK_ABILITY_TAP VEH_QUICK_ABILITY_HOLD VEH_QUICK_ABILITY_HOLD_DELAYED VEH_QUICK_ABILITY_HOLD_TRIGGER` | with the horn (one pad button) |
| `G` | passenger : vehicle | `INTERACT_LOCKON_POS INTERACT_POS` |  |
| `H` | native / In vehicles | `VEH_PUSHBIKE_BELL` |  |
| `H` | native / On foot | `DETONATE` |  |
| `H` | vehicle | `key:H INTERACT_LOCKON_NEG INTERACT_NEG` |  |
| `I` | native / generated companion | `SWITCH_CHARACTER` |  |
| `J` | native / In vehicles | `VEH_FLY_VERTICAL_FLIGHT_MODE` |  |
| `K` | heli : vehicle | `toggle:key:F15 toggle:layer:radio` | preserve Q rudder |
| `K` | plane : vehicle | `toggle:key:F15 toggle:layer:radio` | preserve Q rudder |
| `LAlt` | foot | `key:LAlt key:F14 key:F24` | distinct Focus combo sources + separate ability action |
| `LAlt` | native / In vehicles | `SPECIAL_ABILITY` |  |
| `LBracket` | native / On foot | `PING` |  |
| `LCtrl` | car : vehicle | `key:F21` | car-only boost; F6 camera alias is excluded by this override |
| `LCtrl` | common | `key:F6` | original camera commands except where overridden (car/UI) |
| `LCtrl` | heli : vehicle | `key:F6` | retain original native camera commands in this non-car context |
| `LCtrl` | menu : - | `key:LCtrl` | menu/map recenter |
| `LCtrl` | motorbike : vehicle | `pad:LS_DOWN key:F6` |  |
| `LCtrl` | native / In vehicles | `VEH_FLY_THROTTLE_DOWN VEH_PLANE_THROTTLE_DOWN` |  |
| `LCtrl` | native / generated companion | `AMBIENT_INSPECT PING_SP` |  |
| `LCtrl` | native / generated companion | `CONSUMABLE_INFO_CARD` |  |
| `LCtrl` | native / generated companion | `MINIGAME_FISHING_RESET_CAST MINIGAME_FISHING_RELEASE_FISH SCRIPT_RRIGHT` |  |
| `LCtrl` | native / generated companion | `MINIGAME_BARBECUE_SERVE ROBBERY_INSPECT_EXIT` |  |
| `LCtrl` | native / menu | `FRONTEND_LS GAME_MENU_LS MAP_MENU_LS` |  |
| `LCtrl` | native / wheel | `RADIAL_MENU_SHORTCUT_RRIGHT HUD_QUICK_SELECT_QUICK_USE_RRIGHT HUD_QUICK_SELECT_EXIT_MODIFY_MODE HUD_QUICK_SELECT_DROP_TARGET HUD_QUICK_SELECT_DROP_TARGET_LOOT` |  |
| `LCtrl` | passenger : vehicle | `key:F6` | retain original native camera commands in this non-car context |
| `LCtrl` | plane : vehicle | `key:F6` | retain original native camera commands in this non-car context |
| `LCtrl` | radio : - | **Blocked / empty** | prevent boost / camera aliases; native radio back is unchanged |
| `LCtrl` | wheel : - | **Blocked / empty** | block car boost / camera alias; native wheel functions still work |
| `Left` | bicycle : vehicle | `key:Left` | no hidden radio hold on bicycles |
| `Left` | foot | `key:Left key:F15 layer:radio` |  |
| `Left` | native / In vehicles | `VEH_SHUFFLE` |  |
| `Left` | native / generated companion | `ITEM_HAND_SWAP CONTEXT_SECONDARY PLAYER_MENU QUICK_USE_ITEM_ALT SPORTS_DETAIL_SIGHT_ALT_NEG SCRIPT_PAD_LEFT ID_2D2` |  |
| `Left` | native / generated companion | `WEAPON_SPECIAL_THREE WEAPON_HOMING_NEW_TARGET SCOPED_DETONATE ON_FOOT_NEXT_RADIO ON_FOOT_RADIO_ON_OFF` |  |
| `Left` | native / generated companion | `VEH_TOGGLE_EXTERIOR VEH_DRIVE_ASSIST VEH_INDICATOR_LEFT` | radio on/off remains available inside [radio] |
| `Left` | native / menu | `FRONTEND_LEFT FRONTEND_LEADERBOARD FRONTEND_MAP_NAV_LEFT GAME_MENU_LEFT GAME_MENU_DECREASE_AMOUNT GAME_MENU_DECREASE_SLIDER DOCUMENT_PAGE_NEXT` |  |
| `Left` | native / menu | `MAP_MENU_LEFT GAME_MENU_LEFT_ALT` |  |
| `Left` | native / wheel | `HUD_QUICK_SELECT_TRAY_LEFT` |  |
| `Left` | vehicle | `key:Left` | retain native left indicator and other non-radio D-pad actions |
| `Left` | wheel : - | `key:Left` |  |
| `LShift` | heli : vehicle | **Blocked / empty** |  |
| `LShift` | motorbike : vehicle | `pad:LS_UP` |  |
| `LShift` | native / In vehicles | `VEH_FLY_THROTTLE_UP VEH_PLANE_THROTTLE_UP` |  |
| `LShift` | native / On foot | `SPRINT VEH_PUSHBIKE_SPRINT_ALT` | bicycle sprint too; accurate aim is [aim] N |
| `LShift` | native / generated companion | `LOCKPICK_L3 SCRIPT_LS DANCE_LOCK_STATE DANCE_MOVE_A MINIGAME_ARCADE_SURVIVOR_SPRINT MINIGAME_ARCADE_SURVIVOR_MEDKIT` |  |
| `LShift` | native / wheel | `HUD_QUICK_SELECT_TOGGLE_STATS` |  |
| `LShift` | passenger : vehicle | **Blocked / empty** |  |
| `LShift` | plane : vehicle | **Blocked / empty** |  |
| `M` | native / On foot | `MAP` |  |
| `M` | native / generated companion | `MULTIPLAYER_INFO PLAYER_TASKLOG REGULAR_RADAR ID_2AF SCRIPT_SELECT MINIGAME_ARCADE_PAUSE RACE_RESPAWN` |  |
| `M` | native / generated companion | `VEHICLE_RESET` |  |
| `M` | native / menu | `FRONTEND_SOCIAL_CLUB FRONTEND_SELECT GAME_MENU_SELECT MAP_MENU_SELECT FEED_INTERACT` |  |
| `Mouse1` | aim_throw : - | `key:Mouse1` |  |
| `Mouse1` | context_attack : - | **Blocked / empty** |  |
| `Mouse1` | dual_melee : - | `tap(0-100):key:F23` |  |
| `Mouse1` | firearm_aim : - | `key:Mouse1` |  |
| `Mouse1` | grapple_native : - | `key:F23` |  |
| `Mouse1` | melee : - | `key:F23` |  |
| `Mouse1` | melee_timing : - | `tap(0-100):key:F23` |  |
| `Mouse1` | menu : - | `key:Space` | over an item (see menu_click_on_item) |
| `Mouse1` | native / In vehicles | `VEH_ATTACK VEH_CAR_ATTACK VEH_PASSENGER_ATTACK VEH_FLY_ATTACK VEH_PLANE_ATTACK VEH_BOAT_ATTACK VEH_ARTICULATED_ARM_ATTACHMENT` |  |
| `Mouse1` | native / On foot | `ATTACK DRAW_WEAPON` | shoot/draw; [melee] also sends F23 |
| `Mouse1` | native / generated companion | `MINIGAME_FISHING_HOOK` |  |
| `Mouse1` | native / generated companion | `VIEWFINDER_TAKE_PHOTO INSPECT_ZOOM ITEM_INSPECT_ZOOM TOGGLE_HAND_HOLD CONTEXT_RT` |  |
| `Mouse1` | native / generated companion | `MINIGAME_FISHING_LEAN_RIGHT SCRIPT_RT MINIGAME_PUZZLE_RT MINIGAME_USE_WRENCH` |  |
| `Mouse1` | native / generated companion | `ID_2B1 SCRIPTED_FLY_ZDOWN DANCE DANCE_MOVE_B` |  |
| `Mouse1` | native / generated companion | `MINIGAME_RIGHT_ACTION MINIGAME_ARCADE_HUNTER_SHOOT MINIGAME_POOL_SET_POWER` |  |
| `Mouse1` | native / generated companion | `AMBIENT_INFO_INSPECT_ZOOM` |  |
| `Mouse1` | native / wheel | `RADIAL_MENU_SHORTCUT_RDOWN HUD_QUICK_SELECT_ENTER_MODIFY_MODE HUD_QUICK_SELECT_CHANGE_AMMO` |  |
| `Mouse1` | r26_throw_recovery : - | **Blocked / empty** |  |
| `Mouse1` | r27_weapon_attack : - | `tap(0-100):key:F23` |  |
| `Mouse1` | r28_dedicated : - | `key:Mouse1` |  |
| `Mouse1` | r31_activity_cancelled : - | **Blocked / empty** |  |
| `Mouse1` | r31_activity_native : - | `key:Mouse1` |  |
| `Mouse1` | r31_carried_native : - | `key:Mouse1` |  |
| `Mouse1` | r31_native_default : - | `key:Mouse1` |  |
| `Mouse1` | r32_activity_triggers : - | `key:Mouse1` |  |
| `Mouse1` | radio : - | `tap:HUD_QUICK_SELECT_QUICK_USE_RDOWN` | turn the radio on / off (A) |
| `Mouse1` | release_throw_hold : - | **Blocked / empty** |  |
| `Mouse1` | talk : - | `tap:INTERACT_LOCKON_POS tap:INTERACT_POS` | greet / positive reply (A) |
| `Mouse1` | throw_target : - | `key:F23` |  |
| `Mouse1` | unarmed_adaptive : - | `tap(0-100):key:F23` |  |
| `Mouse1` | unarmed_timing : - | `tap(0-100):key:F23` |  |
| `Mouse1` | wheel : - | `tap:HUD_QUICK_SELECT_QUICK_USE_RDOWN HUD_QUICK_SELECT_ENTER_MODIFY_MODE` | equip the hovered item (A); hold: customize; no shooting |
| `Mouse2` | aim : - | `key:NumDecimal key:F11 layer:aim_throw` | normal aim also locks on; combat skips aim_throw as in R4 |
| `Mouse2` | combat_intent : - | `key:Mouse2 key:NumDecimal MELEE_STRAFE` |  |
| `Mouse2` | combat_lockon : - | `key:Mouse2 key:NumDecimal key:F11 MELEE_STRAFE` |  |
| `Mouse2` | common | `key:NumDecimal key:F11` |  |
| `Mouse2` | firearm_aim : - | `key:NumDecimal` |  |
| `Mouse2` | grapple_active_lockon : - | `key:Mouse2 key:NumDecimal MELEE_STRAFE` |  |
| `Mouse2` | melee_native : - | `key:Mouse2 key:NumDecimal key:F11 MELEE_STRAFE` |  |
| `Mouse2` | menu : - | `key:C` |  |
| `Mouse2` | native / In vehicles | `VEH_AIM VEH_CAR_AIM VEH_PASSENGER_AIM VEH_BOAT_AIM VEH_PLANE_AIM` |  |
| `Mouse2` | native / generated companion | `VIEWFINDER_ENTER CONTEXT_LT EMOTE_ACTION MINIGAME_FISHING_LEAN_LEFT ID_2AC ID_2B2 SCRIPT_LT` |  |
| `Mouse2` | native / generated companion | `SCRIPTED_FLY_ZUP DANCE_STRAFE MINIGAME_PUZZLE_LT MINIGAME_LEFT_ACTION MINIGAME_ARCADE_HUNTER_RELOAD MINIGAME_ARCADE_TWINSHOOTER_POWER AMBIENT_INFO_INSPECT` |  |
| `Mouse2` | native / wheel | `HUD_QUICK_SELECT_AUDIO_VOLUME_INCREASE` |  |
| `Mouse2` | r26_throw_recovery : - | `key:NumDecimal` |  |
| `Mouse2` | r27_weapon_lock : - | `key:NumMul MELEE_STRAFE` |  |
| `Mouse2` | r28_armed_defense : - | `key:Mouse2 key:F11 key:NumMul` |  |
| `Mouse2` | r28_armed_neutral : - | `key:F11 key:NumMul` |  |
| `Mouse2` | r28_dedicated : - | `key:NumDecimal` |  |
| `Mouse2` | r31_carried_native : - | `key:Mouse2 key:NumDecimal key:F11` |  |
| `Mouse2` | r31_native_default : - | `key:Mouse2 key:NumDecimal key:F11` |  |
| `Mouse2` | r32_activity_triggers : - | `key:Mouse2` |  |
| `Mouse2` | r32_armed_defense : - | `key:Mouse2 key:NumDecimal key:F11 key:NumMul` |  |
| `Mouse2` | radio : - | `layer:radio_tabs` | held: the wheel moves the left rail |
| `Mouse2` | release_throw_hold : - | `key:NumDecimal` |  |
| `Mouse2` | release_throw_ready : - | `key:F11 key:NumMul` |  |
| `Mouse2` | talk : - | `tap:INTERACT_LOCKON_NEG tap:INTERACT_NEG` | taunt / negative reply (X) |
| `Mouse2` | throw_target : - | `key:NumDecimal` |  |
| `Mouse2` | unarmed_defense : - | `key:NumDecimal MELEE_STRAFE` |  |
| `Mouse2` | unarmed_native_defense : - | `key:Mouse2 key:NumDecimal key:F11 key:NumMul` |  |
| `Mouse2` | wheel : - | `tap:HUD_QUICK_SELECT_NEXT_WHEEL` | Equipment / Items view (RB) |
| `Mouse3` | map : - | `key:R` | add a marker (X) |
| `Mouse3` | native / In vehicles | `INTERACT_LOCKON_Y` | native keycap shows MMB; shared NPC interaction |
| `Mouse3` | radio : - | **Blocked / empty** | block native MMB interaction while radio UI is open |
| `Mouse3` | wheel : - | **Blocked / empty** | block native MMB interaction while the wheel is open |
| `Mouse4` | map : - | `key:F13` | previous tab (LB) |
| `Mouse5` | map : - | `key:E` | next tab (RB) |
| `N` | aim : - | `key:F19` | original baseline native press/release |
| `N` | context_attack : - | `key:N tap(0-1000):key:F23` |  |
| `N` | dual_melee : - | `tap(0-1000):key:F23` |  |
| `N` | foot | **Blocked / empty** | accurate aim is only in [aim] |
| `N` | grapple_native : - | **Blocked / empty** |  |
| `N` | melee_native : - | **Blocked / empty** |  |
| `N` | melee_timing : - | `tap(0-1000):key:F23` |  |
| `N` | native / In vehicles | `SHOVE` | native contextual shove; accepted door kick uses LMB |
| `N` | native / generated companion | `CONTEXT_X` |  |
| `N` | r26_throw_recovery : - | **Blocked / empty** |  |
| `N` | r27_weapon_attack : - | `tap(0-1000):key:F23` |  |
| `N` | r28_dedicated : - | **Blocked / empty** |  |
| `N` | r31_carried_native : - | **Blocked / empty** |  |
| `N` | r31_native_default : - | **Blocked / empty** |  |
| `N` | release_throw_hold : - | **Blocked / empty** |  |
| `N` | throw_target : - | **Blocked / empty** |  |
| `N` | unarmed_adaptive : - | `tap(0-500):key:F23` |  |
| `N` | unarmed_timing : - | `tap(0-500):key:F23` |  |
| `Num5` | car : vehicle | `VEH_ARTICULATED_ARM_MOVE_UD VEH_MOVE_UD` |  |
| `Num5` | heli : vehicle | **Blocked / empty** |  |
| `Num5` | motorbike : vehicle | **Blocked / empty** |  |
| `Num5` | plane : vehicle | **Blocked / empty** |  |
| `Num5` | vehicle | `pad:LS_DOWN` |  |
| `Num7` | native / In vehicles | `VEH_FLY_SELECT_TARGET_LEFT` |  |
| `Num8` | car : vehicle | `VEH_ARTICULATED_ARM_MOVE_UD*-1 VEH_MOVE_UD*-1` |  |
| `Num8` | heli : vehicle | **Blocked / empty** |  |
| `Num8` | motorbike : vehicle | **Blocked / empty** |  |
| `Num8` | plane : vehicle | **Blocked / empty** |  |
| `Num8` | vehicle | `pad:LS_UP` |  |
| `Num9` | native / In vehicles | `VEH_FLY_SELECT_TARGET_RIGHT` |  |
| `NumDecimal` | native / On foot | `AIM` | internal native aim alias; no contextual LT actions |
| `NumMul` | native / On foot | `MELEE_STRAFE` | R19 internal alias, only sustained unarmed defense emits it |
| `NumSub` | foot | **Blocked / empty** | internal throw speed alias, not a standalone physical control |
| `NumSub` | native / generated companion | `THROWABLE_DECREASE_THROW_SPEED` | isolated from armed defensive Space |
| `P` | common | `key:Esc` | pause, as Esc |
| `P` | foot | **Blocked / empty** |  |
| `PageDown` | native / menu | `FRONTEND_RT GAME_MENU_TAB_RIGHT_SECONDARY SHOP_CHANGE_CURRENCY` |  |
| `PageUp` | native / menu | `FRONTEND_LT GAME_MENU_TAB_LEFT_SECONDARY` |  |
| `Period` | vehicle | `tap(0-650):key:F15 tap(350-470):HUD_QUICK_SELECT_AUDIO_SELECTION_NEXT` |  |
| `Q` | bicycle : vehicle | `VEH_PUSHBIKE_REAR_BRAKE` | the rear-brake action (the game reads it; no visible effect seen yet); no radio |
| `Q` | foot | `PICKUP key:F10 INTERACT_LOCKON_NEG INTERACT_NEG` |  |
| `Q` | heli : vehicle | **Blocked / empty** |  |
| `Q` | menu : - | `key:F13` | previous tab |
| `Q` | native / In vehicles | `VEH_PUSHBIKE_REAR_BRAKE` |  |
| `Q` | native / In vehicles | `VEH_FLY_YAW_LEFT VEH_PLANE_YAW_LEFT PICKUP` | helicopter / plane rudder |
| `Q` | native / generated companion | `PARACHUTE_BRAKE_LEFT` |  |
| `Q` | native / generated companion | `PARACHUTE_ATTACK` |  |
| `Q` | native / generated companion | `SCRIPT_RB MINIGAME_PUZZLE_RB MINIGAME_ARCADE_HUNTER_WEAPON_NEXT MINIGAME_ARCADE_TWINSHOOTER_RELOAD POI_CYCLE_NEXT PROMPT_PAGE_NEXT` |  |
| `Q` | native / wheel | `RADIAL_MENU_SLOT_NAV_PREV HUD_QUICK_SELECT_AUDIO_TRACK_REVERSE` |  |
| `Q` | plane : vehicle | **Blocked / empty** |  |
| `Q` | vehicle | `toggle:key:F15 toggle:layer:radio` |  |
| `Q` | wheel : - | `tap:HUD_QUICK_SELECT_PREV_ITEM` | previous weapon/item in the hovered slot (LT) |
| `R` | native / In vehicles | `VEHICLE_MELEE` |  |
| `R` | native / In vehicles | `FRONTEND_X FRONTEND_RLEFT GAME_MENU_OPTION` |  |
| `R` | native / On foot | `COVER` |  |
| `R` | native / generated companion | `CONCEAL_WEAPON COVER_AIM WEAPON_SUB_ACTION OPEN_EMOTE_WHEEL` |  |
| `R` | native / generated companion | `SURRENDER INTERACT_LOCKON_TARGET_INFO INTERACT_LOCKON_STUDY_BINOCULARS INTERACT_MIDDLE_FINGER SPORTS_ALTERNATE_ATTACK ID_2B4 ID_2B5` |  |
| `R` | native / generated companion | `ID_2D1` |  |
| `R` | native / generated companion | `MINIGAME_RETRY MINIGAME_FISHING_MANUAL_REEL_IN MINIGAME_FISHING_CHANGE_LURE` |  |
| `R` | native / generated companion | `SCRIPT_RLEFT MINIGAME_BARBECUE_PRESS` |  |
| `R` | native / generated companion | `VEHICLE_CALLOUT VEH_TRANSITION VEH_SMASH_WINDOW VEH_DOCK VEH_UNDOCK VEH_BOAT_STRAFE VEH_BOAT_STRAFE_LEFT VEH_COUNTER_JACKING` |  |
| `R` | native / generated companion | `VEH_WHEELCHAIR_HANDBRAKE VEH_ARTICULATED_ARM_STICK` |  |
| `R` | native / menu | `FRONTEND_PHOTO_MODE MAP_MENU_OPTION SHOP_SPECIAL FEED_MESSAGE_X POI_CARD_SWAP` |  |
| `R` | native / wheel | `RADIAL_MENU_SHORTCUT_RLEFT HUD_QUICK_SELECT_STOW_TARGET` |  |
| `R` | r28_dedicated_aim : - | **Blocked / empty** |  |
| `R` | radio : - | `tap:HUD_QUICK_SELECT_QUICK_USE_PRIMARY` | On Demand: view episodes (X) |
| `R` | wheel : - | `tap:HUD_QUICK_SELECT_QUICK_USE_PRIMARY tap:HUD_QUICK_SELECT_TOGGLE_SUPPRESSOR` | pills (X; on a pistol: suppressor) |
| `RBracket` | common | `key:F20` | camera view (see F20 in [native]) |
| `Right` | native / In vehicles | `CONTEXT TALK` | controller D-pad right context and talk |
| `Right` | native / On foot | `SHOW_SWITCH_CHARACTER` |  |
| `Right` | native / generated companion | `SCRIPT_PAD_RIGHT` |  |
| `Right` | native / generated companion | `OPEN_PHOTO_MODE TAG_TARGET WEAPON_SPECIAL_TWO QUICK_USE_ITEM SPORTS_DETAIL_SIGHT_ALT_POS` |  |
| `Right` | native / generated companion | `OPEN_POCKET_MENU ID_2D3 ACTIVITY_SHOW_SCOREBOARD` |  |
| `Right` | native / generated companion | `VEH_ROOF VEH_GRAPPLING_HOOK VEH_TOGGLE_HOOK_ATTACH VEH_TRAIN_DECOUPLE VEH_INDICATOR_RIGHT` |  |
| `Right` | native / menu | `FRONTEND_RIGHT FRONTEND_MAP_NAV_RIGHT GAME_MENU_RIGHT GAME_MENU_INCREASE_AMOUNT GAME_MENU_INCREASE_SLIDER DOCUMENT_PAGE_PREV MAP_MENU_RIGHT` |  |
| `Right` | native / menu | `SHOP_SELL GAME_MENU_RIGHT_ALT HUD_CARD_NEXT` |  |
| `Right` | native / wheel | `HUD_QUICK_SELECT_TRAY_RIGHT` |  |
| `S` | foot | `@LS_DOWN` |  |
| `S` | heli : vehicle | `@PITCH_UP` |  |
| `S` | native / In vehicles | `VEH_BRAKE VEH_CAR_BRAKE VEH_BOAT_BRAKE VEH_PUSHBIKE_FRONT_BRAKE` | bicycle: front brake (the pad's LT; reverses when stopped) |
| `S` | native / In vehicles | `GAME_MENU_STICK_DOWN FRONTEND_NAV_DOWN` |  |
| `S` | native / generated companion | `VEH_UNDOCK_FROM_REVERSE` |  |
| `S` | plane : vehicle | `@PITCH_UP` |  |
| `S` | pool_ball : - | `MINIGAME_POOL_REPOSITION_CUE_BALL_UD MINIGAME_POOL_REPOSITION_CUE_BALL_LR*0.01` |  |
| `S` | pool_cue : - | **Blocked / empty** |  |
| `S` | vehicle | `LOCKPICK_LEFT_UD` |  |
| `Space` | foot | `key:F1 key:F8 key:Space key:NumSub` | jump, defense, native contextual A |
| `Space` | melee_defense : - | `key:F8 key:Space` | native contextual A plus defense; no jump |
| `Space` | native / In vehicles | `VEH_HANDBRAKE VEH_HANDBRAKE_ALT VEH_PUSHBIKE_JUMP` |  |
| `Space` | native / In vehicles | `FRONTEND_ACCEPT GAME_MENU_ACCEPT FRONTEND_RDOWN SKIP_CUTSCENE` |  |
| `Space` | native / generated companion | `SKIP_SEQUENCE COVER_TRANSITION CONTEXT_A PARACHUTE_DEPLOY PARACHUTE_SMOKE` |  |
| `Space` | native / generated companion | `EMOTE_COMM DROP CATCH CATCH_HOLD` |  |
| `Space` | native / generated companion | `MINIGAME_FISHING_KEEP_FISH MINIGAME_FISHING_MANUAL_REEL_OUT_MODIFER ID_2A6 ID_2A9 ID_2AA ID_2B0 ID_2B3 SCRIPT_RDOWN` |  |
| `Space` | native / generated companion | `DIVE_ASCEND MINIGAME_ARCADE_BEAT_EM_UP_DEFEND MINIGAME_BARBECUE_FLIP MINIGAME_POOL_SET_CUE_BALL_POSITION MINIGAME_ACTION BUDDY_WEAPON_HANDOVER MINIGAME_ARCADE_SURVIVOR_PICKUP CONTEXT_ACTION_ALT` |  |
| `Space` | native / generated companion | `VEH_JUMP VEH_TRAVERSAL VEH_DROP_PROJECTILE VEH_HELI_STRAFE VEH_OAR_DRIVEN_BOAT_SPRINT VEH_WHEELCHAIR_ACCELERATE` |  |
| `Space` | native / menu | `MAP_MENU_ACCEPT FEED_MESSAGE_ACCEPT PHONE_NOTIFICATION_ACCEPT` |  |
| `Space` | r28_armed_defense : - | `key:F8 key:Space` |  |
| `Space` | r28_dedicated : - | `key:F1 key:Space key:NumSub` |  |
| `Space` | r32_armed_defense : - | `key:F8 key:Space` |  |
| `Space` | unarmed_defense : - | `key:F8 key:Space` |  |
| `Space` | unarmed_native_defense : - | `key:F8 key:Space` |  |
| `T` | native / generated companion | `ID_2AB` | carried-item action; hold T as prompted by game; test food/drinks |
| `Tab` | common | `key:F13` | with the native wheel key (see F13 in [native]); no pad buttons (native only) |
| `Tab` | native / On foot | `OPEN_WHEEL_MENU ID_34B` | ID_34B: an unnamed LB action; the wheel may need it held to stay open |
| `Tab` | native / generated companion | `PREV_CAMERA TOGGLE_HOLSTER OPEN_VEHICLE_TRUNK_MENU EMOTE_GROUP_LINK PARACHUTE_TOGGLE_HOLSTER QUICK_EQUIP_ITEM SCRIPT_LB DANCE_MOVE_D` |  |
| `Tab` | native / generated companion | `MINIGAME_PUZZLE_LB MINIGAME_ARCADE_BEAT_EM_UP_PICKUP MINIGAME_ARCADE_BEAT_EM_UP_DROP MINIGAME_ARCADE_HUNTER_WEAPON_PREV MINIGAME_ARCADE_TWINSHOOTER_WEAPON_NEXT INTERACT_LOCKON_STUDY_BINOCULARS_ALT POI_CYCLE_PREV` |  |
| `Tab` | native / generated companion | `VEH_TOGGLE_HOLSTER` |  |
| `Tab` | native / wheel | `HUD_QUICK_SELECT_AUDIO_VOLUME_DECREASE` |  |
| `Up` | heli : vehicle | `key:Up` | no talk/reply layer in aircraft |
| `Up` | native / In vehicles | `INTERACT_LOCKON_VEH` | D-pad up: lock on to a person from a vehicle |
| `Up` | native / On foot | `PHONE` |  |
| `Up` | native / generated companion | `PHONE_RESPOND PHONE_CAMERA_TAP TOGGLE_WEAPON_SCOPE WEAPON_SPECIAL INTERACT_OPTION1 SPORTS_DETAIL_SIGHT SCRIPT_PAD_UP` |  |
| `Up` | native / menu | `FRONTEND_UP FRONTEND_MAP_NAV_UP GAME_MENU_UP GAME_MENU_UP_ALT` |  |
| `Up` | native / wheel | `HUD_QUICK_SELECT_TOGGLE_FLASHLIGHT HUD_QUICK_SELECT_AUDIO_UP` |  |
| `Up` | plane : vehicle | `key:Up` | no talk/reply layer in aircraft |
| `Up` | radio : - | `key:Up` | native rail navigation; do not activate the vehicle talk layer |
| `Up` | vehicle | `key:Up layer:talk` |  |
| `Up` | wheel : - | `key:Up` |  |
| `V` | aim : - | `key:V key:F23` | aimed firearm strike; no F12 RT grapple input |
| `V` | armed_melee : - | `key:V` |  |
| `V` | carried_aim : - | `key:Mouse1` |  |
| `V` | context_attack : - | **Blocked / empty** |  |
| `V` | firearm_strike : - | `key:V key:F23` |  |
| `V` | foot | `key:V key:F12` | R13: neutral V never sends basic melee |
| `V` | grapple_active_lockon : - | `MELEE_GRAPPLE MELEE_GRAPPLE_HOLD_ON MELEE_GRAPPLE_AUTO_GRAB` |  |
| `V` | grapple_press : - | `key:V key:F12` |  |
| `V` | grapple_press_cancelled : - | **Blocked / empty** |  |
| `V` | grapple_timing : - | `tap:MELEE_GRAPPLE_RELEASE` | only a NEW press can release, no repeated fire action |
| `V` | melee_combat : - | `key:V key:F12` |  |
| `V` | native / generated companion | `STUNT_JUMP_RETRY STUNT_JUMP_AUTO_START` |  |
| `V` | native / generated companion | `ID_2A7 ID_2B7 DANCE_TOGGLE_INTIMATE DANCE_FLOURISH DANCE_MOVE_C` |  |
| `V` | native / menu | `FRONTEND_RS GAME_MENU_RS MAP_MENU_RS HUD_STATS_PAGE_NEXT` |  |
| `V` | r26_throw_recovery : - | **Blocked / empty** |  |
| `V` | r28_dedicated : - | **Blocked / empty** |  |
| `V` | r31_carried_native : - | **Blocked / empty** |  |
| `V` | r31_native_default : - | `key:V` |  |
| `V` | release_throw_hold : - | **Blocked / empty** |  |
| `V` | release_throw_ready : - | **Blocked / empty** |  |
| `V` | throw_release : - | **Blocked / empty** |  |
| `V` | throw_target : - | `key:Mouse1` |  |
| `W` | bicycle : vehicle | `VEH_PUSHBIKE_PEDAL VEH_PUSHBIKE_PEDAL_ALT` | the game maps only one of the two, depending on its control scheme |
| `W` | foot | `@LS_UP` |  |
| `W` | heli : vehicle | `@PITCH_DOWN` |  |
| `W` | native / In vehicles | `VEH_BOAT_ACCELERATE VEH_OAR_DRIVEN_BOAT_ACCELERATE` | VEH_ACCELERATE / VEH_CAR_ACCELERATE: [vehicle] W (the throttle level) |
| `W` | native / In vehicles | `GAME_MENU_STICK_UP FRONTEND_NAV_UP` |  |
| `W` | native / generated companion | `VEH_UNDOCK_FROM_ACCELERATE` |  |
| `W` | plane : vehicle | `@PITCH_DOWN` |  |
| `W` | pool_ball : - | `MINIGAME_POOL_REPOSITION_CUE_BALL_UD*-1 MINIGAME_POOL_REPOSITION_CUE_BALL_LR*0.01` |  |
| `W` | pool_cue : - | **Blocked / empty** |  |
| `W` | vehicle | `LOCKPICK_LEFT_UD*-1 VEH_ACCELERATE*level VEH_CAR_ACCELERATE*level` |  |
| `WheelDown` | aim : - | `key:F18` | scope and binoculars: zoom out |
| `WheelDown` | foot | `weapon:next` |  |
| `WheelDown` | heli : vehicle | `VEH_FLY_SELECT_NEXT_WEAPON` |  |
| `WheelDown` | map : - | **Blocked / empty** |  |
| `WheelDown` | menu : - | `key:Down` |  |
| `WheelDown` | plane : vehicle | `VEH_FLY_SELECT_NEXT_WEAPON` |  |
| `WheelDown` | radio : - | `HUD_QUICK_SELECT_AUDIO_SELECTION_NEXT` | next station |
| `WheelDown` | radio_episodes : - | `tap:HUD_QUICK_SELECT_STICK_DOWN tap:HUD_QUICK_SELECT_RIGHT_AXIS_Y` |  |
| `WheelDown` | radio_tabs : - | `tap:HUD_QUICK_SELECT_STICK_DOWN tap:HUD_QUICK_SELECT_RIGHT_AXIS_Y` |  |
| `WheelDown` | vehicle | `VEH_SELECT_NEXT_WEAPON` |  |
| `WheelDown` | wheel : - | `tap:key:Down` |  |
| `WheelUp` | aim : - | `key:F17` | scope and binoculars: zoom in |
| `WheelUp` | foot | `weapon:prev` |  |
| `WheelUp` | heli : vehicle | `VEH_FLY_SELECT_PREV_WEAPON` |  |
| `WheelUp` | map : - | **Blocked / empty** |  |
| `WheelUp` | menu : - | `key:Up` | one row up / down per notch |
| `WheelUp` | plane : vehicle | `VEH_FLY_SELECT_PREV_WEAPON` |  |
| `WheelUp` | radio : - | `HUD_QUICK_SELECT_AUDIO_SELECTION_PREV` | previous station |
| `WheelUp` | radio_episodes : - | `tap:HUD_QUICK_SELECT_STICK_UP tap:HUD_QUICK_SELECT_RIGHT_AXIS_Y*-1` |  |
| `WheelUp` | radio_tabs : - | `tap:HUD_QUICK_SELECT_STICK_UP tap:HUD_QUICK_SELECT_RIGHT_AXIS_Y*-1` |  |
| `WheelUp` | vehicle | `VEH_SELECT_PREV_WEAPON` |  |
| `WheelUp` | wheel : - | `tap:key:Up` | worn-item variants (D-pad up / down) |
| `X` | native / In vehicles | `VEH_DUCK` |  |
| `X` | native / generated companion | `THROWABLE_TOGGLE_OVER_UNDER THROWABLE_ACTION` |  |
| `X` | native / generated companion | `VEH_AUTODRIVE_TOGGLE VEH_DETACH VEH_SLIM_JIM_ABORT VEH_ABORT VEH_PUBLIC_TRANSPORT_EMERGENCY_STOP_ON_DOOR VEH_BOAT_STRAFE_RIGHT` |  |
| `X` | r28_dedicated : - | **Blocked / empty** |  |
| `Y` | aim : - | `tap:key:F16` | one native shoulder-switch pulse while aiming |
| `Y` | foot | **Blocked / empty** | shoulder switching is available only in [aim] |
| `Y` | native / menu | `FRONTEND_RUP FRONTEND_Y GAME_MENU_EXTRA_OPTION MAP_MENU_EXTRA_OPTION MAP_POI POI_CARD_CONTEXTUAL SHOP_BUY FEED_MESSAGE_Y` |  |
| `Y` | passenger : vehicle | **Blocked / empty** | only the driver gets the headlight aliases |
| `Y` | radio : - | **Blocked / empty** | prevent shoulder / headlight aliases in radio UI |
| `Y` | vehicle | `key:F5` | press Y: cycle headlights; no separate hold action |
| `Y` | wheel : - | **Blocked / empty** | block shoulder / headlight alias; native menu functions still work |

## [options]

| Name | Exact expression | INI note |
|---|---|---|
| `overlay_key` | `F4` |  |
| `aim_key` | `Mouse2` |  |
| `tap_ms` | `120` |  |
| `hold_ms` | `220` |  |
| `pressure_key` | `P` |  |
| `pressure_note` | `on` |  |
| `pressure_counts` | `500` |  |
| `pressure_actions` | `SCRIPT_LT SCRIPT_RT CONTEXT_LT CONTEXT_RT` |  |
| `host_pad` | `auto` |  |
| `vodka` | `on` |  |
| `log` | `on` |  |
| `map_pan_speed` | `300` |  |
| `map_click_slop` | `30` |  |
| `map_drag_invert` | `off` |  |
| `map_wheel_invert` | `off` |  |
| `diagnostic_dump_key` | `End` |  |
| `diagnostic_record_key` | `Home` |  |
| `write_watch` | `off` |  |
| `wheel_ms` | `120` |  |
| `kind.0` | `car` |  |
| `kind.1` | `plane` |  |
| `kind.5` | `heli` |  |
| `kind.7` | `motorbike` |  |
| `kind.8` | `bicycle` |  |
| `kind.9` | `boat` |  |

## [mouse]

| Name | Exact expression | INI note |
|---|---|---|
| `camera` | `native` |  |
| `sensitivity` | `1.0` |  |
| `aim_sensitivity` | `0.7` |  |
| `vehicle_sensitivity` | `1.0` |  |
| `invert_y` | `false` |  |
| `zoom_scale` | `true` |  |
| `wheel_sensitivity` | `1.0` |  |
| `vertical_sensitivity` | `1.0` |  |
| `no_coast` | `false` |  |
| `vehicle_auto_center` | `off` |  |
| `menu_hover` | `true` |  |
| `menu_click_on_item` | `true` |  |
| `menu_cursor` | `true` |  |
| `confine_cursor` | `true` |  |
| `menu_pointer_speed` | `1.0` |  |
| `phone_navigation_sensitivity` | `0` |  |

## [groups]

| Name | Exact expression | INI note |
|---|---|---|
| `@A` | `JUMP MELEE_BLOCK FRONTEND_ACCEPT FRONTEND_RDOWN PARACHUTE_DEPLOY GAME_MENU_ACCEPT SKIP_CUTSCENE DROP MELEE_COUNTER DIVE_ASCEND CONTEXT_A COVER_TRANSITION VEH_TRAVERSAL INTERACT_LOCKON_POS INTERACT_POS PICKUP_CARRIABLE PICKUP_CARRIABLE2 REVIVE LOOT3 CATCH CATCH_HOLD MINIGAME_ACTION CONTEXT_ACTION_ALT` |  |
| `@B` | `CONTEXT_B CONTEXT_ACTION DUCK FRONTEND_CANCEL GAME_MENU_CANCEL FRONTEND_RRIGHT DYNAMIC_REST_SCENARIO PING_REMOVE_OBJECTIVE DROP_AMMO THROWABLE_TOGGLE_OVER_UNDER THROWABLE_ACTION INTERACT_LOCKON_A INTERACT_LOCKON_TRACK_ANIMAL INTERACT_HIT_CARRIABLE MINIGAME_QUIT LADDER_SLIDE ROBBERY_INSPECT_EXIT VEH_DETACH VEH_SLIM_JIM_ABORT VEH_PUBLIC_TRANSPORT_EMERGENCY_STOP_ON_DOOR` |  |
| `@X` | `RELOAD MELEE_ATTACK MELEE_ATTACK_HOLD_ON MELEE_ATTACK_HEAVY MELEE_ATTACK_COMBO CONTEXT_X NEXT_CAMERA THROW_CANCEL SHOVE FRONTEND_X FRONTEND_RLEFT FRONTEND_DELETE GAME_MENU_OPTION INTERACT_LOCKON_NEG INTERACT_NEG SHOP_SPECIAL VEHICLE_CALLOUT VEH_TRANSITION VEH_SMASH_WINDOW VEH_COUNTER_JACKING STUNT_JUMP_RETRY STUNT_JUMP_AUTO_START DANCE_FLOURISH` |  |
| `@Y` | `ENTER VEH_EXIT CONTEXT_Y LOOT LOOT2 SHOP_BUY INTERACT_LOCKON_Y INTERACT_LOCKON_ROB MAP_POI GAME_MENU_EXTRA_OPTION FRONTEND_Y FRONTEND_RUP SWITCH_CAMERA QUICK_SWAP_WEAPON IGNITE DYNAMIC_SCENARIO ROBBERY_INSPECT RACE_QUIT` |  |
| `@LB` | `OPEN_WHEEL_MENU PICKUP PREV_CAMERA OPEN_VEHICLE_TRUNK_MENU CINEMATIC_CAM_EXIT FRONTEND_LB GAME_MENU_TAB_LEFT INTERACT_LOCKON_STUDY_BINOCULARS_ALT POI_CYCLE_PREV` |  |
| `@RB` | `COVER FRONTEND_RB GAME_MENU_TAB_RIGHT SWITCH_CHARACTER CONCEAL_WEAPON SPECIAL_ABILITY_ACTION SURRENDER INTERACT_LOCKON_TARGET_INFO INTERACT_LOCKON_STUDY_BINOCULARS INTERACT_MIDDLE_FINGER POI_CYCLE_NEXT` |  |
| `@LS` | `SPRINT FRONTEND_LS` |  |
| `@RS` | `LOOK_BEHIND PING PING_SP CINEMATIC_CAM_HOLD CINEMATIC_CAM_CHANGE_SHOT FOCUS_CAM_HOLD CONSUMABLE_INFO_CARD STUNT_JUMP_CANCEL_CINEMATIC_CAMERA` |  |
| `@UP` | `FRONTEND_UP TOGGLE_WEAPON_SCOPE PHONE_CAMERA_TAP SNIPER_ZOOM_IN_SECONDARY WEAPON_SPECIAL INTERACT_OPTION1 SPORTS_DETAIL_SIGHT GAME_MENU_UP FRONTEND_NAV_UP FRONTEND_MAP_NAV_UP` |  |
| `@DOWN` | `FRONTEND_DOWN SELECT_RADAR_MODE MAINTAIN_RADAR_MODE SNIPER_ZOOM_OUT_SECONDARY DROP_WEAPON CINEMATIC_CAM_EXIT INTERACT_OPTION2 GAME_MENU_DOWN FRONTEND_NAV_DOWN FRONTEND_MAP_NAV_DOWN` |  |
| `@LEFT` | `FRONTEND_LEFT SWITCH_SHOULDER CONTEXT_SECONDARY PLAYER_MENU FRONTEND_LEADERBOARD QUICK_USE_ITEM_ALT WEAPON_SPECIAL_THREE SCOPED_DETONATE SPORTS_DETAIL_SIGHT_ALT_NEG GAME_MENU_LEFT FRONTEND_NAV_LEFT FRONTEND_MAP_NAV_LEFT VEH_SHUFFLE VEH_DRIVE_ASSIST WEAPON_HOMING_NEW_TARGET` |  |
| `@RIGHT` | `FRONTEND_RIGHT TALK CONTEXT DETONATE OPEN_POCKET_MENU QUICK_USE_ITEM OPEN_PHOTO_MODE SHOP_SELL HUD_CARD_NEXT WEAPON_SPECIAL_TWO SHOW_SWITCH_CHARACTER SPORTS_DETAIL_SIGHT_ALT_POS GAME_MENU_RIGHT FRONTEND_NAV_RIGHT FRONTEND_MAP_NAV_RIGHT VEH_INDICATOR_RIGHT VEH_ROOF` |  |
| `@LT` | `AIM INTERACT_LOCKON MELEE_STRAFE CONTEXT_LT FRONTEND_LT GAME_MENU_TAB_LEFT_SECONDARY AMBIENT_INFO_INSPECT EMOTE_ACTION VEH_BRAKE VEH_CAR_BRAKE VEH_BOAT_BRAKE VEH_PUSHBIKE_FRONT_BRAKE VEH_FLY_THROTTLE_DOWN VEH_PLANE_THROTTLE_DOWN VEH_PASSENGER_AIM VEH_UNDOCK_FROM_REVERSE SCRIPTED_FLY_ZUP` |  |
| `@RT` | `ATTACK DRAW_WEAPON MELEE_FIRE MELEE_FIRE_HOLD_ON MELEE_GRAPPLE MELEE_GRAPPLE_HOLD_ON MELEE_GRAPPLE_AUTO_GRAB TOGGLE_HAND_HOLD CONTEXT_RT INSPECT_ZOOM FRONTEND_RT GAME_MENU_TAB_RIGHT_SECONDARY AMBIENT_INFO_INSPECT_ZOOM VEH_ACCELERATE VEH_CAR_ACCELERATE VEH_BOAT_ACCELERATE VEH_OAR_DRIVEN_BOAT_ACCELERATE VEH_PUSHBIKE_PEDAL_ALT VEH_FLY_THROTTLE_UP VEH_PLANE_THROTTLE_UP VEH_PASSENGER_ATTACK VEH_UNDOCK_FROM_ACCELERATE SCRIPTED_FLY_ZDOWN` |  |
| `@LS_UP` | `PARACHUTE_PITCH_UD*-1 PARACHUTE_PITCH_UP_ONLY LOCKPICK_LEFT_UD*-1 MOVE_UD*-1 MOVE_UP_ONLY SCRIPT_LEFT_AXIS_Y*-1 FRONTEND_AXIS_Y*-1 SPORTS_LEFT_AXIS_Y*-1 FRONTEND_NAV_UP GAME_MENU_STICK_UP SCRIPTED_FLY_UD*-1 MINIGAME_MOVE_UD*-1 MINIGAME_ROTATE_LEFT_STICK_Y*-1 INSPECT_UD*-1 VEH_MOVE_UD*-1 GAME_MENU_LEFT_AXIS_Y*-1 MINIGAME_FISHING_LEFT_AXIS_Y*-1 MELEE_GRAPPLE_MOVE_UP` |  |
| `@LS_DOWN` | `PARACHUTE_PITCH_UD PARACHUTE_PITCH_DOWN_ONLY LOCKPICK_LEFT_UD MOVE_UD MOVE_DOWN_ONLY SCRIPT_LEFT_AXIS_Y FRONTEND_AXIS_Y SPORTS_LEFT_AXIS_Y FRONTEND_NAV_DOWN GAME_MENU_STICK_DOWN SCRIPTED_FLY_UD MINIGAME_MOVE_UD MINIGAME_ROTATE_LEFT_STICK_Y INSPECT_UD VEH_MOVE_UD GAME_MENU_LEFT_AXIS_Y MINIGAME_FISHING_LEFT_AXIS_Y MELEE_GRAPPLE_MOVE_DOWN` |  |
| `@LS_LEFT` | `PARACHUTE_TURN_LR*-1 PARACHUTE_TURN_LEFT_ONLY LOCKPICK_LEFT_LR*-1 MOVE_LR*-1 MOVE_LEFT_ONLY SCRIPT_LEFT_AXIS_X*-1 FRONTEND_AXIS_X*-1 SPORTS_LEFT_AXIS_X*-1 FRONTEND_NAV_LEFT GAME_MENU_STICK_LEFT SCRIPTED_FLY_LR*-1 MINIGAME_MOVE_LR*-1 MINIGAME_ROTATE_LEFT_STICK_X*-1 INSPECT_LR*-1 MINIGAME_FISHING_LEFT_AXIS_X*-1 MELEE_GRAPPLE_MOVE_LEFT` |  |
| `@LS_RIGHT` | `PARACHUTE_TURN_LR PARACHUTE_TURN_RIGHT_ONLY LOCKPICK_LEFT_LR MOVE_LR MOVE_RIGHT_ONLY SCRIPT_LEFT_AXIS_X FRONTEND_AXIS_X SPORTS_LEFT_AXIS_X FRONTEND_NAV_RIGHT GAME_MENU_STICK_RIGHT SCRIPTED_FLY_LR MINIGAME_MOVE_LR MINIGAME_ROTATE_LEFT_STICK_X INSPECT_LR MINIGAME_FISHING_LEFT_AXIS_X MELEE_GRAPPLE_MOVE_RIGHT` |  |
| `@STEER_LEFT` | `LOCKPICK_LEFT_LR*-1 VEH_MOVE_LR*-1 VEH_MOVE_LEFT_ONLY VEH_CAR_TURN_LR*-1 VEH_CAR_TURN_LEFT_ONLY VEH_BOAT_TURN_LR*-1 MOVE_LR*-1 MOVE_LEFT_ONLY` |  |
| `@STEER_RIGHT` | `LOCKPICK_LEFT_LR VEH_MOVE_LR VEH_MOVE_RIGHT_ONLY VEH_CAR_TURN_LR VEH_CAR_TURN_RIGHT_ONLY VEH_BOAT_TURN_LR MOVE_LR MOVE_RIGHT_ONLY` |  |
| `@LEAN_FORWARD` | `VEH_MOVE_UD*-1 VEH_MOVE_UP_ONLY MOVE_UD*-1 MOVE_UP_ONLY` |  |
| `@LEAN_BACK` | `VEH_MOVE_UD VEH_MOVE_DOWN_ONLY MOVE_UD MOVE_DOWN_ONLY` |  |
| `@PITCH_DOWN` | `VEH_FLY_PITCH_UD*-1 VEH_FLY_PITCH_DOWN_ONLY VEH_PLANE_PITCH_UD*-1 VEH_PLANE_PITCH_DOWN_ONLY VEH_MOVE_UD*-1 MOVE_UD*-1` |  |
| `@PITCH_UP` | `VEH_FLY_PITCH_UD VEH_FLY_PITCH_UP_ONLY VEH_PLANE_PITCH_UD VEH_PLANE_PITCH_UP_ONLY VEH_MOVE_UD MOVE_UD` |  |
| `@ROLL_LEFT` | `VEH_FLY_ROLL_LR*-1 VEH_FLY_ROLL_LEFT_ONLY VEH_PLANE_ROLL_LR*-1 VEH_PLANE_ROLL_LEFT_ONLY VEH_MOVE_LR*-1 MOVE_LR*-1` |  |
| `@ROLL_RIGHT` | `VEH_FLY_ROLL_LR VEH_FLY_ROLL_RIGHT_ONLY VEH_PLANE_ROLL_LR VEH_PLANE_ROLL_RIGHT_ONLY VEH_MOVE_LR MOVE_LR` |  |
| `@ACCEPT` | `FRONTEND_ACCEPT GAME_MENU_ACCEPT FRONTEND_RDOWN SKIP_CUTSCENE` |  |
| `@BACK` | `FRONTEND_CANCEL GAME_MENU_CANCEL FRONTEND_RRIGHT CELLPHONE_CANCEL` |  |

**Coverage:** 401 binding rows and 69 configuration rows.
