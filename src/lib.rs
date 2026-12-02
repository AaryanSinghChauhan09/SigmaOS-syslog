// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-syslog — System logging daemon.
//!
//! Provides structured logging with severity levels, facility codes,
//! and log rotation support.
//!
//! Components emit records through [`client::Logger`].

pub mod client;

pub use client::{LogClientError, LogSink, Logger};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Emergency,
    Alert,
    Critical,
    Error,
    Warning,
    Notice,
    Info,
    Debug,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Emergency => write!(f, "emerg"),
            Self::Alert => write!(f, "alert"),
            Self::Critical => write!(f, "crit"),
            Self::Error => write!(f, "err"),
            Self::Warning => write!(f, "warning"),
            Self::Notice => write!(f, "notice"),
            Self::Info => write!(f, "info"),
            Self::Debug => write!(f, "debug"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facility {
    Kernel,
    User,
    Mail,
    Daemon,
    Auth,
    Syslog,
    Lpr,
    News,
    Uucp,
    Cron,
    AuthPriv,
    Ftp,
    Local0,
    Local1,
    Local2,
    Local3,
    Local4,
    Local5,
    Local6,
    Local7,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub severity: Severity,
    pub facility: Facility,
    pub process: String,
    pub pid: u32,
    pub message: String,
}

impl LogEntry {
    pub fn new(
        severity: Severity,
        facility: Facility,
        process: String,
        pid: u32,
        message: String,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            severity,
            facility,
            process,
            pid,
            message,
        }
    }

    pub fn to_syslog_format(&self) -> String {
        format!(
            "{} {}[{}]: {}: {}",
            self.timestamp.format("%b %d %H:%M:%S"),
            self.process,
            self.pid,
            self.severity,
            self.message
        )
    }
}

#[derive(Debug, Clone)]
pub struct SyslogConfig {
    pub log_path: String,
    pub max_size_mb: u64,
    pub max_files: u32,
}

impl Default for SyslogConfig {
    fn default() -> Self {
        Self {
            log_path: "/var/log/sigmaos/syslog".into(),
            max_size_mb: 100,
            max_files: 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_display() {
        assert_eq!(Severity::Error.to_string(), "err");
        assert_eq!(Severity::Info.to_string(), "info");
    }

    #[test]
    fn test_log_entry_creation() {
        let entry = LogEntry::new(
            Severity::Warning,
            Facility::User,
            "test".into(),
            1234,
            "test message".into(),
        );
        assert_eq!(entry.process, "test");
        assert_eq!(entry.pid, 1234);
    }

    #[test]
    fn test_syslog_format() {
        let entry = LogEntry::new(
            Severity::Info,
            Facility::Daemon,
            "sigmaos-syslog".into(),
            1,
            "system started".into(),
        );
        let formatted = entry.to_syslog_format();
        assert!(formatted.contains("sigmaos-syslog"));
        assert!(formatted.contains("info"));
    }
}
