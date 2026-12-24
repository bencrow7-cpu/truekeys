// R36 LMB loader probe. Read-only observation; no hooks, input, or title writes.
// Uses regular Windows module APIs and does not assume the title is the process EXE.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <psapi.h>
#include <cstdint>
#include <cstdio>

namespace {
constexpr DWORD kStamp = 0x6af783d4;
constexpr DWORD kImageSize = 0x0b06d000;
constexpr uintptr_t kCountRva = 0xab77bd4;
constexpr uintptr_t kGameInputRva = 0x6793f10;
// The native loader's notification layout (loaded/unloaded entries share this prefix).
struct Notice { ULONG flags; const void* full; const void* name; void* base; ULONG size; };
using Callback = void (NTAPI*)(ULONG, const Notice*, void*);
using Register = LONG (NTAPI*)(ULONG, Callback, void*, void**);
using Unregister = LONG (NTAPI*)(void*);
volatile LONG candidate_notices = 0;
volatile LONG total_notices = 0;
void NTAPI notified(ULONG reason, const Notice* data, void*) {
    // Under the loader lock: no calls to other DLLs, allocation, logging, or title inspection.
    if (reason != 1 || !data) return;
    InterlockedIncrement(&total_notices);
    if (data->size == kImageSize) InterlockedIncrement(&candidate_notices);
}


struct State { int matches = 0; int count_state = -1; int slot_state = -1; };
bool equal(State a, State b) {
    return a.matches == b.matches && a.count_state == b.count_state && a.slot_state == b.slot_state;
}
template<class T> bool peek(uintptr_t at, T& value) {
    SIZE_T n = 0;
    return ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(at),
                             &value, sizeof(value), &n) && n == sizeof(value);
}

bool recognized(HMODULE module) {
    MODULEINFO info{};
    if (!K32GetModuleInformation(GetCurrentProcess(), module, &info, sizeof(info))
        || info.SizeOfImage != kImageSize) return false;
    uintptr_t base = reinterpret_cast<uintptr_t>(module);
    IMAGE_DOS_HEADER dos{};
    IMAGE_NT_HEADERS64 nt{};
    if (!peek(base, dos) || dos.e_magic != IMAGE_DOS_SIGNATURE
        || dos.e_lfanew < sizeof(IMAGE_DOS_HEADER) || dos.e_lfanew > 4096
        || !peek(base + static_cast<uintptr_t>(dos.e_lfanew), nt)) return false;
    return nt.Signature == IMAGE_NT_SIGNATURE
        && nt.FileHeader.Machine == IMAGE_FILE_MACHINE_AMD64
        && nt.FileHeader.TimeDateStamp == kStamp
        && nt.OptionalHeader.Magic == IMAGE_NT_OPTIONAL_HDR64_MAGIC
        && nt.OptionalHeader.SizeOfImage == kImageSize;
}

