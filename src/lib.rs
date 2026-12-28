// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-coresched engine — a faithful port of util-linux 2.41.3
//! `schedutils/coresched.c`.
//!
//! Core scheduling cookies via `prctl(PR_SCHED_CORE, ...)`.
//! `unsafe` is used for the prctl(2) syscall wrapper — no safe-std
//! equivalent exists.

/// PR_SCHED_CORE and sub-operations (sched/core_sched.h userspace ABI).
pub const PR_SCHED_CORE: libc::c_int = 62;
pub const PR_SCHED_CORE_GET: libc::c_int = 0;
pub const PR_SCHED_CORE_CREATE: libc::c_int = 1;
pub const PR_SCHED_CORE_SHARE_TO: libc::c_int = 2;
pub const PR_SCHED_CORE_SHARE_FROM: libc::c_int = 3;

/// Scope values.
pub const SCOPE_THREAD: libc::c_int = 0; // pid
pub const SCOPE_THREAD_GROUP: libc::c_int = 1; // tgid
pub const SCOPE_PROCESS_GROUP: libc::c_int = 2; // pgid

/// sched_core_cookie.
pub type Cookie = u64;

fn prctl_sched_core(
    cmd: libc::c_int,
    pid: libc::pid_t,
    scope_or_type: libc::c_int,
    cookie: *mut Cookie,
) -> i32 {
    // prctl(PR_SCHED_CORE, cmd, pid, arg4, arg5)
    unsafe {
        libc::syscall(
            libc::SYS_prctl,
            PR_SCHED_CORE,
            cmd,
            pid as libc::c_long,
            scope_or_type as libc::c_long,
            cookie as libc::c_long,
        ) as i32
    }
}

/// core_sched_get_cookie(): read the cookie of `pid` (THREAD scope).
pub fn get_cookie(pid: libc::pid_t) -> std::io::Result<Cookie> {
    let mut cookie: Cookie = 0;
    let rc = prctl_sched_core(PR_SCHED_CORE_GET, pid, SCOPE_THREAD, &mut cookie);
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(cookie)
}

