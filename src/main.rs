// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-syslog CLI

use sigmaos_syslog::{LogEntry, Severity, Facility, SyslogConfig};
use std::env;
use std::process::exit;

fn usage() -> ! {
    eprintln!("sigmaos-syslog — SigmaOS system logging daemon");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  sigmaos-syslog log <severity> <facility> <process> <pid> <message>");
    eprintln!("  sigmaos-syslog status");
    exit(2);
}

fn main() {
    env_logger::init();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let cmd = args[0].as_str();
    let rest = &args[1..];

    match cmd {
        "log" => {
            if rest.len() < 5 {
                usage();
            }
            let severity = match rest[0].as_str() {
                "emerg" => Severity::Emergency,
                "alert" => Severity::Alert,
                "crit" => Severity::Critical,
                "err" => Severity::Error,
                "warning" => Severity::Warning,
                "notice" => Severity::Notice,
                "info" => Severity::Info,
                "debug" => Severity::Debug,
                _ => usage(),
            };
            let facility = match rest[1].as_str() {
                "kernel" => Facility::Kernel,
                "user" => Facility::User,
                "daemon" => Facility::Daemon,
                "auth" => Facility::Auth,
                "syslog" => Facility::Syslog,
                "local0" => Facility::Local0,
                "local1" => Facility::Local1,
                "local2" => Facility::Local2,
                "local3" => Facility::Local3,
                "local4" => Facility::Local4,
                "local5" => Facility::Local5,
                "local6" => Facility::Local6,
                "local7" => Facility::Local7,
                _ => Facility::User,
            };
            let process = rest[2].clone();
            let pid: u32 = rest[3].parse().unwrap_or(0);
            let message = rest[4..].join(" ");
            
            let entry = LogEntry::new(severity, facility, process, pid, message);
            println!("{}", entry.to_syslog_format());
        }
        "status" => {
            let config = SyslogConfig::default();
            println!("Syslog path: {}", config.log_path);
            println!("Max size: {} MB", config.max_size_mb);
            println!("Max files: {}", config.max_files);
        }
        _ => usage(),
    }
}
