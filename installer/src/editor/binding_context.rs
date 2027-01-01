//! Read-only descriptions learned from the approved Swingers Edition mapping
//! and manual tests. Never create actions, change the catalogue's native
//! names, or infer a current physical key from the R48 default.
use super::{keys::key_eq, model::Model};

/// User-facing names are evidence-backed aliases, never replacement native identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence { Project, External, HashDerived, Unresolved }

#[derive(Clone, Copy, Debug)]
pub struct ResearchedLabel {
    pub label: &'static str,
    pub evidence: Evidence,
    pub note: &'static str,
}

pub fn researched_label(name: &str) -> Option<ResearchedLabel> {
    use Evidence::*;
    let name = name.trim().to_ascii_uppercase();
    let (label, evidence, note) = match name.strip_prefix("INPUT_").unwrap_or(&name) {
        "ID_2AB" => ("Drop / put down held item", Project, "Project tests corroborate carried food/drink disposal with the native key family. Exact independent action identity is not isolated; follow the hold prompt. Not weapon drop."),
        "ID_2A5" => ("Wardrobe interaction", Project, "Wardrobe prompt identified in accepted INI research; PR #282 also observes this raw ID near door break-in. RC2 also observed this action repeatedly on E in household contexts. Neither observation proves an exclusive action identity."),
        "ID_2B6" => ("Trunk / vehicle-entry prompt", Project, "Trunk prompt identified in the accepted INI; external research also reports the same hash for the Slim Jim prompt. RC2 observed it alongside ID_2A5 in contextual E interactions; do not treat it as an exclusive trunk command."),
        "ID_2B1" => ("Dispose of held item at bin", External, "Upstream PR #214 reports this HUD action at a bin. Not separately verified in Swingers Edition; do not infer every context or change its assignment."),
        "ID_2B4" => ("Smoke cigarette (reported)", External, "PengVIn controller-watch research associates hash 0x7e29e406 with smoking; requires Swingers Edition verification."),
        "ID_2B7" => ("Trunk storage interaction (reported)", External, "SixM documentation identifies hash 0x28ca46bf as a trunk storage control. Requires Swingers Edition verification."),
        "ID_2B5" => ("Unidentified action 2B5", Unresolved, "Shares an on-foot native source with cover and other prompts. PengVIn reports that it did not trigger cigarette smoking; its actual purpose is unknown."),
        "ID_2D1" => ("Unidentified action 2D1", Unresolved, "On-foot shared native source; no verified gameplay purpose. Keep assigned until identified."),
        "ID_2A6" | "ID_2A9" | "ID_2AA" | "ID_2B0" | "ID_2B3" => ("Unidentified on-foot context action", Unresolved, "Shared native A source on foot. Its exact function is unknown; do not assume it is jump, block or a minigame action just because it shares the source."),
        "ID_2A7" => ("Unidentified on-foot context action", Unresolved, "Shared native X source on foot. Exact prompt and function remain unknown."),
        "ID_2A8" | "ID_2B8" => ("Unidentified interaction-context action", Unresolved, "Shares the native Y source on foot with contextual interactions. Exact prompt and purpose remain unknown."),
        "ID_2AC" | "ID_2B2" => ("Unidentified aim-context action", Unresolved, "Shares the native left-trigger source on foot. Exact purpose is not established; not necessarily aiming."),
        "ID_2AF" => ("Unidentified HUD-context action", Unresolved, "Shares the native View source on foot. Exact purpose is not established; not necessarily map or radar."),
        "ID_2D2" => ("Unidentified left-direction context action", Unresolved, "Shares the native left-direction source on foot; exact prompt unknown."),
        "ID_2D3" => ("Unidentified right-direction context action", Unresolved, "Shares the native right-direction source on foot; exact prompt unknown."),
        "ID_34B" => ("Weapon wheel companion (unidentified)", Unresolved, "Accepted configuration pairs it with OPEN_WHEEL_MENU. Exact independent purpose remains unverified; preserve the pair."),
        "WEAPON_SUB_ACTION" => ("Weapon secondary action (possible quick throw)", Unresolved, "Default controller guides document cover on a shoulder-button tap and quick throw while aiming on a hold. A related native INI groups this action with COVER_AIM and CONCEAL_WEAPON. Exact action identity and timing are not independently verified; retain the native route."),
        "CONTEXT_RT" => ("Context-sensitive right-trigger action", Unresolved, "Native contextual input used by scripted activities/pressure controls. Not an independent confirmed action for any one gameplay function."),
        "ID_16B" => ("Alternate next camera (hash-derived)", HashDerived, "Candidate name INPUT_NEXT_CAMERA_ALT matches both script and enum hashes at this index. Actual function is untested."),
        "ID_2B" => ("Alternate character switch (hash-derived)", HashDerived, "Candidate name INPUT_SWITCH_CHARACTER_ALT matches both script and enum hashes at this index. Actual function is untested."),
        "ID_17" => ("Radial menu special action (reported)", External, "Index and script hash 0x6333af34 match SDK name INPUT_RADIAL_MENU_SPECIAL. Actual gameplay/keyboard availability not verified."),
        "ID_CC" => ("Vehicle menu upper option (reported)", External, "Index and script hash 0x107eb417 match SDK name INPUT_VEHICLE_MENU_RUP. Actual gameplay/keyboard availability not verified."),
        "ID_CD" => ("Vehicle menu lower option (reported)", External, "Index and script hash 0x043aa3b7 match SDK name INPUT_VEHICLE_MENU_RDOWN. Actual gameplay/keyboard availability not verified."),
        "ID_CE" => ("Vehicle menu left option (reported)", External, "Index and script hash 0x83bf2f8d match SDK name INPUT_VEHICLE_MENU_RLEFT. Actual gameplay/keyboard availability not verified."),
        "ID_CF" => ("Vehicle menu right option (reported)", External, "Index and script hash 0xda1c059e match SDK name INPUT_VEHICLE_MENU_RRIGHT. Actual gameplay/keyboard availability not verified."),
        "ID_F1" => ("Helicopter aim (reported)", External, "Index and script hash 0x5dba410b match SDK name INPUT_VEH_HELI_AIM. Actual gameplay/keyboard availability not verified."),
        "ID_1FB" => ("Start action replay (reported)", External, "Index and script hash 0xd9961107 match SDK name INPUT_REPLAY_ACTION_REPLAY_START. Actual gameplay/keyboard availability not verified."),
        "ID_1FC" => ("Cancel action replay (reported)", External, "Index and script hash 0x93776cae match SDK name INPUT_REPLAY_ACTION_REPLAY_CANCEL. Actual gameplay/keyboard availability not verified."),
        "ID_1FD" => ("Start replay recording (reported)", External, "Index and script hash 0xfd28d0f4 match SDK name INPUT_REPLAY_RECORDING_START. Actual gameplay/keyboard availability not verified."),
        "ID_1FE" => ("Stop replay recording (reported)", External, "Index and script hash 0xdb16e702 match SDK name INPUT_REPLAY_RECORDING_STOP. Actual gameplay/keyboard availability not verified."),
        "ID_1FF" => ("Save replay snapshot (reported)", External, "Index and script hash 0xefec8fde match SDK name INPUT_REPLAY_SAVE_SNAPSHOT. Actual gameplay/keyboard availability not verified."),
        "ID_211" => ("Toggle interaction lock-on (reported)", External, "Index and script hash 0x2c94f83e match SDK name INPUT_INTERACT_LOCKON_TOGGLE. Actual gameplay/keyboard availability not verified."),
        "ID_212" => ("Toggle lock-on context (reported)", External, "Index and script hash 0xc8a381c5 match SDK name INPUT_INTERACT_LOCKON_CONTEXT_TOGGLE. Actual gameplay/keyboard availability not verified."),
        "ID_217" => ("Alternate positive lock-on interaction (reported)", External, "Index and script hash 0x1b52e5fd match SDK name INPUT_INTERACT_LOCKON_POS_ALTERNATE. Actual gameplay/keyboard availability not verified."),
        "ID_21B" => ("Next lock-on target (reported)", External, "Index and script hash 0x1ab89562 match SDK name INPUT_INTERACT_LOCKON_NEXT_TARGET. Actual gameplay/keyboard availability not verified."),
        "ID_21C" => ("Previous lock-on target (reported)", External, "Index and script hash 0xe0c80020 match SDK name INPUT_INTERACT_LOCKON_PREV_TARGET. Actual gameplay/keyboard availability not verified."),
        "ID_25A" => ("Loot ammunition (reported)", External, "Index and script hash 0xc23d7b9e match SDK name INPUT_LOOT_AMMO. Actual gameplay/keyboard availability not verified."),
        "ID_267" => ("Menu touch zoom factor (reported)", External, "Index and script hash 0xe7f89c38 match SDK name INPUT_FRONTEND_TOUCH_ZOOM_FACTOR. Actual gameplay/keyboard availability not verified."),
        "ID_268" => ("Menu touch zoom x (reported)", External, "Index and script hash 0x16661ad0 match SDK name INPUT_FRONTEND_TOUCH_ZOOM_X. Actual gameplay/keyboard availability not verified."),
        "ID_269" => ("Menu touch zoom y (reported)", External, "Index and script hash 0x253db87f match SDK name INPUT_FRONTEND_TOUCH_ZOOM_Y. Actual gameplay/keyboard availability not verified."),
        "ID_26A" => ("Menu touch drag x (reported)", External, "Index and script hash 0xec93548e match SDK name INPUT_FRONTEND_TOUCH_DRAG_X. Actual gameplay/keyboard availability not verified."),
        "ID_26B" => ("Menu touch drag y (reported)", External, "Index and script hash 0x9ac130eb match SDK name INPUT_FRONTEND_TOUCH_DRAG_Y. Actual gameplay/keyboard availability not verified."),
        "ID_26C" => ("Menu touch tap x (reported)", External, "Index and script hash 0xc10e180a match SDK name INPUT_FRONTEND_TOUCH_TAP_X. Actual gameplay/keyboard availability not verified."),
        "ID_26D" => ("Menu touch tap y (reported)", External, "Index and script hash 0xcf4b3484 match SDK name INPUT_FRONTEND_TOUCH_TAP_Y. Actual gameplay/keyboard availability not verified."),
        "ID_26E" => ("Menu touch double tap x (reported)", External, "Index and script hash 0x1661fab0 match SDK name INPUT_FRONTEND_TOUCH_DOUBLE_TAP_X. Actual gameplay/keyboard availability not verified."),
        "ID_26F" => ("Menu touch double tap y (reported)", External, "Index and script hash 0x96e87bbf match SDK name INPUT_FRONTEND_TOUCH_DOUBLE_TAP_Y. Actual gameplay/keyboard availability not verified."),
        "ID_270" => ("Menu touch hold x (reported)", External, "Index and script hash 0x0ff17f1d match SDK name INPUT_FRONTEND_TOUCH_HOLD_X. Actual gameplay/keyboard availability not verified."),
        "ID_271" => ("Menu touch hold y (reported)", External, "Index and script hash 0x398ed257 match SDK name INPUT_FRONTEND_TOUCH_HOLD_Y. Actual gameplay/keyboard availability not verified."),
        "ID_272" => ("Menu touch swipe up x (reported)", External, "Index and script hash 0x0b71d439 match SDK name INPUT_FRONTEND_TOUCH_SWIPE_UP_X. Actual gameplay/keyboard availability not verified."),
        "ID_273" => ("Menu touch swipe up y (reported)", External, "Index and script hash 0x19ca70ea match SDK name INPUT_FRONTEND_TOUCH_SWIPE_UP_Y. Actual gameplay/keyboard availability not verified."),
        "ID_274" => ("Menu touch swipe down x (reported)", External, "Index and script hash 0xe3b30955 match SDK name INPUT_FRONTEND_TOUCH_SWIPE_DOWN_X. Actual gameplay/keyboard availability not verified."),
        "ID_275" => ("Menu touch swipe down y (reported)", External, "Index and script hash 0xbdff3dea match SDK name INPUT_FRONTEND_TOUCH_SWIPE_DOWN_Y. Actual gameplay/keyboard availability not verified."),
        "ID_276" => ("Menu touch swipe left x (reported)", External, "Index and script hash 0x2545b0de match SDK name INPUT_FRONTEND_TOUCH_SWIPE_LEFT_X. Actual gameplay/keyboard availability not verified."),
        "ID_277" => ("Menu touch swipe left y (reported)", External, "Index and script hash 0xd43d0ece match SDK name INPUT_FRONTEND_TOUCH_SWIPE_LEFT_Y. Actual gameplay/keyboard availability not verified."),
        "ID_278" => ("Menu touch swipe right x (reported)", External, "Index and script hash 0xeab68397 match SDK name INPUT_FRONTEND_TOUCH_SWIPE_RIGHT_X. Actual gameplay/keyboard availability not verified."),
        "ID_279" => ("Menu touch swipe right y (reported)", External, "Index and script hash 0x675b7ce3 match SDK name INPUT_FRONTEND_TOUCH_SWIPE_RIGHT_Y. Actual gameplay/keyboard availability not verified."),
        "ID_27E" => ("Quit multiplayer race (reported)", External, "Index and script hash 0x5184d4de match SDK name INPUT_MULTIPLAYER_RACE_QUIT. Actual gameplay/keyboard availability not verified."),
        "ID_2E3" => ("Show HUD controls (reported)", External, "Index and script hash 0x4a0a61b0 match SDK name INPUT_HUD_SHOW_CONTROLS. Actual gameplay/keyboard availability not verified."),
        _ => return None,
    };
    Some(ResearchedLabel { label, evidence, note })
}

