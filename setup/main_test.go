package main

import (
	"bytes"
	"os"

	"testing"
)

func check(t *testing.T, e error) {
	t.Helper()
	if e != nil {
		t.Fatal(e)
	}
}
func put(t *testing.T, p string, b []byte) { t.Helper(); check(t, os.WriteFile(p, b, 0600)) }

var stock = []byte("fixture original")

func fixture(t *testing.T) (string, string) {
	t.Helper()
	t.Setenv("CNF_NO_TRUEKEYS", "")
	r := t.TempDir()
	root := join(r, "Runners", "cnf-ee424ca0e9")
	game := join(r, "Grand Theft Auto VI", "game")
	for _, d := range []string{join(root, "bin"), game, join(r, "Local", "cnf")} {
		check(t, os.MkdirAll(d, 0700))
	}
	t.Setenv("LOCALAPPDATA", join(r, "Local"))
	user, e := os.ReadFile("../../upload/AVRT.dll")
	check(t, e)
	if digest(user) != priorHash {
		t.Fatal("unexpected test DLL")
	}
	put(t, join(root, "bin", bridge), user)
	put(t, join(root, "launch.cmd"), []byte("launch"))
	put(t, join(root, "bin", "cnf.exe"), []byte("CNF"))
	exe := join(game, "game_scarlett_master.exe")
	put(t, exe, []byte("game"))
	put(t, join(r, "Local", "cnf", "game.txt"), []byte(exe+"\r\n"))
	stockHash = digest(stock)
	gameHash = digest([]byte("game"))
	put(t, join(game, loader), stock)
	return root, game
}
func TestRoot(t *testing.T) {
	r, g := fixture(t)
	for _, p := range []string{r, join(r, "launch.cmd"), join(r, "bin"), join(r, "bin", "cnf.exe")} {
		got, e := rootOf("\"" + p + "\"")
		check(t, e)
		if got != r {
			t.Fatal(got)
		}
	}
	if selectedGame() != g {
		t.Fatal("wrong game")
	}
}
func TestStock(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	check(t, q.apply())
	for _, n := range names {
		check(t, verify(q.path(n), q.target[n]))
	}
	a, e := resolve(r, "")
	check(t, e)
	check(t, a.apply())
	check(t, verify(join(g, loader), stock))
	for _, n := range names {
		if n != loader && n != bridge && exists(q.path(n)) {
			t.Fatal(n)
		}
	}
}
func TestSwingers(t *testing.T) {
	r, g := fixture(t)
	check(t, os.Mkdir(join(r, "bin", "plugins"), 0700))
	put(t, join(g, original), stock)
	payload, e := files.ReadFile("payload/" + loader)
	check(t, e)
	put(t, join(g, loader), payload)
	put(t, join(g, ini), []byte("old custom INI"))
	put(t, join(g, icons), []byte("old icons"))
	v := join(r, "bin", "plugins", vise)
	put(t, v, []byte("[vise-mnk]\nenabled=1\nother=7\n[alt]\nenabled=1\n"))
	q, e := resolve(r, g)
	check(t, e)
	check(t, q.apply())
	b, e := read(v)
	check(t, e)
	if !bytes.Contains(b, []byte("enabled = 0")) || !bytes.Contains(b, []byte("other=7\n[alt]\nenabled=1")) {
		t.Fatal(string(b))
	}
	a, e := resolve(r, g)
	check(t, e)
	check(t, a.apply())
	for n, data := range q.current {
		check(t, verify(q.path(n), data))
	}
}
func TestConflict(t *testing.T) {
	r, g := fixture(t)
	f := join(r, "bin", bridge)
	put(t, f, []byte("foreign"))
	if _, e := resolve(r, g); e == nil {
		t.Fatal("foreign DLL accepted")
	}
	check(t, verify(f, []byte("foreign")))
}
func TestWrongGame(t *testing.T) {
	r, g := fixture(t)
	put(t, join(g, "game_scarlett_master.exe"), []byte("wrong"))
	if _, e := resolve(r, g); e == nil {
		t.Fatal("wrong game")
	}
}
func TestWrongLoader(t *testing.T) {
	r, g := fixture(t)
	put(t, join(g, loader), []byte("other"))
	if _, e := resolve(r, g); e == nil {
		t.Fatal("foreign loader")
	}
}
func TestBadBackup(t *testing.T) {
	r, g := fixture(t)
	put(t, join(g, original), []byte("bad"))
	if _, e := resolve(r, g); e == nil {
		t.Fatal("bad backup")
	}
}
func TestRollback(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	put(t, q.path(bridge), []byte("new"))
	if q.apply() == nil {
		t.Fatal("race")
	}
	check(t, verify(q.path(loader), stock))
	check(t, verify(q.path(bridge), []byte("new")))
	if exists(q.backup()) || exists(q.path(vise)) || exists(q.path(original)) {
		t.Fatal("rollback")
	}
}
func TestEditedFiles(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	check(t, q.apply())
	put(t, q.path(ini), []byte("edited"))
	a, e := resolve(r, g)
	check(t, e)
	check(t, verify(a.path(ini), []byte("edited")))
}
func TestDisabled(t *testing.T) {
	r, g := fixture(t)
	t.Setenv("CNF_NO_TRUEKEYS", "1")
	if _, e := resolve(r, g); e == nil {
		t.Fatal("disabled")
	}
}
func TestUploadedDLL(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	user := q.current[bridge]
	check(t, q.apply())
	check(t, verify(q.path(prior), user))
	check(t, verify(join(q.backup(), bridge), user))
	for n, h := range map[string]string{bridge: wrapperHash, starterName: starterHash, prior: priorHash} {
		got, e := hashFile(q.path(n))
		check(t, e)
		if got != h {
			t.Fatal(n)
		}
	}
	a, e := resolve(r, "")
	check(t, e)
	check(t, a.apply())
	check(t, verify(q.path(bridge), user))
	if exists(q.path(prior)) || exists(q.path(starterName)) {
		t.Fatal("side files not removed")
	}
}
func TestOtherFiles(t *testing.T) {
	r, g := fixture(t)
	for _, n := range []string{prior, starterName} {
		f := join(r, "bin", n)
		put(t, f, []byte("existing"))
		if _, e := resolve(r, g); e == nil {
			t.Fatal(n)
		}
		check(t, verify(f, []byte("existing")))
		check(t, os.Remove(f))
	}
}
func TestPriorInstall(t *testing.T) {
	r, g := fixture(t)
	check(t, os.Mkdir(join(r, "TrueKeys-CNF-backup"), 0700))
	if _, e := resolve(r, g); e == nil {
		t.Fatal("prior install")
	}
}
func TestBadAvrtBackup(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	check(t, q.apply())
	put(t, join(q.backup(), bridge), []byte("corrupt"))
	if _, e = resolve(r, g); e == nil {
		t.Fatal("backup accepted")
	}
	check(t, verify(q.path(prior), q.current[bridge]))
}
func TestLateConflict(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	put(t, q.path(starterName), []byte("changed"))
	if q.apply() == nil {
		t.Fatal("late collision")
	}
	check(t, verify(q.path(bridge), q.current[bridge]))
	check(t, verify(q.path(loader), stock))
	check(t, verify(q.path(starterName), []byte("changed")))
	if exists(q.path(prior)) {
		t.Fatal("rollback failed")
	}
}
func TestMenu(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	check(t, command([]string{"check", r, g, "-"}))
	check(t, command([]string{"install", r, g, q.token()}))
	a, e := resolve(r, g)
	check(t, e)
	if a.state() != "installed" {
		t.Fatal(a.state())
	}
	put(t, a.path(ini), []byte("my bindings"))
	if command([]string{"restore", r, g, a.token()}) == nil {
		t.Fatal("stale target")
	}
	a, e = resolve(r, g)
	check(t, e)
	check(t, command([]string{"restore", r, g, a.token()}))
}
func TestBadRuntime(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	check(t, q.apply())
	put(t, join(q.backup(), savedStarter), []byte("invalid"))
	a, e := resolve(r, g)
	check(t, e)
	if command([]string{"recover", r, g, a.token()}) == nil {
		t.Fatal("accepted invalid loader")
	}
	check(t, verify(a.path(loader), embeddedLoader()))
}
func TestGameMismatch(t *testing.T) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	other := join(t.TempDir(), "game_scarlett_master.exe")
	put(t, other, []byte("game"))
	put(t, join(os.Getenv("LOCALAPPDATA"), "cnf", "game.txt"), []byte(other))
	if command([]string{"install", r, g, q.token()}) == nil {
		t.Fatal("wrong folder")
	}
	check(t, verify(q.path(loader), stock))
}

