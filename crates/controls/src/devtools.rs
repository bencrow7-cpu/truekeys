//! Debug tools on two keys (research tools first written by Night6767), files next to the game:
//!
//! - **Dump key**: `truekeys-dump-<n>.txt`, read only: what the plug-in sees now (state, keys, layers),
//!   every mapping of the game's controls grouped by its input context (active contexts first),
//!   the camera's look block, and the weapon slots / inventory. In a menu also the menus' focus
//!   trees (`truekeys-menu-tree-<n>.txt`, menu.rs). And a scan of the process memory for
//!   `INPUT_` names on a thread of its own (`truekeys-names-<n>.txt`): names matched against the
//!   game's controls, for actions data/actions.tsv has no name for.
//! - **Record key**: starts / stops a recording, `truekeys-timeline-<n>.txt`: per frame where something
//!   changed, the held keys, the actions the plug-in drives and their values, the mouse; which
//!   input contexts are active whenever that changes; the player's equipped-weapons component
//!   (ECS 0x19) byte changes; with `write_watch = on` ([options]) also each code address that wrote
//!   the equipped weapon (hardware watchpoints, watch.rs), reported when the recording stops.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;
use core::sync::atomic::{AtomicBool, Ordering};

use host::sys::{self, File, WidePath};

use crate::peek::{copy, obj, ptr, r32, r64, r8, rel};

/// The game's control system (the mapper): controls (`+0x44` count, `+0x48` array, 0x160 each,
/// `+0x128` name hash, `+0x04 / +0x08` its mappings) and the per-source records (`+0x2F0`).
const MAPPER: usize = 0x0AB7_7B90;
const CONTROLS: usize = 0x0AB7_7BD4;
const CONTROL_SIZE: usize = 0x160;
const SOURCES: usize = 0x0AB7_7E80;
/// Mapping classes (vtable RVAs).
const PLAIN: usize = 0x065B_4C80;
const STEPS: usize = 0x065B_4E00;
const THRESHOLD: usize = 0x065B_4F20;

pub struct Dev {
    f11: bool,
    f8: bool,
    rec: Option<Rec>,
    last_mode: Option<bool>,
    auto_count: u32,
    continuous_at: u64,
    continuous_started: bool,
    pub write_watch: bool,
}

struct Rec {
    file: File,
    n: u32,
    t0: u64,
    last: String,
    ctx_sig: u64,
    ctx_at: u64,
    comp19: usize,
    comp19_was: Vec<u8>,
    lines: u32,
    hits: Vec<u32>,
    last_input: String,
    automatic: bool,
    flush_at: u64,
}

/// What the step hands the recorder each frame.
pub struct Frame<'a> {
    pub state: &'a str,
    pub layer: &'a str,
    pub held: &'a [u16],
    pub values: &'a BTreeMap<usize, f32>,
    pub mouse: (i32, i32),
    pub name: &'a dyn Fn(usize) -> String,
    pub hashes: &'a [u32],
    pub pad_mode: bool,
}

static NAMES_RUNNING: AtomicBool = AtomicBool::new(false);

impl Dev {
    pub const fn new() -> Self {
        Dev { f11: false, f8: false, rec: None, last_mode: None, auto_count: 0, continuous_at: 0, continuous_started: false, write_watch: false }
    }

    /// Whether dump / record keys changed since the last call to [`Dev::keys`].
    pub fn wants(&self, f11: bool, f8: bool) -> bool {
        f11 != self.f11 || f8 != self.f8
    }

    /// Dump / record key presses (with the game's window in front). Returns log lines.
    pub fn keys(&mut self, base: usize, f11: bool, f8: bool, header: &str, hashes: &[u32], name_of: &dyn Fn(u32) -> String, extra: &mut dyn FnMut(&mut Vec<String>)) -> Vec<String> {
        let mut log = Vec::new();
        if f11 && !self.f11 {
            log.extend(self.dump(base, header, hashes, name_of, extra, true));
        }
        if f8 && !self.f8 {
            log.extend(self.toggle_recording(base, header, false));
        }
        self.f11 = f11;
        self.f8 = f8;
        log
    }

