// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2027 CNF Owned Add-on contributors
// This program comes with ABSOLUTELY NO WARRANTY. See LICENSE for details.

use core::arch::global_asm;
use core::ffi::c_void;
use std::fs::OpenOptions;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

const DEFAULT_OWNED: &str = "9PN4LLBR8RCH,9PLVSSH8849X";

// RVAs for cnf-ee424ca0e9 (sha256 d12f1ea0795b69fc1db42f09c72f811963d143d10fc91fa756f1781616b7588a)
const RVA_MAKE_VTABLE: usize = 0x488530;
const RVA_ASYNC_BEGIN: usize = 0x413ee0;
const RVA_ASYNC_STEP0: usize = 0x414860;
const RVA_ASYNC_COMPLETE: usize = 0x414490;
const RVA_ASYNC_STATUS: usize = 0x414770;

static BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_MAKE_VTABLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_DUR_ASYNC: AtomicUsize = AtomicUsize::new(0);

static mut TOKEN_SENTINEL: u8 = 0;
static mut OWNED_TAG: u8 = 0;

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static VALID_LOG_COUNT: AtomicUsize = AtomicUsize::new(0);
static RESULT_LOG_COUNT: AtomicUsize = AtomicUsize::new(0);
static WHEN_LOST_COUNT: AtomicUsize = AtomicUsize::new(0);
static REG_COUNTER: AtomicUsize = AtomicUsize::new(0x1000);
static LOG_LOCK: Mutex<()> = Mutex::new(());

type MakeVtableFn = unsafe extern "system" fn(usize, u64, usize) -> *mut usize;
type AsyncBeginFn = unsafe extern "system" fn(usize, u32, usize, usize) -> i32;
type Step0Fn = unsafe extern "system" fn(usize, u32) -> i32;
type CompleteFn = unsafe extern "system" fn(usize, i32, u64);
type StatusFn = unsafe extern "system" fn(usize, u8) -> i32;
type AsyncDurableFn = unsafe extern "system" fn(usize, usize, *const u8, usize) -> i32;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetModuleFileNameW(hmod: *mut c_void, buf: *mut u16, size: u32) -> u32;
    fn LoadLibraryW(path: *const u16) -> *mut c_void;
    fn GetProcAddress(hmod: *mut c_void, name: *const u8) -> *mut c_void;
    fn VirtualAlloc(addr: *mut c_void, size: usize, alloc_type: u32, protect: u32) -> *mut c_void;
    fn VirtualProtect(addr: *mut c_void, size: usize, new_protect: u32, old_protect: *mut u32) -> i32;
    fn FlushInstructionCache(process: *mut c_void, addr: *mut c_void, size: usize) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn CreateThread(
        attr: *mut c_void,
        stack: usize,
        start: extern "system" fn(*mut c_void) -> u32,
        param: *mut c_void,
        flags: u32,
        tid: *mut u32,
    ) -> *mut c_void;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn DisableThreadLibraryCalls(h: *mut c_void) -> i32;
    fn GetTickCount64() -> u64;
    fn IsBadReadPtr(ptr: *const c_void, len: usize) -> i32;
}

fn log_line(msg: &str) {
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = LOG_PATH.get_or_init(|| {
        let mut buf = [0u16; 1024];
        let n = unsafe { GetModuleFileNameW(core::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
        let p = if n > 0 {
            String::from_utf16_lossy(&buf[..n as usize])
        } else {
            String::from("cnf.exe")
        };
        let pb = PathBuf::from(&p);
        let root = pb
            .parent()
            .and_then(|bin| bin.parent())
            .unwrap_or_else(|| std::path::Path::new("."))
            .to_path_buf();
        root.join("logs").join("cnf-owned-addon.log")
    });
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tick = unsafe { GetTickCount64() };
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{} ms] {}", tick, msg);
    }
}

macro_rules! avrt_thunk {
    ($sym:ident, $slot:ident) => {
        #[no_mangle]
        pub static mut $slot: usize = 0;
        global_asm!(concat!(
            ".globl ", stringify!($sym), "\n",
            stringify!($sym), ":\n",
            "    mov rax, qword ptr [rip + ", stringify!($slot), "]\n",
            "    jmp rax\n"
        ));
    };
}

