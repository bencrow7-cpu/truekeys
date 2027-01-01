package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"
)

const rc41Hash = "1c2cd3a39fba66a9cd64ef7357d51794e1e5d4fcdd9fefb5e1b5bcae5d701cae"
const rc4Hash = "680f212796f179003bfa76dd8059b5e5f0439a17ef9b7ede22bd5e8b4249ff3f"
const rc3Hash = "4eb651049368135bed33b4c926e6d2503f1a5a330ac5d142c89f057f5ec1363c"
const stableHash = "a9855218ed14f36e3efe92860648146c7724b278dbe71a4376de839aef224cec"

const savedStarter = "before-RC4.3-starter.saved"

func (q Plan) stable() ([]byte, error) {
	b, e := read(join(q.backup(), savedStarter))
	if e != nil || digest(b) != oldStarterHash {
		return nil, fail("No verified previous starter backup here. No files changed.")
	}
	return b, nil
}
func (q Plan) recoverRuntime() error {
	b, e := q.stable()
	if e != nil {
		return e
	}
	if e = checked(join(q.Game, "game_scarlett_master.exe"), gameHash); e != nil {
		return e
	}
	if digest(q.current[starterName]) != starterHash {
		return fail("Expected RC4.3. Check files again.")
	}
	f := join(q.backup(), fmt.Sprintf("RC4.3-%d.saved", time.Now().UnixNano()))
	if e = exclusive(f, q.current[starterName]); e != nil {
		return e
	}
	return replace(q.path(starterName), q.current[starterName], b)
}
func checkSelection(q Plan) error {
	if os.Getenv("CNF_NO_TRUEKEYS") != "" {
		return fail("CNF_NO_TRUEKEYS is set. Remove the launch override before using TrueKeys.")
	}
	if active := selectedGame(); active != "" && !strings.EqualFold(filepath.Clean(q.Game), filepath.Clean(active)) {
		return fmt.Errorf("CNF game.txt selects %s but setup targets %s. Select the same game in CNF and TrueKeys.", active, q.Game)
	}
	return nil
}