    fn dump(&mut self, base: usize, header: &str, hashes: &[u32], name_of: &dyn Fn(u32) -> String,
        extra: &mut dyn FnMut(&mut Vec<String>), scan_names: bool) -> Vec<String> {
        let mut out = alloc::vec![String::from(header)];
        atlas(base, name_of, &mut out);
        camera_block(base, &mut out);
        extra(&mut out);
        let result = new_capture("dump").map(|(n, mut file)| {
            let ok = file.write(out.join("\n").as_bytes());
            file.flush();
            (n, ok)
        });
        crate::menu::ask_dump();
        let scan = scan_names && names_start(base, hashes);
        let msg = match result { Some((n, ok)) => alloc::format!("Diagnostic dump {n}: truekeys-dump-{n}.txt ({}); menu trees asked; name scan started={scan}", if ok { "written" } else { "FAILED" }), None => String::from("Diagnostic dump: could not reserve file") };
        let _ = write("truekeys-diagnostic-status.txt", &[msg.clone()]);
        alloc::vec![msg]
    }

    fn toggle_recording(&mut self, base: usize, header: &str, automatic: bool) -> Vec<String> {
        let mut log = Vec::new();
            match self.rec.take() {
                Some(mut r) => {
                    crate::hooks::diagnostic_pad_capture(false);
                    let mut tail = String::new();
                    if self.write_watch && !r.automatic {
                        let threads = host::watch::arm(false);
                        let hits = host::watch::HITS.load(Ordering::Relaxed);
                        let _ = write!(tail, "write watch off ({threads} threads); {hits} write(s) to the equipped weapon, last 64 by code address:\n");
                        let mut by: BTreeMap<usize, u32> = BTreeMap::new();
                        for s in &host::watch::RING[..(hits as usize).min(64)] {
                            *by.entry(s.load(Ordering::Relaxed)).or_default() += 1;
                        }
                        for (rip, n) in by {
                            let _ = writeln!(tail, "  {} x{n} (slot {})", rel(base, rip & !1), rip & 1);
                        }
                    }
                    let _ = writeln!(tail, "recording stopped after {} ms, {} lines", sys::now_ms().saturating_sub(r.t0), r.lines);
                    r.file.write(tail.as_bytes());
                    r.file.flush();
                    let msg = alloc::format!("Diagnostic recording {} stopped (truekeys-timeline-{}.txt)", r.n, r.n);
                    let _ = write("truekeys-diagnostic-status.txt", &[msg.clone()]);
                    log.push(msg);
                }
                None => {
                    match new_capture("timeline") {
                        Some((n, mut file)) => {
                            let comp19 = crate::weapons::component(base, 0x19).unwrap_or(0);
                            let mut head = alloc::format!("{header}\nrecording {n} ({}): ms state layer | keys | actions | mouse\n", if automatic { "automatic comparison" } else { "manual" });
                            if self.write_watch && !automatic && comp19 != 0 {
                                host::watch::TARGETS[0].store(comp19 + 0x88, Ordering::Relaxed);
                                host::watch::TARGETS[1].store(comp19 + 0x90, Ordering::Relaxed);
                                host::watch::HITS.store(0, Ordering::Relaxed);
                                let threads = host::watch::arm(true);
                                let _ = writeln!(head, "write watch on the equipped weapon ({:#x} +0x88 / +0x90) in {threads} threads", comp19);
                            }
                            let _ = writeln!(head, "DIAG_INPUT: pre-filter writer bits/axes (may include stand-ins); native nonzero read IDs/hashes, last observed source (may be stale/zero); not proof of action execution");
                            file.write(head.as_bytes());
                            file.flush();
                            let comp19_was = if comp19 != 0 { copy(comp19, 0x1D0).unwrap_or_default() } else { Vec::new() };
                            let hits = crate::hooks::learn::HITS.iter().map(|hit| hit.load(Ordering::Relaxed)).collect();
                            crate::hooks::diagnostic_pad_capture(true);
                            self.rec = Some(Rec { file, n, t0: sys::now_ms(), last: String::new(), ctx_sig: 0, ctx_at: 0, comp19, comp19_was, lines: 0, hits, last_input: String::new(), automatic, flush_at: sys::now_ms() });
                            let msg = alloc::format!("Diagnostic recording {n} started (truekeys-timeline-{n}.txt; {}; Home stops it)", if automatic { "automatic comparison" } else { "manual" });
                            let _ = write("truekeys-diagnostic-status.txt", &[msg.clone()]);
                            log.push(msg);
                        }
                        None => {
                            let msg = String::from("Diagnostic recording: could not create the file");
                            let _ = write("truekeys-diagnostic-status.txt", &[msg.clone()]);
                            log.push(msg);
                        }
                    }
                }
            }
        log
    }