avrt_thunk!(AvCreateTaskIndex, AVRT_SLOT_0);
avrt_thunk!(AvQuerySystemResponsiveness, AVRT_SLOT_1);
avrt_thunk!(AvQueryTaskIndexValue, AVRT_SLOT_2);
avrt_thunk!(AvRevertMmThreadCharacteristics, AVRT_SLOT_3);
avrt_thunk!(AvRtCreateThreadOrderingGroup, AVRT_SLOT_4);
avrt_thunk!(AvRtCreateThreadOrderingGroupExA, AVRT_SLOT_5);
avrt_thunk!(AvRtCreateThreadOrderingGroupExW, AVRT_SLOT_6);
avrt_thunk!(AvRtDeleteThreadOrderingGroup, AVRT_SLOT_7);
avrt_thunk!(AvRtJoinThreadOrderingGroup, AVRT_SLOT_8);
avrt_thunk!(AvRtLeaveThreadOrderingGroup, AVRT_SLOT_9);
avrt_thunk!(AvRtWaitOnThreadOrderingGroup, AVRT_SLOT_10);
avrt_thunk!(AvSetMmMaxThreadCharacteristicsA, AVRT_SLOT_11);
avrt_thunk!(AvSetMmMaxThreadCharacteristicsW, AVRT_SLOT_12);
avrt_thunk!(AvSetMmThreadCharacteristicsA, AVRT_SLOT_13);
avrt_thunk!(AvSetMmThreadCharacteristicsW, AVRT_SLOT_14);
avrt_thunk!(AvSetMmThreadPriority, AVRT_SLOT_15);
avrt_thunk!(AvSetMultimediaMode, AVRT_SLOT_16);
avrt_thunk!(AvTaskIndexYield, AVRT_SLOT_17);
avrt_thunk!(AvTaskIndexYieldCancel, AVRT_SLOT_18);
avrt_thunk!(AvThreadOpenTaskIndex, AVRT_SLOT_19);

fn init_avrt_forwarders() {
    let path: Vec<u16> = "C:\\Windows\\System32\\AVRT.dll\0".encode_utf16().collect();
    let h = unsafe { LoadLibraryW(path.as_ptr()) };
    if h.is_null() {
        return;
    }
    let names: [&[u8]; 20] = [
        b"AvCreateTaskIndex\0",
        b"AvQuerySystemResponsiveness\0",
        b"AvQueryTaskIndexValue\0",
        b"AvRevertMmThreadCharacteristics\0",
        b"AvRtCreateThreadOrderingGroup\0",
        b"AvRtCreateThreadOrderingGroupExA\0",
        b"AvRtCreateThreadOrderingGroupExW\0",
        b"AvRtDeleteThreadOrderingGroup\0",
        b"AvRtJoinThreadOrderingGroup\0",
        b"AvRtLeaveThreadOrderingGroup\0",
        b"AvRtWaitOnThreadOrderingGroup\0",
        b"AvSetMmMaxThreadCharacteristicsA\0",
        b"AvSetMmMaxThreadCharacteristicsW\0",
        b"AvSetMmThreadCharacteristicsA\0",
        b"AvSetMmThreadCharacteristicsW\0",
        b"AvSetMmThreadPriority\0",
        b"AvSetMultimediaMode\0",
        b"AvTaskIndexYield\0",
        b"AvTaskIndexYieldCancel\0",
        b"AvThreadOpenTaskIndex\0",
    ];
    let slots: [*mut usize; 20] = {
        [
            core::ptr::addr_of_mut!(AVRT_SLOT_0),
            core::ptr::addr_of_mut!(AVRT_SLOT_1),
            core::ptr::addr_of_mut!(AVRT_SLOT_2),
            core::ptr::addr_of_mut!(AVRT_SLOT_3),
            core::ptr::addr_of_mut!(AVRT_SLOT_4),
            core::ptr::addr_of_mut!(AVRT_SLOT_5),
            core::ptr::addr_of_mut!(AVRT_SLOT_6),
            core::ptr::addr_of_mut!(AVRT_SLOT_7),
            core::ptr::addr_of_mut!(AVRT_SLOT_8),
            core::ptr::addr_of_mut!(AVRT_SLOT_9),
            core::ptr::addr_of_mut!(AVRT_SLOT_10),
            core::ptr::addr_of_mut!(AVRT_SLOT_11),
            core::ptr::addr_of_mut!(AVRT_SLOT_12),
            core::ptr::addr_of_mut!(AVRT_SLOT_13),
            core::ptr::addr_of_mut!(AVRT_SLOT_14),
            core::ptr::addr_of_mut!(AVRT_SLOT_15),
            core::ptr::addr_of_mut!(AVRT_SLOT_16),
            core::ptr::addr_of_mut!(AVRT_SLOT_17),
            core::ptr::addr_of_mut!(AVRT_SLOT_18),
            core::ptr::addr_of_mut!(AVRT_SLOT_19),
        ]
    };
    for i in 0..20 {
        let p = unsafe { GetProcAddress(h, names[i].as_ptr()) };
        unsafe {
            *slots[i] = p as usize;
        }
    }
}

