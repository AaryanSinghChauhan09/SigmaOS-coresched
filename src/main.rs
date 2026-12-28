// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-coresched — CLI entry point (util-linux coresched.c port).

use sigmaos_coresched::*;
use std::env;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<String> = OnceLock::new();
static PROG: OnceLock<String> = OnceLock::new();

fn argv0_raw() -> &'static str {
    ARGV0.get().map(String::as_str).unwrap_or("coresched")
}
fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("coresched")
}

fn warnx(msg: &str) {
    eprintln!("{}: {}", prog(), msg);
}

fn tryhelp() -> ! {
    eprintln!("Try '{} --help' for more information.", prog());
    exit(1);
}

fn errtryhelp(msg: &str) -> ! {
    eprintln!("{}: {}", argv0_raw(), msg);
    tryhelp();
}

fn bad_usage(msg: &str) -> ! {
    warnx(msg);
    tryhelp();
}

fn err_fail(msg: &str) -> ! {
    eprintln!("{}: {}", prog(), msg);
    exit(1);
}

fn err_errno(msg: &str) -> ! {
    let e = std::io::Error::last_os_error();
    eprintln!(
        "{}: {}: {}",
        prog(),
        msg,
        errno_str(e.raw_os_error().unwrap_or(0))
    );
    exit(1);
}

fn usage() -> ! {
    print!("\nUsage:\n coresched [get] [--source <PID>]\n coresched new [-t <TYPE>] --dest <PID>\n coresched new [-t <TYPE>] -- PROGRAM [ARGS...]\n coresched copy [--source <PID>] [-t <TYPE>] --dest <PID>\n coresched copy [--source <PID>] [-t <TYPE>] -- PROGRAM [ARGS...]\n\nManage core scheduling cookies for tasks.\n\nFunctions:\n get                      retrieve the core scheduling cookie of a PID\n new                      assign a new core scheduling cookie to an existing\n                            PID or execute a program with a new cookie\n copy                     copy the core scheduling cookie from an existing PID\n                            to another PID, or execute a program with that\n                            copied cookie\n\nOptions:\n -s, --source <PID>       which PID to get the cookie from\n                            If omitted, it is the PID of coresched itself\n -d, --dest <PID>         which PID to modify the cookie of\n\n -t, --dest-type <TYPE>   type of the destination PID, or the type of the PID\n                            when a new core scheduling cookie is created.\n                            Can be one of the following: pid, tgid or pgid.\n                            The default is tgid.\n\n -v, --verbose      verbose\n -h, --help         display this help\n -V, --version      display version\n\nFor more details see coresched(1).\n");
    let _ = std::io::stdout().flush();
    exit(0);
}

fn version() -> ! {
    println!("coresched from util-linux 2.41.3");
    exit(0);
}

#[derive(Clone, Copy, PartialEq)]
enum Cmd {
    Get,
    New,
    Copy,
}

struct Args {
    src: Option<libc::pid_t>,
    dest: Option<libc::pid_t>,
    scope: libc::c_int,
    cmd: Cmd,
    exec_mode: bool,
    verbose: bool,
}

const LONGOPTS: &[(&str, u8, bool)] = &[
    ("source", b's', true),
    ("dest", b'd', true),
    ("dest-type", b't', true),
    ("verbose", b'v', false),
    ("version", b'V', false),
    ("help", b'h', false),
];

fn parse_pid_opt(optarg: &[u8], what: &str) -> libc::pid_t {
    let s = String::from_utf8_lossy(optarg).into_owned();
    match parse_pid(&s) {
        Ok(p) => p,
        Err(e) if e == libc::ERANGE => {
            eprintln!("{}: {}: '{}': {}", prog(), what, s, errno_str(e));
            exit(1);
        }
        Err(_) => {
            eprintln!("{}: {}: '{}'", prog(), what, s);
            exit(1);
        }
    }
}

