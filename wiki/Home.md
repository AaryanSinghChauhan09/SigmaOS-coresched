# SigmaOS-coresched

coresched — manage core scheduling cookies (util-linux port)

**Status:** Beta · GPL-3.0-or-later

## Component Contract

- **Provides:** `coresched`, `core-scheduling`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 6 lib + 17 CLI tests green; 66-invocation differential vs util-linux 2.41.3 byte-identical`
- **Next milestone:** publish to GitHub; registry + wiki sync

## Overview

Manage core scheduling cookies for tasks — a faithful Rust port of
util-linux 2.41.3 `coresched(1)`.

## Usage

```
coresched [get] [--source <PID>]
coresched new [-t <TYPE>] --dest <PID>
coresched new [-t <TYPE>] -- PROGRAM [ARGS...]
coresched copy [--source <PID>] [-t <TYPE>] --dest <PID>
coresched copy [--source <PID>] [-t <TYPE>] -- PROGRAM [ARGS...]
```

- `get` — print the core scheduling cookie of a PID (default: self)
- `new` — create a new cookie for `--dest`, or exec a program with one
  (`-t pid|tgid|pgid`, default `tgid`)
- `copy` — pull the cookie from `--source` (default: self) and push it
  to `--dest`, or exec a program with it
- `-v, --verbose` — report cookie values on stderr

Cookie ops go through `prctl(PR_SCHED_CORE, …)`; unsupported kernels
(SMT unavailable / no `CONFIG_SCHED_CORE`) fail with the reference
diagnostic. Exec-mode `execvp` failure exits 127 (ENOENT) or 126.

## Verification

- `cargo test` — 6 lib + 17 CLI tests
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`
- Differential harness vs `/usr/bin/coresched` (util-linux 2.41.3):
  66 invocations byte-identical on stdout+stderr+exit code
  (cookie hex values normalized — randomly generated per process)

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-coresched)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