/// The externally named but unconfigured IDs are searchable references, not
/// newly enabled actions. The raw table and selectable catalogue stay frozen.
pub fn research_references(query: &str) -> Vec<(&'static str, ResearchedLabel)> {
    const IDS: &[&str] = &["ID_16B", "ID_2B", "ID_17", "ID_CC", "ID_CD", "ID_CE", "ID_CF", "ID_F1", "ID_1FB", "ID_1FC", "ID_1FD", "ID_1FE", "ID_1FF", "ID_211", "ID_212", "ID_217", "ID_21B", "ID_21C", "ID_25A", "ID_267", "ID_268", "ID_269", "ID_26A", "ID_26B", "ID_26C", "ID_26D", "ID_26E", "ID_26F", "ID_270", "ID_271", "ID_272", "ID_273", "ID_274", "ID_275", "ID_276", "ID_277", "ID_278", "ID_279", "ID_27E", "ID_2E3"];
    if query.trim().is_empty() { return Vec::new(); }
    IDS.iter().filter_map(|&id| researched_label(id).map(|info| (id, info)))
        .filter(|(id, info)| matches_query(&format!("{id} {} {}", info.label, info.note), query))
        .collect()
}

pub fn action_note(name: &str) -> Option<&'static str> {
    if let Some(info) = researched_label(name) { return Some(info.note); }
    let name = name.trim().to_ascii_uppercase();
    Some(match name.strip_prefix("INPUT_").unwrap_or(&name) {
        "CONCEAL_WEAPON" => "Contextual weapon concealment. Gameplay guides document automatic vehicle holstering and concealed holstered sidearms, but not a separate conceal button. Longarms can remain visible. Exact native action behavior unverified; retain its existing assignment.",
        "COVER_AIM" => "Contextual cover aiming. Default controls separate cover entry from aiming in cover. Likely related to the cover family, but independent native behavior is unverified; retain its existing assignment.",
        "COVER" => "Default controller shoulder-button tap enters or leaves cover. While aiming a sustained press may perform quick throw; exact native companion action remains unverified.",
        "VEH_GRAPPLING_HOOK" | "VEH_TOGGLE_HOOK_ATTACH" => "Tow/hook equipment context. External guides document hook release with the right direction even while driving; automatic attachment on contact is also reported. Which individual native ID owns release is unverified. Keep the related pair until isolated.",
        "VEH_TRAIN_DECOUPLE" => "Train coupling context; normally mutually exclusive with driving an ordinary road vehicle. Native availability unverified.",
        "VEH_SHUFFLE" => "Potential vehicle seat shuffle; exact trigger and eligibility unverified. Character switching and passenger commands have separate documented controller combinations; do not equate them with this native ID.",
        "VEH_TOGGLE_EXTERIOR" => "Contextual vehicle exterior action; exact equipment and prompt unverified. Vehicle menu lights/windows/roof actions are documented; this ID is not uniquely identified.",
        "VEH_DRIVE_ASSIST" => "Potential vehicle driving assistance; do not equate this ID with VEH_AUTODRIVE_TOGGLE. Documented Auto Drive uses a cinematic view and dedicated prompt. Exact native behavior unverified.",
        "VEH_AUTODRIVE_TOGGLE" => "Documented Auto Drive uses the cinematic camera and an enable/disable prompt, usually hold Circle/B. Exact native mapping unverified; ordinary duck and Auto Drive may be context separated.",
        "VEH_JUMP" | "VEH_TRAVERSAL" | "VEH_DROP_PROJECTILE" => "Specialized vehicle action; not ordinary handbrake or bicycle jump. Exact eligible vehicles and simultaneous handbrake availability unverified.",
        "VEH_HANDBRAKE" | "VEH_HANDBRAKE_ALT" => "Land vehicle handbrake family. Do not classify bicycle jump, helicopter strafe or boat sprint as ordinary road-car conflicts; specialized vehicle co-availability remains unverified.",
        "VEHICLE_MELEE" => "External in-game Help describes vehicle door strikes in cars and kicks on bikes/scooters. Separate vehicle classes; exact eligibility for callout, transition and window prompts remains unverified.",
        "VEHICLE_CALLOUT" | "VEH_TRANSITION" | "VEH_SMASH_WINDOW" => "Distinct vehicle interaction prompts; precise activation conditions unverified. Do not group solely because they share a native key with vehicle melee.",
        "VEH_QUICK_ABILITY_TAP" | "VEH_QUICK_ABILITY_HOLD" | "VEH_QUICK_ABILITY_HOLD_DELAYED" | "VEH_QUICK_ABILITY_HOLD_TRIGGER" => "Vehicle quick-ability timing family. Controller guides document horn and nitrous sharing a stick button; nitrous has press/hold modes on equipped vehicles. Exact native member or duplication with CAR_BOOST remains unverified.",
        "VEH_CAR_BOOST" => "Dedicated native car boost; distinct from horn assignment. Nitrous is documented for equipped cars and motorcycles; relationship to the native quick-ability family remains unverified.",
        "PHONE" | "PHONE_RESPOND" | "PHONE_CAMERA_TAP" => "Phone context. Default direction tap opens phone and hold opens WAiNK; scope directions apply while aiming. An open phone or incoming notification can coexist with a gameplay state; preserve phone input ownership.",
        "TOGGLE_WEAPON_SCOPE" => "Weapon-specific scope/view action; default aiming controls include scope directions and right-stick-click view/throw-path. Exact native toggle semantics unverified.",
        "SELECT_RADAR_MODE" | "MAINTAIN_RADAR_MODE" | "REVEAL_HUD" => "Radar/quick-navigation family; default direction tap shows HUD or minimap, hold opens quick navigation. Preserve timing; investigate drop/other prompt only if it is simultaneously available.",
        "QUICK_SWAP_WEAPON" => "Default controller quick swap while aiming, on the same button as ordinary vehicle interaction. A nearby entry prompt while aiming is a conditional edge case; not a general remap requirement.",
        "ENTER" => "Default controller interact/vehicle entry, generally outside firearm aim; quick swap uses the same original button in the aiming context.",
        "PICKUP" => "Ground weapon pickup uses a nearby prompt according to control guides; distinguish from NPC reply, loot and carrying. Concurrent reachable prompts remain possible but unverified.",
        "LOOT" | "LOOT2" | "LOOT3" | "PICKUP_CARRIABLE" | "PICKUP_CARRIABLE2" | "REVIVE" => "Prompt-driven interaction family, not equivalent to all NPC greetings. Preserve contextual guards and unrelated native members.",
        "OPEN_VEHICLE_TRUNK_MENU" => "Trunk storage/loadout requires nearby vehicle interaction according to guides; normal holster tap and loadout hold are separate. Exact native ownership unverified.",
        "DROP_AMMO" => "Contextual ammunition drop; not ordinary crouch, and exact availability/gesture is unverified. Preserve until reproduced.",
        "ITEM_HAND_SWAP" | "QUICK_USE_ITEM" | "QUICK_USE_ITEM_ALT" => "Item-specific native actions. Exact item/prompt and timing unverified; not ordinary radio or indicator actions.",
        "SHOW_SWITCH_CHARACTER" => "Hold the native right-direction input to open the partner/character menu; the separate SWITCH_CHARACTER action selects/switches character where available. User reports this hold menu also on the direction used for the right vehicle indicator. Preserve menu access and native timing independently of towing equipment.",
        "SWITCH_CHARACTER" => "Character switching action distinct from opening the partner/character menu. Default controller uses held right direction plus the right shoulder button; the custom physical selection key can differ. Character and partner menus may remain available in vehicles, so do not assume an on-foot-only context.",
        "TAG_TARGET" => "External in-game Help reports tagging a focused target when its prompt appears. Not a normal character-switch action; context can require aim/focus.",
        "STUNT_JUMP_RETRY" | "STUNT_JUMP_AUTO_START" => "Stunt-jump activity inputs. Exact eligibility and timing unverified; potential conflict with boost only if stunt action is available while accelerating.",
        "VEHICLE_RESET" => "Likely scenario-specific vehicle reset. Native availability not established during ordinary driving or map opening.",
        "AMBIENT_INSPECT" | "PING_SP" | "CONSUMABLE_INFO_CARD" => "Separate native inspection, ping and consumable-information contexts; exact simultaneous availability unverified. Preserve current assignments pending concrete conflict.",
        "OPEN_EMOTE_WHEEL" => "Open the emote wheel in the applicable social context.",
        "INTERACT_LOCKON_TARGET_INFO" => "Show information about a focused target; distinct from starting lock-on.",
        "INTERACT_LOCKON_STUDY_BINOCULARS" => "Study or scan a target through binoculars; separate from normal cover.",
        "TOGGLE_HAND_HOLD" => "Toggle hand holding when offered by the social interaction prompt. Upstream PR #214 reports this can conflict with melee without prompt ownership.",
        "VIEWFINDER_TAKE_PHOTO" => "Capture a photo in the viewfinder context; unrelated to firing a gun.",
        "INSPECT_ZOOM" | "ITEM_INSPECT_ZOOM" | "AMBIENT_INFO_INSPECT_ZOOM" => "Zoom in the respective inspection context; distinct from firearm and melee attack.",
        "ATTACK" => "Fire with a firearm; also used by native contextual attacks and carried-item throws. Door kick / break-in has an external exact hold-action report; our existing door mappings are unchanged pending weapon-specific verification.",
        "SHOVE" => "Shared contextual attack or shove, not a unique door-kick identifier. The proposed dedicated melee-equipped door-kick remap is deferred.",
        "CONTEXT_X" => "Native X-family context prompt; may be requested by a scripted interaction. When an empty-hand native activity owns the triggers, the exact prompt preserves this key instead of fine aim. Not a uniquely identified TV power or door-kick action.",
        "SCRIPT_PAD_LEFT" | "SCRIPT_PAD_RIGHT" | "SCRIPT_PAD_UP" | "SCRIPT_PAD_DOWN" => "Native scripted direction, distinct from phone, radio and radar. RC5 controller/KBM dumps establish a shared active scripted mapper context; the four native directions bypass radio/phone/radar only in that verified signature. Specific TV channel/volume semantics remain unverified.",
        "DYNAMIC_SCENARIO" => "Native scenario action (0x07A), read in several RC2 controller and KBM household contexts. Does not prove a specific couch, chair or Lucia interaction.",
        "CONTEXT_RT" => "Native contextual right-trigger action. RC4 recent-read hypothesis did not resolve standing television; not a confirmed TV action.",
        "SCRIPT_RS" => "Native scripted right-stick-click context, possible TV close-up or inspection. Exact prompt required; television behavior unverified.",
        "SCRIPT_RLEFT" => "Native scripted X-family context; may be an activity option, not a unique television power control. Exact prompt required.",
        "MELEE_ATTACK" | "MELEE_ATTACK_LIGHT" => "Light melee with an empty hand or equipped melee weapon. The native melee alias is shared with heavy, combo and grapple attacks; check the conditional layers before moving it.",
        "MELEE_ATTACK_HOLD_ON" => "Native held melee attack, index 0x134. Upstream PR #282 reports a standalone door kick / breakable-door prompt and isolated hold pulse. Not exclusive to doors; current Trukey mappings unchanged.",
        "MELEE_ATTACK_HEAVY" => "Heavy melee uses the shared native attack family with different timing. Keep the light/heavy timing routes separate.",
        "MELEE_ATTACK_COMBO" => "Alternating light and heavy melee chains; preserve both timing routes.",
        "MELEE_GRAPPLE" | "MELEE_GRAPPLE_HOLD_ON" | "MELEE_GRAPPLE_AUTO_GRAB" | "MELEE_FIRE" | "MELEE_FIRE_HOLD_ON" => "Grapple initiation is context-dependent: empty hand and applicable lock-on/combat state. The same physical key may have a different function with a weapon equipped.",
        "MELEE_GRAPPLE_RELEASE" => "Release an active grapple on a new deliberate press; not an initiation or weapon-strike action.",
        "MELEE_GRAPPLE_ATTACK" | "MELEE_GRAPPLE_ATTACK_LIGHT" | "MELEE_GRAPPLE_ATTACK_HEAVY" | "MELEE_GRAPPLE_ATTACK_HOLD_ON" => "Active grapple strike family. Light and heavy are timed routes, not ordinary free-standing attacks.",
        "MELEE_GRAPPLE_MOVE_UP" | "MELEE_GRAPPLE_MOVE_DOWN" | "MELEE_GRAPPLE_MOVE_LEFT" | "MELEE_GRAPPLE_MOVE_RIGHT" => "Directional movement while grappling follows the movement groups. A dedicated grapple-turn mapping remains unverified.",
        "MELEE_BLOCK" | "MELEE_COUNTER" => "Melee defense: tap for dodge, hold for block; counter when the native context permits it. Verified in locked-on combat.",
        "MELEE_STRAFE" | "INTERACT_LOCKON" => "NPC lock-on and melee strafe, distinct from firearm/throwable aiming. Preserve the equipped-hand context.",
        "AIM" => "Native firearm aim or explicitly owned throw aim. Melee lock-on uses its own contextual route.",
        "ACCURATE_AIM" => "Fine-aim toggle for a firearm while aiming. Resets when releasing aim or changing weapons; reflex-sight and iron-sight behavior tested.",
        "SWITCH_SHOULDER" => "Shoulder switch while aiming; the same physical key can operate vehicle lights in a different state.",
        "THROW_CANCEL" => "Native throw cancellation/drop when the item and aim context permit it. For the precision-throw route, release aim before cancellation as described in the configured layer.",
        "THROWABLE_INCREASE_THROW_SPEED" | "THROWABLE_DECREASE_THROW_SPEED" => "Native throwable speed/aim controls; not the ordinary melee timing family.",
        "DROP_WEAPON" => "Weapon drop prompt, distinct from put-down for a carried food/drink/object. Documented loadout drop actions do not establish this native ID is active in ordinary armed walking; verify only with an actual drop prompt.",
        "RELOAD" => "Firearm reload; the native key can also carry the contextual throw-cancel function.",
        "VEH_HEADLIGHT_NEXT" => "Vehicle headlight mode cycle, independent of the aiming shoulder-switch context.",
        "VEH_INDICATOR_LEFT" | "VEH_INDICATOR_RIGHT" => "Left/right vehicle indicators; documented controller direction taps. Separate from on-foot controls. A road towing vehicle can also use the right direction to release a tow hook while moving; a genuine potential shared-state conflict if both actions are active.",
        "FRONTEND_CANCEL" | "GAME_MENU_CANCEL" => "Back/cancel in the game's menus. The VISE overlay separately uses its configured toggle and Backspace navigation/recovery.",
        "SURRENDER" => "Surrender in an applicable social or law interaction; no claim that the key starts surrender in ordinary gameplay.",
        "INTERACT_MIDDLE_FINGER" => "Contextual rude gesture when offered; separate from normal armed attack.",
        "SPORTS_ALTERNATE_ATTACK" => "Alternate attack in an activity or sport; not the general light or heavy melee command.",
        "SCRIPTED_FLY_ZDOWN" => "Scripted vertical descent in a flying activity; not ordinary aircraft throttle.",
        "DANCE" => "Dance when an activity prompt owns the input; avoid carrying this press into combat. RC2 observed extensive DANCE reads during a native Mouse1 activity. RC3 tests only a single exact prompt; no confirmed television identity.",
        "DANCE_MOVE_B" => "Dance move B in a prompted dance activity; not the firearm trigger outside that activity.",
        "TOGGLE_HOLSTER" => "Default controller tap draws/holsters; holding opens the loadout. Vehicle holster behavior can be automatic or manual. PR #283 reports camera flash interference; retain prompt and timing boundaries.",
        "SNIPER_ZOOM" => "Scope or binocular zoom; other native zoom actions may depend on the equipped sight. JF v1.5.0 reports removing competing movement inputs.",
        "SNIPER_ZOOM_IN_ONLY" => "Scope zoom in when native zoom is available; keep normal walking and mouse aiming independent.",
        "SNIPER_ZOOM_OUT_ONLY" => "Scope zoom out when native zoom is available; preserve ordinary movement outside scope view.",
        "CONTEXT_LT" => "Scripted left-trigger prompt, e.g. activity interaction or held contextual viewing. Not proof of a unique television control.",
        "SCRIPT_LT" => "Scripted left-trigger action. RC4 mapper snapshots confirm Mouse2 and controller LT in the exclusive script context; RC5 tests the native route.",
        "SCRIPT_RT" => "Scripted right-trigger action. RC4 native mapper snapshots confirm Mouse1 and controller RT in the exclusive script context; RC5 tests the native route. Not ordinary firearm fire or a uniquely identified TV action.",
        "WEAPON_SPECIAL" | "WEAPON_SPECIAL_TWO" | "WEAPON_SPECIAL_THREE" => "Weapon-specific contextual interaction; do not assume identical behavior across weapons or that a phone or menu direction consumes it. Exact weapon and prompt requirements are unverified.",
        _ => return None,
    })
}