    /// Bounded captures on device transitions, independent of Home delivery.
    /// Manual recording is never interrupted by the automatic recorder.
    pub fn auto_compare(&mut self, base: usize, pad_mode: bool, header: &str) -> Vec<String> {
        let mut log = Vec::new();
        let previous = self.last_mode.replace(pad_mode);
        if previous.is_none() && self.rec.is_none() {
            let msg = String::from("RC3 automatic comparison armed: Home toggles manual recording; End dumps; device changes start bounded clips.");
            let _ = write("truekeys-diagnostic-status.txt", &[msg.clone()]);
            log.push(msg);
        }
        let changed = previous.is_some_and(|old| old != pad_mode) || (previous.is_none() && pad_mode);
        let expired = self.rec.as_ref().is_some_and(|r| r.automatic
            && sys::now_ms().saturating_sub(r.t0) >= 120_000);
        if self.rec.as_ref().is_some_and(|r| r.automatic) && (expired || changed) {
            log.extend(self.toggle_recording(base, header, true));
        }
        if changed && self.rec.is_none() && !self.f8 && self.auto_count < 12 {
            self.auto_count += 1;
            log.extend(self.toggle_recording(base, header, true));
        }
        log
    }

    /// RC4 diagnostic candidate: begin on the first usable frame, rotate every
    /// two minutes or device change, and snapshot native mappings without a key.
    /// The explicit Home/End tools remain optional bookmarks. A failed open
    /// retries after five seconds, not every frame.
    pub fn continuous(&mut self, base: usize, pad_mode: bool, header: &str,
        hashes: &[u32], name_of: &dyn Fn(u32) -> String, extra: &mut dyn FnMut(&mut Vec<String>)) -> Vec<String> {
        let mut log = Vec::new();
        let now = sys::now_ms();
        let first = !self.continuous_started;
        let changed = self.last_mode.replace(pad_mode).is_some_and(|old| old != pad_mode);
        let expired = self.rec.as_ref().is_some_and(|r| now.saturating_sub(r.t0) >= 120_000);
        if (first && self.continuous_at == 0) || changed || expired || (self.rec.is_none() && now.saturating_sub(self.continuous_at) >= 5000) {
            if self.rec.is_some() { log.extend(self.toggle_recording(base, header, true)); }
            self.continuous_at = now;
            if first { log.push(String::from("RC4 continuous diagnostics: automatic timeline, native dump and name scan.")); }
            log.extend(self.toggle_recording(base, header, true));
            if let Some(n) = self.rec.as_ref().map(|r| r.n) {
                self.continuous_started = true;
                log.extend(self.dump(base, header, hashes, name_of, extra, first));
                let msg = alloc::format!("RC4 recording active: truekeys-timeline-{n}.txt; automatic native dump requested");
                let _ = write("truekeys-diagnostic-status.txt", &[msg.clone()]);
                log.push(msg);
            }
        }
        log
    }

