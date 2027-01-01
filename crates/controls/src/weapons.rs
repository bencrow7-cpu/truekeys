//! Weapon slots on the number keys and a weapons-only mouse wheel, through the game's own equip
//! function (research and first version by Night6767).
//!
//! The game has the PC weapon-slot actions (`SELECT_WEAPON_*`) but no control for them, so instead
//! the plug-in looks up the player's carried weapons in the inventory and equips the selected item:
//!
//! - `0x1405332F0 (equipped, &guid, slot, &options) -> u32` equips an item. `equipped` is the
//!   player's equipped-weapons component (ECS component 0x19) + 0x10; slot 0 is the right hand
//!   (a holster slot would stow the item instead). Options (48 bytes): `+0x00` = 0x3_0000_0002
//!   (animated equip), `+0x0D` = 0x0101, `+0x20` = a weapon hash with a zero guid (unarmed:
//!   0xA2719263), else 0. It runs for every ped; its three call sites are redirected through
//!   [`equip_seen`] to follow what the player picks some other way (the wheel, a pickup).
//! - The inventory (ECS component 0x26) `+0x18 -> +0x10` is a hash table: `+0x60` group count (a
//!   power of two), `+0x68` the groups, 0x190 bytes each: 16 control bytes (bit 7 clear = used),
//!   then 16 entries `{guid lo, guid hi, item}`.
//! - item `+0x78` equippable part: `+0x28` definition (`+0x10` weapon info: `+0x20` weapon hash,
//!   `+0x370` fire type: 1 melee / gadget, 2 bullets (pistol, rifle), 3-5 other shots, projectiles
//!   and sprays; `+0x110` / `+0x118` ammo types, empty on the guns seen), `+0x30` (else definition `+0x100`) the
//!   slot config: three slot tables at `+0x28 / +0x30 / +0x38`, each `+0x10 -> +0x14` count,
//!   `+0x18` u32 slots. Slot 0 right hand, 1 left hand, 2-3 holsters, 4+ back / sling.
//!
//! Keys: 1 unarmed, 2 melee, 3 sidearms, 4 gadgets (binoculars, flashlight, fishing rod),
//! 5 long guns, 6 other firearms / throwables; 7-9 are free. Pressing a key again cycles through its
//! items. The wheel cycles unarmed + every weapon, gadgets left out.

#![cfg_attr(test, allow(dead_code))]

use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::peek::{copy, ptr, r16, r32, r64, r8};

const EQUIP: usize = 0x0053_32F0;
const EQUIP_PROLOGUE: [u8; 7] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53];
const EQUIP_CALLS: [u32; 3] = [0x0053_2BBD, 0x00A4_AB54, 0x0146_3C01];
const LOCAL_PLAYER: usize = 0x0AB5_6E38;
const ECS_TABLE: usize = 0x0ABB_EED8;
const ECS_STRIDE: usize = 0x0ABB_EECC;
const ECS_POOLS: usize = 0x0ABB_EEE8;
pub const UNARMED: u32 = 0xA271_9263;
const BINOCULARS: u32 = 0x316C_3F7E;
const FLASHLIGHT: u32 = 0x44E7_75A3;
const FISHING_ROD: u32 = 0x6260_CDB7;
// The research notes and the user's inventory dump identify this as the knife.
// Its projectile fire type is genuine; it can also perform the native melee actions.
const DUAL_USE_KNIFE: u32 = 0x7155_CD2C;
// R28: matched inventory GUID/equipment dump and R27 grenade-only input trace.
// Do not infer other explosives from this item's slot or non-firearm metadata.
const DEDICATED_GRENADE: u32 = 0x34C0_6751;
// R27 bat session: native aim arc observed, ordinary melee remains intact.
const OBSERVED_BAT: u32 = 0x5A1F_4C6E;
// R5: run1(1) showed the first definition wrongly taking F23 while aimed;
// run6 associated the second with successful native aimed throws. Exact object
// names are not established. Keep inventory slots and unaimed routing unchanged.
const OBSERVED_AIM_THROW: [u32; 2] = [0x8119_F208, 0x4E56_9F4C];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseRange {
    Other,
    Melee,
    ThrowableMelee,
    ObservedThrowable,
    DedicatedThrowable,
}

impl CloseRange {
    // R4/R5: a positively read empty hand or a classified close-range item.
    // ObservedThrowable retains the R4 melee_combat layer outside aim only:
    // melee_layer() is false while aimed, before confirmed_combat is used.
    // An unreadable hand or an unrecognized carried object must not opt in.
    pub fn confirmed_combat(self, hand_empty: Option<bool>) -> bool {
        match hand_empty {
            Some(true) => true,
            Some(false) => matches!(self, Self::Melee | Self::ObservedThrowable),
            None => false,
        }
    }

    // Ordinary melee retains the original layer behavior even when aiming.
    // The dual-use knife gets the melee layer only outside aim so ATTACK throws it while aimed.
    pub fn melee_layer(self, gun: bool, aim: bool) -> bool {
        match self {
            Self::ThrowableMelee | Self::ObservedThrowable => !aim,
            Self::Melee => true,
            Self::Other => !gun,
            Self::DedicatedThrowable => false,
        }
    }

    // R6: only a positively identified in-hand throwable opts into aim isolation.
    // Do not infer a throwable from an unreadable/cached hand, an ordinary weapon,
    // or a generic slot. The knife and the two R5 observed definitions are known.
    pub fn targeted_throw(self, hand_present: bool) -> bool {
        hand_present && matches!(self, Self::ThrowableMelee | Self::ObservedThrowable)
    }

    // R6 adds confirmed unaimed combat to R4's exclusive native melee path.
    // Keep R5 behavior for older INIs and for unknown/unreadable or guarded contexts.
    pub fn exclusive_melee(self, aim: bool, combat: bool, r6: bool) -> bool {
        self.exclusive(aim) || (combat && (aim || r6))
    }

    // For unaimed close-range weapons, consume the native mouse ATTACK rather than adding it to
    // the native F23 melee actions. Unarmed, gadgets and other layers keep their original behavior.
    pub fn exclusive(self, aim: bool) -> bool {
        !matches!(self, Self::Other | Self::DedicatedThrowable) && !aim
    }
}

/// Carried hints are not proof that a melee weapon or grenade is a consumable.
pub fn native_carried_route(class: CloseRange, positive_carry: bool) -> bool {
    positive_carry && matches!(class, CloseRange::Other | CloseRange::ObservedThrowable)
}

#[cfg(test)]
#[test]
fn r30_native_carried_route_never_steals_melee_or_grenades() {
    for class in [CloseRange::Other, CloseRange::ObservedThrowable] {
        assert!(native_carried_route(class, true));
        assert!(!native_carried_route(class, false));
    }
    for class in [CloseRange::Melee, CloseRange::ThrowableMelee, CloseRange::DedicatedThrowable] {
        assert!(!native_carried_route(class, true));
        assert!(!native_carried_route(class, false));
    }
}

/// R8: retain positive carried-item prompt evidence for one aim session and
/// one attack press; never carry it into a different hand, UI or aim session.
#[derive(Default)]
pub struct CarriedAim {
    active: bool,
    clicked: bool,
}

impl CarriedAim {
    pub fn step(&mut self, eligible: bool, hint: bool, attack_down: bool) -> bool {
        if !eligible {
            *self = Self::default();
            return false;
        }
        if self.clicked && !attack_down {
            // A completed attack may have consumed the carried object.
            self.active = false;
            self.clicked = false;
        }
        self.active |= hint;
        if self.active && attack_down {
            self.clicked = true;
        }
        self.active
    }
}

/// R25: one owned native throw per fresh press, on V release only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReleaseThrow {
    #[default]
    Idle,
    Armed,
    Cancelled,
    Firing(u64),
}

impl ReleaseThrow {
    pub fn step(&mut self, now: u64, held: bool, fresh: bool, eligible: bool, cancel: bool) {
        *self = match *self {
            Self::Armed if !eligible || cancel => if held { Self::Cancelled } else { Self::Idle },
            Self::Armed if !held => Self::Firing(now.saturating_add(100)),
            Self::Armed => Self::Armed,
            Self::Cancelled if held => Self::Cancelled,
            Self::Cancelled => Self::Idle,
            Self::Firing(end) if eligible && !cancel && !held && now < end => Self::Firing(end),
            Self::Firing(_) if held => Self::Cancelled,
            Self::Firing(_) => Self::Idle,
            Self::Idle if fresh && held && eligible && !cancel => Self::Armed,
            Self::Idle => Self::Idle,
        };
    }
    pub fn precision(self) -> bool {
        matches!(self, Self::Armed | Self::Firing(_))
    }
    pub fn firing(self) -> bool {
        matches!(self, Self::Firing(_))
    }
}