/// A name and explanation for explicit, runtime-selected conditional layers.
/// These are reference descriptions, not a claim that a layer is active now.
#[derive(Clone, Copy)]
pub struct Scope {
    pub section: &'static str,
    pub label: &'static str,
    pub explanation: &'static str,
}
const SCOPES: &[Scope] = &[
    Scope { section: "melee_combat", label: "Contextual melee and grapple", explanation: "Confirmed melee combat; shared aliases and independent grapple route." },
    Scope { section: "melee_native", label: "Native melee", explanation: "Native melee input in eligible combat." },
    Scope { section: "combat_intent", label: "Combat intent", explanation: "Separates combat intent from aim and other interactions." },
    Scope { section: "combat_lockon", label: "Melee lock-on", explanation: "Engaged melee lock-on, not firearm precision aim." },
    Scope { section: "melee_defense", label: "Melee defense", explanation: "Contextual block, dodge and counter." },
    Scope { section: "melee_timing", label: "Timed melee attacks", explanation: "Light and heavy use shared native attack aliases with different durations." },
    Scope { section: "unarmed_timing", label: "Unarmed attack timing", explanation: "Light/heavy attacks for an empty hand." },
    Scope { section: "unarmed_defense", label: "Unarmed defense", explanation: "Block and dodge while unarmed." },
    Scope { section: "unarmed_adaptive", label: "Adaptive unarmed attack", explanation: "Runtime-managed timing for unarmed attacks." },
    Scope { section: "unarmed_native_defense", label: "Native unarmed defense", explanation: "Runtime-selected native guard and defense inputs." },
    Scope { section: "dual_melee", label: "Dual-use melee weapon", explanation: "Attack routes for a known weapon that can also be thrown." },
    Scope { section: "context_attack", label: "Native contextual attack", explanation: "Shared attack/shove prompt guard. Not a verified door-specific route." },
    Scope { section: "armed_melee", label: "Melee weapon in hand", explanation: "Prevents empty-hand grapple fallback on equipped melee weapons." },
    Scope { section: "grapple_active", label: "Active grapple", explanation: "Actions while already grappling." },
    Scope { section: "grapple_timing", label: "Grapple strikes and release", explanation: "Timed strikes and deliberate new-press release." },
    Scope { section: "grapple_native", label: "Native grapple attacks", explanation: "Native attack family in a confirmed grapple." },
    Scope { section: "grapple_press", label: "Grapple initiation", explanation: "Press owned by the empty-hand initiation context." },
    Scope { section: "grapple_press_cancelled", label: "Cancelled grapple press", explanation: "Blocks a held key from becoming a new action after its context changes." },
    Scope { section: "grapple_active_lockon", label: "Locked-on grapple", explanation: "Explicit grapple initiation while locked on." },
    Scope { section: "grapple_shared_x", label: "Shared grapple attack alias", explanation: "Runtime-managed native attack routing during grapple." },
    Scope { section: "firearm_aim", label: "Firearm aiming", explanation: "Confirmed firearm aim and fine-aim context." },
    Scope { section: "firearm_strike", label: "Firearm strike", explanation: "Native gun strike rather than empty-hand grapple." },
    Scope { section: "throw_target", label: "Targeted throw", explanation: "Aim context for an eligible throwable." },
    Scope { section: "carried_aim", label: "Carried-item aim", explanation: "Positive carried-item evidence, not a melee weapon." },
    Scope { section: "aim_throw", label: "Throw aiming", explanation: "Runtime-selected throw aim layer." },
    Scope { section: "throw_release", label: "Throw release guard", explanation: "Prevents the same held key from becoming a grapple after a throw." },
    Scope { section: "release_throw_ready", label: "Precision throw ready", explanation: "Only eligible aimed throwable items enter the release-throw route." },
    Scope { section: "release_throw_hold", label: "Precision throw held", explanation: "Hold to aim; release to execute only in the owned throw session." },
    Scope { section: "r26_throw_recovery", label: "Throw recovery", explanation: "Keeps recovery input separate until the throw session ends." },
    Scope { section: "r27_weapon_attack", label: "Equipped melee weapon attacks", explanation: "Native timed light/heavy pulses; preserve both when remapping." },
    Scope { section: "r27_weapon_lock", label: "Equipped weapon lock-on", explanation: "Native melee strafe instead of throw aim." },
    Scope { section: "r28_armed_neutral", label: "Armed neutral lock-on", explanation: "NPC focus and strafe without starting a precision throw." },
    Scope { section: "r28_armed_defense", label: "Armed melee defense", explanation: "Equipped-weapon block and dodge route." },
    Scope { section: "r28_dedicated", label: "Dedicated throwable", explanation: "Native action for an explicitly identified grenade." },
    Scope { section: "r28_dedicated_aim", label: "Dedicated throwable aim", explanation: "Native aiming for an identified dedicated throwable." },
    Scope { section: "r31_activity_native", label: "Native activity controls", explanation: "A known activity can own the native trigger input." },
    Scope { section: "r31_activity_cancelled", label: "Cancelled activity press", explanation: "Prevents an owned activity press from changing function mid-press." },
    Scope { section: "r31_carried_native", label: "Native carried-object controls", explanation: "Positive carried-object evidence retains native aim and attack." },
    Scope { section: "r31_native_default", label: "Unknown held item", explanation: "Conservative native fallback; no guessed melee or throw state." },
    Scope { section: "r32_activity_triggers", label: "Paired activity triggers", explanation: "Native paired trigger actions for recognized activities." },
    Scope { section: "r32_armed_defense", label: "Native armed defense", explanation: "Single native lock-on, strafe and defense route." },
    Scope { section: "r55_activity_x", label: "Scripted context action", explanation: "Fresh native CONTEXT_X prompt dispatches only that action in an owned empty-hand native activity." },
    Scope { section: "r55_activity_x_cancelled", label: "Context action recovery", explanation: "Does not switch a held context press to fine aim when leaving the activity." },
    Scope { section: "r55_activity_navigation", label: "Scripted navigation", explanation: "Fresh native SCRIPT_PAD_LEFT prompt dispatches only that direction without opening the radio layer." },
    Scope { section: "r55_activity_navigation_cancelled", label: "Scripted navigation recovery", explanation: "Waits for release before reopening world radio." },
    Scope { section: "r55_activity_option", label: "Scripted option action", explanation: "Exact SCRIPT_RLEFT prompt only; isolated from shared gameplay bindings." },
    Scope { section: "r55_activity_option_cancelled", label: "Scripted option action recovery", explanation: "Suppresses the held key until release when the activity ends." },
    Scope { section: "r55_activity_view", label: "Scripted view action", explanation: "Exact SCRIPT_RS prompt only; isolated from shared gameplay bindings." },
    Scope { section: "r55_activity_view_cancelled", label: "Scripted view action recovery", explanation: "Suppresses the held key until release when the activity ends." },
    Scope { section: "r55_activity_down", label: "Scripted down navigation", explanation: "Exact SCRIPT_PAD_DOWN prompt only; isolated from shared gameplay bindings." },
    Scope { section: "r55_activity_down_cancelled", label: "Scripted down navigation recovery", explanation: "Suppresses the held key until release when the activity ends." },
    Scope { section: "r55_activity_up", label: "Scripted up navigation", explanation: "Exact SCRIPT_PAD_UP prompt only; isolated from shared gameplay bindings." },
    Scope { section: "r55_activity_up_cancelled", label: "Scripted up navigation recovery", explanation: "Suppresses the held key until release when the activity ends." },
    Scope { section: "r55_activity_right", label: "Scripted right navigation", explanation: "Exact SCRIPT_PAD_RIGHT prompt only; isolated from shared gameplay bindings." },
    Scope { section: "r55_activity_right_cancelled", label: "Scripted right navigation recovery", explanation: "Suppresses the held key until release when the activity ends." },
    Scope { section: "r56_firearm_strike_aim", label: "Aimed firearm strike support", explanation: "Runtime-managed contextual LT added only with a confirmed firearm, aim, and held strike. Preserve the native aim key." },
    Scope { section: "r56_activity_context_rt", label: "Exact contextual RT", explanation: "Candidate route for a single unambiguous native prompt in neutral, empty-hand activity." },
    Scope { section: "r56_activity_context_rt_cancelled", label: "Contextual RT recovery", explanation: "Suppresses the held activity key until release." },
    Scope { section: "r56_activity_script_rt", label: "Exact scripted RT", explanation: "Candidate isolated scripted trigger when its exact prompt is visible." },
    Scope { section: "r56_activity_script_rt_cancelled", label: "Scripted RT recovery", explanation: "Suppresses the held activity key until release." },
    Scope { section: "r56_activity_dance", label: "Exact DANCE prompt", explanation: "Candidate isolated DANCE action; RC2 reads do not prove it is a television action." },
    Scope { section: "r56_activity_dance_cancelled", label: "Dance activity recovery", explanation: "Suppresses the held activity key until release." },
    Scope { section: "r57_firearm_strike_aim", label: "Aimed firearm strike isolation", explanation: "Historical RC4 experiment, inactive in RC5: both physical controller and KBM aimed strikes failed. Unaimed strike remains available." },
    Scope { section: "r57_activity_direction", label: "Script direction without radio", explanation: "Historical RC4 read-based experiment, inactive in RC5. It never activated in the submitted RC4 traces." },
    Scope { section: "r58_script_activity", label: "Exclusive scripted triggers and directions", explanation: "RC5: all six native script mappings must be active under one validated owner with combat inactive. Native mouse and arrow sources take priority over combat and radio; held inputs wait for release on context loss." },
    Scope { section: "r57_diagnostic_capture", label: "Continuous automatic diagnostics", explanation: "Startup and rolling input timelines, native dumps and name scan; no diagnostic key required." },
    Scope { section: "r56_diagnostic_capture", label: "Diagnostic comparison capture", explanation: "Enables bounded automatic diagnostic clips when the input device changes." },
];