    /// One frame of the recording.
    pub fn frame(&mut self, base: usize, f: &Frame, name_of: &dyn Fn(u32) -> String) {
        let Some(r) = self.rec.as_mut() else { return };
        let now = sys::now_ms();
        let t = now.saturating_sub(r.t0);
        let mut line = alloc::format!("{} {} |", f.state, f.layer);
        for &k in f.held {
            let _ = write!(line, " {}", crate::config::key_name(k));
        }
        line.push_str(" |");
        for (&id, &v) in f.values {
            if v != 0.0 {
                let _ = write!(line, " {}={v:.2}", (f.name)(id));
            }
        }
        let moved = f.mouse != (0, 0);
        if moved {
            let _ = write!(line, " | mouse {:+},{:+}", f.mouse.0, f.mouse.1);
        }
        let mut out = String::new();
        if line != r.last || moved {
            let _ = writeln!(out, "{:>7} {line}", t);
            r.last = line;
        }
        // Correlate native nonzero reads with pre-filter writer state. Only during
        // a manual recording; the action IDs remain visible even without labels.
        let pad = crate::hooks::diagnostic_pad_snapshot();
        let mut input = alloc::format!(
            "mode={} raw_buttons={:#010x} LT={:.2} RT={:.2} LS={:.2},{:.2} RS={:.2},{:.2} | native_nonzero_reads:",
            if f.pad_mode { "pad" } else { "kbm" }, pad[0],
            f32::from_bits(pad[1]), f32::from_bits(pad[2]), f32::from_bits(pad[3]),
            f32::from_bits(pad[4]), f32::from_bits(pad[5]), f32::from_bits(pad[6])
        );
        for (id, hit) in crate::hooks::learn::HITS.iter().enumerate() {
            let current = hit.load(Ordering::Relaxed);
            let changed = current != r.hits[id];
            r.hits[id] = current;
            if changed {
                let hash = f.hashes.get(id).copied().unwrap_or(0);
                let src = crate::hooks::learn::SOURCES[id].load(Ordering::Relaxed);
                let _ = write!(input, " {}(id={id:#05x},hash={hash:#010x},last_src={src:#x})", (f.name)(id));
            }
        }
        if input != r.last_input {
            let _ = writeln!(out, "{:>7} DIAG_INPUT {input}", t);
            r.last_input = input;
        }
        // Active contexts, every ~250 ms: the list when it changes.
        if now >= r.ctx_at + 250 {
            r.ctx_at = now;
            let ctxs = active_contexts(base, name_of);
            let sig = ctxs.iter().fold(0u64, |a, (o, _)| a.rotate_left(9) ^ *o as u64);
            if sig != r.ctx_sig {
                r.ctx_sig = sig;
                let _ = writeln!(out, "{:>7} CONTEXTS {}", t, ctxs.iter().map(|(o, s)| alloc::format!("{o:#x}[{s}]")).collect::<Vec<_>>().join(" "));
            }
        }
        // The equipped-weapons component: bytes that changed.
        if r.comp19 != 0 {
            if let Some(now_b) = copy(r.comp19, 0x1D0) {
                if now_b.len() == r.comp19_was.len() && now_b != r.comp19_was {
                    let mut l = alloc::format!("{:>7} EQUIPPED", t);
                    let mut i = 0;
                    while i < now_b.len() {
                        if now_b[i..i + 8] != r.comp19_was[i..i + 8] {
                            let (a, b) = (u64::from_le_bytes(r.comp19_was[i..i + 8].try_into().unwrap_or([0; 8])), u64::from_le_bytes(now_b[i..i + 8].try_into().unwrap_or([0; 8])));
                            let _ = write!(l, " +{i:#x} {a:#x}->{b:#x}");
                        }
                        i += 8;
                    }
                    let _ = writeln!(out, "{l}");
                }
                r.comp19_was = now_b;
            }
        }
        if !out.is_empty() {
            r.lines += out.lines().count() as u32;
            r.file.write(out.as_bytes());
        }
        if now.saturating_sub(r.flush_at) >= 1000 {
            r.flush_at = now;
            r.file.flush();
        }
    }
}

