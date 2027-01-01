package main

import (
	"bytes"
	"crypto/sha256"
	"embed"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"time"
	"unicode/utf8"
)

//go:embed payload/*
var files embed.FS

const loader = "amd_fidelityfx_loader_xbox.dll"
const original = "amd_fidelityfx_loader_xbox_original.dll"
const ini = "truekeys.ini"
const icons = "input_icons_truekeys.gfx"

const bridge = "avrt.dll"
const prior = "avrt_owned.dll"
const starterName = "avrt_truekeys.dll"
const priorHash = "ead5a195386c632174239b5aa4c0d55b811b4cb611f870ad614b7e8e60a2d7bc"
const wrapperHash = "7dbe3951cf474161779364820c7139185eaa86e5bade3499f80211cf99d097f9"
const starterHash = "4a2541d4880502fe7158203e13926575beeff100d716e13351c2877c17715096"
const oldStarterHash = "3c04adb8bca0ae3e27e6ef6f38615c52278069cd7f36bef2a04d9ca3298a5a86"
const vise = "vise-mnk.ini"

var names = []string{original, ini, icons, loader, vise, prior, starterName, bridge}
var stockHash = "431bdd2e26c0c8214fd7601140eb9fe6d8a249f5000539453a9a9b6a0b7c0ee8"
var gameHash = "e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993"

type Record struct {
	Game, Root    string
	MadePlugins   bool
	AVRTMode      string `json:",omitempty"`
	Format        int
	Before, After map[string]string
}
type Plan struct {
	Record
	restoring bool

	current, target map[string][]byte
}

