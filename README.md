# SigmaOS-syslog

System logging for SigmaOS — syslog-format entries, severity/facility
model, and a client `Logger` that emits to `/dev/log` or file sinks.

- **Category:** System
- **Language:** Rust

## Model

`LogEntry` carries `Severity` (emerg…debug), `Facility`
(kernel/user/mail/daemon/auth/syslog/lpr/news/uucp/cron/authpriv/ftp/
local0–7), process name, pid, timestamp, and message;
`to_syslog_format()` renders the classic `<PRI>`-style line.

`SyslogConfig` declares the target (`/var/log/sigmaos/syslog`,
100 MB × 5 files) — the rotation knobs exist as config but no rotation
engine ships yet.

## Client (`client.rs`)

`Logger` is the embeddable API: `Logger::new(process)` writes to the
`/dev/log` unix datagram socket (default `LogSink::Socket`),
`Logger::with_sink`/`to_file` allow `Socket`/`File`/`Null` sinks, and
`info/warn/error/debug` emit entries. Logging failures return
`LogClientError` — they never crash the caller.

## CLI

```
sigmaos-syslog log <severity> <facility> <process> <pid> <message>
sigmaos-syslog status        # effective SyslogConfig values
```

`log` validates the severity/facility names and prints the formatted
syslog line to stdout — it does not write to the log file itself.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-journald](https://github.com/AaryanSinghChauhan09/SigmaOS-journald) — journald logging backend
- [SigmaOS-audit-log](https://github.com/AaryanSinghChauhan09/SigmaOS-audit-log) — audit logging
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
