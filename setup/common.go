package main

import (
	"bufio"
	"bytes"
	"crypto/sha256"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"

	"runtime"
	"strings"
)

var join = filepath.Join
var fail = errors.New

func digest(b []byte) string { return fmt.Sprintf("%x", sha256.Sum256(b)) }
func exists(p string) bool   { _, e := os.Lstat(p); return !os.IsNotExist(e) }
func read(p string) ([]byte, error) {
	s, e := os.Lstat(p)
	if e != nil {
		return nil, e
	}
	if !s.Mode().IsRegular() || s.Size() > 16<<20 {
		return nil, fmt.Errorf("Unsafe or oversized file %s", p)
	}
	return os.ReadFile(p)
}
func exclusive(p string, b []byte) error {
	f, e := os.OpenFile(p, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0600)
	if e != nil {
		return e
	}
	_, e = f.Write(b)
	if e == nil {
		e = f.Sync()
	}
	closeErr := f.Close()
	if e == nil {
		e = closeErr
	}
	if e == nil {
		e = verify(p, b)
	}
	if e != nil {
		os.Remove(p)
	}
	return e
}
func verify(p string, want []byte) error {
	x, e := read(p)
	if e != nil {
		return e
	}
	if !bytes.Equal(x, want) {
		return fmt.Errorf("Changed file, stopped to protect edits: %s", p)
	}
	return nil
}
func replace(p string, prior, next []byte) error {
	if e := verify(p, prior); e != nil {
		return e
	}
	if bytes.Equal(prior, next) {
		return nil
	}
	f, e := os.CreateTemp(filepath.Dir(p), ".truekeys-new-*")
	if e != nil {
		return e
	}
	t := f.Name()
	defer os.Remove(t)
	_, e = f.Write(next)
	if e == nil {
		e = f.Sync()
	}
	if closeErr := f.Close(); e == nil {
		e = closeErr
	}
	if e != nil {
		return e
	}
	if e = verify(t, next); e != nil {
		return e
	}
	if e := verify(p, prior); e != nil {
		return e
	}
	if e := os.Rename(t, p); e != nil {
		return e
	}
	return verify(p, next)
}

var input = bufio.NewReader(os.Stdin)

func ask(s string) string {
	fmt.Print(s)
	v, _ := input.ReadString('\n')
	return strings.Trim(strings.TrimSpace(v), "\"")
}
func checkRunning() error {
	if runtime.GOOS == "windows" {
		out, e := exec.Command(join(os.Getenv("SystemRoot"), "System32", "tasklist.exe"), "/FO", "CSV", "/NH").Output()
		if e != nil {
			return e
		}
		for _, n := range []string{"cnf.exe", "vodka-continued.exe", "larp.exe", "vodka-native.exe", "game_scarlett_master.exe"} {
			if bytes.Contains(bytes.ToLower(out), []byte("\""+n+"\"")) {
				return fmt.Errorf("Close %s before continuing.", n)
			}
		}
	}
	return nil
}
func confirm(op string) bool {
	for {
		v := strings.TrimSpace(ask("Type " + op + " (any capitalization) or press Enter to cancel: "))
		if strings.EqualFold(v, op) {
			return true
		}
		if v == "" || strings.EqualFold(v, "cancel") {
			return false
		}
		fmt.Println("Unrecognized choice. Nothing changed. Try again.")
	}
}

func normalDir(p string) error {
	s, e := os.Lstat(p)
	if e != nil {
		return e
	}
	if !s.IsDir() || s.Mode()&os.ModeSymlink != 0 {
		return fmt.Errorf("Expected a normal folder at %s", p)
	}
	return nil
}