pub(crate) fn new_capture(kind: &str) -> Option<(u32, File)> {
    let dir = sys::exe_dir();
    let names = sys::file_names(&dir, &alloc::format!("truekeys-{kind}-*.txt"));
    let start = crate::runfiles::next_capture_number(&names, kind);
    for offset in 0..32 {
        let n = start.checked_add(offset)?;
        let path = WidePath::join(&[&dir], &alloc::format!("truekeys-{kind}-{n}.txt"));
        if let Some(file) = File::create_new(&path) { return Some((n, file)); }
    }
    None
}

fn write(name: &str, lines: &[String]) -> bool {
    let mut text = lines.join("\n");
    text.push('\n');
    sys::write_file_atomic(&WidePath::join(&[&sys::exe_dir()], name), text.as_bytes())
}

/// The game's controls: (count, array).
fn controls(base: usize) -> Option<(usize, usize)> {
    let count = r32(base + CONTROLS) as usize;
    let at = r64(base + CONTROLS + 4);
    (count > 0 && count < 100_000 && ptr(at)).then_some((count, at))
}

/// RC5 fast, read-only mapper check. No full atlas scan or game writes on the input path.
pub(crate) fn script_activity_owner(base: usize) -> Option<usize> {
    let (count, at) = controls(base)?;
    crate::script_activity::owner(|index, hash| {
        if index >= count { return None; }
        let c = at + index * CONTROL_SIZE;
        if r32(c + 0x128) != hash { return None; }
        let header = copy(c + 4, 12)?;
        let n = u32::from_le_bytes(header[0..4].try_into().ok()?) as usize;
        let list = u64::from_le_bytes(header[4..12].try_into().ok()?) as usize;
        if n == 0 { return Some(0); }
        if n > 16 || !ptr(list) { return None; }
        let entries = copy(list, n * 8)?;
        let mut active = 0;
        for raw in entries.chunks_exact(8) {
            let m = u64::from_le_bytes(raw.try_into().ok()?) as usize;
            if !ptr(m) { return None; }
            let row = copy(m, 0x48)?;
            if usize::from(u16::from_le_bytes(row[0x18..0x1a].try_into().ok()?)) != index { return None; }
            if row[0x41] != 1 { continue; }
            let owner = u64::from_le_bytes(row[8..16].try_into().ok()?) as usize;
            if !ptr(owner) || (active != 0 && active != owner) { return None; }
            active = owner;
        }
        Some(active)
    }).filter(|&owner| r64(owner).checked_sub(base) == Some(0x065b4f50) && r32(owner + 0x10) == 6)
}