#[cfg(test)]
#[test]
fn r25_release_throw_owns_press_and_cancels_on_context_loss() {
    use ReleaseThrow::*;
    let mut t = Idle;
    t.step(10, true, true, true, false);
    assert_eq!(t, Armed);
    t.step(500, true, false, true, false);
    assert!(t.precision() && !t.firing());
    t.step(510, false, false, true, false);
    assert_eq!(t, Firing(610));
    t.step(580, false, false, true, false);
    assert!(t.firing());
    t.step(610, false, false, true, false);
    assert_eq!(t, Idle);
    t.step(700, true, true, true, false);
    t.step(800, true, false, true, true);
    assert_eq!(t, Cancelled);
    t.step(900, true, false, true, false);
    assert_eq!(t, Cancelled);
    t.step(1000, false, false, true, false);
    assert_eq!(t, Idle);
    t.step(1100, true, true, true, false);
    t.step(1200, false, false, false, false);
    assert_eq!(t, Idle);
    t.step(1300, true, true, false, false);
    t.step(1400, true, false, true, false);
    assert_eq!(t, Idle);
    t.step(1500, false, false, true, false);
    assert_eq!(t, Idle);
    t.step(1600, true, true, true, false);
    t.step(1601, false, false, true, true);
    assert_eq!(t, Idle);
    t.step(1700, true, true, true, false);
    t.step(1701, false, false, true, false);
    assert!(t.firing());
    t.step(1702, false, false, false, false);
    assert_eq!(t, Idle);
}

/// R26: separate the one-shot attack pulse from the aim session which owns it.
/// Keep the camera on pure aim until RMB is released, even after the hand empties.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct ThrowSession {
    pub recovery: bool,
    pub cancel_owned: bool,
}

impl ThrowSession {
    pub fn step(&mut self, aim_live: bool, foot_live: bool, new_nonempty_hand: bool,
        fired: bool, cancel_held: bool, cancel_start: bool) {
        self.recovery = aim_live && !new_nonempty_hand && (self.recovery || fired);
        // Don't turn a cancellation press into a crouch when the throw is
        // cancelled, or when RMB is released before C.
        self.cancel_owned = foot_live && cancel_held && (self.cancel_owned || cancel_start);
    }
}

#[cfg(test)]
#[test]
fn r26_camera_session_outlives_throw_pulse_and_cancellation_owns_c() {
    let mut s = ThrowSession::default();
    s.step(true, true, false, true, false, false);
    assert!(s.recovery);
    s.step(true, true, false, false, false, false);
    assert!(s.recovery); // native attack finished; hand may now be empty
    s.step(false, true, false, false, false, false);
    assert!(!s.recovery);
    s.step(true, true, false, true, false, false);
    s.step(true, true, true, false, false, false);
    assert!(!s.recovery); // changing to another equipped weapon
    s.step(true, true, false, false, true, true);
    assert!(s.cancel_owned && !s.recovery);
    s.step(false, true, false, false, true, false);
    assert!(s.cancel_owned); // still held after aim release
    s.step(false, true, false, false, false, false);
    assert!(!s.cancel_owned);
    s.step(true, true, false, true, true, true);
    s.step(false, false, false, false, true, false);
    assert_eq!(s, ThrowSession::default());
}

/// One explicit follow-up press, within the same combat route only.
#[derive(Default)]
pub struct AttackBuffer {
    scope: u8,
    pending: Option<(u16, u64, u64)>,
}

impl AttackBuffer {
    pub fn sync(&mut self, scope: u8, reset: bool) -> bool {
        let changed = reset || scope != self.scope;
        if changed || scope == 0 { self.pending = None; }
        self.scope = scope;
        changed
    }
    pub fn offer(&mut self, key: u16, duration: u64) -> bool {
        self.offer_recent(key, duration, 0, u64::MAX)
    }
    /// R16 only: never keep a follow-up beyond the input latency deadline.
    pub fn offer_recent(&mut self, key: u16, duration: u64, now: u64, max_wait: u64) -> bool {
        if self.pending.is_some_and(|(_, _, deadline)| now > deadline) { self.pending = None; }
        if self.scope == 0 || self.pending.is_some() { return false; }
        self.pending = Some((key, duration, now.saturating_add(max_wait)));
        true
    }
    /// R18: keep the latest physical input rather than an older expired request.
    pub fn offer_latest(&mut self, key: u16, duration: u64, now: u64, max_wait: u64) -> bool {
        if self.scope == 0 { return false; }
        self.pending = Some((key, duration, now.saturating_add(max_wait)));
        true
    }
    pub fn ready_by(&self, start: u64) -> bool {
        self.pending.is_some_and(|(_, _, deadline)| start <= deadline)
    }
    pub fn take(&mut self) -> Option<(u16, u64)> { self.take_at(0) }
    pub fn take_at(&mut self, start: u64) -> Option<(u16, u64)> {
        self.pending.take().and_then(|(key, duration, deadline)| (start <= deadline).then_some((key, duration)))
    }
}

#[cfg(test)]
#[test]
fn r15_attack_buffer_is_bounded_and_context_scoped() {
    let mut b = AttackBuffer::default();
    assert!(!b.offer(1, 100));
    assert!(b.sync(1, false));
    assert!(b.offer(9, 450));
    assert!(!b.offer(10, 100));
    assert!(!b.sync(1, false));
    assert_eq!(b.take(), Some((9, 450)));
    assert_eq!(b.take(), None);
    assert!(b.offer(10, 100));
    assert!(b.sync(2, false));
    assert_eq!(b.take(), None);
    assert!(b.offer(10, 100));
    assert!(b.sync(2, true));
    assert_eq!(b.take(), None);
    assert!(b.sync(0, false));
    assert!(!b.offer(10, 100));
}

#[cfg(test)]
#[test]
fn r16_attack_buffer_expires_and_never_replays_late() {
    let mut b = AttackBuffer::default();
    b.sync(5, false);
    assert!(b.offer_recent(9, 500, 1000, 200));
    assert_eq!(b.take_at(1201), None);
    assert!(b.offer_recent(9, 500, 1300, 200));
    assert!(!b.offer_recent(10, 100, 1400, 200));
    assert_eq!(b.take_at(1500), Some((9, 500)));
    assert!(b.offer_recent(9, 500, 1600, 200));
    assert!(b.offer_recent(10, 100, 1801, 200));
    assert_eq!(b.take_at(1900), Some((10, 100)));
    assert!(b.offer_recent(9, 500, 2000, 200));
    b.sync(6, false);
    assert_eq!(b.take_at(2040), None);
}

/// A positive native heavy-action read is evidence, not proof of a strike.
/// Preserve the full native hold unless a recent real input needs the next
/// press, never shorten below 300ms, and never shorten a light pulse.
pub fn adaptive_heavy_release(pulse: (u16, u64, u64), now: u64, acknowledged: bool, fresh_follow_up: bool) -> bool {
    pulse.2.saturating_sub(pulse.1) >= 400 && now.saturating_sub(pulse.1) >= 300
        && now < pulse.2 && acknowledged && fresh_follow_up
}

/// One physical grapple press selects its route once, even if the game
/// enters or leaves the grapple state before the key is released.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GrapplePress {
    #[default]
    Idle,
    Initiate,
    LockedInitiate,
    Release,
    Cancelled,
}

impl GrapplePress {
    pub fn step(&mut self, held: bool, fresh: bool, eligible: bool, active: bool) {
        if !held {
            *self = Self::Idle;
        } else if *self != Self::Idle && !eligible {
            *self = Self::Cancelled;
        } else if *self == Self::Idle && fresh && eligible {
            *self = if active { Self::Release } else { Self::Initiate };
        }
    }