func legacyFixture(t *testing.T, path string) (Plan, string, string) {
	r, g := fixture(t)
	q, e := resolve(r, g)
	check(t, e)
	q.target[loader], e = os.ReadFile(path + loader)
	check(t, e)
	q.target[starterName], e = os.ReadFile("../../rc4/setup/payload/" + starterName)
	check(t, e)
	q.After = sums(q.target)
	check(t, q.apply())
	custom := append([]byte("# personal bindings\r\n"), q.target[ini]...)
	put(t, q.path(ini), custom)
	a, e := resolve(r, g)
	check(t, e)
	if a.state() != "update" {
		t.Fatal(a.state())
	}
	return a, r, g
}
func upgradeVersion(t *testing.T, path string) {
	a, r, g := legacyFixture(t, path)
	check(t, command([]string{"update", r, g, a.token()}))
	b, e := resolve(r, g)
	check(t, e)
	if b.state() != "recoverable" || digest(b.current[starterName]) != starterHash {
		t.Fatal(b.state())
	}
	check(t, verify(join(b.backup(), savedStarter), a.current[starterName]))
	for _, n := range names {
		if n != starterName {
			check(t, verify(b.path(n), a.current[n]))
		}
	}
	check(t, command([]string{"recover", r, g, b.token()}))
	c, e := resolve(r, g)
	check(t, e)
	if c.state() != "update" {
		t.Fatal(c.state())
	}
	for _, n := range names {
		check(t, verify(c.path(n), a.current[n]))
	}
	check(t, command([]string{"update", r, g, c.token()}))
	d, e := resolve(r, g)
	check(t, e)
	check(t, command([]string{"restore", r, g, d.token()}))
	check(t, verify(join(g, loader), stock))
	check(t, verify(d.path(bridge), a.current[prior]))
}
func TestRC2To43(t *testing.T)  { upgradeVersion(t, "../../cnf2/payload/") }
func TestRC3To43(t *testing.T)  { upgradeVersion(t, "../../rc3/setup/payload/") }
func TestRC4To43(t *testing.T)  { upgradeVersion(t, "../../rc4fixture/payload/") }
func TestRC41To43(t *testing.T) { upgradeVersion(t, "../../rc41fixture/payload/") }
func TestRC42To43(t *testing.T) { upgradeVersion(t, "../../rc4/setup/payload/") }
func TestBadStarterBackup(t *testing.T) {
	a, r, g := legacyFixture(t, "../../rc4/setup/payload/")
	put(t, join(a.backup(), savedStarter), []byte("wrong"))
	if command([]string{"update", r, g, a.token()}) == nil {
		t.Fatal("unverified backup accepted")
	}
	check(t, verify(a.path(starterName), a.current[starterName]))
}
func TestChangedStarter(t *testing.T) {
	a, r, g := legacyFixture(t, "../../rc4/setup/payload/")
	put(t, a.path(starterName), []byte("external"))
	if command([]string{"update", r, g, a.token()}) == nil {
		t.Fatal("replaced external starter")
	}
	check(t, verify(a.path(starterName), []byte("external")))
}
