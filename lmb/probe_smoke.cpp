// CI verifies that the DLL starts and writes its observation log in an ordinary Windows process.
#include <windows.h>
#include <cstdio>
int wmain(int argc, wchar_t** argv) {
    if (argc!=2 || !LoadLibraryW(argv[1])) return 2;
    Sleep(1500);
    return 0;
}
