// CNF menu support from nevardasilva/cnf-truekeys PR 5, adapted for the integrated runtime.
// Written from the public PE / Win32 documentation and truekeys' source (GPL-3.0). GPL-3.0-or-later.
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0601
#endif
#include <windows.h>

#define BASE ((BYTE *)0x140000000ull)
#define STAMP 0x6AF783D4u
#define IMAGE 0x0B06D000u
static void put(const char *s) { (void)s; }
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
void WINAPI cnf_filter_f11(void) {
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

static BOOL patch_iat(void **slot, void *fn, void **orig) {
    DWORD old;
    if (!VirtualProtect(slot, 8, PAGE_READWRITE, &old)) return FALSE;
    // Windows binds the imports of a program before it runs a DLL's start code.
    *orig = *slot;
    *slot = fn;
    VirtualProtect(slot, 8, old, &old);
    return TRUE;
}
void WINAPI cnf_menu_init(void) {
    BYTE *m = (BYTE *)GetModuleHandleW(NULL);
    IMAGE_NT_HEADERS64 *nt = (IMAGE_NT_HEADERS64 *)(m + *(DWORD *)(m + 0x3C));
    DWORD rva = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress;

    for (IMAGE_IMPORT_DESCRIPTOR *i = (void *)(m + rva); rva && i->Name; i++) {
        ULONGLONG *name = (void *)(m + i->OriginalFirstThunk);
        void **slot = (void *)(m + i->FirstThunk);
        for (; i->OriginalFirstThunk && *name; name++, slot++) {
            if (*name >> 63) continue;
            const char *fn = (char *)m + (DWORD)*name + 2;
            if (!lstrcmpA(fn, "RegisterRawInputDevices"))
                patch_iat(slot, (void *)on_register_raw, (void **)&host_register_raw);
            else if (!lstrcmpA(fn, "DefWindowProcW"))
                patch_iat(slot, (void *)on_def_wndproc, (void **)&host_def_wndproc);
            else if (!lstrcmpA(fn, "SetCursor"))
                patch_iat(slot, (void *)on_set_cursor, (void **)&host_set_cursor);
            else if (!lstrcmpA(fn, "PostMessageW"))
                patch_iat(slot, (void *)on_post_message, (void **)&host_post_message);
        }
    }


}