/// core_sched_create_cookie(): assign a new cookie to `pid` with `scope`.
pub fn create_cookie(pid: libc::pid_t, scope: libc::c_int) -> std::io::Result<()> {
    let rc = prctl_sched_core(PR_SCHED_CORE_CREATE, pid, scope, std::ptr::null_mut());
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// core_sched_pull_cookie(): pull (share from) the cookie of `pid`.
pub fn pull_cookie(pid: libc::pid_t) -> std::io::Result<()> {
    let rc = prctl_sched_core(
        PR_SCHED_CORE_SHARE_FROM,
        pid,
        SCOPE_THREAD,
        std::ptr::null_mut(),
    );
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// core_sched_push_cookie(): push the current cookie to `pid`.
pub fn push_cookie(pid: libc::pid_t, scope: libc::c_int) -> std::io::Result<()> {
    let rc = prctl_sched_core(PR_SCHED_CORE_SHARE_TO, pid, scope, std::ptr::null_mut());
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// is_core_sched_supported(): EINVAL/ENODEV on the GET probe means no.
pub fn is_core_sched_supported() -> bool {
    match get_cookie(unsafe { libc::getpid() }) {
        Ok(_) => true,
        Err(e) => {
            let n = e.raw_os_error().unwrap_or(0);
            !(n == libc::EINVAL || n == libc::ENODEV)
        }
    }
}

/// parse_core_sched_type(): "pid"/"tgid"/"pgid" -> scope.
pub fn parse_scope(s: &str) -> Option<libc::c_int> {
    match s {
        "pid" => Some(SCOPE_THREAD),
        "tgid" => Some(SCOPE_THREAD_GROUP),
        "pgid" => Some(SCOPE_PROCESS_GROUP),
        _ => None,
    }
}

/// strtopid_or_err(): str2num_or_err(s, 10, errmesg, 1, SINT_MAX(pid_t)).
/// ul_strtos64 = strtoimax base-10, whole string must be consumed
/// (leading whitespace and sign allowed, trailing junk rejected).
/// Returns the pid, or EINVAL (syntax) / ERANGE (range or overflow) —
/// matching str2num_or_err's err(ERANGE)/errx split.
pub fn parse_pid(s: &str) -> Result<libc::pid_t, i32> {
    let b = s.as_bytes();
    if b.is_empty() {
        return Err(libc::EINVAL);
    }
    let mut i = 0;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        neg = b[i] == b'-';
        i += 1;
    }
    let digit_start = i;
    let mut val: i128 = 0;
    let mut overflow = false;
    while i < b.len() && b[i].is_ascii_digit() {
        if val <= (i64::MAX as i128) {
            val = val * 10 + (b[i] - b'0') as i128;
            if val > i64::MAX as i128 {
                overflow = true;
            }
        }
        i += 1;
    }
    if i == digit_start || i != b.len() {
        return Err(libc::EINVAL);
    }
    if overflow {
        return Err(libc::ERANGE);
    }
    let num: i128 = if neg { -val } else { val };
    if num < i64::MIN as i128 || num > i64::MAX as i128 {
        return Err(libc::ERANGE);
    }
    // str2num_or_err range check: low=1, up=SINT_MAX(pid_t)=i32::MAX
    if num < 1 || num > i32::MAX as i128 {
        return Err(libc::ERANGE);
    }
    Ok(num as libc::pid_t)
}

/// Bare strerror for an errno.
pub fn errno_str(errno: i32) -> String {
    let msg = std::io::Error::from_raw_os_error(errno).to_string();
    match msg.rfind(" (os error") {
        Some(p) => msg[..p].to_string(),
        None => msg,
    }
}

/// execvp with PATH search; returns the errno on failure (for errexec).
pub fn exec_command(argv: &[Vec<u8>]) -> i32 {
    let c_args: Vec<std::ffi::CString> = argv
        .iter()
        .map(|a| std::ffi::CString::new(a.as_slice()).unwrap())
        .collect();
    let mut ptrs: Vec<*const libc::c_char> = c_args.iter().map(|c| c.as_ptr()).collect();
    ptrs.push(std::ptr::null());
    unsafe {
        libc::execvp(ptrs[0], ptrs.as_ptr());
    }
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_parse() {
        assert_eq!(parse_scope("pid"), Some(SCOPE_THREAD));
        assert_eq!(parse_scope("tgid"), Some(SCOPE_THREAD_GROUP));
        assert_eq!(parse_scope("pgid"), Some(SCOPE_PROCESS_GROUP));
        assert_eq!(parse_scope("bogus"), None);
        assert_eq!(parse_scope("PID"), None);
    }

    #[test]
    fn parse_pid_valid() {
        assert_eq!(parse_pid("1"), Ok(1));
        assert_eq!(parse_pid(" 42"), Ok(42));
        assert_eq!(parse_pid("+42"), Ok(42));
        assert_eq!(parse_pid("2147483647"), Ok(i32::MAX));
    }

    #[test]
    fn parse_pid_einval() {
        assert_eq!(parse_pid(""), Err(libc::EINVAL));
        assert_eq!(parse_pid("abc"), Err(libc::EINVAL));
        assert_eq!(parse_pid("42 "), Err(libc::EINVAL)); // trailing junk
        assert_eq!(parse_pid("4x2"), Err(libc::EINVAL));
        assert_eq!(parse_pid("+"), Err(libc::EINVAL));
    }

    #[test]
    fn parse_pid_erange() {
        assert_eq!(parse_pid("0"), Err(libc::ERANGE));
        assert_eq!(parse_pid("-5"), Err(libc::ERANGE));
        assert_eq!(parse_pid("2147483648"), Err(libc::ERANGE));
        assert_eq!(parse_pid("4294967297"), Err(libc::ERANGE));
        assert_eq!(parse_pid("9223372036854775808"), Err(libc::ERANGE));
    }

    #[test]
    fn errno_str_bare() {
        assert_eq!(errno_str(2), "No such file or directory");
        assert_eq!(errno_str(3), "No such process");
    }

    #[test]
    fn self_cookie_readable() {
        // kernel may or may not support core scheduling; both outcomes ok
        let _ = get_cookie(unsafe { libc::getpid() });
    }
}