pub fn scope(section: &str) -> Option<&'static Scope> {
    SCOPES.iter().find(|s| s.section == section)
}

pub struct KeyRoute<'a> {
    pub scope: &'static Scope,
    pub value: &'a str,
}

/// Read actual parsed INI lines so remapped keys and intentionally empty
/// overrides are reflected rather than displaying stale defaults.
pub fn routes_for_key<'a>(model: &'a Model, key: &str) -> Vec<KeyRoute<'a>> {
    let mut routes = Vec::new();
    for scope in SCOPES {
        if let Some(section) = model.section(scope.section) {
            for bind in section.binds.iter().filter(|b| key_eq(&b.key, key)) {
                routes.push(KeyRoute { scope, value: &bind.value });
            }
        }
    }
    routes
}

/// Match all query words without requiring a raw INI identifier.
pub fn matches_query(text: &str, query: &str) -> bool {
    let text = text.to_ascii_lowercase();
    query.split_whitespace().all(|word| text.contains(&word.to_ascii_lowercase()))
}

/// Presentation-only description of one configured route. Never reinterpret aliases
/// as real physical user keys, and retain the original expression in the UI.
pub fn route_description(value: &str) -> String {
    if value.trim().is_empty() {
        return "Blocked in this context (explicit empty override)".into();
    }
    value.split_whitespace().map(|word| {
        let target = super::model::strip_timing(word);
        let timing = if word == target { String::new() } else {
            format!("{} — ", word[..word.len() - target.len()].trim_end_matches(':'))
        };
        let label = if let Some(alias) = target.strip_prefix("key:") {
            format!("Native key route: {alias}")
        } else if let Some(action) = super::model::action_of(word) {
            super::actions::label_of(&action).map(str::to_owned)
                .unwrap_or_else(|| format!("Unverified action: {action}"))
        } else {
            format!("Configured route: {target}")
        };
        format!("{timing}{label}")
    }).collect::<Vec<_>>().join("; ")
}

