//! Windows runner adapter boundary. Keep the shared runtime, editor and settings
//! in their existing owners; only runner-specific helper invocations and the
//! resulting registration policy belong here.
use std::{ffi::OsString, path::Path};
use crate::core::DiskInstallState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedOperation {
    Check,
    Install,
    Restore,
    CleanupBackups,
}
impl SharedOperation {
    pub fn from_flag(flag: &str) -> Option<Self> {
        match flag {
            "" => Some(Self::Check),
            "--install" => Some(Self::Install),
            "--restore" => Some(Self::Restore),
            "--cleanup-backups" => Some(Self::CleanupBackups),
            _ => None,
        }
    }
    fn flag(self) -> Option<&'static str> {
        match self {
            Self::Check => None,
            Self::Install => Some("--install"),
            Self::Restore => Some("--restore"),
            Self::CleanupBackups => Some("--cleanup-backups"),
        }
    }
    pub fn non_registering(self) -> bool {
        matches!(self, Self::Restore | Self::CleanupBackups)
    }
}

/// The existing bundled helper supports two distinct routes. OS-native paths
/// remain arguments, never shell strings.
pub enum HelperTarget<'a> {
    GameOnly { game: &'a Path },
    Shared { runner: &'a Path, game: &'a Path },
}
fn helper_args(target: HelperTarget<'_>, vodka_exe: &str) -> Vec<OsString> {
    let mut args = match target {
        HelperTarget::GameOnly { game } => vec![game.as_os_str().to_owned(), "--game-only".into()],
        HelperTarget::Shared { runner, game } => vec![runner.as_os_str().to_owned(), game.as_os_str().to_owned()],
    };
    if !vodka_exe.is_empty() {
        args.push("--vodka-exe".into());
        args.push(vodka_exe.into());
    }
    args
}

#[cfg(windows)]
fn helper_command(target: HelperTarget<'_>, vodka_exe: &str) -> std::io::Result<std::process::Command> {
    use std::os::windows::process::CommandExt;
    let helper = std::env::current_exe()?.with_file_name("lmb-helper.exe");
    let mut cmd = std::process::Command::new(helper);
    cmd.args(helper_args(target, vodka_exe))
        .creation_flags(0x08000000)
        .env("PYTHONIOENCODING", "utf-8");
    Ok(cmd)
}

/// VODKA preflight is read-only and must finish before the caller can
/// install. Uninstallation and disk-only verification remain independent.
#[cfg(windows)]
pub fn vodka_preflight(game: &Path, vodka_exe: &str, log: &mut Vec<String>) -> Result<(), String> {
    let mut cmd = helper_command(HelperTarget::GameOnly { game }, vodka_exe).map_err(|e| e.to_string())?;
    let out = cmd.output().map_err(|e| format!("Could not run the bundled preflight helper: {e}"))?;
    log.extend(String::from_utf8_lossy(&out.stdout).lines().map(str::to_string));
    log.extend(String::from_utf8_lossy(&out.stderr).lines().map(str::to_string));
    if out.status.success() { Ok(()) } else { Err("Input ownership preflight stopped; review the report.".into()) }
}

/// VODKA keeps its core uninstall independent from ownership preflight:
/// removing the shared runtime may be necessary to resolve a conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VodkaOperation { Inspect, Install, Uninstall }

/// Keep the VODKA sequence in the adapter, not the view. Failed ownership
/// checks never reach installation, but cannot prohibit explicit uninstall.
pub fn run_vodka_with(
    operation: VodkaOperation,
    log: &mut Vec<String>,
    preflight: impl FnOnce(&mut Vec<String>) -> Result<(), String>,
    mutate: impl FnOnce(VodkaOperation, &mut Vec<String>) -> Result<(), String>,
) -> Result<(), String> {
    if operation != VodkaOperation::Uninstall { preflight(log)?; }
    if operation != VodkaOperation::Inspect { mutate(operation, log)?; }
    Ok(())
}

/// A successful read-only check can register a supported target; an install
/// must verify its current files. Uninstall never registers a new target.
pub fn vodka_register(operation: VodkaOperation, error_free: bool, supported: bool, current: bool) -> bool {
    error_free && supported && match operation {
        VodkaOperation::Inspect => true,
        VodkaOperation::Install => current,
        VodkaOperation::Uninstall => false,
    }
}

/// Runner backend contract: the common sequence owns authorization order,
/// but runner-specific helper execution and runtime setup are replaceable.
/// No extra runner is registered by this interface.
#[cfg(any(windows, test))]
trait SharedBackend {
    fn execute(&mut self, operation: SharedOperation) -> std::io::Result<std::process::Output>;
    fn install_runtime(&mut self, log: &mut Vec<String>) -> Result<(), String>;
}

