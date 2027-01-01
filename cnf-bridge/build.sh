#!/bin/sh
# Needs mingw-w64 (Debian / Ubuntu: apt install gcc-mingw-w64-x86-64).
set -e
cd "$(dirname "$0")/src"
x86_64-w64-mingw32-windres avrt.rc -O coff -o avrt.res
x86_64-w64-mingw32-gcc -O2 -Wall -Wextra -mno-stack-arg-probe -fno-stack-protector -fno-tree-loop-distribute-patterns \
  -nostdlib -shared -Wl,-e,start -Wl,--dynamicbase,--nxcompat,--high-entropy-va -s \
  -o ../bin/avrt.dll starter.c mem.c avrt.res -lkernel32
rm avrt.res
