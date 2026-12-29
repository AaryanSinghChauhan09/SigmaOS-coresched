# SigmaOS-coresched

Manage core scheduling cookies: get/new/copy via prctl(PR_SCHED_CORE), pid/tgid/pgid scopes, exec-mode cookie injection, strtopid-faithful parsing, util-linux-faithful getopt diagnostics (util-linux coresched port)

## Overview

`SigmaOS-coresched` — Manage core scheduling cookies: get/new/copy via prctl(PR_SCHED_CORE), pid/tgid/pgid scopes, exec-mode cookie injection, strtopid-faithful parsing, util-linux-faithful getopt diagnostics (util-linux coresched port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