func (q Plan) backup() string { return join(q.Root, "TrueKeys-CNF2-backup") }
func (q Plan) path(n string) string {
	if n == bridge || n == prior || n == starterName {
		return join(q.Root, "bin", n)
	}
	if n == vise {
		return join(q.Root, "bin", "plugins", n)
	}
	return join(q.Game, n)
}
func hashFile(p string) (string, error) {
	f, e := os.Open(p)
	if e != nil {
		return "", e
	}
	defer f.Close()
	s, e := f.Stat()
	if e != nil || !s.Mode().IsRegular() {
		return "", fmt.Errorf("Expected a regular file at %s", p)
	}
	h := sha256.New()
	if _, e = io.Copy(h, f); e != nil {
		return "", e
	}
	return fmt.Sprintf("%x", h.Sum(nil)), nil
}
func (q Plan) snapshot() (map[string][]byte, error) {
	out := map[string][]byte{}
	for _, n := range names {
		p := q.path(n)
		if !exists(p) {
			continue
		}
		b, e := read(p)
		if e != nil {
			return nil, e
		}
		out[n] = b
	}
	return out, nil
}
func sums(m map[string][]byte) map[string]string {
	out := map[string]string{}
	for n, b := range m {
		out[n] = digest(b)
	}
	return out
}
func checked(path string, expected string) error {
	h, e := hashFile(path)
	if e != nil {
		return e
	}
	if h != expected {
		return fmt.Errorf("Unsupported or changed game build at %s. This candidate requires the unmodified Baseline 1.0 game build.", path)
	}
	return nil
}
func clean(s string) string {
	return filepath.Clean(strings.Trim(strings.TrimSpace(strings.TrimPrefix(s, "\ufeff")), "\""))
}
func rootOf(raw string) (string, error) {
	if strings.TrimSpace(raw) == "" {
		return "", fail("No CNF location selected.")
	}
	p, e := filepath.Abs(clean(raw))
	if e != nil {
		return "", e
	}
	if s, e := os.Stat(p); e != nil {
		return "", e
	} else if !s.IsDir() {
		p = filepath.Dir(p)
	}
	if strings.EqualFold(filepath.Base(p), "bin") && exists(join(filepath.Dir(p), "launch.cmd")) {
		p = filepath.Dir(p)
	}
	for _, f := range []string{join(p, "launch.cmd"), join(p, "bin", "cnf.exe")} {
		if st, e := os.Stat(f); e != nil || !st.Mode().IsRegular() {
			return "", fmt.Errorf("Expected %s. Select the CNF folder containing launch.cmd.", f)
		}
	}
	return p, normalDir(join(p, "bin"))
}
func selectedGame() string {
	if d := os.Getenv("LOCALAPPDATA"); d != "" {
		if b, e := read(join(d, "cnf", "game.txt")); e == nil && utf8.Valid(b) {
			p := clean(string(b))
			if filepath.IsAbs(p) && strings.EqualFold(filepath.Base(p), "game_scarlett_master.exe") && exists(p) {
				return filepath.Dir(p)
			}
		}
	}
	return ""
}
func resolve(root, game string) (Plan, error) {
	var q Plan
	q.Root = root
	if exists(join(root, "bin", "plugins")) {
		if e := normalDir(join(root, "bin", "plugins")); e != nil {
			return q, e
		}
	}
	q.restoring = exists(q.backup())
	if q.restoring {
		if e := normalDir(q.backup()); e != nil {
			return q, e
		}
		raw, e := read(join(q.backup(), "record.json"))
		if e != nil {
			return q, e
		}
		if json.Unmarshal(raw, &q.Record) != nil || !strings.EqualFold(q.Root, root) || !filepath.IsAbs(q.Game) || q.After[original] != stockHash || q.Format != 2 || !q.validAVRT() {
			return q, fail("Backup does not match CNF folder.")
		}
	} else {
		q.Game = clean(game)
		if strings.EqualFold(filepath.Base(q.Game), "game_scarlett_master.exe") {
			q.Game = filepath.Dir(q.Game)
		}
		if !filepath.IsAbs(q.Game) {
			return q, fail("Select the game folder containing game_scarlett_master.exe.")
		}
		q.Format = 2
		q.MadePlugins = !exists(join(root, "bin", "plugins"))
	}
	if e := normalDir(q.Game); e != nil {
		return q, e
	}
	var e error
	q.current, e = q.snapshot()
	if e != nil {
		return q, e
	}
	if q.restoring {
		e = q.restorePlan()
	} else {
		e = q.installPlan()
	}
	return q, e
}
func disableVise(b []byte) ([]byte, error) {
	if len(b) == 0 {
		return []byte("[vise-mnk]\r\nenabled = 0\r\n"), nil
	}
	if !utf8.Valid(b) || bytes.IndexByte(b, 0) >= 0 {
		return nil, fail("Unsupported VISE keyboard file encoding.")
	}
	result := bytes.Clone(b)
	section := false
	found := false
	for _, line := range bytes.Split(bytes.TrimPrefix(b, []byte("\xef\xbb\xbf")), []byte("\n")) {
		s := strings.TrimSpace(string(line))
		if strings.HasPrefix(s, "[") {
			section = strings.EqualFold(s, "[vise-mnk]")
			found = found || section
		}
	}
	if !found {
		return nil, fail("Unrecognized vise-mnk.ini. Existing file preserved.")
	}
	re := regexp.MustCompile(`(?i)^([ \t]*enabled[ \t]*=[ \t]*)[^ \t;#\r\n]+`)
	lines := bytes.SplitAfter(result, []byte("\n"))
	section = false
	var out bytes.Buffer
	for _, line := range lines {
		s := strings.TrimSpace(strings.TrimPrefix(string(line), "\ufeff"))
		if strings.HasPrefix(s, "[") {
			section = strings.EqualFold(s, "[vise-mnk]")
			if section {
				out.Write(bytes.TrimRight(line, "\r\n"))
				out.WriteString("\r\nenabled = 0\r\n")
				continue
			}
		}
		if section && re.Match(line) {
			continue
		}
		out.Write(line)
	}
	return out.Bytes(), nil
}
func (q *Plan) installPlan() error {
	var issues []error
	if e := checked(join(q.Game, "game_scarlett_master.exe"), gameHash); e != nil {
		issues = append(issues, e)
	}
	active, backup := q.current[loader], q.current[original]
	stock := digest(active) == stockHash
	if backup != nil && digest(backup) != stockHash {
		issues = append(issues, fail("The saved original FidelityFX loader does not match the supported game. It will not be replaced."))
	}
	if !stock && backup == nil {
		issues = append(issues, fail("The verified original FidelityFX loader is missing."))
	}
	if active != nil && !stock && !(bytes.Contains(active, []byte("truekeys_dll_main")) && bytes.Contains(bytes.ToLower(active), []byte("amd_fidelityfx_loader_xbox_original"))) {
		issues = append(issues, fail("Unknown active FidelityFX loader. Other mods will not be overwritten."))
	}
	if os.Getenv("CNF_NO_TRUEKEYS") != "" {
		issues = append(issues, fail("Unset CNF_NO_TRUEKEYS before installing."))
	}
	if len(join(q.Root, "bin", bridge)) >= 260 {
		issues = append(issues, fail("CNF path exceeds the starter limit."))
	}
	if backup == nil && active == nil {
		issues = append(issues, fail("No FidelityFX loader found."))
	}
	v, e := disableVise(q.current[vise])
	if e != nil {
		issues = append(issues, e)
	}
	if exists(join(q.Root, "TrueKeys-CNF-backup")) {
		issues = append(issues, fail("Previous RC1 installation detected. Restore it with its original setup before using RC4."))
	}
	addon, present := q.current[bridge]
	if !present {
		var err error
		addon, err = files.ReadFile("payload/" + prior)
		if err != nil || digest(addon) != priorHash {
			return fail("Bundled AVRT add-on failed verification.")
		}
	} else if digest(addon) != priorHash {
		issues = append(issues, fmt.Errorf("Unrecognized bin/avrt.dll. File left untouched. SHA-256 %s", digest(addon)))
	}
	wrapper, e := files.ReadFile("payload/" + bridge)
	if e != nil || digest(wrapper) != wrapperHash {
		return fail("Shared loader verification failed.")
	}
	starter, e := files.ReadFile("payload/" + starterName)
	if e != nil || digest(starter) != starterHash {
		return fail("TrueKeys starter verification failed.")
	}
	if existing, ok := q.current[prior]; ok && digest(existing) != priorHash {
		issues = append(issues, fmt.Errorf("Unrecognized AVRT add-on. Left %s untouched. SHA-256 %s", q.path(prior), digest(existing)))
	}
	// A restored runner may retain a verified starter without a setup record.
	// Keep it in Before so Restore returns exactly the original directory.
	existing, hasStarter := q.current[starterName]
	if hasStarter {
		switch h := digest(existing); h {
		case starterHash, oldStarterHash, priorHash:
			// A duplicate add-on in the starter slot is redundant only when the
			// verified original is also available for the normal AVRT location.
			if h == priorHash && !bytes.Equal(existing, addon) {
				issues = append(issues, fail("AVRT add-on in starter slot has no matching original. Files left untouched."))
			}
		default:
			issues = append(issues, fmt.Errorf("Unknown TrueKeys starter. Left %s untouched. SHA-256 %s", q.path(starterName), h))
		}
	}
	if hasStarter || !present {
		if v, ok := q.current[ini]; ok && (len(v) == 0 || len(v) > 1<<20 || !utf8.Valid(v) || bytes.IndexByte(v, 0) >= 0) {
			issues = append(issues, fail("Existing truekeys.ini cannot be safely reused. Files left untouched."))
		}

	}
	for _, dir := range []string{q.Game, join(q.Root, "bin"), join(q.Root, "bin", "plugins")} {
		for _, n := range []string{"truekeys.asi", "truekeys.dll", "native_input.dll", "jf_pc_native_controls.dll"} {
			if exists(join(dir, n)) {
				issues = append(issues, fmt.Errorf("Competing input mod: %s", join(dir, n)))
			}
		}
	}
	if e = errors.Join(issues...); e != nil {
		return e
	}
	if backup == nil {
		backup = active
	}
	q.target = map[string][]byte{original: backup, bridge: wrapper, prior: addon, starterName: starter, vise: v}
	for _, n := range names[1:4] {
		b, e := files.ReadFile("payload/" + n)
		if e != nil {
			return e
		}
		q.target[n] = b
	}
	if (hasStarter || !present) && q.current[ini] != nil {
		q.target[ini] = q.current[ini]
	}
	q.Before = sums(q.current)
	q.After = sums(q.target)
	return nil
}
func (q *Plan) restorePlan() error {
	q.target = map[string][]byte{}
	for _, n := range names {
		if h, ok := q.Before[n]; ok {
			b, e := read(join(q.backup(), n))
			if e != nil || digest(b) != h {
				return fmt.Errorf("Backup verification failed for %s", n)
			}
			q.target[n] = b
		}
		b, ok := q.current[n]
		if n == ini {
			continue
		}
		if n == starterName && digest(b) == starterHash {
			continue
		}
		if n == loader && (digest(b) == digest(embeddedLoader()) || digest(b) == stableHash || digest(b) == rc3Hash || digest(b) == rc4Hash || digest(b) == rc41Hash) {
			continue
		}
		if ok && digest(b) != q.After[n] && digest(b) != q.Before[n] {
			return fmt.Errorf("Changed file %s. Preserve your edits and recover the matching installed file before restore.", q.path(n))
		}
	}
	if q.Before[original] != stockHash && q.Before[loader] != stockHash {
		return fail("Original loader backup unavailable")
	}
	return nil
}
func (q Plan) save() error {
	stage, e := os.MkdirTemp(q.Root, ".TrueKeys-CNF2-stage-")
	if e != nil {
		return e
	}
	defer os.RemoveAll(stage)
	for n, b := range q.current {
		if e = exclusive(join(stage, n), b); e != nil {
			return e
		}
	}
	data, e := json.Marshal(q.Record)
	if e != nil {
		return e
	}
	if e = exclusive(join(stage, "record.json"), data); e != nil {
		return e
	}
	if exists(q.backup()) {
		return fail("Backup appeared during setup. Try again.")
	}
	return os.Rename(stage, q.backup())
}
func update(p string, old, next []byte) error {
	if old == nil && next == nil {
		if exists(p) {
			return fmt.Errorf("Unexpected file %s", p)
		}
		return nil
	}
	if old == nil {
		return exclusive(p, next)
	}
	if next == nil {
		if e := verify(p, old); e != nil {
			return e
		}
		return os.Remove(p)
	}
	return replace(p, old, next)
}
func (q Plan) apply() (err error) {
	if !q.restoring {
		if q.current[bridge] == nil {
			if exists(q.path(bridge)) {
				return fail("AVRT changed. Check files again.")
			}
			switch chooseAddon() {
			case 6:
				q.AVRTMode = "optional"
			case 7:
				q.AVRTMode = "alone"
				q.target[bridge] = q.target[starterName]
				for _, n := range []string{prior, starterName} {
					delete(q.target, n)
					if b, ok := q.current[n]; ok {
						q.target[n] = b
					}
				}
			default:
				return fail("Installation cancelled. Files unchanged.")
			}
			if e := checkRunning(); e != nil {
				return e
			}
			q.After = sums(q.target)
		} else if e := verify(q.path(bridge), q.current[bridge]); e != nil {
			return e
		}
		if !q.validAVRT() {
			return fail("Invalid AVRT plan.")
		}
	}
	if !q.restoring {
		if e := q.save(); e != nil {
			return e
		}
	}
	order := names
	if q.restoring {
		order = []string{bridge, starterName, prior, vise, loader, ini, icons, original}
	}
	var done []string
	plugins := join(q.Root, "bin", "plugins")
	created := false
	defer func() {
		if err == nil {
			return
		}
		var recovery []error
		for i := len(done) - 1; i >= 0; i-- {
			n := done[i]
			if e := update(q.path(n), q.target[n], q.current[n]); e != nil {
				recovery = append(recovery, e)
			}
		}
		if created {
			if e := os.Remove(plugins); e != nil {
				recovery = append(recovery, e)
			}
		}
		if !q.restoring && len(recovery) == 0 {
			if e := q.archive(); e != nil {
				recovery = append(recovery, e)
			}
		}
		err = errors.Join(err, errors.Join(recovery...))
	}()
	if !exists(plugins) && q.target[vise] != nil {
		if e := os.Mkdir(plugins, 0755); e != nil {
			return e
		}
		created = true
	}
	for _, n := range order {
		if bytes.Equal(q.current[n], q.target[n]) && (q.current[n] == nil) == (q.target[n] == nil) {
			continue
		}
		if n == bridge && !q.restoring && q.AVRTMode != "alone" {
			for _, key := range []string{prior, starterName} {
				if err = verify(q.path(key), q.target[key]); err != nil {
					return err
				}
			}
			if q.current[n] != nil {
				if err = verify(join(q.backup(), bridge), q.current[n]); err != nil {
					return err
				}
			}
		}
		if err = update(q.path(n), q.current[n], q.target[n]); err != nil {
			return err
		}
		done = append(done, n)
	}
	if q.restoring {
		if err = q.archive(); err != nil {
			return err
		}
		if q.MadePlugins {
			os.Remove(plugins)
		}
	}
	return nil
}
func (q Plan) archive() error {
	return os.Rename(q.backup(), fmt.Sprintf("%s-archived-%d", q.backup(), time.Now().UnixNano()))
}
func main() {
	if e := command(os.Args[1:]); e != nil {
		fmt.Println(e)
		os.Exit(1)
	}
}

var chooseAddon = promptAddon

func (q Plan) validAVRT() bool {
	_, had := q.Before[bridge]
	shared := q.After[bridge] == wrapperHash && q.After[prior] == priorHash
	switch q.AVRTMode {
	case "":
		return q.Before[bridge] == priorHash && shared && (q.After[starterName] == starterHash || q.After[starterName] == oldStarterHash)
	case "optional":
		return !had && shared && q.After[starterName] == starterHash
	case "alone":
		return !had && q.After[bridge] == starterHash && q.After[prior] == q.Before[prior] && q.After[starterName] == q.Before[starterName]
	}
	return false
}