/// LMB and Both modes share the same profile/install route. Preserve the
/// preflight -> core runtime installation -> helper mutation order.
/// Failed preflight or runtime setup must never reach helper mutation.
#[cfg(any(windows, test))]
fn run_shared_with(backend: &mut impl SharedBackend, operation: SharedOperation)
    -> std::io::Result<std::process::Output>
{
    if operation != SharedOperation::Install {
        return backend.execute(operation);
    }
    let mut check = backend.execute(SharedOperation::Check)?;
    if !check.status.success() { return Ok(check); }
    let mut log = Vec::new();
    if let Err(e) = backend.install_runtime(&mut log) {
        check.stderr.extend_from_slice(format!("\n{}\nSTOP: {e}", log.join("\n")).as_bytes());
        return Err(std::io::Error::other(String::from_utf8_lossy(&check.stderr).into_owned()));
    }
    let mut result = backend.execute(SharedOperation::Install).map_err(|e| std::io::Error::other(
        format!("Shared runtime setup completed, but runner installation could not complete: {e}.\n{}\nCheck disk and runner status before retrying.", log.join("\n"))
    ))?;
    let mut combined = log.join("\n").into_bytes();
    combined.push(b'\n');
    combined.extend_from_slice(&result.stdout);
    if !result.status.success() {
        combined.extend_from_slice(b"\nShared runtime setup completed, but runner installation did not complete. Check disk and runner status before retrying.\n");
    }
    result.stdout = combined;
    Ok(result)
}

#[cfg(windows)]
struct BundledSharedBackend<'a> {
    runner: &'a Path,
    vodka_exe: &'a str,
    game: &'a Path,
}

#[cfg(windows)]
impl SharedBackend for BundledSharedBackend<'_> {
    fn execute(&mut self, operation: SharedOperation) -> std::io::Result<std::process::Output> {
        let mut cmd = helper_command(HelperTarget::Shared { runner: self.runner, game: self.game }, self.vodka_exe)?;
        if let Some(flag) = operation.flag() { cmd.arg(flag); }
        cmd.output()
    }

    fn install_runtime(&mut self, log: &mut Vec<String>) -> Result<(), String> {
        crate::core::install(self.game, None, Some(true), None, log)
    }
}

#[cfg(windows)]
pub fn run_shared(runner: &Path, game: &Path, vodka_exe: &str, operation: SharedOperation)
    -> std::io::Result<std::process::Output>
{
    let mut backend = BundledSharedBackend { runner, game, vodka_exe };
    run_shared_with(&mut backend, operation)
}

/// Inspect without launching a helper, changing settings or registering paths.
pub fn disk_status(game: &Path) -> Result<DiskInstallState, String> {
    crate::core::inspect(game).map(|s| s.disk_installation(game)).map_err(|e| e.to_string())
}

/// Preserve the shared UI's acceptance/registration rules. A read-only
/// successful check may register a supported game; install must be current.
/// Cleanup and restore never register a new location.
pub fn shared_result(operation: SharedOperation, helper_ok: bool, disk: &Result<DiskInstallState, String>)
    -> (bool, bool)
{
    let verified = disk.as_ref().is_ok_and(|s| s.current());
    let supported = disk.as_ref().is_ok_and(|s| *s != DiskInstallState::Unsupported);
    let non_registering = operation.non_registering();
    let register = helper_ok && !non_registering && supported
        && (operation != SharedOperation::Install || verified);
    (helper_ok && (register || non_registering), register)
}

#[cfg(test)]
mod tests {
    use super::*;
    use SharedOperation::*;

    #[test]
    fn r53_vodka_sequence_blocks_mutation_on_failed_preflight() {
        use std::cell::RefCell;
        let calls = RefCell::new(Vec::new());
        let mut log = Vec::new();
        let result = run_vodka_with(VodkaOperation::Install, &mut log,
            |_| { calls.borrow_mut().push("check"); Err("conflict".into()) },
            |_, _| { calls.borrow_mut().push("mutate"); Ok(()) });
        assert_eq!(result, Err("conflict".into()));
        assert_eq!(*calls.borrow(), ["check"]);
    }

