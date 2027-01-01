// avrt.dll beside cnf.exe: starts an installed truekeys under CNF.
//
// Hosts normally map the game folder's amd_fidelityfx_loader_xbox.dll, which is how truekeys gets in.
// CNF answers that DLL's functions itself and never loads the file. This DLL is found instead of
// Windows' avrt.dll (every call goes on to the real one), waits until CNF has mapped the game, and
// puts a jump on the game's entry point: the moment the host is done and no game code has run yet.
// There it loads the truekeys from the game folder, tells it where the game's image is, puts the entry
// point's bytes back and lets the game start. No file of CNF, the game or truekeys is changed.
//
// Written from the public PE / Win32 documentation and truekeys' source (GPL-3.0). GPL-3.0-or-later.
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0601
#endif
#include <windows.h>

#define BASE ((BYTE *)0x140000000ull)
#define STAMP 0x6AF783D4u
#define IMAGE 0x0B06D000u

// ---- Windows' own avrt.dll -------------------------------------------------------------------
typedef UINT_PTR (WINAPI *any6)(UINT_PTR, UINT_PTR, UINT_PTR, UINT_PTR, UINT_PTR, UINT_PTR);
static HMODULE real_avrt(void) {
    static HMODULE volatile h;
    if (!h) {
        WCHAR p[MAX_PATH + 16];
        UINT n = GetSystemDirectoryW(p, MAX_PATH);
        if (n && n < MAX_PATH) { lstrcatW(p, L"\\avrt.dll"); h = LoadLibraryW(p); }
    }
    return h;
}
#define PASS(name) \
    __declspec(dllexport) UINT_PTR WINAPI name(UINT_PTR a, UINT_PTR b, UINT_PTR c, UINT_PTR d, UINT_PTR e, UINT_PTR f) { \
        static any6 volatile to; \
        if (!to) to = (any6)(void *)GetProcAddress(real_avrt(), #name); \
        if (!to) { SetLastError(ERROR_PROC_NOT_FOUND); return 0; } \
        return to(a, b, c, d, e, f); \
    }
PASS(AvCreateTaskIndex) PASS(AvQuerySystemResponsiveness) PASS(AvQueryTaskIndexValue)
PASS(AvRevertMmThreadCharacteristics) PASS(AvRtCreateThreadOrderingGroup)
PASS(AvRtCreateThreadOrderingGroupExA) PASS(AvRtCreateThreadOrderingGroupExW)
PASS(AvRtDeleteThreadOrderingGroup) PASS(AvRtJoinThreadOrderingGroup) PASS(AvRtLeaveThreadOrderingGroup)
PASS(AvRtWaitOnThreadOrderingGroup) PASS(AvSetMmMaxThreadCharacteristicsA)
PASS(AvSetMmMaxThreadCharacteristicsW) PASS(AvSetMmThreadCharacteristicsA)
PASS(AvSetMmThreadCharacteristicsW) PASS(AvSetMmThreadPriority) PASS(AvSetMultimediaMode)
PASS(AvTaskIndexYield) PASS(AvTaskIndexYieldCancel) PASS(AvThreadOpenTaskIndex)

// Swingers Edition 2027-01-01: no file diagnostics or comparison scan.
// Keep evaluations of arguments that perform startup work.
static void put(const char *s) { (void)s; }
static void num(const char *label, ULONGLONG v) { (void)label; (void)v; }
static void putw(const char *label,const WCHAR *w) { (void)label; (void)w; }

// ---- the game's file --------------------------------------------------------------------------
static WCHAR game[MAX_PATH * 4], keys[MAX_PATH * 4 + 64];
static BYTE entry_stock[14];
static DWORD entry_rva, text_rva, text_size, text_raw;

static BOOL at(HANDLE f, DWORD off, void *p, DWORD n) {
    DWORD got; LARGE_INTEGER o; o.QuadPart = off;
    return SetFilePointerEx(f, o, NULL, FILE_BEGIN) && ReadFile(f, p, n, &got, NULL) && got == n;
}
static BOOL same_tail(const WCHAR *s, int n, const WCHAR *tail) {
    int t = lstrlenW(tail);
    return n >= t && CompareStringOrdinal(s + n - t, t, tail, t, TRUE) == CSTR_EQUAL;
}
// The game's exe: the first argument that is an .exe after the host's own name.
static BOOL find_game(void) {
    const WCHAR *c = GetCommandLineW();
    int arg = 0;
    while (*c) {
        while (*c == ' ' || *c == '\t') c++;
        if (!*c) break;
        int n = 0, q = 0;
        for (; *c && (q || (*c != ' ' && *c != '\t')); c++) {
            if (*c == '"') { q = !q; continue; }
            if (n < MAX_PATH * 4 - 1) game[n++] = *c;
        }
        game[n] = 0;
        if (arg++ && same_tail(game, n, L".exe") && GetFileAttributesW(game) != INVALID_FILE_ATTRIBUTES) return TRUE;
    }
    // Started without one: what configure.cmd kept.
    WCHAR p[MAX_PATH + 32]; char raw[1024]; DWORD got = 0;
    DWORD n = GetEnvironmentVariableW(L"LOCALAPPDATA", p, MAX_PATH);
    if (!n || n >= MAX_PATH) return FALSE;
    lstrcatW(p, L"\\cnf\\game.txt");
    HANDLE f = CreateFileW(p, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return FALSE;
    ReadFile(f, raw, sizeof raw - 1, &got, NULL); CloseHandle(f);
    while (got && (raw[got - 1] == '\r' || raw[got - 1] == '\n' || raw[got - 1] == ' ')) got--;
    raw[got] = 0;
    return MultiByteToWideChar(CP_OEMCP, 0, raw, -1, game, MAX_PATH * 4) && GetFileAttributesW(game) != INVALID_FILE_ATTRIBUTES;
}
static BOOL read_game(void) {
    BYTE h[0x1000]; BOOL ok = FALSE;
    HANDLE f = CreateFileW(game, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) { put("the game's exe cannot be opened\r\n"); return FALSE; }
    if (at(f, 0, h, sizeof h) && *(WORD *)h == 0x5A4D && *(DWORD *)(h + 0x3C) < 0x800) {
        IMAGE_NT_HEADERS64 *nt = (IMAGE_NT_HEADERS64 *)(h + *(DWORD *)(h + 0x3C));
        if (nt->FileHeader.TimeDateStamp != STAMP || nt->OptionalHeader.SizeOfImage != IMAGE)
            put("the game's exe is not build 1.0.2.1; truekeys stays off\r\n");
        else {
            IMAGE_SECTION_HEADER *s = IMAGE_FIRST_SECTION(nt);
            entry_rva = nt->OptionalHeader.AddressOfEntryPoint;
            for (int i = 0; i < nt->FileHeader.NumberOfSections && (BYTE *)(s + 1) <= h + sizeof h; i++, s++)
                if (entry_rva >= s->VirtualAddress && entry_rva + 14 <= s->VirtualAddress + s->SizeOfRawData) {
                    text_rva = s->VirtualAddress; text_size = s->SizeOfRawData; text_raw = s->PointerToRawData;
                    if (s->Misc.VirtualSize < text_size) text_size = s->Misc.VirtualSize;
                    ok = at(f, text_raw + entry_rva - text_rva, entry_stock, 14);
                }
            if (!ok) put("the game's entry point was not found in its exe\r\n");
        }
    } else put("the game's exe cannot be read\r\n");
    CloseHandle(f);
    return ok;
}

// ---- start ------------------------------------------------------------------------------------
static HMODULE WINAPI gmh_w(const WCHAR *n) { return n ? GetModuleHandleW(n) : (HMODULE)BASE; }
static HMODULE WINAPI gmh_a(const char *n) { return n ? GetModuleHandleA(n) : (HMODULE)BASE; }
// truekeys' forwards to the original FidelityFX loader: CNF never calls them.
static UINT_PTR WINAPI unused(void) { put("a FidelityFX forward was called\r\n"); return 1; }

static BOOL starts(const char *s, const char *with) {
    for (; *with; s++, with++) if ((*s | 32) != (*with | 32)) return FALSE;
    return TRUE;
}
static BOOL bind_keys(BYTE *m) {
    IMAGE_NT_HEADERS64 *nt = (IMAGE_NT_HEADERS64 *)(m + *(DWORD *)(m + 0x3C));
    IMAGE_DATA_DIRECTORY d = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    if (!d.VirtualAddress) return TRUE;
    for (IMAGE_IMPORT_DESCRIPTOR *i = (void *)(m + d.VirtualAddress); i->Name; i++) {
        const char *dll = (char *)m + i->Name;
        BOOL ffx = starts(dll, "amd_fidelityfx");
        HMODULE from = ffx ? NULL : LoadLibraryA(dll);
        ULONGLONG *name = (void *)(m + (i->OriginalFirstThunk ? i->OriginalFirstThunk : i->FirstThunk));
        ULONGLONG *slot = (void *)(m + i->FirstThunk);
        for (; *name; name++, slot++) {
            const char *fn = *name >> 63 ? (char *)(ULONG_PTR)(*name & 0xFFFF) : (char *)m + (DWORD)*name + 2;
            void *to = ffx ? (void *)unused : from ? (void *)GetProcAddress(from, fn) : NULL;
            if (!(*name >> 63) && !ffx) {
                if (!lstrcmpA(fn, "GetModuleHandleW")) to = (void *)gmh_w;
                if (!lstrcmpA(fn, "GetModuleHandleA")) to = (void *)gmh_a;
            }
            if (!to) { put("truekeys needs "); put(dll); put("!"); put(*name >> 63 ? "(ordinal)" : fn); put(", which is not there\r\n"); return FALSE; }
            DWORD old;
            if (!VirtualProtect(slot, 8, PAGE_READWRITE, &old)) { put("truekeys' imports cannot be written\r\n"); return FALSE; }
            *(void **)slot = to;
            VirtualProtect(slot, 8, old, &old);
        }
    }
    return TRUE;
}
static BOOL code(void *at_, const void *b, SIZE_T n) {
    DWORD old;
    if (!VirtualProtect(at_, n, PAGE_EXECUTE_READWRITE, &old)) return FALSE;
    for (SIZE_T i = 0; i < n; i++) ((volatile BYTE *)at_)[i] = ((const BYTE *)b)[i];
    VirtualProtect(at_, n, old, &old);
    FlushInstructionCache(GetCurrentProcess(), at_, n);
    return TRUE;
}

// ---- suppress F11 in the game's keyboard buffer -----------------------------------------------
// F11 is CNF's options menu key, while truekeys hardcodes F11 (table[0x7A]) for its debug and
// menu-tree dump, which crashes inside menu.rs when triggered while the game's pause menu is open.
// CNF's overlay reads keys from its own raw-input array, so clearing VK_F11 in the game's keyboard
// table right after INPUT_UPDATE keeps CNF's F11 menu working while stopping truekeys' F11 dump.
#define INPUT_UPDATE_RVA 0x041CB8E0u
#define KEYBOARD_STATE   0x09AB17E8u

__attribute__((naked)) static void orig_input_update(void) {
    __asm__(
        "push %rsi\n"
        "sub $0x20, %rsp\n"
        "movabs $0x14AB77B98, %rcx\n"
        "movabs $0x140004B40, %rax\n"
        "call *%rax\n"
        "movabs $0x1441CB8F1, %rax\n"
        "jmp *%rax\n");
}
static void WINAPI on_input_update(void) {
    orig_input_update();
    ((volatile BYTE *)(BASE + KEYBOARD_STATE))[VK_F11] = 0;
    ((volatile BYTE *)(BASE + KEYBOARD_STATE + 0x100))[VK_F11] = 0;
}
static void hook_input_update(void) {
    static const BYTE want[17] = {
        0x56, 0x48, 0x83, 0xEC, 0x20,
        0x48, 0x8D, 0x0D, 0xAC, 0xC2, 0x9A, 0x06,
        0xE8, 0x4F, 0x92, 0xE3, 0xFB
    };
    BYTE *at_ = BASE + INPUT_UPDATE_RVA;
    for (int i = 0; i < 17; i++) if (at_[i] != want[i]) return;
    BYTE j[17] = {0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x90, 0x90, 0x90};
    *(void **)(j + 6) = (void *)on_input_update;
    if (code(at_, j, 17)) put("filtered F11 from game keyboard buffer\r\n");
}

__attribute__((used)) static ULONG_PTR entry_address;
static LONG ran;

// At the game's entry point, on the thread that starts the game.
__attribute__((used)) static void on_entry(void) {
    if (!code(BASE + entry_rva, entry_stock, 14)) put("the entry point could not be put back\r\n");
    if (InterlockedExchange(&ran, 1)) return;
    put("the game's entry point was reached\r\n");
    // Use the selected game's preset. Scope both hints to this process.
    WCHAR dir[MAX_PATH * 4]; lstrcpyW(dir,game);
    int end=lstrlenW(dir);
    while(end && dir[end-1]!=L'\\' && dir[end-1]!=L'/') --end;
    if (end) { dir[end]=0; SetEnvironmentVariableW(L"LARP_GAME_DIR",dir); }
    SetEnvironmentVariableW(L"LARP_MNK", L"0");

    BYTE *m = (BYTE *)LoadLibraryExW(keys, NULL, DONT_RESOLVE_DLL_REFERENCES);
    if (!m) { num("truekeys cannot be loaded, error ", GetLastError()); put("\r\n"); return; }
    num("truekeys mapped at ", (ULONG_PTR)m); put("\r\n");
    if (!GetProcAddress((HMODULE)m, "truekeys_dll_main")) { put("the DLL in the game folder is not truekeys: install truekeys there\r\n"); return; }
    if (!bind_keys(m)) return;
    IMAGE_NT_HEADERS64 *nt = (IMAGE_NT_HEADERS64 *)(BASE + *(DWORD *)(BASE + 0x3C));
    DWORD *size = &nt->OptionalHeader.SizeOfImage, had = *size, old;
    num("the game's header: size ", had); num(", stamp ", nt->FileHeader.TimeDateStamp); put("\r\n");
    BOOL swap = had != IMAGE && VirtualProtect(size, 4, PAGE_READWRITE, &old);
    if (swap) *size = IMAGE;
    IMAGE_NT_HEADERS64 *tk = (IMAGE_NT_HEADERS64 *)(m + *(DWORD *)(m + 0x3C));
    BOOL ok = ((BOOL (WINAPI *)(void *, DWORD, void *))(m + tk->OptionalHeader.AddressOfEntryPoint))(m, DLL_PROCESS_ATTACH, NULL);
    if (swap) { *size = had; VirtualProtect(size, 4, old, &old); }
    put(ok ? "truekeys started\r\n" : "truekeys' start returned FALSE\r\n");
    if (ok) hook_input_update();
}
__attribute__((naked, used)) static void trap(void) {
    __asm__(
        "push %rbp\n mov %rsp, %rbp\n"
        "push %rcx\n push %rdx\n push %r8\n push %r9\n push %rax\n push %r10\n push %r11\n push %rbx\n"
        "sub $0x80, %rsp\n and $-16, %rsp\n"
        "call on_entry\n"
        "lea -0x40(%rbp), %rsp\n"
        "pop %rbx\n pop %r11\n pop %r10\n pop %rax\n pop %r9\n pop %r8\n pop %rdx\n pop %rcx\n pop %rbp\n"
        "jmp *entry_address(%rip)\n");
}

// ---- CNF F11 menu mouse mediation -------------------------------------------------------------
// Two things break mouse navigation in CNF's F11 menu once truekeys is running:
// 1. CNF's input thread registers Raw Input for mouse (usage page 1, usage 2) on a message-only
//    window and reads F11 menu clicks and scroll wheel exclusively from WM_INPUT there. truekeys
//    registers its own message-only window for (1, 2), replacing CNF's per-process registration.
// 2. CNF controls its F11 cursor purely via WM_SETCURSOR (triggered by WM_APP + 1 on every menu
//    open/close). truekeys subclasses the main window, pins and hides the cursor in play, and
//    swallows WM_SETCURSOR because it doesn't know CNF's menu is open.
//
// We intercept CNF's own IAT (RegisterRawInputDevices, DefWindowProcW, SetCursor, PostMessageW),
// share WM_INPUT from truekeys' raw-input window back to CNF's handler, and sandwich truekeys'
// main-window subclass so CNF's F11 transitions put truekeys into its modal/unfocused state.
#define CNF_WM_REFRESH_CURSOR (WM_APP + 1u)
#define TK_WM_SYNC_CURSOR     (WM_APP + 0x174Bu)

typedef BOOL     (WINAPI *reg_raw_fn)(PCRAWINPUTDEVICE, UINT, UINT);
typedef LRESULT  (WINAPI *def_wp_fn)(HWND, UINT, WPARAM, LPARAM);
typedef HCURSOR  (WINAPI *set_cur_fn)(HCURSOR);
typedef BOOL     (WINAPI *post_msg_fn)(HWND, UINT, WPARAM, LPARAM);
typedef LONG_PTR (WINAPI *get_wlp_fn)(HWND, int);
typedef LONG_PTR (WINAPI *set_wlp_fn)(HWND, int, LONG_PTR);
typedef LRESULT  (WINAPI *call_wp_fn)(WNDPROC, HWND, UINT, WPARAM, LPARAM);
typedef UINT     (WINAPI *get_raw_devs_fn)(PRAWINPUTDEVICE, PUINT, UINT);
typedef HWND     (WINAPI *get_fg_fn)(void);

static reg_raw_fn      host_register_raw;
static def_wp_fn       host_def_wndproc;
static set_cur_fn      host_set_cursor;
static post_msg_fn     host_post_message;

static LONG            u_ready;
static get_wlp_fn      u_get_wlp;
static set_wlp_fn      u_set_wlp;
static call_wp_fn      u_call_wp;
static get_raw_devs_fn u_get_raw_devs;
static get_fg_fn       u_get_fg;

static HWND    volatile cnf_input_hwnd;
static WNDPROC volatile cnf_raw_wndproc;
static HWND    volatile tk_raw_hwnd;
static WNDPROC volatile tk_raw_orig;
static LONG             raw_fwd_tid;
static DWORD   volatile raw_check_tick;

static HWND    volatile cnf_main_hwnd;
static WNDPROC volatile cnf_wndproc;
static WNDPROC volatile tk_wndproc;
static LONG             cnf_menu_open;
static LONG             suppress_msg;
static LONG             probe_tid;
static LONG             probe_arrow;

static BOOL init_user32(void) {
    if (InterlockedCompareExchange(&u_ready, 0, 0)) return TRUE;
    HMODULE u = GetModuleHandleW(L"user32.dll");
    if (!u) return FALSE;
    get_wlp_fn g      = (get_wlp_fn)(void *)GetProcAddress(u, "GetWindowLongPtrW");
    set_wlp_fn s      = (set_wlp_fn)(void *)GetProcAddress(u, "SetWindowLongPtrW");
    call_wp_fn c      = (call_wp_fn)(void *)GetProcAddress(u, "CallWindowProcW");
    get_raw_devs_fn r = (get_raw_devs_fn)(void *)GetProcAddress(u, "GetRegisteredRawInputDevices");
    get_fg_fn f       = (get_fg_fn)(void *)GetProcAddress(u, "GetForegroundWindow");
    if (!g || !s || !c || !r || !f) return FALSE;
    u_get_wlp = g; u_set_wlp = s; u_call_wp = c; u_get_raw_devs = r; u_get_fg = f;
    InterlockedExchange(&u_ready, 1);
    return TRUE;
}

static LRESULT CALLBACK our_tk_raw_wndproc(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    if (msg == WM_INPUT) {
        HWND cnf_hw = cnf_input_hwnd;
        WNDPROC cnf_wp = cnf_raw_wndproc;
        if (cnf_hw && cnf_wp) {
            InterlockedExchange(&raw_fwd_tid, (LONG)GetCurrentThreadId());
            u_call_wp(cnf_wp, cnf_hw, msg, w, l);
            InterlockedExchange(&raw_fwd_tid, 0);
        }
        if (InterlockedCompareExchange(&cnf_menu_open, 0, 0))
            return host_def_wndproc(hwnd, msg, w, l);
    }
    WNDPROC orig = tk_raw_orig;
    return orig ? u_call_wp(orig, hwnd, msg, w, l) : host_def_wndproc(hwnd, msg, w, l);
}

static void check_raw_owner(BOOL force) {
    if (!cnf_input_hwnd || !cnf_raw_wndproc || !init_user32()) return;
    if (!force) {
        DWORD now = GetTickCount();
        if (now - raw_check_tick < 250) return;
        raw_check_tick = now;
    }
    RAWINPUTDEVICE devs[32];
    UINT n = 32;
    UINT got = u_get_raw_devs(devs, &n, sizeof(RAWINPUTDEVICE));
    if (got == (UINT)-1) return;
    for (UINT i = 0; i < got; i++) {
        if (devs[i].usUsagePage == 1 && devs[i].usUsage == 2 &&
            devs[i].hwndTarget && devs[i].hwndTarget != cnf_input_hwnd &&
            devs[i].hwndTarget != tk_raw_hwnd) {
            HWND h = devs[i].hwndTarget;
            WNDPROC cur = (WNDPROC)u_get_wlp(h, GWLP_WNDPROC);
            if (cur && cur != our_tk_raw_wndproc) {
                InterlockedExchangePointer((PVOID volatile *)&tk_raw_orig, (PVOID)cur);
                InterlockedExchangePointer((PVOID volatile *)&tk_raw_hwnd, (PVOID)h);
                WNDPROC prev = (WNDPROC)u_set_wlp(h, GWLP_WNDPROC, (LONG_PTR)our_tk_raw_wndproc);
                if (prev && prev != our_tk_raw_wndproc)
                    InterlockedExchangePointer((PVOID volatile *)&tk_raw_orig, (PVOID)prev);
                put("shared raw mouse input with CNF\r\n");
            }
            break;
        }
    }
}

static void send_to_tk(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    WNDPROC tk = tk_wndproc;
    if (!tk) return;
    LONG prev = InterlockedExchange(&suppress_msg, (LONG)msg);
    u_call_wp(tk, hwnd, msg, w, l);
    InterlockedExchange(&suppress_msg, prev);
}

static LONG probe_cnf_menu(HWND hwnd) {
    WNDPROC wp = cnf_wndproc;
    if (!wp) return 0;
    InterlockedExchange(&probe_arrow, 0);
    InterlockedExchange(&probe_tid, (LONG)GetCurrentThreadId());
    u_call_wp(wp, hwnd, WM_SETCURSOR, (WPARAM)hwnd, MAKELPARAM(HTCLIENT, WM_MOUSEMOVE));
    InterlockedExchange(&probe_tid, 0);
    return InterlockedCompareExchange(&probe_arrow, 0, 0);
}

static void sync_cnf_menu(HWND hwnd) {
    LONG open = probe_cnf_menu(hwnd);
    LONG was = InterlockedExchange(&cnf_menu_open, open);
    if (open == was) return;
    if (open) {
        check_raw_owner(TRUE);
        send_to_tk(hwnd, WM_ENTERMENULOOP, 0, 0);
        send_to_tk(hwnd, WM_KILLFOCUS, 0, 0);
    } else {
        send_to_tk(hwnd, WM_EXITMENULOOP, 0, 0);
        if (u_get_fg && u_get_fg() == hwnd)
            send_to_tk(hwnd, WM_SETFOCUS, 0, 0);
    }
}

static LRESULT CALLBACK our_outer_wndproc(HWND hwnd, UINT msg, WPARAM w, LPARAM l);
static LRESULT CALLBACK our_inner_wndproc(HWND hwnd, UINT msg, WPARAM w, LPARAM l);

static void ensure_outer(HWND hwnd) {
    if (!tk_wndproc && init_user32()) {
        WNDPROC cur = (WNDPROC)u_get_wlp(hwnd, GWLP_WNDPROC);
        if (cur && cur != our_inner_wndproc && cur != our_outer_wndproc) {
            InterlockedExchangePointer((PVOID volatile *)&tk_wndproc, (PVOID)cur);
            WNDPROC prev = (WNDPROC)u_set_wlp(hwnd, GWLP_WNDPROC, (LONG_PTR)our_outer_wndproc);
            if (prev && prev != our_outer_wndproc)
                InterlockedExchangePointer((PVOID volatile *)&tk_wndproc, (PVOID)prev);
            put("wrapped truekeys window procedure\r\n");
            if (InterlockedCompareExchange(&cnf_menu_open, 0, 0)) {
                send_to_tk(hwnd, WM_ENTERMENULOOP, 0, 0);
                send_to_tk(hwnd, WM_KILLFOCUS, 0, 0);
            }
        }
    }
    if (tk_wndproc && !tk_raw_hwnd) check_raw_owner(FALSE);
}

static LRESULT CALLBACK our_outer_wndproc(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    if (!tk_raw_hwnd) check_raw_owner(FALSE);
    if (msg == CNF_WM_REFRESH_CURSOR) {
        sync_cnf_menu(hwnd);
        return u_call_wp(cnf_wndproc, hwnd, msg, w, l);
    }
    if (InterlockedCompareExchange(&cnf_menu_open, 0, 0)) {
        if (msg == TK_WM_SYNC_CURSOR) return 0;
        return u_call_wp(cnf_wndproc, hwnd, msg, w, l);
    }
    return u_call_wp(tk_wndproc, hwnd, msg, w, l);
}

static LRESULT CALLBACK our_inner_wndproc(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    if ((UINT)InterlockedCompareExchange(&suppress_msg, 0, 0) == msg)
        return 0;
    ensure_outer(hwnd);
    if (msg == CNF_WM_REFRESH_CURSOR)
        sync_cnf_menu(hwnd);
    return u_call_wp(cnf_wndproc, hwnd, msg, w, l);
}

static BOOL WINAPI on_register_raw(PCRAWINPUTDEVICE devs, UINT count, UINT size) {
    BOOL r = host_register_raw(devs, count, size);
    if (r && devs && size >= sizeof(RAWINPUTDEVICE) && init_user32()) {
        for (UINT i = 0; i < count; i++) {
            if (devs[i].usUsagePage == 1 && devs[i].usUsage == 2 && devs[i].hwndTarget) {
                WNDPROC wp = (WNDPROC)u_get_wlp(devs[i].hwndTarget, GWLP_WNDPROC);
                if (wp) {
                    InterlockedExchangePointer((PVOID volatile *)&cnf_raw_wndproc, (PVOID)wp);
                    InterlockedExchangePointer((PVOID volatile *)&cnf_input_hwnd, (PVOID)devs[i].hwndTarget);
                }
            }
        }
    }
    return r;
}

static LRESULT WINAPI on_def_wndproc(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    DWORD tid = GetCurrentThreadId();
    if (msg == WM_INPUT && (DWORD)InterlockedCompareExchange(&raw_fwd_tid, 0, 0) == tid)
        return 0;
    if (msg == WM_SETCURSOR && (DWORD)InterlockedCompareExchange(&probe_tid, 0, 0) == tid)
        return 1;
    return host_def_wndproc(hwnd, msg, w, l);
}

static HCURSOR WINAPI on_set_cursor(HCURSOR h) {
    if ((DWORD)InterlockedCompareExchange(&probe_tid, 0, 0) == GetCurrentThreadId()) {
        InterlockedExchange(&probe_arrow, h ? 1 : 0);
        return h;
    }
    return host_set_cursor(h);
}

static BOOL WINAPI on_post_message(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    if (msg == CNF_WM_REFRESH_CURSOR && hwnd && hwnd != cnf_input_hwnd && !cnf_main_hwnd && init_user32()) {
        WNDPROC cur = (WNDPROC)u_get_wlp(hwnd, GWLP_WNDPROC);
        if (cur && cur != our_inner_wndproc && cur != our_outer_wndproc) {
            if (InterlockedCompareExchangePointer((PVOID volatile *)&cnf_main_hwnd, (PVOID)hwnd, NULL) == NULL) {
                InterlockedExchangePointer((PVOID volatile *)&cnf_wndproc, (PVOID)cur);
                WNDPROC prev = (WNDPROC)u_set_wlp(hwnd, GWLP_WNDPROC, (LONG_PTR)our_inner_wndproc);
                if (prev && prev != our_inner_wndproc)
                    InterlockedExchangePointer((PVOID volatile *)&cnf_wndproc, (PVOID)prev);
                put("hooked CNF main window\r\n");
            }
        }
    }
    return host_post_message(hwnd, msg, w, l);
}

// ---- waiting for the game ---------------------------------------------------------------------
typedef BOOL (WINAPI *protect_fn)(void *, SIZE_T, DWORD, DWORD *);
static protect_fn host_protect;
static LONG armed;

static BOOL readable(const void *p, SIZE_T n, BOOL *runs) {
    MEMORY_BASIC_INFORMATION i;
    if (!VirtualQuery(p, &i, sizeof i) || i.State != MEM_COMMIT || (i.Protect & (PAGE_NOACCESS | PAGE_GUARD))) return FALSE;
    if (runs) *runs = (i.Protect & 0xF0) != 0;
    return (BYTE *)p + n <= (BYTE *)i.BaseAddress + i.RegionSize;
}
static void try_arm(void) {
    BOOL runs = FALSE;
    BYTE *e = BASE + entry_rva;
    if (armed || !readable(e, 14, &runs) || !runs || !readable(BASE, 0x400, NULL)) return;
    if (*(WORD *)BASE != 0x5A4D) return;
    for (int i = 0; i < 14; i++) if (e[i] != entry_stock[i]) return;
    if (InterlockedExchange(&armed, 1)) return;
    BYTE j[14] = {0xFF, 0x25, 0, 0, 0, 0};
    *(void **)(j + 6) = (void *)trap;
    entry_address = (ULONG_PTR)e;
    put(code(e, j, 14) ? "the game is mapped; waiting at its entry point\r\n" : "the game is mapped, but its entry point cannot be written\r\n");
}
static BOOL WINAPI on_protect(void *p, SIZE_T n, DWORD prot, DWORD *old) {
    BOOL r = host_protect(p, n, prot, old);
    if (!armed && r && (BYTE *)p < BASE + IMAGE && (BYTE *)p + n > BASE) {
        DWORD err = GetLastError();
        try_arm();
        SetLastError(err);
    }
    return r;
}
static BOOL patch_iat(void **slot, void *fn, void **orig) {
    DWORD old;
    if (!VirtualProtect(slot, 8, PAGE_READWRITE, &old)) return FALSE;
    // Windows binds the imports of a program before it runs a DLL's start code.
    *orig = *slot;
    *slot = fn;
    VirtualProtect(slot, 8, old, &old);
    return TRUE;
}
static BOOL hook_host(void) {
    BYTE *m = (BYTE *)GetModuleHandleW(NULL);
    IMAGE_NT_HEADERS64 *nt = (IMAGE_NT_HEADERS64 *)(m + *(DWORD *)(m + 0x3C));
    DWORD rva = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress;
    BOOL vp_ok = FALSE;
    for (IMAGE_IMPORT_DESCRIPTOR *i = (void *)(m + rva); rva && i->Name; i++) {
        ULONGLONG *name = (void *)(m + i->OriginalFirstThunk);
        void **slot = (void *)(m + i->FirstThunk);
        for (; i->OriginalFirstThunk && *name; name++, slot++) {
            if (*name >> 63) continue;
            const char *fn = (char *)m + (DWORD)*name + 2;
            if (!lstrcmpA(fn, "VirtualProtect"))
                vp_ok = patch_iat(slot, (void *)on_protect, (void **)&host_protect);
            else if (!lstrcmpA(fn, "RegisterRawInputDevices"))
                patch_iat(slot, (void *)on_register_raw, (void **)&host_register_raw);
            else if (!lstrcmpA(fn, "DefWindowProcW"))
                patch_iat(slot, (void *)on_def_wndproc, (void **)&host_def_wndproc);
            else if (!lstrcmpA(fn, "SetCursor"))
                patch_iat(slot, (void *)on_set_cursor, (void **)&host_set_cursor);
            else if (!lstrcmpA(fn, "PostMessageW"))
                patch_iat(slot, (void *)on_post_message, (void **)&host_post_message);
        }
    }
    return vp_ok;
}

BOOL WINAPI start(HINSTANCE self, DWORD why, void *r) {
    (void)r;
    if (why != DLL_PROCESS_ATTACH) return TRUE;
    DisableThreadLibraryCalls(self);
    WCHAR p[MAX_PATH + 32], on[4];
    DWORD n = GetModuleFileNameW(self, p, MAX_PATH);
    if (!n || n >= MAX_PATH || GetEnvironmentVariableW(L"CNF_NO_TRUEKEYS", on, 4)) return TRUE;
    if (!find_game()) { put("the game's exe is not in the command line or game.txt\r\n"); return TRUE; }
    putw("game: ", game);
    lstrcpyW(keys, game);
    int k = lstrlenW(keys);
    while (k && keys[k - 1] != '\\' && keys[k - 1] != '/') k--;
    lstrcpyW(keys + k, L"amd_fidelityfx_loader_xbox_original.dll");
    if (GetFileAttributesW(keys) == INVALID_FILE_ATTRIBUTES) { put("truekeys is not installed in the game's folder\r\n"); return TRUE; }
    lstrcpyW(keys + k, L"amd_fidelityfx_loader_xbox.dll");
    if (!read_game()) return TRUE;
    put(hook_host() ? "waiting for the host to map the game\r\n" : "the host's VirtualProtect was not found\r\n");
    return TRUE;
}
