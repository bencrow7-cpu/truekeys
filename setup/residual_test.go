package main

import (
	"os"
	"strings"
	"testing"
)

func TestEarlierStarterWithoutRecord(t *testing.T) {
	r, g := fixture(t)
	old, e := os.ReadFile("../../rc4/setup/payload/" + starterName)
	check(t, e)
	add, e := read(join(r, "bin", bridge))
	check(t, e)
	custom := []byte("[options]\r\nlog = off\r\n[foot]\r\nB = RELOAD\r\n")
	put(t, join(g, ini), custom)
	put(t, join(r, "bin", starterName), old)
	a, e := resolve(r, g)
	check(t, e)
	check(t, verify(a.path(starterName), old))
	check(t, command([]string{"install", r, g, a.token()}))
	b, e := resolve(r, g)
	check(t, e)
	if b.state() != "installed" || digest(b.current[starterName]) != starterHash {
		t.Fatal("runtime mismatch")
	}
	check(t, verify(join(b.backup(), starterName), old))
	check(t, verify(b.path(ini), custom))
	check(t, verify(b.path(prior), add))
	check(t, command([]string{"restore", r, g, b.token()}))
	check(t, verify(b.path(starterName), old))
	check(t, verify(b.path(bridge), add))
	check(t, verify(b.path(ini), custom))
}
func TestUnknownStarterIdentified(t *testing.T) {
	r, g := fixture(t)
	f := join(r, "bin", starterName)
	data := []byte("unknown")
	put(t, f, data)
	if _, e := resolve(r, g); e == nil || !strings.Contains(e.Error(), digest(data)) {
		t.Fatal(e)
	}
	check(t, verify(f, data))
	if exists(join(r, "TrueKeys-CNF2-backup")) {
		t.Fatal("created backup")
	}
}
func TestStaleStarterAfterCheck(t *testing.T) {
	r, g := fixture(t)
	old, e := os.ReadFile("../../rc4/setup/payload/" + starterName)
	check(t, e)
	put(t, join(r, "bin", starterName), old)
	a, e := resolve(r, g)
	check(t, e)
	next, e := files.ReadFile("payload/" + starterName)
	check(t, e)
	put(t, a.path(starterName), next)
	if command([]string{"install", r, g, a.token()}) == nil {
		t.Fatal("stale plan")
	}
	check(t, verify(a.path(starterName), next))
	check(t, verify(a.path(bridge), a.current[bridge]))
}
func TestDuplicateOriginalInStarterSlot(t *testing.T) {
	r, g := fixture(t)
	add, e := read(join(r, "bin", bridge))
	check(t, e)
	put(t, join(r, "bin", starterName), add)
	a, e := resolve(r, g)
	check(t, e)
	check(t, command([]string{"install", r, g, a.token()}))
	b, e := resolve(r, g)
	check(t, e)
	if b.state() != "installed" || digest(b.current[starterName]) != starterHash {
		t.Fatal("runtime mismatch")
	}
	check(t, verify(join(b.backup(), starterName), add))
	check(t, verify(b.path(prior), add))
	check(t, command([]string{"restore", r, g, b.token()}))
	check(t, verify(b.path(starterName), add))
	check(t, verify(b.path(bridge), add))
}
func TestDuplicateWithoutMatchingOriginal(t *testing.T) {
	r, g := fixture(t)
	add, e := read(join(r, "bin", bridge))
	check(t, e)
	put(t, join(r, "bin", starterName), add)
	put(t, join(r, "bin", bridge), []byte("unrecognized"))
	if _, e := resolve(r, g); e == nil {
		t.Fatal("missing original accepted")
	}
	check(t, verify(join(r, "bin", starterName), add))
}
func TestBundledInstallRestore(t *testing.T) {
	setChoice(t, 6)
	r, g := fixture(t)
	path := join(r, "bin", bridge)
	add, e := read(path)
	check(t, e)
	check(t, os.Remove(path))
	custom := []byte("[options]\r\nlog = off\r\n")
	put(t, join(g, ini), custom)
	a, e := resolve(r, g)
	check(t, e)
	check(t, command([]string{"check", r, g, "-"}))
	if exists(path) || exists(a.backup()) {
		t.Fatal("check wrote files")
	}
	check(t, command([]string{"install", r, g, a.token()}))
	b, e := resolve(r, g)
	check(t, e)
	if b.state() != "installed" || digest(b.current[bridge]) != wrapperHash {
		t.Fatal("not installed")
	}
	check(t, verify(b.path(prior), add))
	if exists(join(b.backup(), bridge)) {
		t.Fatal("invented original")
	}
	check(t, verify(b.path(ini), custom))
	check(t, command([]string{"restore", r, g, b.token()}))
	if exists(path) {
		t.Fatal("added AVRT retained")
	}
	check(t, verify(b.path(ini), custom))
	if exists(b.path(prior)) || exists(b.path(starterName)) {
		t.Fatal("restore incomplete")
	}
}
func TestBundledRace(t *testing.T) {
	r, g := fixture(t)
	path := join(r, "bin", bridge)
	check(t, os.Remove(path))
	a, e := resolve(r, g)
	check(t, e)
	put(t, path, []byte("new"))
	if a.apply() == nil {
		t.Fatal("race")
	}
	check(t, verify(path, []byte("new")))
}
func TestBundledRollback(t *testing.T) {
	setChoice(t, 6)
	r, g := fixture(t)
	path := join(r, "bin", bridge)
	check(t, os.Remove(path))
	a, e := resolve(r, g)
	check(t, e)
	put(t, a.path(starterName), []byte("other"))
	if a.apply() == nil {
		t.Fatal("accepted changed starter")
	}
	if exists(path) || exists(a.backup()) || exists(a.path(prior)) {
		t.Fatal("rollback incomplete")
	}
	check(t, verify(a.path(starterName), []byte("other")))
}
func TestBundledEmptyFileConflict(t *testing.T) {
	r, g := fixture(t)
	path := join(r, "bin", bridge)
	put(t, path, []byte{})
	if _, e := resolve(r, g); e == nil {
		t.Fatal("overwrote empty file")
	}
	check(t, verify(path, []byte{}))
}
func setChoice(t *testing.T, v int) {
	prev := chooseAddon
	t.Cleanup(func() { chooseAddon = prev })
	chooseAddon = func() int { return v }
}
func TestStandalone(t *testing.T) {
	setChoice(t, 7)
	r, g := fixture(t)
	path := join(r, "bin", bridge)
	check(t, os.Remove(path))
	a, e := resolve(r, g)
	check(t, e)
	check(t, a.apply())
	b, e := resolve(r, g)
	check(t, e)
	if b.state() != "installed" || digest(b.current[bridge]) != starterHash || exists(b.path(prior)) || exists(b.path(starterName)) {
		t.Fatal("unexpected add-on")
	}
	check(t, b.apply())
	if exists(path) {
		t.Fatal("standalone file retained")
	}
}
func TestCancelled(t *testing.T) {
	for _, v := range []int{0, 2} {
		setChoice(t, v)
		r, g := fixture(t)
		path := join(r, "bin", bridge)
		check(t, os.Remove(path))
		a, e := resolve(r, g)
		check(t, e)
		if a.apply() == nil || exists(path) || exists(a.backup()) {
			t.Fatal("cancel wrote files")
		}
		check(t, verify(a.path(loader), stock))
	}
}
func TestOwnedAlreadyPresent(t *testing.T) {
	setChoice(t, 6)
	r, g := fixture(t)
	path := join(r, "bin", bridge)
	b, e := read(path)
	check(t, e)
	check(t, os.Remove(path))
	put(t, join(r, "bin", prior), b)
	a, e := resolve(r, g)
	check(t, e)
	check(t, a.apply())
	z, e := resolve(r, g)
	check(t, e)
	check(t, z.apply())
	check(t, verify(a.path(prior), b))
	if exists(path) {
		t.Fatal("added loader retained")
	}
}
