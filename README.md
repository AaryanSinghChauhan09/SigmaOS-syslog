# SigmaOS-syslog

SigmaOS system logging daemon.

## Overview
Provides structured logging with severity levels, facility codes, and log rotation support for system-wide event logging.

## Features
- Severity levels (Emergency, Alert, Critical, Error, Warning, Notice, Info, Debug)
- Facility codes (Kernel, User, Daemon, Auth, Syslog, Local0-7)
- Timestamped log entries
- Process and PID tracking
- RFC 3164 syslog format output
- Configurable log rotation

## Usage

```bash
sigmaos-syslog log <severity> <facility> <process> <pid> <message>
sigmaos-syslog status
```

## Example

```bash
sigmaos-syslog log info daemon sigmaos-syslog 1 "system started"
```

## Build & Test

```sh
cargo build
cargo test
```

## See Also

- [SigmaOS-audit-log](https://github.com/AaryanSinghChauhan09/SigmaOS-audit-log) — Security audit logging
- [SigmaOS-logrotate](https://github.com/AaryanSinghChauhan09/SigmaOS-logrotate) — Log rotation management
- [SigmaOS-system-logger](https://github.com/AaryanSinghChauhan09/SigmaOS-system-logger) — System logger