    /// R24 matches the confirmed native distinction: social lock-on is not
    /// a grapple context. Cancel that press rather than draw a weapon.
    pub fn step_r24(&mut self, held: bool, fresh: bool, eligible: bool, active: bool,
        aim: bool, combat: bool) {
        if !held {
            *self = Self::Idle;
        } else if *self != Self::Idle && (!eligible || (*self == Self::LockedInitiate && !aim)) {
            *self = Self::Cancelled;
        } else if *self == Self::Idle && fresh && eligible {
            *self = if active { Self::Release }
                else if !aim { Self::Initiate }
                else if combat { Self::LockedInitiate }
                else { Self::Cancelled };
        }
    }
}

/// Recent explicit unarmed attack input (not aim or an attempted grapple)
/// is a conservative proxy for an established fight, not a game stance flag.
pub fn grapple_combat_window(since: &mut Option<u64>, now: u64, eligible: bool,
    combat_input: bool) -> bool {
    if !eligible { *since = None; return false; }
    if combat_input { *since = Some(now); }
    since.is_some_and(|t| now.saturating_sub(t) < 5000)
}

#[cfg(test)]
#[test]
fn r24_grapple_requires_prior_combat_and_owns_each_press() {
    use GrapplePress::*;
    let mut p = Idle;
    let mut since = None;
    assert!(!grapple_combat_window(&mut since, 0, true, false));
    p.step_r24(true, true, true, false, true, false);
    assert_eq!(p, Cancelled);
    assert!(grapple_combat_window(&mut since, 100, true, true));
    p.step_r24(true, false, true, false, true, true);
    assert_eq!(p, Cancelled);
    p.step_r24(false, false, true, false, true, true);
    p.step_r24(true, true, true, false, true, true);
    assert_eq!(p, LockedInitiate);
    p.step_r24(true, false, true, true, true, false);
    assert_eq!(p, LockedInitiate);
    p.step_r24(true, false, true, true, false, false);
    assert_eq!(p, Cancelled);
    p.step_r24(false, false, true, true, false, false);
    p.step_r24(true, true, true, true, true, false);
    assert_eq!(p, Release);
    p.step_r24(false, false, true, false, false, false);
    p.step_r24(true, true, true, false, false, false);
    assert_eq!(p, Initiate);
    assert!(!grapple_combat_window(&mut since, 5100, true, false));
    assert!(grapple_combat_window(&mut since, 5200, true, true));
    assert!(!grapple_combat_window(&mut since, 5201, false, false));
    assert!(!grapple_combat_window(&mut since, 5202, true, false));
}

#[cfg(test)]
#[test]
fn r21_grapple_press_cannot_switch_route_until_release() {
    use GrapplePress::*;
    let mut press = Idle;
    press.step(true, true, true, false);
    assert_eq!(press, Initiate);
    press.step(true, false, true, true);
    assert_eq!(press, Initiate);
    press.step(false, false, true, true);
    assert_eq!(press, Idle);
    press.step(true, true, true, true);
    assert_eq!(press, Release);
    press.step(true, false, true, false);
    assert_eq!(press, Release);
    press.step(true, false, false, false);
    assert_eq!(press, Cancelled);
    press.step(true, false, true, false);
    assert_eq!(press, Cancelled);
    press.step(false, false, true, false);
    assert_eq!(press, Idle);
    press.step(true, true, false, false);
    press.step(true, false, true, false);
    assert_eq!(press, Idle); // do not steal a key pressed in another context
}

/// Only a sustained lock-on defense changes the native LT-family route.
pub fn sustained_guard(since: &mut Option<u64>, active: bool, now: u64) -> bool {
    if !active { *since = None; return false; }
    now.saturating_sub(*since.get_or_insert(now)) >= 180
}

#[cfg(test)]
#[test]
fn r18_adaptive_heavy_preserves_unacknowledged_and_isolated_strikes() {
    let p = (9, 1000, 1500);
    assert!(!adaptive_heavy_release(p, 1299, true, true));
    assert!(!adaptive_heavy_release(p, 1300, false, true));
    assert!(!adaptive_heavy_release(p, 1300, true, false));
    assert!(adaptive_heavy_release(p, 1300, true, true));
    assert!(!adaptive_heavy_release((9, 1000, 1100), 1050, true, true));
    let mut b = AttackBuffer::default();
    b.sync(5, false);
    assert!(b.offer_latest(9, 500, 1000, 200));
    assert!(b.offer_latest(10, 100, 1100, 200));
    assert!(b.ready_by(1300));
    assert_eq!(b.take_at(1299), Some((10, 100)));
    b.offer_latest(10, 100, 1500, 200);
    assert!(!b.ready_by(1701));
    assert_eq!(b.take_at(1701), None);
    let mut since = None;
    assert!(!sustained_guard(&mut since, true, 1000));
    assert!(!sustained_guard(&mut since, true, 1179));
    assert!(sustained_guard(&mut since, true, 1180));
    assert!(!sustained_guard(&mut since, false, 1200));
    assert!(!sustained_guard(&mut since, true, 1250));
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static IN_OUR_CALL: AtomicBool = AtomicBool::new(false);
/// The player's last equip seen at the equip function: guid lo / hi (0, 0: unarmed), and whether
/// one is waiting to be taken by the step.
static SEEN_LO: AtomicUsize = AtomicUsize::new(0);
static SEEN_HI: AtomicUsize = AtomicUsize::new(0);
static SEEN_NEW: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Item {
    // R33: equippable +0x20, distinct from the shared weapon-info hash.
    pub catalog: u32,
    // R34: native weapon category, independently corroborated by all 34 catalog dumps.
    pub weapon_category: u32,
    pub guid: (u64, u64),
    pub key: u8,
    pub weapon: u32,
    pub ammo: u32,
    pub firearm: bool,
    pub slots: [u32; 6],
    pub nslots: usize,
    pub def40: usize,
}

type Guid = (u64, u64);

/// Current GUIDs for the hands, holsters and back slots. The inventory also contains weapons
/// which no longer occupy any of these places. Their definitions alone aren't proof of ownership.
#[derive(Default)]
struct Loadout([Option<Guid>; 6]);

impl Loadout {
    fn read(base: usize) -> Option<Self> {
        let equipment = component(base, 0x19)?;
        let owner = r64(equipment + 0x10);
        if !ptr(owner) {
            return None;
        }
        // The game's equip path looks up a GUID in six 0x28-byte records (0x140A1BB10).
        // Use the current item (+8), not the pending item (+0), of each record.
        let records = copy(owner + 0x58 + 0x30, 6 * 0x28)?;
        let mut loadout = Self::default();
        for (slot, record) in loadout.0.iter_mut().zip(records.chunks_exact(0x28)) {
            let current = u64::from_le_bytes(record[8..16].try_into().ok()?) as usize;
            if current == 0 { continue; }
            if !ptr(current) { return None; }
            let bytes = copy(current, 16)?;
            let lo = u64::from_le_bytes(bytes[..8].try_into().ok()?);
            let hi = u64::from_le_bytes(bytes[8..].try_into().ok()?);
            if lo != 0 && hi != 0 { *slot = Some((lo, hi)); }
        }
        Some(loadout)
    }

    fn selectable(&self, item: &Item) -> bool {
        // These three named tools can live in the inventory without occupying a weapon slot.
        matches!(item.weapon, BINOCULARS | FLASHLIGHT | FISHING_ROD) || self.0.contains(&Some(item.guid))
    }
}

/// The item in the player's right hand now: Some(None) while the hand is empty (unarmed), None
/// when the equipped-weapons component can't be read. Read straight from the component (as
/// [`equip`] checks it), so holstering and the game's own equips count too.
pub fn in_hand(base: usize) -> Option<Option<(u64, u64)>> {
    Loadout::read(base).map(|l| l.0[0])
}

/// The inventory item `guid`'s memory for the log: the equippable part, its definition and the
/// weapon info (for finding what marks a gun).
pub fn item_dump(base: usize, guid: (u64, u64), out: &mut Vec<String>) {
    let Some(inv) = component(base, 0x26) else { return };
    let tab = r64(r64(inv + 0x18) + 0x10);
    if !ptr(tab) {
        return;
    }
    let groups = r32(tab + 0x60) as usize;
    let table = r64(tab + 0x68);
    if groups == 0 || groups > 1024 || !groups.is_power_of_two() || !ptr(table) {
        return;
    }
    for g in 0..groups {
        for i in 0..16 {
            let grp = table + g * 0x190;
            if r8(grp + i) & 0x80 != 0 {
                continue;
            }
            let e = grp + 0x10 + i * 0x18;
            if (r64(e) as u64, r64(e + 8) as u64) != guid {
                continue;
            }
            let at = r64(e + 16);
            let eq = r64(at + 0x78);
            let def = if ptr(eq) { r64(eq + 0x28) } else { 0 };
            let info = if ptr(def) { r64(def + 0x10) } else { 0 };
            out.push(alloc::format!("item {at:#x} equippable {eq:#x} definition {def:#x} weapon info {info:#x}"));
            for (name, p, len) in [("equippable", eq, 0x80), ("definition", def, 0x120), ("weapon info", info, 0x400)] {
                if ptr(p) {
                    out.push(alloc::format!(" {name}:"));
                    crate::peek::rows(out, p, len, "  ");
                }
            }
            return;
        }
    }
}

/// R13: a live equipped GUID can be omitted by the selectable inventory scan
/// (e.g. duplicated model or unavailable slot config). Read only the already
/// verified weapon info for that exact GUID, never guess from a previous hand.
/// Type 2 is the observed bullet firearm; projectile knives remain excluded.
pub fn equipped_bullet_weapon(base: usize, guid: (u64, u64)) -> bool {
    let Some(inv) = component(base, 0x26) else { return false };
    let tab = r64(r64(inv + 0x18) + 0x10);
    if !ptr(tab) { return false; }
    let groups = r32(tab + 0x60) as usize;
    let table = r64(tab + 0x68);
    if groups == 0 || groups > 1024 || !groups.is_power_of_two() || !ptr(table) { return false; }
    const GROUP: usize = 0x190;
    let Some(raw) = copy(table, groups * GROUP) else { return false };
    let rd64 = |o: usize| u64::from_le_bytes(raw[o..o + 8].try_into().unwrap_or([0; 8]));
    for g in 0..groups {
        for i in 0..16 {
            if raw[g * GROUP + i] & 0x80 != 0 { continue; }
            let e = g * GROUP + 0x10 + i * 0x18;
            if (rd64(e), rd64(e + 8)) != guid { continue; }
            let at = rd64(e + 16) as usize;
            if !ptr(at) { return false; }
            let eq = r64(at + 0x78);
            if !ptr(eq) { return false; }
            let def = r64(eq + 0x28);
            if !ptr(def) { return false; }
            let info = r64(def + 0x10);
            return ptr(info) && bullet_metadata(r32(info + 0x20), r32(info + 0x370));
        }
    }
    false
}

fn bullet_metadata(weapon: u32, fire_type: u32) -> bool {
    weapon != 0 && weapon != UNARMED && weapon != DUAL_USE_KNIFE
        && !OBSERVED_AIM_THROW.contains(&weapon) && fire_type == 2
}

/// The six loadout places (hands, holsters, back) for the log: `-` when empty.
pub fn loadout_line(base: usize) -> String {
    match Loadout::read(base) {
        None => String::from("unreadable"),
        Some(l) => {
            let parts: Vec<String> = l.0.iter().map(|g| g.map_or_else(|| String::from("-"), |(lo, _)| alloc::format!("{:08x}", lo as u32))).collect();
            parts.join(" ")
        }
    }
}

/// The slots: items per key 2..=9 (index 0 = key 2), the key in hand (1 unarmed) and each key's
/// cursor.
pub struct Slots {
    pub buckets: [Vec<Item>; 8],
    pub active: u8,
    pub cursor: [usize; 8],
    pub synced_ms: u64,
    last_right: Option<Guid>,
}

impl Slots {
    pub const fn new() -> Self {
        Slots { buckets: [const { Vec::new() }; 8], active: 1, cursor: [0; 8], synced_ms: 0, last_right: None }
    }
}

/// Whether the equip function is the supported build's (checked before anything is called).
pub fn functions_match(base: usize, size: usize) -> bool {
    EQUIP + EQUIP_PROLOGUE.len() <= size
        // SAFETY: inside the mapped image.
        && unsafe { core::slice::from_raw_parts((base + EQUIP) as *const u8, EQUIP_PROLOGUE.len()) } == EQUIP_PROLOGUE
}

#[cfg(not(test))]
pub fn sites() -> Vec<host::hooks::CallSite> {
    EQUIP_CALLS
        .iter()
        .map(|&call_rva| host::hooks::CallSite { call_rva, original_rva: EQUIP as u32, replacement: equip_seen as *const core::ffi::c_void })
        .collect()
}

pub fn set_base(base: usize) {
    BASE.store(base, Ordering::Release);
    INSTALLED.store(true, Ordering::Release);
}

pub fn installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}

