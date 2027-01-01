// Native binds must stay staged until both CNF and the game exit.
#[cfg(windows)]
pub fn running(_: &std::path::Path) -> bool {
    #[repr(C)]
    struct Entry {
        size:u32,usage:u32,pid:u32,heap:usize,module:u32,threads:u32,parent:u32,priority:i32,flags:u32,name:[u16;260]
    }
    #[link(name="kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags:u32,pid:u32)->isize;
        fn Process32FirstW(h:isize,p:*mut Entry)->i32;
        fn Process32NextW(h:isize,p:*mut Entry)->i32;
        fn CloseHandle(h:isize)->i32;
    }
    unsafe {
        let h=CreateToolhelp32Snapshot(2,0);
        if h == -1 {return true}
        let mut entry:Entry=std::mem::zeroed();
        entry.size=std::mem::size_of::<Entry>() as u32;
        let mut ok=Process32FirstW(h,&mut entry);
        let active=loop {
            if ok==0 {break std::io::Error::last_os_error().raw_os_error()!=Some(18)}
            let n=entry.name.iter().position(|&c|c==0).unwrap_or(260);
            let name=String::from_utf16_lossy(&entry.name[..n]);
            if name.eq_ignore_ascii_case("cnf.exe")||name.eq_ignore_ascii_case("game_scarlett_master.exe"){break true}
            ok=Process32NextW(h,&mut entry);
        };
        CloseHandle(h);
        active
    }
}
#[cfg(not(windows))]
pub fn running(_: &std::path::Path)->bool {false}
