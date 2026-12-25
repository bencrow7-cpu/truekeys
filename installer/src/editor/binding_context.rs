//! Read-only descriptions learned from the approved Swingers Edition mapping
//! and manual tests. Never create actions, change the catalogue's native
//! names, or infer a current physical key from the R48 default.
use super::{keys::key_eq, model::Model};

pub fn action_note(name: &str) -> Option<&'static str> {
    let name = name.trim().to_ascii_uppercase();
    Some(match name.strip_prefix("INPUT_").unwrap_or(&name) {
        "ATTACK" => "Fire with a firearm; also used by native contextual attacks and carried-item throws. A door kick is not a separate confirmed action.",
        "SHOVE" | "CONTEXT_X" => "Shared contextual attack or shove, not a unique door-kick identifier. The proposed dedicated melee-equipped door-kick remap is deferred.",
        "MELEE_ATTACK" | "MELEE_ATTACK_LIGHT" => "Light melee with an empty hand or equipped melee weapon. The native melee alias is shared with heavy, combo and grapple attacks; check the conditional layers before moving it.",
        "MELEE_ATTACK_HOLD_ON" | "MELEE_ATTACK_HEAVY" => "Heavy melee uses the shared native attack family with different timing. Keep the light/heavy timing routes separate.",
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
        "ID_2AB" => "Native carried food/drink or item disposal action. Follow the game's hold prompt; not a weapon drop.",
        "DROP_WEAPON" => "Weapon drop prompt, distinct from putting down a food/drink or miscellaneous carried object.",
        "RELOAD" => "Firearm reload; the native key can also carry the contextual throw-cancel function.",
        "VEH_HEADLIGHT_NEXT" => "Vehicle headlight mode cycle, independent of the aiming shoulder-switch context.",
        "VEH_INDICATOR_LEFT" | "VEH_INDICATOR_RIGHT" => "Left/right vehicle indicators; separate from the on-foot/radio controls on those keys.",
        "FRONTEND_CANCEL" | "GAME_MENU_CANCEL" => "Back/cancel in the game's menus. The VISE overlay separately uses its configured toggle and Backspace navigation/recovery.",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{actions, doc::Doc};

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
}
