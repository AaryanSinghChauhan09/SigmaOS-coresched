# STATUS — SigmaOS-SigmaOS-coresched

- **Status**: Implemented (Beta)
- **Upstream**: util-linux 2.41.3 `schedutils/coresched.c` port
- **Engine**: `prctl(PR_SCHED_CORE, …)` syscall wrapper for
  GET/CREATE/SHARE_TO/SHARE_FROM with thread/tgid/pgid scopes;
  `strtopid_or_err`-faithful pid parser (`ul_strtos64` semantics,
  `[1, i32::MAX]` range → EINVAL vs ERANGE diagnostic split);
  `errexec`-faithful exec failure (127 ENOENT / 126 other);
  permuting getopt_long with unique-prefix abbreviation.
- **Oracle parity**: 66/66 differential invocations byte-identical
  (stdout+stderr+rc) vs util-linux 2.41.3 — all subcommands, exec
  modes, error paths, getopt diagnostics; cookie values verified
  format-identical (`0x%x`, normalized for randomness).
- **Limits**: live cookie mutation verified on this host (kernel
  supports core scheduling); unsupported-kernel path returns the
  reference error but is not exercisable here.
