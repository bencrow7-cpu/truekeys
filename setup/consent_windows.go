package main

import (
	"syscall"
	"unsafe"
)

func promptAddon() int {
	title, _ := syscall.UTF16PtrFromString("TrueKeys CNF RC4.3 - Optional add-on")
	body, _ := syscall.UTF16PtrFromString("Also install LinkLinLink's CNF Owned Add-on v0.0.3?\n\nThis optional third-party DLL changes CNF's local license checks for the Ultimate Edition Upgrade and Vice City Pack. Use only for content you own. It may write logs\\cnf-owned-addon.log.\n\nYes - Install TrueKeys and the add-on. Restore original files removes installer-added DLLs.\nNo - Install TrueKeys alone (default).\nCancel - Leave all files unchanged.")
	box := syscall.NewLazyDLL("user32.dll").NewProc("MessageBoxW")
	if box.Find() != nil {
		return 0
	}
	answer, _, _ := box.Call(0, uintptr(unsafe.Pointer(body)), uintptr(unsafe.Pointer(title)), 0x10000|0x100|0x30|3)
	return int(answer)
}