/// The local player's ECS component `index` (0x19 equipped weapons, 0x26 inventory), as the game
/// finds it (0x1451CADA0): the ped's id `+0x9C` -> the component table's slot -> the pool.
pub fn component(base: usize, index: usize) -> Option<usize> {
    let ped = r64(base + LOCAL_PLAYER);
    if !ptr(ped) {
        return None;
    }
    let id = r32(ped + 0x9C) as usize;
    if id & 0x3E_0000 != 0x6_0000 {
        return None;
    }
    let table = r64(base + ECS_TABLE);
    let stride = r32(base + ECS_STRIDE) as usize;
    if !ptr(table & !3) || stride == 0 {
        return None;
    }
    let slot = r16(table + ((id & 0x1_FFFF) * stride + index) * 2) as usize;
    if slot == 0xFFFF {
        return None;
    }
    let pools = r64(base + ECS_POOLS);
    let start = r64(pools + index * 16);
    let size = r64(pools + index * 16 + 8);
    (ptr(start) && size != 0 && size < 0x10_0000).then_some(start + slot * size)
}

/// An inventory item that can go in the right hand, with what it is.
fn item_info(at: usize) -> Option<(usize, Item)> {
    let eq = r64(at + 0x78);
    if !ptr(eq) {
        return None;
    }
    let def = r64(eq + 0x28);
    let mut cfg = r64(eq + 0x30);
    if cfg == 0 && ptr(def) {
        cfg = r64(def + 0x100);
    }
    if !ptr(cfg) {
        return None;
    }
    let (mut hand, mut slots, mut nslots) = (false, [0u32; 6], 0usize);
    for t in 0..3 {
        let holder = r64(cfg + 0x28 + 8 * t);
        let list = if ptr(holder) { r64(holder + 0x10) } else { 0 };
        if !ptr(list) {
            continue;
        }
        let count = r32(list + 0x14).min(16) as usize;
        let arr = r64(list + 0x18);
        if !ptr(arr) {
            continue;
        }
        for k in 0..count {
            let s = r32(arr + 4 * k);
            hand |= s == 0;
            if nslots < slots.len() && !slots[..nslots].contains(&s) {
                slots[nslots] = s;
                nslots += 1;
            }
        }
    }
    if !hand {
        return None;
    }
    let (mut weapon, mut ammo, mut firearm, mut def40, mut weapon_category) = (0, 0, false, 0, 0);
    if ptr(def) {
        def40 = r64(def + 0x40);
        let info = r64(def + 0x10);
        if ptr(info) {
            weapon = r32(info + 0x20);
            weapon_category = r32(info + 0x30);
            // The fire type (+0x364 bit 1, noted before, is clear on the pistol and the rifle).
            firearm = matches!(r32(info + 0x370), 2..=5);
            if r16(info + 0x118) != 0 {
                let first = r64(r64(info + 0x110));
                let sub = if ptr(first) { r64(first + 0x28) } else { 0 };
                if ptr(sub) {
                    ammo = r32(sub + 0x20);
                }
            }
        }
    }
    let mut item = Item { catalog: r32(eq + 0x20), weapon_category, guid: (0, 0), key: 0, weapon, ammo, firearm, slots, nslots, def40 };
    item.key = classify(&item);
    Some((if ptr(def) { def } else { eq }, item))
}

// R33: matched equippable catalog IDs and weapon-info IDs from the ordered
// R32 equipment diagnostics. The same weapon info can be used by multiple props.
// Require the exact pair, zero ammo and the observed projectile/non-projectile
// metadata. A shared info hash alone is not evidence of a melee weapon.
fn r33_catalog_melee(i: &Item) -> bool {
    i.ammo == 0 && match (i.weapon, i.catalog, i.firearm) {
        (0x8119_F208, 0xF59F_9D17 | 0x92B2_4A47 | 0x72E7_B75C |
            0xC64C_C482 | 0x6531_E559 | 0x3BB4_EDF6 | 0x573F_E73A |
            0x2ADA_4BA0 | 0x5357_41A4, false) => true,
        (0x54B1_5580, 0xBB98_E9A9, true) |
        (0x8852_F2F6, 0x3DEF_9F33, true) => true,
        _ => false,
    }
}