fn main() {
    let args_os: Vec<Vec<u8>> = env::args_os()
        .map(|a| a.as_os_str().as_bytes().to_vec())
        .collect();
    if !args_os.is_empty() {
        let _ = ARGV0.set(String::from_utf8_lossy(&args_os[0]).into_owned());
        let base = args_os[0]
            .iter()
            .rposition(|&b| b == b'/')
            .map(|i| &args_os[0][i + 1..])
            .unwrap_or(&args_os[0]);
        let _ = PROG.set(String::from_utf8_lossy(base).into_owned());
    }

    let mut a = Args {
        src: None,
        dest: None,
        scope: SCOPE_THREAD_GROUP,
        cmd: Cmd::Get,
        exec_mode: false,
        verbose: false,
    };

    // permuting getopt_long "s:d:t:vVh"
    let mut operands: Vec<Vec<u8>> = Vec::new();
    let mut i = 1usize;
    let mut end_opts = false;
    while i < args_os.len() {
        let arg = &args_os[i];
        if end_opts || arg.is_empty() || arg[0] != b'-' || arg.len() == 1 {
            operands.push(arg.clone());
            i += 1;
            continue;
        }
        if arg == b"--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if arg.starts_with(b"--") {
            let body = &arg[2..];
            let (name, eq) = match body.iter().position(|&b| b == b'=') {
                Some(p) => (&body[..p], Some(&body[p + 1..])),
                None => (body, None),
            };
            let name_s = String::from_utf8_lossy(name).into_owned();
            // exact match wins; otherwise unique-prefix abbreviation
            let exact = LONGOPTS.iter().position(|(n, _, _)| *n == name_s);
            let matches: Vec<usize> = match exact {
                Some(e) => vec![e],
                None => LONGOPTS
                    .iter()
                    .enumerate()
                    .filter(|(_, (n, _, _))| n.starts_with(name_s.as_str()))
                    .map(|(i, _)| i)
                    .collect(),
            };
            if matches.len() != 1 {
                if matches.is_empty() {
                    errtryhelp(&format!("unrecognized option '--{}'", name_s));
                } else {
                    let list: Vec<String> = matches
                        .iter()
                        .map(|&j| format!("'--{}'", LONGOPTS[j].0))
                        .collect();
                    errtryhelp(&format!(
                        "option '--{}' is ambiguous; possibilities: {}",
                        name_s,
                        list.join(" ")
                    ));
                }
            }
            let (_, c, has_arg) = LONGOPTS[matches[0]];
            let optarg: Option<Vec<u8>> = if has_arg {
                if let Some(v) = eq {
                    Some(v.to_vec())
                } else {
                    i += 1;
                    if i >= args_os.len() {
                        eprintln!(
                            "{}: option '--{}' requires an argument",
                            argv0_raw(),
                            LONGOPTS[matches[0]].0
                        );
                        tryhelp();
                    }
                    Some(args_os[i].clone())
                }
            } else {
                if eq.is_some() {
                    errtryhelp(&format!(
                        "option '--{}' doesn't allow an argument",
                        LONGOPTS[matches[0]].0
                    ));
                }
                None
            };
            apply_long(&mut a, c, optarg.as_deref());
            i += 1;
            continue;
        }
        // short opts with required args
        let mut j = 1usize;
        while j < arg.len() {
            let c = arg[j];
            match c {
                b's' | b'd' | b't' => {
                    let rest = &arg[j + 1..];
                    let val: Vec<u8> = if !rest.is_empty() {
                        rest.to_vec()
                    } else {
                        i += 1;
                        if i >= args_os.len() {
                            eprintln!(
                                "{}: option requires an argument -- '{}'",
                                argv0_raw(),
                                c as char
                            );
                            tryhelp();
                        }
                        args_os[i].clone()
                    };
                    apply_short(&mut a, c, &val);
                    j = arg.len();
                }
                b'v' => {
                    a.verbose = true;
                    j += 1;
                }
                b'h' => usage(),
                b'V' => version(),
                _ => errtryhelp(&format!("invalid option -- '{}'", c as char)),
            }
        }
        i += 1;
    }

    // operand: optional function name
    let mut op_idx = 0usize;
    if operands.is_empty() {
        a.cmd = Cmd::Get;
    } else {
        match operands[0].as_slice() {
            b"get" => a.cmd = Cmd::Get,
            b"new" => a.cmd = Cmd::New,
            b"copy" => a.cmd = Cmd::Copy,
            _ => bad_usage("Unknown function"),
        }
        op_idx = 1;
    }

    if a.cmd == Cmd::Get && a.dest.is_some() {
        bad_usage("get does not accept the --dest option");
    }
    if a.cmd == Cmd::New && a.src.is_some() {
        bad_usage("new does not accept the --source option");
    }
    if a.cmd != Cmd::New && a.src.is_none() {
        a.src = Some(unsafe { libc::getpid() });
    }

    // In the C code, getopt permutes argv so argv[optind..] are the
    // non-option args; exec_argv_offset=optind then slices argv at the
    // first command word — equivalent to operands[op_idx..] here.
    // argv[optind..] after the function token = operands[op_idx..]
    let exec_args: Vec<Vec<u8>> = operands.get(op_idx..).unwrap_or(&[]).to_vec();
    let rest_nonempty = operands.len() > op_idx;
    if rest_nonempty {
        match a.cmd {
            Cmd::Get => bad_usage("bad usage of the get function"),
            Cmd::New => {
                if a.dest.is_some() {
                    bad_usage("new requires either a -d/--dest or a command");
                }
                a.exec_mode = true;
            }
            Cmd::Copy => {
                if a.dest.is_some() {
                    bad_usage("copy requires either a -d/--dest or a command");
                }
                a.exec_mode = true;
            }
        }
    } else {
        match a.cmd {
            Cmd::New if a.dest.is_none() => {
                bad_usage("new requires either a -d/--dest or a command")
            }
            Cmd::Copy if a.dest.is_none() => {
                bad_usage("copy requires either a -d/--dest or a command")
            }
            _ => {}
        }
    }

    if !is_core_sched_supported() {
        err_fail("Core scheduling is not supported on this system. Either SMT is unavailable or your kernel does not support CONFIG_SCHED_CORE.");
    }

    match a.cmd {
        Cmd::Get => {
            let pid = a.src.unwrap();
            match get_cookie(pid) {
                Ok(cookie) => println!("cookie of pid {} is 0x{:x}", pid, cookie),
                Err(_) => err_errno(&format!("Failed to get cookie from PID {}", pid)),
            }
        }
        Cmd::New => {
            if a.exec_mode {
                exec_with_cookie(&a, &exec_args);
            } else {
                let dest = a.dest.unwrap();
                match create_cookie(dest, a.scope) {
                    Ok(()) => {
                        if a.verbose {
                            if let Ok(c) = get_cookie(dest) {
                                warnx(&format!("set cookie of PID {} to 0x{:x}", dest, c));
                            }
                        }
                    }
                    Err(_) => err_errno(&format!("Failed to create cookie for PID {}", dest)),
                }
            }
        }
        Cmd::Copy => {
            if a.exec_mode {
                exec_with_cookie(&a, &exec_args);
            } else {
                let (src, dest) = (a.src.unwrap(), a.dest.unwrap());
                match pull_cookie(src) {
                    Ok(()) => {}
                    Err(_) => err_errno(&format!("Failed to pull cookie from PID {}", src)),
                }
                match push_cookie(dest, a.scope) {
                    Ok(()) => {}
                    Err(_) => err_errno(&format!("Failed to push cookie to PID {}", dest)),
                }
                if a.verbose {
                    if let Ok(before) = get_cookie(src) {
                        warnx(&format!(
                            "copied cookie 0x{:x} from PID {} to PID {}",
                            before, src, dest
                        ));
                    }
                }
            }
        }
    }
}

