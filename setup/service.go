package main

import (
	"encoding/json"
	"fmt"
	"path/filepath"
	"strings"
	"time"
)

func embeddedLoader() []byte {
	b, e := files.ReadFile("payload/" + loader)
	if e != nil {
		panic(e)
	}
	return b
}
func (q Plan) token() string {
	b, _ := json.Marshal([]any{q.Record, q.restoring, sums(q.current)})
	return digest(b)
}
func (q Plan) state() string {
	if !q.restoring {
		return "ready"
	}
	for _, n := range names {
		if n == ini || n == loader || (n == starterName && q.AVRTMode != "alone") {
			continue
		}
		if _, ok := q.current[n]; !ok && q.After[n] == "" {
			continue
		}
		if digest(q.current[n]) != q.After[n] {
			return "incomplete"
		}
	}
	if len(q.current[ini]) == 0 {
		return "incomplete"
	}
	h := digest(q.current[loader])
	if h != digest(embeddedLoader()) && h != stableHash && h != rc3Hash && h != rc4Hash && h != rc41Hash {
		return "incomplete"
	}
	if q.AVRTMode == "alone" {
		return "installed"
	}
	switch digest(q.current[starterName]) {
	case starterHash:
		if _, e := q.stable(); e == nil && q.After[starterName] == oldStarterHash {
			return "recoverable"
		}
		return "installed"
	case oldStarterHash:
		if q.After[starterName] == oldStarterHash {
			return "update"
		}
	}
	return "incomplete"
}
func command(args []string) error {
	if len(args) != 4 {
		return fail("Open truekeys.exe to manage your installation.")
	}
	op := args[0]
	root, e := rootOf(args[1])
	if e != nil {
		return e
	}
	g := args[2]
	if g == "-" {
		g = selectedGame()
	}
	q, e := resolve(root, g)
	if e != nil {
		return e
	}
	if g != "" && q.restoring {
		cg := clean(g)
		if strings.EqualFold(filepath.Base(cg), "game_scarlett_master.exe") {
			cg = filepath.Dir(cg)
		}
		if !strings.EqualFold(cg, q.Game) {
			return fmt.Errorf("CNF backup belongs to %s. Select that folder first.", q.Game)
		}
	}
	if op != "restore" {
		if e = checkSelection(q); e != nil {
			return e
		}
	}
	state := q.state()
	if op == "check" {
		fmt.Printf("%s\n%s\n%s\n%s\n", state, q.Root, q.Game, q.token())
		return nil
	}
	if e = checkRunning(); e != nil {
		return e
	}
	if args[3] != q.token() {
		return fail("Files changed. Check again before continuing.")
	}
	switch op {
	case "recover":
		if state != "recoverable" {
			return fail("Verified previous starter backup needed.")
		}
		return q.recoverRuntime()
	case "install":
		if state != "ready" {
			return fail("Already installed.")
		}
		return q.apply()
	case "update":
		if state != "update" {
			return fail("Only the verified RC2, RC3, RC4, RC4.1 or RC4.2 installation can be updated.")
		}
		if e = checked(join(q.Game, "game_scarlett_master.exe"), gameHash); e != nil {
			return e
		}
		if len(q.current[ini]) > 1<<20 {
			return fail("This INI exceeds the 1 MiB runtime limit.")
		}
		saved := join(q.backup(), fmt.Sprintf("before-RC4.3-%d.ini", time.Now().UnixNano()))
		if e = exclusive(saved, q.current[ini]); e != nil {
			return e
		}
		next, e := files.ReadFile("payload/" + starterName)
		if e != nil || digest(next) != starterHash {
			return fail("Invalid CNF runtime.")
		}
		f := join(q.backup(), savedStarter)
		if !exists(f) {
			if e = exclusive(f, q.current[starterName]); e != nil {
				return e
			}
		}
		if e = verify(f, q.current[starterName]); e != nil {
			return e
		}
		return replace(q.path(starterName), q.current[starterName], next)
	case "restore":
		if !q.restoring {
			return fail("No backup found.")
		}
		if b, ok := q.current[ini]; ok {
			saved := join(q.backup(), fmt.Sprintf("last-bindings-%d.ini", time.Now().UnixNano()))
			if e = exclusive(saved, b); e != nil {
				return e
			}
		}
		return q.apply()
	}
	return fail("Unsupported operation.")
}
