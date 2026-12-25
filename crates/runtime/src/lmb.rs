// Experimental R37 native Windows loader entry. No background-thread game writes.
// The early attach window is not guaranteed across runners: refuse instead of installing late.
use core::{ffi::c_void, mem::{size_of, MaybeUninit}, sync::atomic::{AtomicUsize, Ordering}};
const STAMP: u32 = 0x6af783d4;
const SIZE: usize = 0x0b06d000;
const IMPORT: [u32; 2] = [0x06791ab4, 0x564];
const COUNT: usize = 0x0ab77bd4;
const SLOT: usize = 0x06793f10;
static mut DIR: [u16; 520] = [0; 520];
static DIR_LEN: AtomicUsize = AtomicUsize::new(0);
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetCurrentProcess() -> usize;
    fn K32EnumProcessModules(process: usize, modules: *mut usize, bytes: u32, needed: *mut u32) -> i32;
    fn ReadProcessMemory(process: usize, address: usize, dest: *mut c_void, bytes: usize, read: *mut usize) -> i32;
    fn VirtualQuery(address: usize, info: *mut Page, bytes: usize) -> usize;
    fn GetModuleFileNameW(module: usize, path: *mut u16, len: u32) -> u32;
    fn GetModuleHandleExW(flags: u32, name: *const u16, result: *mut usize) -> i32;
    fn GetProcAddress(module: usize, name: *const u8) -> usize;
    fn GetLastError() -> u32;
    fn GetEnvironmentVariableW(name: *const u16, buf: *mut u16, cap: u32) -> u32;
    fn GetFileAttributesW(path: *const u16) -> u32;
    fn CreateFileW(path: *const u16, access: u32, share: u32, security: usize, disposition: u32, flags: u32, template: usize) -> usize;
    fn WriteFile(file: usize, bytes: *const u8, len: u32, wrote: *mut u32, overlapped: usize) -> i32;
    fn CloseHandle(handle: usize) -> i32;
}
#[repr(C)]
struct Page { base: usize, allocation_base: usize, allocation_protect: u32, partition: u16, _pad: u16, region_size: usize, state: u32, protect: u32, kind: u32, _pad2: u32 }