fn exec_with_cookie(a: &Args, cmd_argv: &[Vec<u8>]) {
    if let Some(src) = a.src {
        if pull_cookie(src).is_err() {
            err_errno(&format!("Failed to pull cookie from PID {}", src));
        }
        if a.verbose {
            if let Ok(c) = get_cookie(src) {
                warnx(&format!("set cookie of PID {} to 0x{:x}", src, c));
            }
        }
    } else {
        let pid = unsafe { libc::getpid() };
        if create_cookie(pid, a.scope).is_err() {
            err_errno(&format!("Failed to create cookie for PID {}", pid));
        }
        if a.verbose {
            if let Ok(c) = get_cookie(pid) {
                warnx(&format!("set cookie of PID {} to 0x{:x}", pid, c));
            }
        }
    }
    let rc = exec_command(cmd_argv);
    let name = String::from_utf8_lossy(&cmd_argv[0]).into_owned();
    eprintln!("{}: failed to execute {}: {}", prog(), name, errno_str(rc));
    exit(if rc == libc::ENOENT { 127 } else { 126 });
}

fn apply_long(a: &mut Args, c: u8, optarg: Option<&[u8]>) {
    match c {
        b's' => {
            a.src = Some(parse_pid_opt(
                optarg.unwrap(),
                "Failed to parse PID for -s/--source",
            ))
        }
        b'd' => {
            a.dest = Some(parse_pid_opt(
                optarg.unwrap(),
                "Failed to parse PID for -d/--dest",
            ))
        }
        b't' => {
            let s = String::from_utf8_lossy(optarg.unwrap()).into_owned();
            match parse_scope(&s) {
                Some(sc) => a.scope = sc,
                None => bad_usage(&format!(
                    "'{}' is an invalid option. Must be one of pid/tgid/pgid",
                    s
                )),
            }
        }
        b'v' => a.verbose = true,
        b'h' => usage(),
        b'V' => version(),
        _ => unreachable!(),
    }
}

fn apply_short(a: &mut Args, c: u8, val: &[u8]) {
    match c {
        b's' => a.src = Some(parse_pid_opt(val, "Failed to parse PID for -s/--source")),
        b'd' => a.dest = Some(parse_pid_opt(val, "Failed to parse PID for -d/--dest")),
        b't' => {
            let s = String::from_utf8_lossy(val).into_owned();
            match parse_scope(&s) {
                Some(sc) => a.scope = sc,
                None => bad_usage(&format!(
                    "'{}' is an invalid option. Must be one of pid/tgid/pgid",
                    s
                )),
            }
        }
        _ => unreachable!(),
    }
}
