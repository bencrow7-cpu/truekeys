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

/// LMB and Both modes share the same profile/install route. Preserve the
/// preflight -> core runtime installation -> helper mutation order.
#[cfg(windows)]
pub fn run_shared(runner: &Path, game: &Path, vodka_exe: &str, operation: SharedOperation)
    -> std::io::Result<std::process::Output>
{
    let mut cmd = helper_command(HelperTarget::Shared { runner, game }, vodka_exe)?;
    if operation != SharedOperation::Install {
        if let Some(flag) = operation.flag() { cmd.arg(flag); }
        return cmd.output();
    }
    let mut check = cmd.output()?;
    if !check.status.success() { return Ok(check); }
    let mut log = Vec::new();
    if let Err(e) = crate::core::install(game, None, Some(true), None, &mut log) {
        check.stderr.extend_from_slice(format!("\n{}\nSTOP: {e}", log.join("\n")).as_bytes());
        return Err(std::io::Error::other(String::from_utf8_lossy(&check.stderr).into_owned()));
    }
    cmd.arg("--install");
    let mut result = cmd.output()?;
    let mut combined = log.join("\n").into_bytes();
    combined.push(b'\n');
    combined.extend_from_slice(&result.stdout);
    result.stdout = combined;
    Ok(result)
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
}