    #[test]
    fn r53_vodka_sequence_preserves_check_install_uninstall_routes() {
        use std::cell::RefCell;
        for (operation, expected) in [
            (VodkaOperation::Inspect, vec!["check"]),
            (VodkaOperation::Install, vec!["check", "install"]),
            (VodkaOperation::Uninstall, vec!["uninstall"]),
        ] {
            let calls = RefCell::new(Vec::new());
            let mut log = Vec::new();
            run_vodka_with(operation, &mut log,
                |_| { calls.borrow_mut().push("check"); Ok(()) },
                |op, _| { calls.borrow_mut().push(if op == VodkaOperation::Install { "install" } else { "uninstall" }); Ok(()) }).unwrap();
            assert_eq!(*calls.borrow(), expected);
        }
    }

    #[test]
    fn r53_vodka_registration_requires_valid_operation_and_disk() {
        for op in [VodkaOperation::Inspect, VodkaOperation::Install, VodkaOperation::Uninstall] {
            for error_free in [false,true] { for supported in [false,true] { for current in [false,true] {
                let expected = error_free && supported && (op == VodkaOperation::Inspect || (op == VodkaOperation::Install && current));
                assert_eq!(vodka_register(op,error_free,supported,current), expected);
            }}}
        }
    }

    #[test]
    fn r53_shared_helper_failure_reports_partial_runtime_setup() {
        let mut backend = FakeBackend::new(vec![Ok(fake_output(0, "preflight", "")),
            Ok(fake_output(1, "", "runner write failed"))], Ok(()));
        let output = run_shared_with(&mut backend, Install).unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("runtime setup completed"));
        assert_eq!(output.stderr.as_slice(), b"runner write failed");
        let mut backend = FakeBackend::new(vec![Ok(fake_output(0, "", "")),
            Err(io::Error::other("helper unavailable"))], Ok(()));
        let err = run_shared_with(&mut backend, Install).unwrap_err().to_string();
        assert!(err.contains("runtime setup completed") && err.contains("helper unavailable") && err.contains("runtime report"));
    }

    fn words(args: &[OsString]) -> Vec<String> { args.iter().map(|s| s.to_string_lossy().into_owned()).collect() }

    #[test]
    fn r50_adapter_game_only_and_shared_arguments_preserve_existing_contract() {
        let game = Path::new("game folder");
        let runner = Path::new("runner folder");
        assert_eq!(words(&helper_args(HelperTarget::GameOnly { game }, "")), ["game folder", "--game-only"]);
        assert_eq!(words(&helper_args(HelperTarget::Shared { game, runner }, "launcher folder/vodka.exe")),
            ["runner folder", "game folder", "--vodka-exe", "launcher folder/vodka.exe"]);
        assert_eq!(words(&helper_args(HelperTarget::GameOnly { game }, "v.exe")),
            ["game folder", "--game-only", "--vodka-exe", "v.exe"]);
        assert_eq!(words(&helper_args(HelperTarget::Shared { game, runner }, "")), ["runner folder", "game folder"]);
    }

    #[test]
    fn r50_adapter_operation_flags_are_closed_and_compatible() {
        for (flag, operation) in [("", Check), ("--install", Install), ("--restore", Restore), ("--cleanup-backups", CleanupBackups)] {
            assert_eq!(SharedOperation::from_flag(flag), Some(operation));
            assert_eq!(operation.flag().unwrap_or(""), flag);
        }
        assert_eq!(SharedOperation::from_flag("--game-only"), None);
        assert_eq!(SharedOperation::from_flag("--unknown"), None);
    }

    #[test]
    fn r50_adapter_registration_policy_preserves_all_disk_and_helper_outcomes() {
        use DiskInstallState::*;
        let states = [Unsupported, NotInstalled, UnknownLoader, MissingOriginal, MissingBindings, MissingIcons, Older, Current];
        for state in states {
            let disk = Ok(state);
            assert_eq!(shared_result(Check, true, &disk), (state != Unsupported, state != Unsupported));
            assert_eq!(shared_result(Install, true, &disk), (state == Current, state == Current));
            for operation in [Check, Install, Restore, CleanupBackups] {
                assert_eq!(shared_result(operation, false, &disk), (false, false));
            }
            for operation in [Restore, CleanupBackups] {
                assert_eq!(shared_result(operation, true, &disk), (true, false));
            }
        }
        let err = Err("read failed".into());
        assert_eq!(shared_result(Check, true, &err), (false, false));
        assert_eq!(shared_result(Install, true, &err), (false, false));
        assert_eq!(shared_result(Restore, true, &err), (true, false));
        assert_eq!(shared_result(CleanupBackups, true, &err), (true, false));
    }
    use std::{collections::VecDeque, io, process::{Output, ExitStatus}};

    fn fake_output(code: u32, stdout: &str, stderr: &str) -> Output {
        #[cfg(windows)]
        let status = <ExitStatus as std::os::windows::process::ExitStatusExt>::from_raw(code);
        #[cfg(unix)]
        let status = <ExitStatus as std::os::unix::process::ExitStatusExt>::from_raw((code as i32) << 8);
        Output { status, stdout: stdout.as_bytes().to_vec(), stderr: stderr.as_bytes().to_vec() }
    }

    struct FakeBackend {
        calls: Vec<&'static str>,
        outcomes: VecDeque<io::Result<Output>>,
        runtime: Result<(), String>,
    }

    impl FakeBackend {
        fn new(outcomes: Vec<io::Result<Output>>, runtime: Result<(), String>) -> Self {
            Self { calls: Vec::new(), outcomes: outcomes.into(), runtime }
        }
    }

    impl SharedBackend for FakeBackend {
        fn execute(&mut self, operation: SharedOperation) -> io::Result<Output> {
            self.calls.push(match operation {
                Check => "check", Install => "helper-install",
                Restore => "restore", CleanupBackups => "cleanup",
            });
            self.outcomes.pop_front().expect("unexpected helper execution")
        }
        fn install_runtime(&mut self, log: &mut Vec<String>) -> Result<(), String> {
            self.calls.push("runtime-install");
            log.push("runtime report".into());
            self.runtime.clone()
        }
    }

    #[test]
    fn r52_backend_noninstall_operations_do_not_mutate_runtime() {
        for (operation, call) in [(Check, "check"), (Restore, "restore"), (CleanupBackups, "cleanup")] {
            let mut backend = FakeBackend::new(vec![Ok(fake_output(0, "report", ""))], Ok(()));
            let result = run_shared_with(&mut backend, operation).unwrap();
            assert_eq!(backend.calls, [call]);
            assert_eq!(result.stdout.as_slice(), b"report");
        }
    }

    #[test]
    fn r52_backend_success_keeps_preflight_runtime_helper_order() {
        let mut backend = FakeBackend::new(vec![Ok(fake_output(0, "preflight", "")),
            Ok(fake_output(0, "installed", "helper warning"))], Ok(()));
        let result = run_shared_with(&mut backend, Install).unwrap();
        assert_eq!(backend.calls, ["check", "runtime-install", "helper-install"]);
        assert!(result.status.success());
        assert_eq!(result.stdout.as_slice(), b"runtime report\ninstalled");
        assert_eq!(result.stderr.as_slice(), b"helper warning");
    }

    #[test]
    fn r52_backend_failed_preflight_blocks_all_mutations() {
        let mut backend = FakeBackend::new(vec![Ok(fake_output(1, "blocked", "ownership conflict"))], Ok(()));
        let result = run_shared_with(&mut backend, Install).unwrap();
        assert_eq!(backend.calls, ["check"]);
        assert!(!result.status.success());
        assert_eq!(result.stderr.as_slice(), b"ownership conflict");
    }

    #[test]
    fn r52_backend_failed_runtime_blocks_helper_install_and_preserves_report() {
        let mut backend = FakeBackend::new(vec![Ok(fake_output(0, "", "check warning"))], Err("disk error".into()));
        let error = run_shared_with(&mut backend, Install).unwrap_err();
        assert_eq!(backend.calls, ["check", "runtime-install"]);
        assert_eq!(error.to_string(), "check warning\nruntime report\nSTOP: disk error");
    }

    #[test]
    fn r52_backend_helper_io_error_does_not_fall_through() {
        let mut backend = FakeBackend::new(vec![Err(io::Error::other("unavailable"))], Ok(()));
        assert_eq!(run_shared_with(&mut backend, Install).unwrap_err().to_string(), "unavailable");
        assert_eq!(backend.calls, ["check"]);
    }

    #[test]
    fn r52_backend_failed_helper_install_is_not_reported_as_success() {
        let mut backend = FakeBackend::new(vec![Ok(fake_output(0, "", "")),
            Ok(fake_output(1, "install stopped", "helper error"))], Ok(()));
        let result = run_shared_with(&mut backend, Install).unwrap();
        assert_eq!(backend.calls, ["check", "runtime-install", "helper-install"]);
        assert!(!result.status.success());
        assert_eq!(result.stdout.as_slice(), b"runtime report\ninstall stopped\nShared runtime setup completed, but runner installation did not complete. Check disk and runner status before retrying.\n");
        assert_eq!(result.stderr.as_slice(), b"helper error");
    }

}