/// Contextual search follows current INI assignments rather than stock keys.
pub fn key_matches_context(model: &Model, key: &str, query: &str) -> bool {
    routes_for_key(model, key).iter().any(|route| {
        let description = route_description(route.value);
        matches_query(&format!("{key} {} {} {} {} {description}", route.scope.section,
            route.scope.label, route.scope.explanation, route.value), query)
    })
}

/// Families describe related native mechanisms, not permission to move every
/// member. Multiple physical routes can use one family with different timing.
pub struct FunctionFamily {
    pub label: &'static str,
    pub members: &'static [&'static str],
    pub guidance: &'static str,
}
const FAMILIES: &[FunctionFamily] = &[
    FunctionFamily { label: "Fire / draw weapon", members: &["ATTACK", "DRAW_WEAPON"], guidance: "The accepted native pair handles firing and drawing. Check separate throw, inspection and activity routes before moving it." },
    FunctionFamily { label: "Melee and grapple strike inputs", members: &["MELEE_ATTACK", "MELEE_ATTACK_HOLD_ON", "MELEE_ATTACK_LIGHT", "MELEE_ATTACK_HEAVY", "MELEE_ATTACK_COMBO", "MELEE_GRAPPLE_ATTACK", "MELEE_GRAPPLE_ATTACK_HOLD_ON", "MELEE_GRAPPLE_ATTACK_LIGHT", "MELEE_GRAPPLE_ATTACK_HEAVY"], guidance: "Light and heavy use different physical timing routes to the shared native family. Firearm strikes may share it too. Do not move the whole alias or combine light with heavy." },
    FunctionFamily { label: "Initiate grapple", members: &["MELEE_FIRE", "MELEE_FIRE_HOLD_ON", "MELEE_GRAPPLE", "MELEE_GRAPPLE_HOLD_ON", "MELEE_GRAPPLE_AUTO_GRAB"], guidance: "Keep initiation separate from grapple release and firearm strikes; preserve cancelled-press guards." },
    FunctionFamily { label: "Block / dodge / counter", members: &["MELEE_BLOCK", "MELEE_COUNTER"], guidance: "Shared defense mechanism; retain tap/hold behavior and separate jump and contextual interactions." },
    FunctionFamily { label: "Weapon wheel", members: &["OPEN_WHEEL_MENU", "ID_34B"], guidance: "Stock native pair plus the wheel-opening route. Preserve the unidentified companion; the tab-navigation alias can serve menus too." },
    FunctionFamily { label: "Focus ability", members: &["SPECIAL_ABILITY", "SPECIAL_ABILITY_ACTION"], guidance: "The accepted configuration deliberately uses two distinct native sources for SPECIAL_ABILITY plus a separate action. Preserve that topology, not duplicate physical assignments." },
    FunctionFamily { label: "Aim / lock-on routing", members: &["AIM", "INTERACT_LOCKON", "MELEE_STRAFE"], guidance: "Separate firearm aim, social focus and melee strafe; inspect the state-specific combinations before remapping." },
];