/// Every mapping: the controls' own lists and every source record's two lists.
fn mappings(base: usize) -> Vec<usize> {
    let mut out = Vec::new();
    if let Some((count, at)) = controls(base) {
        for i in 0..count {
            let c = at + i * CONTROL_SIZE;
            let (n, list) = (r32(c + 4) as usize, r64(c + 8));
            if n > 0 && n <= 16 && ptr(list) {
                out.extend((0..n).map(|k| r64(list + 8 * k)));
            }
        }
    }
    let groups = r32(base + SOURCES) as usize & 0x0FFF_FFFF;
    let g = r64(base + SOURCES + 8);
    if groups > 0 && groups < 4096 && ptr(g) {
        if let Some(m) = copy(g, groups * 0x790) {
            let rd32 = |o: usize| u32::from_le_bytes(m[o..o + 4].try_into().unwrap_or([0; 4]));
            let rd64 = |o: usize| u64::from_le_bytes(m[o..o + 8].try_into().unwrap_or([0; 8])) as usize;
            for k in 0..groups {
                let blk = k * 0x790;
                for j in 0..16 {
                    if m[blk + j] >= 0x80 {
                        continue;
                    }
                    let r = blk + 0x10 + j * 0x78;
                    for (n, p) in [(rd32(r + 0xC) as usize, rd64(r + 0x10)), (rd32(r + 0x1C) as usize, rd64(r + 0x20))] {
                        if n > 0 && n <= 256 && ptr(p) {
                            if let Some(l) = copy(p, n * 8) {
                                out.extend((0..n).map(|q| u64::from_le_bytes(l[q * 8..q * 8 + 8].try_into().unwrap_or([0; 8])) as usize));
                            }
                        }
                    }
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out.retain(|&m| ptr(m));
    out
}

fn source_name(s: u32) -> String {
    match s {
        0xF000 => String::from("-"),
        0..=0xFF => crate::config::key_name(s as u16),
        0x1000..=0x10FF => alloc::format!("kbm:{:#x}", s & 0xFF),
        0x3000..=0x30FF => alloc::format!("pad:{:#x}", s & 0xFF),
        _ => alloc::format!("{s:#x}"),
    }
}

/// One mapping: (owner context, active, line).
fn mapping_line(base: usize, ctl: Option<(usize, usize)>, m: usize, name_of: &dyn Fn(u32) -> String) -> Option<(usize, bool, String)> {
    let mb = copy(m, 0x48)?;
    let rd64 = |o: usize| u64::from_le_bytes(mb[o..o + 8].try_into().unwrap_or([0; 8])) as usize;
    let index = usize::from(u16::from_le_bytes([mb[0x18], mb[0x19]]));
    let hash = ctl.filter(|&(n, _)| index < n).map_or(0, |(_, at)| r32(at + index * CONTROL_SIZE + 0x128));
    let kind = match rd64(0).wrapping_sub(base) {
        PLAIN => "plain",
        STEPS => "steps",
        THRESHOLD => "thresh",
        _ => "other",
    };
    let set = rd64(0x10);
    let (n, entries) = (r32(set + 4) as usize, r64(set + 8));
    let mut ents = String::new();
    if n > 0 && n <= 32 && ptr(entries) {
        for j in 0..n {
            let e = entries + 12 * j;
            let (a, b, mode) = (r32(e), r32(e + 4), r32(e + 8) & 0xFF);
            let _ = write!(ents, "{}{}{} m{mode}", if j > 0 { ", " } else { "" }, source_name(a), if b == 0xF000 { String::new() } else { alloc::format!("+{}", source_name(b)) });
        }
    }
    let active = mb[0x41] == 1;
    let state = u32::from_le_bytes(mb[0x1C..0x20].try_into().unwrap_or([0; 4]));
    Some((rd64(8), active, alloc::format!("{:<36} ctl {index:#05x} {kind:<6} {} st {state} : {ents}", name_of(hash), if active { "ACTIVE" } else { "off   " })))
}

fn atlas(base: usize, name_of: &dyn Fn(u32) -> String, out: &mut Vec<String>) {
    let ctl = controls(base);
    let mut groups: BTreeMap<usize, Vec<(bool, String)>> = BTreeMap::new();
    for m in mappings(base) {
        if let Some((owner, active, line)) = mapping_line(base, ctl, m, name_of) {
            groups.entry(owner).or_default().push((active, line));
        }
    }
    let mut order: Vec<(usize, usize, usize)> = groups.iter().map(|(o, v)| (*o, v.iter().filter(|x| x.0).count(), v.len())).collect();
    order.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out.push(alloc::format!("\n== MAPPINGS by input context ({} contexts; mapper at game+{MAPPER:#x})", order.len()));
    for (owner, act, total) in order {
        let extra = if ptr(owner) { alloc::format!("vt {} type {:#x} prio {:#x}/{:#x}", rel(base, r64(owner)), r32(owner + 0x10), r32(owner + 0x130), r32(owner + 0x134)) } else { String::new() };
        out.push(alloc::format!("\n-- context {owner:#x} {extra}: {act} active of {total}"));
        let mut lines = groups.remove(&owner).unwrap_or_default();
        lines.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        out.extend(lines.into_iter().map(|(_, l)| alloc::format!("   {l}")));
    }
}

/// The input contexts with an active mapping, with a few of their action names.
fn active_contexts(base: usize, name_of: &dyn Fn(u32) -> String) -> Vec<(usize, String)> {
    let ctl = controls(base);
    let mut by: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let Some((n, at)) = ctl else { return Vec::new() };
    for i in 0..n {
        let c = at + i * CONTROL_SIZE;
        let (k, list) = (r32(c + 4) as usize, r64(c + 8));
        if k == 0 || k > 16 || !ptr(list) {
            continue;
        }
        for j in 0..k {
            let m = r64(list + 8 * j);
            if ptr(m) && r8(m + 0x41) == 1 {
                let v = by.entry(r64(m + 8)).or_default();
                if v.len() < 2 {
                    v.push(name_of(r32(c + 0x128)));
                }
            }
        }
    }
    by.into_iter().map(|(o, v)| (o, v.join(","))).collect()
}

fn camera_block(base: usize, out: &mut Vec<String>) {
    let block = crate::camera::LAST_BLOCK.load(Ordering::Relaxed);
    out.push(alloc::format!("\n== CAMERA look block {block:#x} (last filled by the look function; 0x700 bytes)"));
    if !ptr(block) {
        out.push(String::from("  none yet (move the mouse in play first)"));
        return;
    }
    crate::peek::rows(out, block, 0x700, "  ");
    for off in [0xA0usize, 0x140, 0x1C0, 0x240, 0x2C0, 0x340, 0x3D0, 0x450, 0x4D0, 0x550, 0x5F0, 0x670] {
        let node = block + off;
        let core = r64(node + 0x38);
        out.push(alloc::format!("  node +{off:#x}: vt {} inputs {} core {core:#x}{}", rel(base, r64(node)), r32(node + 0xC), if obj(base, core) { alloc::format!(" (vt {})", rel(base, r64(core))) } else { String::new() }));
    }
}

// --- INPUT_ name scan (F11), on a thread of its own ---------------------------------------------

struct ScanArgs {
    hashes: Vec<u32>,
    mapped: Vec<bool>,
    n: u32,
    file: File,
}

fn names_start(base: usize, hashes: &[u32]) -> bool {
    if NAMES_RUNNING.swap(true, Ordering::AcqRel) {
        return false;
    }
    // Which of the plug-in's actions (by hash) have a mapping in the game's controls.
    let mut mapped_hashes: Vec<u32> = Vec::new();
    if let Some((n, at)) = controls(base) {
        for i in 0..n {
            let c = at + i * CONTROL_SIZE;
            if r32(c + 4) != 0 {
                mapped_hashes.push(r32(c + 0x128));
            }
        }
    }
    let mapped = hashes.iter().map(|h| mapped_hashes.contains(h)).collect();
    let Some((n, file)) = new_capture("names") else {
        NAMES_RUNNING.store(false, Ordering::Release);
        return false;
    };
    let args = alloc::boxed::Box::new(ScanArgs { hashes: hashes.to_vec(), mapped, n, file });
    let p = alloc::boxed::Box::into_raw(args) as usize;
    if !host::watch::spawn(names_thread, p) {
        // SAFETY: the box made above, not handed to a thread.
        drop(unsafe { alloc::boxed::Box::from_raw(p as *mut ScanArgs) });
        NAMES_RUNNING.store(false, Ordering::Release);
        return false;
    }
    true
}

unsafe extern "system" fn names_thread(p: usize) -> u32 {
    let mut args = alloc::boxed::Box::from_raw(p as *mut ScanArgs);
    names_scan(&mut args);
    NAMES_RUNNING.store(false, Ordering::Release);
    0
}

fn names_scan(a: &mut ScanArgs) {
    let t0 = sys::now_ms();
    let mut found: BTreeMap<String, u32> = BTreeMap::new();
    let name_char = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_';
    let mut scanned = 0usize;
    let mut at = 0x1_0000usize;
    const PIECE: usize = 4 << 20;
    while at < 0x7FFF_FFFF_0000 {
        let Some(r) = sys::query(at) else { break };
        let next = r.base.saturating_add(r.size).max(at + 0x1000);
        if r.readable() && (r.kind == 0x2_0000 || r.kind == 0x100_0000) && r.protect & 0x300 == 0 {
            let mut off = 0;
            while off < r.size {
                let len = PIECE.min(r.size - off);
                if let Some(buf) = copy(r.base + off, len) {
                    scanned += len;
                    let mut i = 0;
                    while i + 6 <= buf.len() {
                        let Some(p) = buf[i..].windows(6).position(|w| w == b"INPUT_") else { break };
                        let s = i + p;
                        let mut e = s + 6;
                        while e < buf.len() && name_char(buf[e]) {
                            e += 1;
                        }
                        if e - s > 8 && e - s < 80 {
                            *found.entry(String::from_utf8_lossy(&buf[s..e]).into_owned()).or_default() += 1;
                        }
                        i = s + 6;
                    }
                    const W: &[u8] = b"I\0N\0P\0U\0T\0_\0";
                    let mut i = 0;
                    while i + W.len() <= buf.len() {
                        let Some(p) = buf[i..].windows(W.len()).position(|w| w == W) else { break };
                        let s = i + p;
                        let mut e = s + W.len();
                        while e + 1 < buf.len() && buf[e + 1] == 0 && name_char(buf[e]) {
                            e += 2;
                        }
                        if (e - s) / 2 > 8 && (e - s) / 2 < 80 {
                            *found.entry(buf[s..e].iter().step_by(2).map(|&b| b as char).collect()).or_default() += 1;
                        }
                        i = s + W.len();
                    }
                }
                off += if len > 256 && off + len < r.size { len - 256 } else { len };
            }
        }
        at = next;
    }
    let mut out = alloc::vec![alloc::format!(
        "INPUT_ name scan {}: {} MB in {} ms, {} names",
        a.n,
        scanned >> 20,
        sys::now_ms().saturating_sub(t0),
        found.len()
    )];
    out.push(String::from("\n== names of the game's actions (id  name  hash  mapped  seen)"));
    let mut named = alloc::vec![false; a.hashes.len()];
    let mut other = Vec::new();
    for (name, count) in &found {
        let h = host::hash::joaat(name);
        match a.hashes.iter().position(|&x| x == h) {
            Some(id) => {
                named[id] = true;
                out.push(alloc::format!("{id:#05x}  {name:<48} {h:#010x}  {}  x{count}", if a.mapped[id] { "mapped" } else { "no mapping (PC-only?)" }));
            }
            None => other.push(alloc::format!("{name:<48} {h:#010x}  x{count}")),
        }
    }
    out.push(alloc::format!("\n== names that are no action of the table ({})", other.len()));
    out.extend(other);
    out.push(String::from("\n== actions still without a name (id  hash  mapped)"));
    for (id, &h) in a.hashes.iter().enumerate() {
        if !named[id] {
            out.push(alloc::format!("{id:#05x}  {h:#010x}  {}", if a.mapped[id] { "mapped" } else { "-" }));
        }
    }
    let _ = a.file.write(out.join("\n").as_bytes());
    a.file.flush();
}