// R34: category 1 is native melee (all 34 R32 catalog entries); 0 includes
// carried props and dedicated throwables, 2 sidearms, 3 long guns. Source:
// independent JF PC Native Controls wheel_keys.rs research, confirmed in our
// own diagnostics. Category alone does not prove throw capability.
fn r34_native_melee(i: &Item) -> bool {
    i.weapon_category == 1 && i.ammo == 0 && i.weapon != 0 && i.weapon != UNARMED
        && !matches!(i.weapon, DEDICATED_GRENADE | BINOCULARS | FLASHLIGHT | FISHING_ROD)
}

/// The key an item goes on. This is the keyboard shortcut only, not the native wheel or storage.
pub fn classify(i: &Item) -> u8 {
    let slots = &i.slots[..i.nslots];
    if i.weapon == DEDICATED_GRENADE {
        6
    } else if i.weapon == DUAL_USE_KNIFE || r33_catalog_melee(i) || r34_native_melee(i) {
        2
    } else if matches!(i.weapon, BINOCULARS | FLASHLIGHT | FISHING_ROD) {
        4
    } else if slots.iter().any(|&s| s >= 4) {
        5
    } else if slots.iter().any(|&s| s == 2 || s == 3) {
        3
    } else if slots == [0] && !i.firearm && i.ammo == 0 {
        4
    } else if i.firearm || i.ammo != 0 {
        6
    } else {
        2
    }
}

/// Only currently selectable right-hand items, one per definition. Filter before deduplication:
/// two instances of the same model can be in the inventory with only the second one carried.
pub fn scan(base: usize) -> Vec<Item> {
    let mut out = Vec::new();
    let Some(loadout) = Loadout::read(base) else { return out };
    let Some(inv) = component(base, 0x26) else { return out };
    let tab = r64(r64(inv + 0x18) + 0x10);
    if !ptr(tab) {
        return out;
    }
    let groups = r32(tab + 0x60) as usize;
    let table = r64(tab + 0x68);
    if groups == 0 || groups > 1024 || !groups.is_power_of_two() || !ptr(table) {
        return out;
    }
    const GROUP: usize = 0x190;
    let Some(raw) = copy(table, groups * GROUP) else { return out };
    let rd64 = |o: usize| u64::from_le_bytes(raw[o..o + 8].try_into().unwrap_or([0; 8]));
    let mut defs: Vec<usize> = Vec::new();
    for g in 0..groups {
        for i in 0..16 {
            if raw[g * GROUP + i] & 0x80 != 0 {
                continue;
            }
            let e = g * GROUP + 0x10 + i * 0x18;
            let (lo, hi, at) = (rd64(e), rd64(e + 8), rd64(e + 16) as usize);
            if (lo == 0 && hi == 0) || !ptr(at) {
                continue;
            }
            if let Some((def, mut item)) = item_info(at) {
                item.guid = (lo, hi);
                if !loadout.selectable(&item) { continue; }
                if defs.contains(&def) || out.iter().any(|o: &Item| o.guid == (lo, hi)) {
                    continue;
                }
                defs.push(def);
                out.push(item);
            }
        }
    }
    out
}

impl Slots {
    /// Reads the inventory again; a line for the log when the slots changed.
    pub fn sync(&mut self, base: usize, now: u64) -> Option<String> {
        self.synced_ms = now;
        self.replace(scan(base))
    }

    fn replace(&mut self, found: Vec<Item>) -> Option<String> {
        let mut fresh: [Vec<Item>; 8] = [const { Vec::new() }; 8];
        for i in found {
            fresh[usize::from(i.key.clamp(2, 9) - 2)].push(i);
        }
        for b in &mut fresh {
            b.sort_by_key(|i| (i.weapon, i.guid.1));
        }
        if fresh == self.buckets {
            return None;
        }
        for (b, items) in fresh.iter().enumerate() {
            let old = self.buckets[b].get(self.cursor[b]);
            let pos = old.and_then(|i| items.iter().position(|j| j.guid == i.guid));
            if pos.is_none() && self.active == b as u8 + 2 {
                self.active = 1;
            }
            self.cursor[b] = pos.unwrap_or(0);
        }
        self.buckets = fresh;
        let mut l = String::from("WEAPONS slots:");
        for (n, b) in self.buckets.iter().enumerate() {
            if !b.is_empty() {
                l.push_str(&alloc::format!(" {}=", n + 2));
                let names: Vec<String> = b.iter().map(|i| alloc::format!("{:08x}", i.weapon)).collect();
                l.push_str(&names.join("/"));
            }
        }
        Some(l)
    }

    /// Whether the item `guid` shoots (its fire type; None: not among the carried weapons read so
    /// far).
    pub fn firearm(&self, guid: (u64, u64)) -> Option<bool> {
        self.buckets.iter().flatten().find(|i| i.guid == guid).map(|i| i.firearm)
    }

    /// Close-range weapons use the existing melee slot classification, with a dual-use
    /// knife exception and the two observed non-firearm aimed-throw definitions.
    /// The R5 decision is routing-only; classify() and inventory ownership are unchanged.
    pub fn close_range(&self, guid: (u64, u64)) -> CloseRange {
        self.buckets.iter().flatten().find(|i| i.guid == guid).map_or(CloseRange::Other, |i| {
            if i.weapon == DEDICATED_GRENADE {
                CloseRange::DedicatedThrowable
            } else if i.weapon == DUAL_USE_KNIFE {
                CloseRange::ThrowableMelee
            } else if i.key == 2 && (r33_catalog_melee(i) || r34_native_melee(i)) {
                // Native melee category is independent of projectile/fire metadata.
                // Keep ordinary melee, not forced ThrowableMelee.
                CloseRange::Melee
            } else if i.key == 2 && !i.firearm && OBSERVED_AIM_THROW.contains(&i.weapon) {
                CloseRange::ObservedThrowable
            } else if i.key == 2 && !i.firearm {
                CloseRange::Melee
            } else {
                CloseRange::Other
            }
        })
    }

    /// R28: the tested bat is an ordinary melee weapon with an explicit V throw.
    /// Do not infer that other non-firearm objects can be thrown by slot alone.
    pub fn observed_bat(&self, guid: (u64, u64)) -> bool {
        self.buckets.iter().flatten().any(|i| i.guid == guid && i.weapon == OBSERVED_BAT
            && i.key == 2 && !i.firearm)
    }

    /// R34 limited candidate: restore the native V release attack for the
    /// exact R33 corrected catalog pairs, only with corroborating native melee
    /// metadata. This is an explicit aim/throw input, not proof that a throw
    /// animation exists; actual game handling needs in-game validation.
    pub fn r34_catalog_release(&self, guid: (u64, u64)) -> bool {
        self.buckets.iter().flatten().any(|i| i.guid == guid && i.key == 2
            && r34_native_melee(i) && r33_catalog_melee(i))
    }

    /// The item `guid` for the log: weapon hash, whether it shoots, ammo type and key.
    pub fn describe(&self, guid: (u64, u64)) -> String {
        match self.buckets.iter().flatten().find(|i| i.guid == guid) {
            Some(i) => alloc::format!("weapon {:08x} shoots {} ammo {:08x} key {} catalog {:08x} category {}", i.weapon, i.firearm, i.ammo, i.key, i.catalog, i.weapon_category),
            None => String::from("not among the carried weapons"),
        }
    }

    /// Takes an equip the game did by itself (the wheel, a pickup), so the keys and the wheel go on
    /// from there.
    pub fn follow(&mut self) {
        if !SEEN_NEW.swap(false, Ordering::AcqRel) {
            return;
        }
        let guid = (SEEN_LO.load(Ordering::Relaxed) as u64, SEEN_HI.load(Ordering::Relaxed) as u64);
        if guid == (0, 0) {
            self.active = 1;
            return;
        }
        for (b, items) in self.buckets.iter().enumerate() {
            if let Some(p) = items.iter().position(|i| i.guid == guid) {
                self.active = b as u8 + 2;
                self.cursor[b] = p;
                return;
            }
        }
    }