#[derive(Debug, PartialEq, Eq)]
pub struct FamilyRoute {
    pub section: String,
    pub key: String,
    pub expression: String,
}
pub struct FamilyPreview {
    pub family: &'static FunctionFamily,
    pub routes: Vec<FamilyRoute>,
}

/// Return source lines for a related family when the selected physical key (or
/// native source) participates. Use only current INI values, never fixed F-key
/// addresses. Aliases of a shared native source are shown even if unrelated
/// actions also occur on that line; this is a dependency review, not an edit.
pub fn family_previews(model: &Model, key: &str) -> Vec<FamilyPreview> {
    use super::model::{action_of, alias_target};
    let mut out = Vec::new();
    for family in FAMILIES {
        let member = |word: &str| action_of(word).is_some_and(|action| family.members.contains(&action.as_str()));
        let native: Vec<_> = model.native.iter().filter(|n| n.words.iter().any(|w| member(w))).collect();
        let mut routes: Vec<FamilyRoute> = native.iter().map(|n| FamilyRoute {
            section: format!("native / {}", n.ctx), key: n.key.clone(), expression: n.words.join(" "),
        }).collect();
        for section in &model.sections {
            for bind in &section.binds {
                let words = model.expand_words(&bind.words);
                if words.iter().any(|word| member(word) || alias_target(word).is_some_and(|target| native.iter().any(|n| key_eq(&n.key, &target)))) {
                    routes.push(FamilyRoute { section: section.name.clone(), key: bind.key.clone(), expression: bind.value.clone() });
                }
            }
        }
        if routes.iter().any(|route| key_eq(&route.key, key)) {
            out.push(FamilyPreview { family, routes });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{actions, doc::Doc};

    #[test]
    fn contextual_overlap_research_keeps_uncertain_native_identity() {
        let secondary = researched_label("INPUT_WEAPON_SUB_ACTION").unwrap();
        assert_eq!(secondary.evidence, Evidence::Unresolved);
        assert!(secondary.note.contains("not independently verified"));
        assert!(action_note("CONCEAL_WEAPON").unwrap().contains("unverified"));
        assert!(action_note("COVER_AIM").unwrap().contains("unverified"));
        assert!(action_note("VEH_GRAPPLING_HOOK").unwrap().contains("while driving"));
        assert!(action_note("VEH_DRIVE_ASSIST").unwrap().contains("do not equate"));
        assert!(action_note("VEH_QUICK_ABILITY_HOLD").unwrap().contains("unverified"));
    }

    #[test]
    fn r50_context_notes_separate_verified_and_deferred_actions() {
        assert!(action_note("INPUT_SHOVE").unwrap().contains("not a unique door-kick"));
        assert!(action_note("MELEE_GRAPPLE_MOVE_UP").unwrap().contains("unverified"));
        assert!(action_note("accurate_aim").unwrap().contains("while aiming"));
        assert!(action_note("NONEXISTENT_ACTION").is_none());
        assert!(actions::search("door kick", &["foot"]).iter().any(|a| a.name == "ATTACK"));
    }

    #[test]
    fn r50_context_routes_follow_actual_custom_keys_and_empty_overrides() {
        let doc = Doc::parse("[r27_weapon_attack : -]\nJ = tap(0-100):key:F23\nN = tap(0-1000):key:F23\n[throw_release : -]\nJ =\n");
        let model = Model::build(&doc);
        let routes = routes_for_key(&model, "J");
        assert_eq!(routes.len(), 2);
        assert!(routes.iter().any(|r| r.scope.section == "r27_weapon_attack" && r.value.contains("tap(0-100):key:F23")));
        assert!(routes.iter().any(|r| r.scope.section == "throw_release" && r.value.is_empty()));
        assert!(routes_for_key(&model, "V").is_empty());
    }

    #[test]
    fn contextual_board_search_respects_custom_keys_and_multiword_queries() {
        let model = Model::build(&Doc::parse("[r27_weapon_attack : -]\nJ = tap(0-100):key:F23\n[throw_release : -]\nJ =\n"));
        assert!(key_matches_context(&model, "J", "equipped melee"));
        assert!(key_matches_context(&model, "J", "blocked override"));
        assert!(key_matches_context(&model, "J", "tap F23"));
        assert!(!key_matches_context(&model, "N", "equipped melee"));
        assert!(!key_matches_context(&model, "J", "firearm strike"));
        assert!(route_description("tap(0-100):key:F23").contains("Native key route: F23"));
        assert!(route_description("UNKNOWN_ACTION").contains("Unverified action"));
        assert!(route_description("").contains("Blocked"));
    }


    #[test]
    fn researched_labels_keep_raw_native_identity_and_evidence() {
        assert_eq!(actions::find("ID_2AB").unwrap().name, "ID_2AB");
        assert_eq!(actions::label_of("ID_2AB"), Some("Drop / put down held item"));
        assert_eq!(researched_label("ID_2B4").unwrap().evidence, Evidence::External);
        assert_eq!(researched_label("ID_2B5").unwrap().evidence, Evidence::Unresolved);
        assert!(actions::search("put down held item", &["foot"]).iter().any(|a| a.name == "ID_2AB"));
        assert!(researched_label("ID_211").unwrap().note.contains("INPUT_INTERACT_LOCKON_TOGGLE"));
        assert!(research_references("toggle interaction lock-on").iter().any(|(id, _)| *id == "ID_211"));
        assert!(research_references("").is_empty());
        assert_eq!(researched_label("ID_16B").unwrap().evidence, Evidence::HashDerived);
    }

    #[test]
    fn family_preview_follows_timed_aliases_without_rebinding_other_actions() {
        let doc = Doc::parse("[native]\nF23 = MELEE_ATTACK MELEE_ATTACK_HEAVY\nR = COVER ID_2B4\n[foot]\nJ = tap(0-100):key:F23\n[melee_timing : -]\nK = tap(0-1000):key:F23\n");
        let model = Model::build(&doc);
        let previews = family_previews(&model, "J");
        assert_eq!(previews.len(), 1);
        assert_eq!(previews[0].family.label, "Melee and grapple strike inputs");
        assert!(previews[0].routes.iter().any(|r| r.key == "K" && r.expression.contains("0-1000")));
        assert!(previews[0].routes.iter().any(|r| r.key == "F23"));
        assert!(!previews[0].routes.iter().any(|r| r.key == "R"));
        assert!(family_previews(&model, "R").is_empty());
        assert!(family_previews(&model, "Mouse1").is_empty());
    }

}
