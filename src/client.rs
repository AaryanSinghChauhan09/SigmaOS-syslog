//! Syslog client — the library other SigmaOS components use to emit
//! structured log records.
//!
//! `Logger` formats [`LogEntry`] values and writes them to a sink:
//! a unix datagram socket (`/dev/log`) when available, otherwise an
//! append-only file. This implements "log everything using a logging
//! system" for component code without requiring the daemon to run.

#![forbid(unsafe_code)]

use crate::{Facility, LogEntry, Severity};
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;

/// Where log records go.
#[derive(Debug, Clone)]
pub enum LogSink {
    /// Unix datagram socket, e.g. `/dev/log` or the SigmaOS syslog socket.
    Socket(PathBuf),
    /// Append-only file fallback.
    File(PathBuf),
    /// Discard everything (useful in tests/tools).
    Null,
}

impl Default for LogSink {
    fn default() -> Self {
        Self::Socket(PathBuf::from("/dev/log"))
    }
}

/// A component logger bound to a process name and sink.
#[derive(Debug)]
pub struct Logger {
    process: String,
    pid: u32,
    sink: LogSink,
}

/// Errors from the logging client. Logging must never crash the
/// caller — `emit` returns these but callers may ignore them.
#[derive(Debug, thiserror::Error)]
pub enum LogClientError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("socket unavailable: {0}")]
    SocketUnavailable(String),
}

impl Logger {
    /// Logger writing to the default `/dev/log` socket.
    pub fn new(process: impl Into<String>) -> Self {
        Self {
            process: process.into(),
            pid: std::process::id(),
            sink: LogSink::default(),
        }
    }

    /// Logger with an explicit sink.
    pub fn with_sink(process: impl Into<String>, sink: LogSink) -> Self {
        Self {
            process: process.into(),
            pid: std::process::id(),
            sink,
        }
    }

    /// Logger that always falls back to a file (daemon-less mode).
    pub fn to_file(process: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self::with_sink(process, LogSink::File(path.into()))
    }

    /// Emit a log record at the given severity/facility.
    pub fn log(
        &self,
        severity: Severity,
        facility: Facility,
        message: impl Into<String>,
    ) -> Result<(), LogClientError> {
        let entry = LogEntry::new(
            severity,
            facility,
            self.process.clone(),
            self.pid,
            message.into(),
        );
        self.emit(&entry)
    }

    /// Convenience levels.
    pub fn info(&self, facility: Facility, msg: impl Into<String>) -> Result<(), LogClientError> {
        self.log(Severity::Info, facility, msg)
    }
    pub fn warn(&self, facility: Facility, msg: impl Into<String>) -> Result<(), LogClientError> {
        self.log(Severity::Warning, facility, msg)
    }
    pub fn error(&self, facility: Facility, msg: impl Into<String>) -> Result<(), LogClientError> {
        self.log(Severity::Error, facility, msg)
    }
    pub fn debug(&self, facility: Facility, msg: impl Into<String>) -> Result<(), LogClientError> {
        self.log(Severity::Debug, facility, msg)
    }

    /// Emit a pre-built entry (e.g. with a custom timestamp).
    pub fn emit(&self, entry: &LogEntry) -> Result<(), LogClientError> {
        let line = format!("{}\n", entry.to_syslog_format());
        match &self.sink {
            LogSink::Null => Ok(()),
            LogSink::File(path) => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut f = OpenOptions::new().create(true).append(true).open(path)?;
                f.write_all(line.as_bytes())?;
                Ok(())
            }
            LogSink::Socket(path) => {
                let sock = UnixDatagram::unbound()?;
                sock.send_to(line.as_bytes(), path).map_err(|e| {
                    LogClientError::SocketUnavailable(format!("{}: {e}", path.display()))
                })?;
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Facility;

    fn tmp_path(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("sigmaos-syslog-client-{tag}.log"))
    }

    #[test]
    fn file_sink_writes_formatted_line() {
        // Arrange
        let path = tmp_path("basic");
        let _ = std::fs::remove_file(&path);
        let logger = Logger::to_file("sigmaos-test", &path);
        // Act
        logger
            .log(Severity::Warning, Facility::Daemon, "disk almost full")
            .unwrap();
        // Assert
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("sigmaos-test"));
        assert!(text.contains("warning"));
        assert!(text.contains("disk almost full"));
        assert!(text.ends_with('\n'));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn convenience_levels_write() {
        // Arrange
        let path = tmp_path("levels");
        let _ = std::fs::remove_file(&path);
        let logger = Logger::to_file("comp", &path);
        // Act
        logger.info(Facility::User, "i").unwrap();
        logger.warn(Facility::User, "w").unwrap();
        logger.error(Facility::User, "e").unwrap();
        logger.debug(Facility::User, "d").unwrap();
        // Assert
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 4);
        assert!(text.contains("info"));
        assert!(text.contains("warning"));
        assert!(text.contains("err"));
        assert!(text.contains("debug"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn file_sink_creates_parent_dirs() {
        // Arrange
        let path = std::env::temp_dir()
            .join("sigmaos-syslog-nested")
            .join("deep")
            .join("x.log");
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
        let logger = Logger::to_file("comp", &path);
        // Act
        logger.info(Facility::Kernel, "nested ok").unwrap();
        // Assert
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join("sigmaos-syslog-nested"));
    }

    #[test]
    fn null_sink_never_fails() {
        // Arrange
        let logger = Logger::with_sink("comp", LogSink::Null);
        // Act & Assert
        assert!(logger.error(Facility::Auth, "anything").is_ok());
    }

    #[test]
    fn missing_socket_returns_error_not_panic() {
        // Arrange: socket path that does not exist
        let logger = Logger::with_sink(
            "comp",
            LogSink::Socket(PathBuf::from("/nonexistent/sigmaos-log.sock")),
        );
        // Act & Assert
        assert!(logger.info(Facility::Daemon, "x").is_err());
    }

    #[test]
    fn entries_append_not_overwrite() {
        // Arrange
        let path = tmp_path("append");
        let _ = std::fs::remove_file(&path);
        let logger = Logger::to_file("comp", &path);
        // Act
        logger.info(Facility::User, "one").unwrap();
        logger.info(Facility::User, "two").unwrap();
        // Assert
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 2);
        let _ = std::fs::remove_file(&path);
    }
}