pub fn directory() -> &'static [u16] {
    // Written once by the loader before any runtime consumer.
    unsafe { core::slice::from_raw_parts((&raw const DIR).cast::<u16>(), DIR_LEN.load(Ordering::Acquire)) }
}
unsafe fn init_dir(module: usize) -> bool {
    let mut path = [0u16; 520];
    let n = GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) as usize;
    if n == 0 || n >= 480 { return false; }
    let Some(cut) = path[..n].iter().rposition(|&c| c == 92 || c == 47) else { return false };
    core::ptr::copy_nonoverlapping(path.as_ptr(), (&raw mut DIR).cast::<u16>(), cut + 1);
    DIR_LEN.store(cut + 1, Ordering::Release);
    true
}
fn data_path(name: &[u8]) -> [u16; 600] {
    let dir = directory();
    let mut path = [0u16; 600];
    path[..dir.len()].copy_from_slice(dir);
    for (w,b) in path[dir.len()..].iter_mut().zip(name) { *w = *b as u16; }
    path
}
unsafe fn file_present(name: &[u8]) -> bool {
    let p = data_path(name); let a = GetFileAttributesW(p.as_ptr());
    a != u32::MAX && a & (0x10 | 0x400) == 0
}
unsafe fn note(s: &[u8], first: bool) {
    if cfg!(feature = "production") { return; }
    let p = data_path(b"trukey_lmb_r37.log");
    let h = CreateFileW(p.as_ptr(), if first {0x40000000} else {4}, 1, 0, if first {2} else {4}, 0x80, 0);
    if h != usize::MAX && h != 0 {
        let mut n = 0;
        WriteFile(h, s.as_ptr(), s.len() as u32, &mut n, 0);
        CloseHandle(h);
    }
}
unsafe fn peek<T: Copy>(address: usize) -> Option<T> {
    let mut v = MaybeUninit::<T>::uninit(); let mut got = 0;
    if ReadProcessMemory(GetCurrentProcess(), address, v.as_mut_ptr().cast(), size_of::<T>(), &mut got) != 0 && got == size_of::<T>() { Some(v.assume_init()) } else { None }
}
unsafe fn executable(address: usize) -> bool {
    if address <= u32::MAX as usize { return false; }
    let mut p = MaybeUninit::<Page>::uninit();
    if VirtualQuery(address, p.as_mut_ptr(), size_of::<Page>()) != size_of::<Page>() { return false; }
    let p = p.assume_init();
    p.state == 0x1000 && p.protect & 0x100 == 0 && matches!(p.protect & 0xff, 0x10|0x20|0x40|0x80)
}
unsafe fn env_eq(name: &[u8], desired: &[u8]) -> bool {
    let mut key = [0u16; 64]; for (w,b) in key.iter_mut().zip(name) { *w = *b as u16; }
    let mut val = [0u16;64]; let n = GetEnvironmentVariableW(key.as_ptr(),val.as_mut_ptr(),64) as usize;
    n == desired.len() && val[..n].iter().zip(desired).all(|(&w,&b)| w == b as u16)
}
unsafe fn env_absent(name: &[u8]) -> bool {
    let mut key = [0u16; 64]; for (w,b) in key.iter_mut().zip(name) { *w = *b as u16; }
    let mut val = [0u16;64];
    GetEnvironmentVariableW(key.as_ptr(),val.as_mut_ptr(),64)==0 && GetLastError()==203
}
unsafe fn title(base: usize) -> Option<usize> {
    if peek::<u16>(base)? != 0x5a4d { return None; }
    let off = peek::<u32>(base+0x3c)? as usize;
    if !(64..=4096).contains(&off) { return None; }
    let nt = base+off;
    (peek::<u32>(nt)? == 0x4550 && peek::<u16>(nt+4)? == 0x8664 && peek::<u32>(nt+8)? == STAMP &&
     peek::<u16>(nt+24)? == 0x20b && peek::<u32>(nt+24+56)? as usize == SIZE).then_some(nt)
}
unsafe fn stock_call(base: usize, at: usize, to: usize) -> bool {
    peek::<u8>(base+at) == Some(0xe8) && peek::<i32>(base+at+1).is_some_and(|d| (at as i64+5+d as i64)==to as i64)
}
unsafe fn import_ready(base: usize) -> bool {
    // Bound import descriptor/name walking is checked before the existing runtime
    // uses the table. Only named functions the existing runtime consumes are required.
    let wanted: [&[u8]; 14] = [b"GetModuleFileNameW", b"GetTickCount64", b"QueryPerformanceCounter", b"QueryPerformanceFrequency",
        b"GetCurrentThreadId", b"GetCurrentProcess", b"VirtualAlloc", b"OutputDebugStringA",
        b"CreateFileW", b"WriteFile", b"ReadFile", b"CloseHandle", b"GetFileSizeEx", b"GetFileAttributesExW"];
    let mut found = 0u32;
    for desc in (0..IMPORT[1] as usize).step_by(20) {
        let at = base+IMPORT[0] as usize+desc;
        let (Some(lookup),Some(name),Some(iat)) = (peek::<u32>(at),peek::<u32>(at+12),peek::<u32>(at+16)) else { return false; };
        if name == 0 { return found == (1u32<<wanted.len())-1; }
        if lookup == 0 || iat == 0 { return false; }
        let mut terminated = false;
        for i in 0..4096usize {
            let l = lookup as usize+8*i; let a = iat as usize+8*i;
            if l+8 > SIZE || a+8 > SIZE { return false; }
            let Some(entry)=peek::<u64>(base+l) else { return false; };
            if entry == 0 { terminated = true; break; }
            if entry >> 63 != 0 { continue; }
            if entry as usize >= SIZE-128 { return false; }
            let Some(bytes)=peek::<[u8; 96]>(base+entry as usize+2) else { return false; };
            let Some(end)=bytes.iter().position(|&x| x==0) else { return false; };
            if let Some(j)=wanted.iter().position(|w| *w==&bytes[..end]) {
                if !peek::<usize>(base+a).is_some_and(|v| executable(v)) { return false; }
                found |= 1<<j;
            }
        }
        if !terminated { return false; }
    }
    false
}
unsafe fn gate(module: usize) -> Result<usize, &'static [u8]> {
    if !file_present(b"truekeys.ini") || !file_present(b"input_icons_truekeys.gfx") { return Err(b"STOP: candidate INI or icon library absent.\r\n"); }
    if !env_eq(b"LARP_CONTROLS",b"pad") || !env_eq(b"LARP_MAP_MOUSE",b"0") ||
       !env_eq(b"LARP_PROMPTS",b"xbox") || !env_eq(b"LARP_VEHICLE_AUTO_CENTER",b"on") ||
       !(env_eq(b"LARP_MOUSE_CAMERA",b"off") || (file_present(b"trukey_lmb_legacy.flag") && env_absent(b"LARP_MOUSE_CAMERA"))) {
        return Err(b"STOP: runner input ownership not confirmed.\r\n");
    }
    let mut mods=[0usize;4096]; let mut needed=0;
    if K32EnumProcessModules(GetCurrentProcess(),mods.as_mut_ptr(),size_of::<[usize;4096]>() as u32,&mut needed)==0 || needed as usize>size_of::<[usize;4096]>() {
        return Err(b"STOP: module list unavailable.\r\n");
    }
    let mut base=0;
    for &m in &mods[..needed as usize/size_of::<usize>()] {
        if m == 0 { continue; }
        if m != module && GetProcAddress(m,b"truekeys_start\0".as_ptr()) != 0 { return Err(b"STOP: another TrueKeys runtime loaded.\r\n"); }
        if let Some(nt)=title(m) {
            if base!=0 { return Err(b"STOP: multiple matching titles.\r\n"); }
            let Some(count)=peek::<u16>(nt+6) else { return Err(b"STOP: title section table unavailable.\r\n"); };
            let Some(opt)=peek::<u16>(nt+20) else { return Err(b"STOP: title section table unavailable.\r\n"); };
            if count>96 || opt>512 { return Err(b"STOP: unrecognized section table.\r\n"); }
            for i in 0..count as usize {
                let Some(name)=peek::<[u8;8]>(nt+24+opt as usize+i*40) else { return Err(b"STOP: title section unreadable.\r\n"); };
                if name.starts_with(b".tkeys") { return Err(b"STOP: title already patched.\r\n"); }
            }
            base=m;
        }
    }
    if base==0 { return Err(b"STOP: supported title not visible during DLL attach; no late retry.\r\n"); }
    if peek::<u32>(base+COUNT)!=Some(0) { return Err(b"STOP: controls initialized or unreadable; no late retry.\r\n"); }
    if !peek::<usize>(base+SLOT).is_some_and(|v| executable(v)) || !import_ready(base) { return Err(b"STOP: title imports not verified ready.\r\n"); }
    if peek::<[u8;8]>(base+0x001d67c0)!=Some([0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54]) ||
       peek::<[u8;8]>(base+0x01b4e7c0)!=Some([0x41,0x89,0xc9,0xb8,0xff,0xff,0xff,0xff]) ||
       !stock_call(base,0x01a300b0,0x01a30100) {
        return Err(b"STOP: conflicting or unsupported input/prompt code.\r\n");
    }
    if peek::<u32>(base+COUNT)!=Some(0) { return Err(b"STOP: startup window closed.\r\n"); }
    Ok(base)
}
#[no_mangle]
pub extern "system" fn truekeys_lmb_main(module: usize, reason: u32, _: usize) -> i32 {
    if reason != 1 { return 1; }
    unsafe {
        if !init_dir(module) { return 1; }
        note(b"R37 LMB experimental early-attach adapter.\r\n",true);
        match gate(module) {
            Err(why)=>note(why,false),
            Ok(base)=>{
                let mut pin=0;
                if GetModuleHandleExW(5,module as *const u16,&mut pin)==0 { note(b"STOP: unable to pin adapter.\r\n",false); return 1; }
                if peek::<u32>(base+COUNT)!=Some(0) { note(b"STOP: startup window closed.\r\n",false); return 1; }
                note(b"PASS: early attach gates; calling original TrueKeys startup.\r\n",false);
                core::ptr::write_volatile(&raw mut crate::TRUEKEYS_IMPORT_DIR,IMPORT);
                crate::truekeys_start(base);
                note(b"Startup returned; verify truekeys.log, run log and in-game controls.\r\n",false);
            }
        }
    }
    1
}
