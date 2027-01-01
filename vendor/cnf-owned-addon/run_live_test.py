import os
import subprocess
import time
import glob

root = r'G:\GTA6\cnf-ee424ca0e9'
game_exe = r'G:\GTA6\GTA6\game_scarlett_master.exe'
log_dir = os.path.join(root, 'logs')
os.makedirs(log_dir, exist_ok=True)
owned_log = os.path.join(log_dir, 'cnf-owned-addon.log')

env = os.environ.copy()
env['CNF_LOG_DIR'] = log_dir
env['CNF_OWNED'] = '9PN4LLBR8RCH,9PLVSSH8849X'

before_logs = set(glob.glob(os.path.join(log_dir, 'cnf-*.log')))
cmd = [os.path.join(root, 'bin', 'cnf.exe'), game_exe, '-skipToIIS']
print('Launching:', cmd, flush=True)
p = subprocess.Popen(cmd, cwd=root, env=env)

start = time.time()
granted_seen = False
is_valid_seen = False
max_wait = 270
closed_cleanly = None

try:
    while time.time() - start < max_wait:
        time.sleep(5)
        elapsed = time.time() - start
        code = p.poll()
        if code is not None:
            print(f'Process exited early at {elapsed:.1f}s with code {code:#x}', flush=True)
            break
        text = ''
        if os.path.exists(owned_log):
            text = open(owned_log, 'r', errors='replace').read()
        lines = text.strip().splitlines()
        if int(elapsed) % 15 < 5 and lines:
            print(f'[{elapsed:.0f}s] {lines[-1]}', flush=True)
        if 'GRANTED owned addon' in text:
            granted_seen = True
        if '-> true' in text and 'is_license_valid' in text:
            is_valid_seen = True
        when_lost_count = text.count('-> S_OK reg_token=')
        if when_lost_count >= 2:
            print(f'when_lost succeeded {when_lost_count} times. Waiting 20s for entitlement apply...', flush=True)
            time.sleep(20)
            break
        if granted_seen and elapsed > 210:
            print('Granted seen, timeout approaching. Closing game cleanly...', flush=True)
            break

    if p.poll() is None:
        ps = subprocess.run([
            'powershell', '-NoProfile', '-Command',
            f'$proc = Get-Process -Id {p.pid} -ErrorAction SilentlyContinue; if ($proc) {{ $ok = $proc.CloseMainWindow(); Write-Host "CloseMainWindow: $ok" }}'
        ], capture_output=True, text=True, timeout=15)
        print('CloseMainWindow result:', ps.stdout.strip(), ps.stderr.strip(), flush=True)
        try:
            rc = p.wait(timeout=25)
            closed_cleanly = True
            print(f'Exited cleanly with code {rc}', flush=True)
        except subprocess.TimeoutExpired:
            closed_cleanly = False
            print('Did not exit in 25s after WM_CLOSE; terminating test process...', flush=True)
            p.terminate()
            try:
                p.wait(timeout=10)
            except Exception:
                p.kill()
finally:
    if p.poll() is None:
        p.kill()

print('\n===== OWNED ADDON LOG =====', flush=True)
if os.path.exists(owned_log):
    print(open(owned_log, 'r', errors='replace').read(), flush=True)
else:
    print('<no owned addon log file found>', flush=True)

new_logs = sorted(set(glob.glob(os.path.join(log_dir, 'cnf-*.log'))) - before_logs)
print('New game logs:', new_logs, flush=True)
for f in new_logs:
    print(f'===== GAME LOG TAIL: {f} =====', flush=True)
    lines = open(f, 'r', errors='replace').read().splitlines()
    for ln in lines[-35:]:
        print(ln, flush=True)