fn read_cstr_lossy(ptr: *const u8) -> String {
    if ptr.is_null() || unsafe { IsBadReadPtr(ptr as *const c_void, 64) } != 0 {
        return String::from("<unreadable>");
    }
    let mut bytes = Vec::new();
    for i in 0..128 {
        let b = unsafe { *ptr.add(i) };
        if b == 0 {
            break;
        }
        if (32..127).contains(&b) {
            bytes.push(b);
        } else {
            bytes.push(b'?');
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn norm_id(s: &str) -> String {
    let head = s.split('/').next().unwrap_or(s);
    head.trim().to_ascii_uppercase()
}

fn is_owned_id(id: &str) -> bool {
    let target = norm_id(id);
    if target.is_empty() {
        return false;
    }
    let list = std::env::var("CNF_OWNED").unwrap_or_else(|_| DEFAULT_OWNED.to_string());
    list.split(',').any(|item| norm_id(item) == target)
}

unsafe extern "system" fn owned_worker(step: i32, wrapper: *mut usize) -> i32 {
    if wrapper.is_null() {
        return 0;
    }
    let inner = *wrapper;
    if inner == 0 {
        return 0;
    }
    let base = BASE.load(Ordering::Relaxed);
    let step0: Step0Fn = core::mem::transmute(base + RVA_ASYNC_STEP0);
    let complete: CompleteFn = core::mem::transmute(base + RVA_ASYNC_COMPLETE);
    match step {
        0 => step0(inner, 0),
        1 => {
            complete(inner, 0, 0);
            0
        }
        _ => 0,
    }
}

unsafe extern "system" fn hook_durable_async(self_h: usize, ctx: usize, store_id: *const u8, block: usize) -> i32 {
    let run = || {
        let sid = read_cstr_lossy(store_id);
        if ctx == 0 || store_id.is_null() || block == 0 {
            log_line(&format!("durable_async bad args id={:?} ctx={:#x} block={:#x}", sid, ctx, block));
            return 0x80070057u32 as i32;
        }
        if is_owned_id(&sid) {
            let base = BASE.load(Ordering::Relaxed);
            let begin: AsyncBeginFn = core::mem::transmute(base + RVA_ASYNC_BEGIN);
            let tag = core::ptr::addr_of_mut!(OWNED_TAG) as usize;
            let hr = begin(block, 0, tag, owned_worker as *const () as usize);
            log_line(&format!("GRANTED owned addon {:?} (begin hr={:#010x}, block={:#x})", sid, hr as u32, block));
            hr
        } else {
            log_line(&format!("durable_async NOT in owned list {:?} -> original offline handler", sid));
            let orig_p = ORIG_DUR_ASYNC.load(Ordering::Relaxed);
            if orig_p != 0 {
                let orig: AsyncDurableFn = core::mem::transmute(orig_p);
                orig(self_h, ctx, store_id, block)
            } else {
                0x80070057u32 as i32
            }
        }
    };
    catch_unwind(AssertUnwindSafe(run)).unwrap_or(0x80070057u32 as i32)
}

unsafe extern "system" fn hook_license_result(_self_h: usize, block: usize, out_handle: *mut usize) -> i32 {
    let run = || {
        if block == 0 || out_handle.is_null() {
            return 0x80070057u32 as i32;
        }
        let base = BASE.load(Ordering::Relaxed);
        let status: StatusFn = core::mem::transmute(base + RVA_ASYNC_STATUS);
        let hr = status(block, 0u8);
        if hr == 0 {
            let tok = core::ptr::addr_of_mut!(TOKEN_SENTINEL) as usize;
            *out_handle = tok;
            if RESULT_LOG_COUNT.fetch_add(1, Ordering::Relaxed) < 40 {
                log_line(&format!("license_result -> S_OK handle={:#x}", tok));
            }
            0
        } else {
            *out_handle = 0;
            if RESULT_LOG_COUNT.fetch_add(1, Ordering::Relaxed) < 40 {
                log_line(&format!("license_result -> status hr={:#010x}", hr as u32));
            }
            hr
        }
    };
    catch_unwind(AssertUnwindSafe(run)).unwrap_or(0x80070057u32 as i32)
}

unsafe extern "system" fn hook_is_license_valid(_self_h: usize, handle: usize) -> u8 {
    let tok = core::ptr::addr_of_mut!(TOKEN_SENTINEL) as usize;
    let ok = handle != 0 && handle == tok;
    if VALID_LOG_COUNT.fetch_add(1, Ordering::Relaxed) < 30 {
        log_line(&format!("is_license_valid({:#x}) -> {}", handle, ok));
    }
    if ok {
        1
    } else {
        0
    }
}

unsafe extern "system" fn hook_when_lost(
    _self_h: usize,
    lic: usize,
    _queue: usize,
    _context: usize,
    _tell: usize,
    out_reg: *mut u64,
) -> i32 {
    let n = REG_COUNTER.fetch_add(1, Ordering::Relaxed) as u64;
    if !out_reg.is_null() {
        *out_reg = n;
    }
    if WHEN_LOST_COUNT.fetch_add(1, Ordering::Relaxed) < 20 {
        log_line(&format!("when_lost(lic={:#x}) -> S_OK reg_token={}", lic, n));
    }
    0
}

unsafe extern "system" fn hook_no_longer(_self_h: usize, lic: usize, reg: u64, _wait: u8) -> u8 {
    log_line(&format!("no_longer(lic={:#x}, reg={}) -> true", lic, reg));
    1
}

unsafe extern "system" fn hook_make_vtable(label_sv: usize, count: u64, overrides: usize) -> *mut usize {
    let orig_p = ORIG_MAKE_VTABLE.load(Ordering::Relaxed);
    if orig_p == 0 {
        return core::ptr::null_mut();
    }
    let orig: MakeVtableFn = core::mem::transmute(orig_p);
    let table = orig(label_sv, count, overrides);
    let work = || {
        if table.is_null() {
            return;
        }
        if count != 73 && count != 76 {
            return;
        }
        if label_sv == 0 || IsBadReadPtr(label_sv as *const c_void, 16) != 0 {
            return;
        }
        let sptr = *(label_sv as *const *const u8);
        let slen = *((label_sv + 8) as *const usize);
        if sptr.is_null() || slen > 128 || IsBadReadPtr(sptr as *const c_void, slen) != 0 {
            return;
        }
        let s = std::slice::from_raw_parts(sptr, slen);
        if count == 73 && s == b"XStore durables interface" {
            ORIG_DUR_ASYNC.store(*table.add(71), Ordering::Relaxed);
            *table.add(71) = hook_durable_async as *const () as usize;
            *table.add(72) = hook_license_result as *const () as usize;
            log_line("patched XStore durables vtable slots 71 and 72");
        } else if count == 76 && s == b"XStore interface" {
            *table.add(22) = hook_is_license_valid as *const () as usize;
            *table.add(68) = hook_when_lost as *const () as usize;
            *table.add(69) = hook_no_longer as *const () as usize;
            log_line("patched main XStore vtable slots 22, 68 (when_lost), 69 (no_longer)");
        }
    };
    let _ = catch_unwind(AssertUnwindSafe(work));
    table
}

fn install_hook_inner() -> Result<(), String> {
    let exe = unsafe { GetModuleHandleW(core::ptr::null_mut()) } as usize;
    if exe == 0 {
        return Err("GetModuleHandleW(NULL) failed".into());
    }
    BASE.store(exe, Ordering::Relaxed);
    let target = exe + RVA_MAKE_VTABLE;
    let expected: [u8; 13] = [
        0x48, 0x89, 0x5c, 0x24, 0x08, 0x48, 0x89, 0x54, 0x24, 0x10, 0x55, 0x56, 0x57,
    ];
    let got = unsafe { core::slice::from_raw_parts(target as *const u8, 13) };
    if got != expected {
        return Err(format!("prologue mismatch at make_vtable: {:02x?}", got));
    }
    let target_dur = exe + 0x3fd050;
    let got_dur = unsafe { core::slice::from_raw_parts(target_dur as *const u8, 5) };
    if got_dur != [0x49, 0x8b, 0xc1, 0x48, 0x85] {
        return Err(format!("prologue mismatch at dur_async: {:02x?}", got_dur));
    }

    let tramp_mem = unsafe { VirtualAlloc(core::ptr::null_mut(), 0x1000, 0x3000, 0x40) } as *mut u8;
    if tramp_mem.is_null() {
        return Err("VirtualAlloc trampoline failed".into());
    }
    unsafe {
        core::ptr::copy_nonoverlapping(target as *const u8, tramp_mem, 13);
        // 48 B8 <imm64> FF E0  -> movabs rax, target+13; jmp rax
        *tramp_mem.add(13) = 0x48;
        *tramp_mem.add(14) = 0xb8;
        let next_addr = (target + 13) as u64;
        core::ptr::copy_nonoverlapping(next_addr.to_le_bytes().as_ptr(), tramp_mem.add(15), 8);
        *tramp_mem.add(23) = 0xff;
        *tramp_mem.add(24) = 0xe0;
    }

    ORIG_MAKE_VTABLE.store(tramp_mem as usize, Ordering::Relaxed);

    let mut old_protect: u32 = 0;
    if unsafe { VirtualProtect(target as *mut c_void, 13, 0x40, &mut old_protect) } == 0 {
        return Err("VirtualProtect target failed".into());
    }
    unsafe {
        let patch: [u8; 13] = [
            0x48,
            0xb8,
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[0],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[1],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[2],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[3],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[4],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[5],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[6],
            (hook_make_vtable as *const () as usize as u64).to_le_bytes()[7],
            0xff,
            0xe0,
            0x90,
        ];
        core::ptr::copy_nonoverlapping(patch.as_ptr(), target as *mut u8, 13);
        let mut dummy: u32 = 0;
        VirtualProtect(target as *mut c_void, 13, old_protect, &mut dummy);
        FlushInstructionCache(GetCurrentProcess(), target as *mut c_void, 13);
    }
    Ok(())
}

extern "system" fn install_thread(_: *mut c_void) -> u32 {
    for attempt in 0..10 {
        match install_hook_inner() {
            Ok(()) => {
                log_line(&format!("make_vtable hook installed OK on attempt {}", attempt + 1));
                return 0;
            }
            Err(e) => {
                log_line(&format!("install attempt {} failed: {}", attempt + 1, e));
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }
    1
}

#[no_mangle]
pub extern "system" fn DllMain(hinst: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    const DLL_PROCESS_ATTACH: u32 = 1;
    const DLL_PROCESS_DETACH: u32 = 0;
    if reason == DLL_PROCESS_ATTACH {
        init_avrt_forwarders();
        unsafe {
            DisableThreadLibraryCalls(hinst);
        }
        let mut tid: u32 = 0;
        let h = unsafe { CreateThread(core::ptr::null_mut(), 0, install_thread, core::ptr::null_mut(), 0, &mut tid) };
        if !h.is_null() {
            unsafe {
                CloseHandle(h);
            }
        }
    } else if reason == DLL_PROCESS_DETACH {
        // nothing to free: hook lives as long as process
    }
    1
}