    /// Key `key` (1-9) pressed: what to equip (None: nothing on that key). Again on the key in hand:
    /// the next item of that key.
    pub fn pick(&mut self, key: u8) -> Option<Option<Item>> {
        if key == 1 {
            self.active = 1;
            return Some(None);
        }
        if !(2..=9).contains(&key) {
            return None;
        }
        let b = usize::from(key - 2);
        let n = self.buckets[b].len();
        if n == 0 {
            return None;
        }
        let cur = self.cursor[b] % n;
        let next = if self.active == key && n > 1 { (cur + 1) % n } else { cur };
        self.cursor[b] = next;
        self.active = key;
        Some(Some(self.buckets[b][next]))
    }

    /// The wheel cycles unarmed and carried weapons. With no weapons, let the game handle the
    /// wheel; the presence of a flashlight in the inventory doesn't fill an empty weapon slot.
    pub fn step(&mut self, dir: i32) -> Option<Option<Item>> {
        let mut ring: Vec<(u8, usize)> = alloc::vec![(1, 0)];
        for (b, items) in self.buckets.iter().enumerate() {
            if b + 2 == 4 {
                continue;
            }
            ring.extend((0..items.len()).map(|c| (b as u8 + 2, c)));
        }
        if ring.len() <= 1 {
            return None;
        }
        let cur = (self.active, if self.active >= 2 { self.cursor[usize::from(self.active - 2)] } else { 0 });
        let at = ring.iter().position(|&r| r == cur).unwrap_or(0) as i32;
        let (key, c) = ring[(at + dir.signum()).rem_euclid(ring.len() as i32) as usize];
        self.active = key;
        if key == 1 {
            return Some(None);
        }
        self.cursor[usize::from(key - 2)] = c;
        Some(Some(self.buckets[usize::from(key - 2)][c]))
    }
}

/// Equips `item` (None: unarmed) into the right hand through the game's equip function. The
/// game thread only (the per-frame step).
#[cfg(not(test))]
pub fn equip(base: usize, item: Option<Item>) -> Option<u32> {
    if !installed() {
        return None;
    }
    let mgr = component(base, 0x19)? + 0x10;
    if let Some(i) = item {
        let loadout = Loadout::read(base)?;
        if !loadout.selectable(&i) || loadout.0[0] == Some(i.guid) { return None; }
    }
    #[repr(C, align(32))]
    struct Opts([u8; 64]);
    #[repr(C, align(16))]
    struct Guid([u64; 2]);
    let mut opts = Opts([0; 64]);
    opts.0[..8].copy_from_slice(&0x0000_0003_0000_0002u64.to_le_bytes());
    opts.0[0x0D..0x0F].copy_from_slice(&0x0101u16.to_le_bytes());
    let guid = match item {
        Some(i) => Guid([i.guid.0, i.guid.1]),
        None => {
            opts.0[0x20..0x24].copy_from_slice(&UNARMED.to_le_bytes());
            Guid([0, 0])
        }
    };
    IN_OUR_CALL.store(true, Ordering::Release);
    // SAFETY: the supported build's equip function (prologue checked at start), with the player's
    // own equipped-weapons component and an item guid read from the player's inventory.
    let r = unsafe {
        let f: unsafe extern "system" fn(usize, *const Guid, u32, *const Opts) -> u32 = core::mem::transmute(base + EQUIP);
        f(mgr, &guid, 0, &opts)
    };
    IN_OUR_CALL.store(false, Ordering::Release);
    Some(r)
}

/// The redirected equip calls: notes the player's own right-hand equips, then the game's function.
#[cfg(not(test))]
unsafe extern "system" fn equip_seen(mgr: usize, guid: *const [u64; 2], slot: u32, opts: usize) -> u32 {
    let base = BASE.load(Ordering::Acquire);
    if !IN_OUR_CALL.load(Ordering::Relaxed) && slot == 0 && component(base, 0x19).is_some_and(|c| c + 0x10 == mgr) {
        let g = if guid.is_null() { [0, 0] } else { guid.read_unaligned() };
        let hash = if ptr(opts) { r32(opts + 0x20) } else { 0 };
        if g != [0, 0] || hash == UNARMED {
            SEEN_LO.store(g[0] as usize, Ordering::Relaxed);
            SEEN_HI.store(g[1] as usize, Ordering::Relaxed);
            SEEN_NEW.store(true, Ordering::Release);
        }
    }
    let f: unsafe extern "system" fn(usize, *const [u64; 2], u32, usize) -> u32 = core::mem::transmute(base + EQUIP);
    f(mgr, guid, slot, opts)
}