State observe() {
    HMODULE modules[4096]{};
    DWORD needed = 0;
    State s{};
    if (!K32EnumProcessModules(GetCurrentProcess(), modules, sizeof(modules), &needed)
        || needed > sizeof(modules)) { s.matches = -1; return s; }
    for (DWORD i = 0; i < needed / sizeof(HMODULE); ++i) {
        if (!recognized(modules[i])) continue;
        ++s.matches;
        if (s.matches != 1) { s.count_state = s.slot_state = -1; continue; }
        uintptr_t base = reinterpret_cast<uintptr_t>(modules[i]);
        DWORD controls = 0;
        uintptr_t slot = 0;
        if (peek(base + kCountRva, controls)) s.count_state = controls == 0 ? 0 : 1;
        if (peek(base + kGameInputRva, slot)) {
            if (!slot || slot <= UINT32_MAX || (slot >> 63)) s.slot_state = 0;
            else {
                MEMORY_BASIC_INFORMATION page{};
                if (VirtualQuery(reinterpret_cast<void*>(slot), &page, sizeof(page))) {
                    DWORD protect = page.Protect & 0xff;
                    bool exec = protect == PAGE_EXECUTE || protect == PAGE_EXECUTE_READ
                        || protect == PAGE_EXECUTE_READWRITE || protect == PAGE_EXECUTE_WRITECOPY;
                    s.slot_state = page.State == MEM_COMMIT && exec && !(page.Protect & PAGE_GUARD) ? 1 : 2;
                }
            }
        }
    }
    return s;
}
const char* count_text(int n) { return n == 0 ? "zero" : n == 1 ? "nonzero" : "unknown"; }
const char* slot_text(int n) {
    return n == 0 ? "unbound_or_empty" : n == 1 ? "executable_target" : n == 2 ? "nonexecutable_target" : "unknown";
}
DWORD WINAPI worker(void* parameter) {
    auto mod = static_cast<HMODULE>(parameter);
    HMODULE pinned = nullptr;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
                            reinterpret_cast<LPCWSTR>(mod), &pinned)) return 0;
    wchar_t path[32768]{};
    DWORD n = GetModuleFileNameW(mod, path, static_cast<DWORD>((sizeof(path)/sizeof(path[0]))));
    if (!n || n >= (sizeof(path)/sizeof(path[0]))) return 0;
    while (n && path[n-1] != L'\\' && path[n-1] != L'/') --n;
    constexpr wchar_t name[] = L"trukey_lmb_probe.log";
    if (n + (sizeof(name)/sizeof(name[0])) > (sizeof(path)/sizeof(path[0]))) return 0;
    for (size_t i=0; i<(sizeof(name)/sizeof(name[0])); ++i) path[n+i]=name[i];
    FILE* log = nullptr;
    if (_wfopen_s(&log, path, L"w") || !log) return 0;
    fprintf(log,"R36 LMB read-only probe; no hooks, no settings edits, no gameplay input changes.\n");
    fprintf(log,"Build check: PE timestamp and image size only. Import slot state is a readiness hint, not proof.\n");
    // Worker cannot run until the loader releases its lock. This poll cannot prove a pre-entry window.
    fprintf(log,"Observer started after DLL attach; polling timing is not exact loader-entry timing.\n");
    HMODULE ntdll = GetModuleHandleW(L"ntdll.dll");
    auto reg = ntdll ? reinterpret_cast<Register>(GetProcAddress(ntdll,"LdrRegisterDllNotification")) : nullptr;
    auto unreg = ntdll ? reinterpret_cast<Unregister>(GetProcAddress(ntdll,"LdrUnregisterDllNotification")) : nullptr;
    void* cookie = nullptr;
    bool watching = reg && unreg && reg(0,notified,nullptr,&cookie) >= 0 && cookie;
    fprintf(log,"Loader notifications: %s (registered after worker starts).\n",watching?"active":"unavailable");
    fflush(log);
    const ULONGLONG start = GetTickCount64();
    State prior{-99,-99,-99};
    ULONGLONG last = 0;
    LONG last_candidate = -1;
    while (GetTickCount64()-start < 90000) {
        State s = observe();
        ULONGLONG elapsed = GetTickCount64()-start;
        LONG candidates = InterlockedCompareExchange(&candidate_notices,0,0);
        if (!equal(s,prior) || candidates != last_candidate || elapsed-last >= 10000) {
            fprintf(log,"%llu ms: title_matches=%d controls=%s gameinput_slot=%s candidate_load_notices=%ld total_load_notices=%ld\n",
                static_cast<unsigned long long>(elapsed),s.matches,count_text(s.count_state),slot_text(s.slot_state),
                candidates,InterlockedCompareExchange(&total_notices,0,0));
            last_candidate=candidates;
            fflush(log);
            prior=s; last=elapsed;
        }
        Sleep(100);
    }
    if (watching) unreg(cookie);
    fprintf(log,"Observation completed. No title memory written.\n");
    fclose(log);
    return 0;
}
}
BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        // Do not wait or inspect title state while the loader lock is held.
        if (HANDLE th = CreateThread(nullptr,0,worker,instance,0,nullptr)) CloseHandle(th);
    }
    return TRUE;
}
