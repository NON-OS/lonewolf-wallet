// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The process keeps its secrets to itself, before anything is read. On
//! every Unix no core file is written, so a crash never leaves the words or
//! the password on disk. On Linux the process is also made not dumpable:
//! other processes of the same user can then not attach to it, nor read its
//! memory or its environment (LONEWOLF_PASSWORD among it) under /proc. When
//! either step fails the program stops: it does not run with secrets open.

/// Seals this process, or says why it could not.
#[cfg(unix)]
pub fn seal_process() -> Result<(), String> {
    use rustix::process::{setrlimit, Resource, Rlimit};
    let none = Rlimit { current: Some(0), maximum: Some(0) };
    setrlimit(Resource::Core, none).map_err(|e| format!("Core files could not be turned off: {e}"))?;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    rustix::process::set_dumpable_behavior(rustix::process::DumpableBehavior::NotDumpable)
        .map_err(|e| format!("The process could not be closed to other processes: {e}"))?;
    Ok(())
}

/// On Windows the user profile guards the process; nothing to set here.
#[cfg(not(unix))]
pub fn seal_process() -> Result<(), String> {
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn a_sealed_process_writes_no_core_and_is_closed() {
        assert_eq!(super::seal_process(), Ok(()));
        let limits = std::fs::read_to_string("/proc/self/limits").unwrap_or_default();
        let core = limits.lines().find(|l| l.starts_with("Max core file size")).unwrap_or_default();
        assert!(core.split_whitespace().nth(4) == Some("0"), "{core}");
        assert_eq!(rustix::process::dumpable_behavior().ok(), Some(rustix::process::DumpableBehavior::NotDumpable));
    }
}