/// Dump lines (F11): the items found and the slots.
pub fn dump(base: usize, slots: &Slots, out: &mut Vec<String>) {
    out.push(String::from("== WEAPONS: right-hand items in the inventory (ECS 0x26)"));
    for (n, i) in scan(base).iter().enumerate() {
        out.push(alloc::format!(
            "  [{n}] key {} weapon {:08x} ammo {:08x} firearm {} slots {:?} def40 {:#x} guid {:016x}:{:016x}",
            i.key, i.weapon, i.ammo, i.firearm, &i.slots[..i.nslots], i.def40, i.guid.0, i.guid.1
        ));
    }
    out.push(alloc::format!("  in hand: key {}", slots.active));
    for (b, items) in slots.buckets.iter().enumerate() {
        if !items.is_empty() {
            let l: Vec<String> = items.iter().map(|i| alloc::format!("{:08x}", i.weapon)).collect();
            out.push(alloc::format!("  key {} (cursor {}): {}", b + 2, slots.cursor[b], l.join(" ")));
        }
    }
    if let Some(c) = component(base, 0x19) {
        out.push(alloc::format!("== equipped weapons (ECS 0x19) at {c:#x}"));
        crate::peek::rows(out, c, 0x1D0, "  ");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: u8, w: u32) -> Item {
        Item { catalog: 0, weapon_category: 0, guid: (u64::from(w), 1), key, weapon: w, ammo: 0, firearm: false, slots: [0; 6], nslots: 1, def40: 0 }
    }

    #[test]
    fn r33_exact_catalog_pair_routes_melee_without_forcing_throw() {
        let variants = [
            (0xF59F9D17, 0x8119F208, false), // Claw Hammer
            (0x92B24A47, 0x8119F208, false), // Club Hammer
            (0x72E7B75C, 0x8119F208, false), // Mallet
            (0xC64CC482, 0x8119F208, false), // Torque Wrench
            (0x6531E559, 0x8119F208, false), // Wrench
            (0x3BB4EDF6, 0x8119F208, false), // Claw Hammer (01A)
            (0x573FE73A, 0x8119F208, false), // Claw Hammer (03A)
            (0x2ADA4BA0, 0x8119F208, false), // Pipe Wrench (01B)
            (0x535741A4, 0x8119F208, false), // Wrench (04B)
            (0xBB98E9A9, 0x54B15580, true), // EDC Knife
            (0x3DEF9F33, 0x8852F2F6, true), // Switchblade
        ];
        for (catalog, weapon, firearm) in variants {
            let mut i = item(0, weapon);
            i.catalog = catalog;
            i.firearm = firearm;
            i.slots = [0, 1, 0, 0, 0, 0];
            i.nslots = 2;
            i.key = classify(&i);
            assert_eq!(i.key, 2);
            let mut s = Slots::new();
            s.replace(alloc::vec![i]);
            let class = s.close_range(i.guid);
            assert_eq!(class, CloseRange::Melee);
            assert!(class.melee_layer(firearm, true));
            assert!(class.melee_layer(firearm, false));
            assert!(class.confirmed_combat(Some(false)));
            assert!(!class.targeted_throw(true));
            assert!(!s.observed_bat(i.guid));
            assert!(!native_carried_route(class, true));
            assert!(!r33_catalog_melee(&Item { ammo: 1, ..i }));
            assert!(!r33_catalog_melee(&Item { firearm: !firearm, ..i }));
            assert!(!r33_catalog_melee(&Item { catalog: 0, ..i }));
            assert!(!r33_catalog_melee(&Item { weapon: 0x34C06751, ..i }));
        }
    }

    #[test]
    fn r33_unknown_props_and_existing_native_routes_unchanged() {
        let variants = [
            (0, 0x8119F208, false, 2, CloseRange::ObservedThrowable),
            (0x7834603F, 0x4E569F4C, false, 2, CloseRange::ObservedThrowable),
            (0, 0x54B15580, true, 6, CloseRange::Other),
            (0, 0x8852F2F6, true, 6, CloseRange::Other),
            (0xA17B7528, DUAL_USE_KNIFE, true, 2, CloseRange::ThrowableMelee),
            (0x29E48687, OBSERVED_BAT, false, 2, CloseRange::Melee),
            (0, DEDICATED_GRENADE, true, 6, CloseRange::DedicatedThrowable),
            (0, 0x32E2EB0A, true, 6, CloseRange::Other),
        ];
        for (catalog, weapon, firearm, key, expected) in variants {
            let mut i = item(0, weapon);
            i.catalog = catalog;
            i.firearm = firearm;
            i.slots = [0, 1, 0, 0, 0, 0];
            i.nslots = 2;
            i.key = classify(&i);
            assert_eq!(i.key, key);
            assert!(!r33_catalog_melee(&i));
            let mut s = Slots::new();
            s.replace(alloc::vec![i]);
            assert_eq!(s.close_range(i.guid), expected);
        }
    }

    #[test]
    fn r34_native_category_distinguishes_melee_from_firearms_and_props() {
        // 11 observed weapon-info families cover all 34 catalog entries.
        for w in [0x5a1f4c6e, 0x13619090, 0xf7877dcc, 0x7155cd2c,
            0x8119f208, 0xba5151e7, 0xca3f238f, 0x54b15580,
            0x516b507a, 0x3d928a93, 0x8852f2f6] {
            let mut i = item(0, w);
            i.weapon_category = 1;
            i.firearm = matches!(w, 0x7155cd2c | 0x54b15580 | 0x8852f2f6);
            i.key = classify(&i);
            assert_eq!(i.key, 2);
            let mut slots = Slots::new();
            slots.replace(alloc::vec![i]);
            let expected = if w == DUAL_USE_KNIFE { CloseRange::ThrowableMelee } else { CloseRange::Melee };
            assert_eq!(slots.close_range(i.guid), expected);
            assert!(!native_carried_route(expected, true));
            // A native category alone never widens the explicit release allowlist.
            assert!(!slots.r34_catalog_release(i.guid));
        }
        for (w, category) in [(0x4e569f4c, 0), (DEDICATED_GRENADE, 0),
            (0x5952603e, 2), (0x0b8dbec8, 3)] {
            let mut i = item(0, w);
            i.weapon_category = category;
            assert!(!r34_native_melee(&i));
        }
    }

    #[test]
    fn r34_release_trial_requires_exact_pair_and_native_melee() {
        for (catalog, weapon, firearm) in [
            (0xf59f9d17, 0x8119f208, false),
            (0xc64cc482, 0x8119f208, false),
            (0xbb98e9a9, 0x54b15580, true),
            (0x3def9f33, 0x8852f2f6, true),
        ] {
            let mut i = item(2, weapon);
            i.catalog = catalog;
            i.weapon_category = 1;
            i.firearm = firearm;
            let mut slots = Slots::new();
            slots.replace(alloc::vec![i]);
            assert!(slots.r34_catalog_release(i.guid));
            for bad in [Item { weapon_category: 0, ..i }, Item { catalog: 0, ..i },
                Item { ammo: 1, ..i }, Item { firearm: !firearm, ..i }] {
                slots.replace(alloc::vec![bad]);
                assert!(!slots.r34_catalog_release(bad.guid));
            }
        }
    }

    #[test]
    fn r35_preserves_baseline3_ini_bindings() {
        let baseline = include_str!("../../../config/truekeys-custom-v1.5-candidate-r34.ini");
        let candidate = include_str!("../../../config/truekeys-custom-v1.5-candidate-r35.ini");
        assert_eq!(baseline.split_once('\n').unwrap().1, candidate.split_once('\n').unwrap().1);
    }

    #[test]
    fn r34_preserves_r33_ini_bindings() {
        let r33 = include_str!("../../../config/truekeys-custom-v1.5-candidate-r33.ini");
        let r34 = include_str!("../../../config/truekeys-custom-v1.5-candidate-r34.ini");
        assert_eq!(r33.split_once('\n').unwrap().1, r34.split_once('\n').unwrap().1);
    }

    #[test]
    fn r33_preserves_all_r32_ini_bindings() {
        let r32 = include_str!("../../../config/truekeys-custom-v1.5-candidate-r32.ini");
        let r33 = include_str!("../../../config/truekeys-custom-v1.5-candidate-r33.ini");
        assert_eq!(r32.split_once('\n').unwrap().1, r33.split_once('\n').unwrap().1);
    }

    #[test]
    fn r13_bullet_metadata_excludes_empty_knife_and_throwables() {
        assert!(bullet_metadata(0x5952603e, 2));
        assert!(!bullet_metadata(0, 2));
        assert!(!bullet_metadata(DUAL_USE_KNIFE, 2));
        assert!(!bullet_metadata(OBSERVED_AIM_THROW[0], 2));
        assert!(!bullet_metadata(0x5952603e, 3));
    }

    #[test]
    fn r8_carried_aim_requires_positive_evidence_and_resets() {
        let mut carry = CarriedAim::default();
        assert!(!carry.step(true, false, false));
        assert!(carry.step(true, true, false));
        assert!(carry.step(true, false, false)); // NPC prompt replaces item prompt
        assert!(carry.step(true, false, true)); // attack or cancel held
        assert!(carry.step(true, false, true));
        assert!(!carry.step(true, false, false)); // consumed
        assert!(!carry.step(true, false, true)); // do not steal ordinary melee
        assert!(carry.step(true, true, false));
        assert!(!carry.step(false, true, false)); // menu, changed hand, aim ended
        assert!(!carry.step(true, false, false));
    }

    #[test]
    fn keys_cycle_their_items_and_the_wheel_skips_gadgets() {
        let mut s = Slots::new();
        s.buckets[1] = alloc::vec![item(3, 10), item(3, 11)];
        s.buckets[2] = alloc::vec![item(4, 20)];
        s.buckets[3] = alloc::vec![item(5, 30)];
        assert_eq!(s.pick(3), Some(Some(item(3, 10))));
        assert_eq!(s.pick(3), Some(Some(item(3, 11))), "again: the next sidearm");
        assert_eq!(s.pick(7), None, "nothing on 7");
        assert_eq!(s.pick(1), Some(None));
        // Ring: unarmed, 10, 11, 30 (the gadget 20 left out).
        assert_eq!(s.step(1), Some(Some(item(3, 10))));
        assert_eq!(s.step(1), Some(Some(item(3, 11))));
        assert_eq!(s.step(1), Some(Some(item(5, 30))));
        assert_eq!(s.step(1), Some(None));
        assert_eq!(s.step(-1), Some(Some(item(5, 30))));
    }

    #[test]
    fn discarded_weapons_in_the_inventory_are_not_hotkey_or_scroll_candidates() {
        let bat = item(2, 0x5a1f4c6e);
        let rifle = item(5, 0x83fea5e1);
        let carried = Item { guid: (91, 23), ..rifle };
        let tools = item(4, FLASHLIGHT);
        let mut loadout = Loadout::default();
        loadout.0[4] = Some(carried.guid);
        let selectable = |slots: &Loadout| [bat, rifle, carried, tools].into_iter()
            .filter(|i| slots.selectable(i)).collect();
        let mut s = Slots::new();
        s.replace(selectable(&loadout));
        assert_eq!(s.pick(2), None);
        assert_eq!(s.pick(5), Some(Some(carried)));
        assert_eq!(s.step(1), Some(None));
        assert_eq!(s.step(-1), Some(Some(carried)));

        loadout.0[4] = None;
        s.replace(selectable(&loadout));
        assert_eq!(s.pick(5), None);
        assert_eq!(s.step(1), None);
        assert_eq!(s.step(-1), None);
        assert_eq!(s.pick(4), Some(Some(tools)));
        s.replace(Vec::new());
        assert_eq!(s.pick(4), None);
        assert_eq!(s.active, 1);
        assert_eq!(s.cursor, [0; 8]);

        loadout.0[5] = Some(rifle.guid);
        s.replace(selectable(&loadout));
        assert_eq!(s.pick(5), Some(Some(rifle)));
    }

    #[test]
    fn r4_confirmed_combat_excludes_unknown_knife_gun_and_stale_hand() {
        assert!(CloseRange::Other.confirmed_combat(Some(true)));
        assert!(CloseRange::Melee.confirmed_combat(Some(false)));
        for hand in [CloseRange::Other, CloseRange::ThrowableMelee] {
            assert!(!hand.confirmed_combat(Some(false)));
        }
        for classification in [CloseRange::Other, CloseRange::Melee, CloseRange::ThrowableMelee] {
            assert!(!classification.confirmed_combat(None));
        }
    }

    #[test]
    fn r5_observed_throwables_keep_unaimed_melee_and_native_aim_attack() {
        use crate::config::{Config, What, key_code};
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r5.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let m1 = key_code("Mouse1").unwrap();
        let m2 = key_code("Mouse2").unwrap();
        let v = key_code("V").unwrap();
        let f23 = key_code("F23").unwrap();
        let f12 = key_code("F12").unwrap();

        for hash in OBSERVED_AIM_THROW {
            let mut object = item(0, hash);
            object.slots = [0, 1, 0, 0, 0, 0];
            object.nslots = 2;
            object.key = classify(&object);
            assert_eq!(object.key, 2);
            let mut s = Slots::new();
            s.replace(alloc::vec![object]);
            let range = s.close_range(object.guid);
            assert_eq!(range, CloseRange::ObservedThrowable);
            // Preserve all R4 unaimed routing, including independent V grapple.
            assert!(range.melee_layer(false, false) && range.exclusive(false));
            assert!(range.confirmed_combat(Some(false)));
            let on = alloc::vec![alloc::string::String::from("melee"), alloc::string::String::from("melee_combat")];
            let chain = cfg.with_layer(cfg.with_layer(cfg.chain("foot", false), "melee"), "melee_combat");
            let (chain, _) = cfg.with_combat_held_layers(chain, &on, &[], true);
            assert!(matches!(cfg.lookup(&chain, m1).unwrap()[0].what, What::Key(k) if k == f23));
            assert!(cfg.lookup(&chain, v).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == f12)));
            // While aiming, the melee layer and combat opt-in are both disabled,
            // so existing aim_throw owns LMB without F23 or exclusive suppression.
            let melee = range.melee_layer(false, true);
            let combat = melee && range.confirmed_combat(Some(false));
            assert!(!melee && !combat && !range.exclusive(true));
            let (chain, layers) = cfg.with_combat_held_layers(cfg.chain("foot", true), &[], &[m2], combat);
            assert!(layers.iter().any(|n| n == "aim_throw"));
            let targets = cfg.lookup(&chain, m1).unwrap();
            assert_eq!(targets.len(), 1);
            assert!(matches!(targets[0].what, What::Key(k) if k == m1));
            assert!(!range.confirmed_combat(None));
        }
    }

    #[test]
    fn r6_throw_isolation_requires_a_live_known_throwable() {
        for range in [CloseRange::ObservedThrowable, CloseRange::ThrowableMelee] {
            assert!(range.targeted_throw(true));
            assert!(!range.targeted_throw(false));
        }
        for range in [CloseRange::Other, CloseRange::Melee] {
            assert!(!range.targeted_throw(true));
            assert!(!range.targeted_throw(false));
        }
    }

    #[test]
    fn r6_melee_exclusive_only_expands_confirmed_combat() {
        let empty = CloseRange::Other;
        // R5 unaimed empty-hand clicks were additive. R6 is exclusive.
        assert!(!empty.exclusive_melee(false, true, false));
        assert!(empty.exclusive_melee(false, true, true));
        // R4 locked-on melee remains exclusive even in older candidates.
        assert!(empty.exclusive_melee(true, true, false));
        assert!(empty.exclusive_melee(true, true, true));
        // A failed hand read, unknown object or guarded non-combat scenario
        // keeps the legacy additive empty-hand route.
        for aim in [false, true] {
            assert!(!empty.exclusive_melee(aim, false, true));
        }
        // Known melee weapons retain R5 exclusive unaimed behavior.
        assert!(CloseRange::Melee.exclusive_melee(false, false, true));
    }

    #[test]
    fn r5_exception_is_not_a_blanket_slot_two_reclassification() {
        let ordinary = item(2, 0x5a1f4c6e);
        let mut same_hash_firearm = item(2, OBSERVED_AIM_THROW[0]);
        same_hash_firearm.firearm = true;
        let mut same_hash_nonmelee = item(4, OBSERVED_AIM_THROW[1]);
        same_hash_nonmelee.ammo = 1;
        let mut s = Slots::new();
        s.replace(alloc::vec![ordinary, same_hash_firearm, same_hash_nonmelee]);
        assert_eq!(s.close_range(ordinary.guid), CloseRange::Melee);
        assert!(s.close_range(ordinary.guid).melee_layer(false, true));
        assert_eq!(s.close_range(same_hash_firearm.guid), CloseRange::Other);
        assert_eq!(s.close_range(same_hash_nonmelee.guid), CloseRange::Other);
        assert!(CloseRange::Other.confirmed_combat(Some(true)));
    }

    #[test]
    fn close_range_knife_and_standard_melee_preserve_aimed_throw_and_gun_input() {
        let mut knife = item(0, DUAL_USE_KNIFE);
        knife.firearm = true;
        knife.slots = [0, 1, 0, 0, 0, 0];
        knife.nslots = 2;
        knife.key = classify(&knife);
        assert_eq!(knife.key, 2);
        let mut bat = item(0, 0x5a1f4c6e);
        bat.slots = [0, 1, 0, 0, 0, 0];
        bat.nslots = 2;
        bat.key = classify(&bat);
        assert_eq!(bat.key, 2);
        let mut firearm = item(0, 0x32e2eb0a);
        firearm.firearm = true;
        firearm.slots = [0, 1, 2, 3, 0, 0];
        firearm.nslots = 4;
        firearm.key = classify(&firearm);
        let gadget = item(4, FLASHLIGHT);

        let mut s = Slots::new();
        s.replace(alloc::vec![knife, bat, firearm, gadget]);
        let k = s.close_range(knife.guid);
        assert_eq!(k, CloseRange::ThrowableMelee);
        assert!(k.melee_layer(true, false) && k.exclusive(false));
        assert!(!k.melee_layer(true, true) && !k.exclusive(true));
        // Keep the intended behavior even if a future game build reports a different fire type.
        assert!(!k.melee_layer(false, true));
        let b = s.close_range(bat.guid);
        assert_eq!(b, CloseRange::Melee);
        assert!(s.observed_bat(bat.guid));
        assert!(!s.observed_bat(knife.guid));
        assert!(b.melee_layer(false, false) && b.exclusive(false));
        assert!(b.melee_layer(false, true) && !b.exclusive(true));
        let f = s.close_range(firearm.guid);
        assert_eq!(f, CloseRange::Other);
        assert!(!f.melee_layer(true, false) && !f.melee_layer(true, true));
        assert!(!f.exclusive(false));
        let g = s.close_range(gadget.guid);
        assert_eq!(g, CloseRange::Other);
        assert!(g.melee_layer(false, false) && !g.exclusive(false));
        assert_eq!(s.close_range((999, 999)), CloseRange::Other);
    }

    #[test]
    fn r28_confirmed_grenade_never_enters_melee_or_precision_throw() {
        let mut grenade = item(2, DEDICATED_GRENADE);
        grenade.slots = [0, 1, 0, 0, 0, 0];
        grenade.nslots = 2;
        grenade.key = classify(&grenade);
        assert_eq!(grenade.key, 6);
        let mut s = Slots::new();
        s.replace(alloc::vec![grenade]);
        let class = s.close_range(grenade.guid);
        assert_eq!(class, CloseRange::DedicatedThrowable);
        assert!(!class.confirmed_combat(Some(false)));
        assert!(!class.targeted_throw(true));
        for aim in [false, true] {
            assert!(!class.melee_layer(false, aim));
            assert!(!class.exclusive_melee(aim, false, true));
        }
    }

    #[test]
    fn classifies_by_slots() {
        let mut i = item(0, 1);
        i.slots = [0, 4, 0, 0, 0, 0];
        i.nslots = 2;
        assert_eq!(classify(&i), 5);
        i.slots = [0, 2, 0, 0, 0, 0];
        assert_eq!(classify(&i), 3);
        i.nslots = 1;
        assert_eq!(classify(&i), 4, "hand only, no ammo: a gadget");
        i.firearm = true;
        assert_eq!(classify(&i), 6);
        i.weapon = BINOCULARS;
        assert_eq!(classify(&i), 4);
    }
}
