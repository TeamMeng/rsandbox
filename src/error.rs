use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{primitive} is unavailable: {reason}")]
    Unavailable {
        primitive: &'static str,
        reason: String,
    },

    #[error("invalid profile: {0}")]
    InvalidProfile(String),

    #[error("{context}: {source}")]
    Io {
        context: String,
        #[source]
        source: io::Error,
    },

    #[error("child process {step} failed")]
    Child { step: &'static str, errno: i32 },

    #[error("failed to start process: {0}")]
    Spawn(#[source] io::Error),
}

impl Error {
    #[allow(dead_code)]
    pub(crate) fn unavailable(primitive: &'static str, reason: impl Into<String>) -> Self {
        Error::Unavailable {
            primitive,
            reason: reason.into(),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn io(context: impl Into<String>, source: io::Error) -> Self {
        Error::Io {
            context: context.into(),
            source,
        }
    }

    pub fn raw_os_error(&self) -> Option<i32> {
        match self {
            Error::Child { errno, .. } => Some(*errno),
            Error::Io { source, .. } | Error::Spawn(source) => source.raw_os_error(),
            _ => None,
        }
    }
}

impl From<Error> for io::Error {
    fn from(value: Error) -> io::Error {
        match value {
            Error::Child { errno, .. } => io::Error::from_raw_os_error(errno),
            Error::Io { source, .. } | Error::Spawn(source) => source,
            other => io::Error::other(other.to_string()),
        }
    }
}

#[allow(dead_code)]
#[inline]
pub(crate) fn errno() -> i32 {
    io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_os_error_extracts_errno() {
        assert_eq!(
            Error::Child {
                step: "prctl",
                errno: 1
            }
            .raw_os_error(),
            Some(1)
        );
        assert_eq!(
            Error::io("open", io::Error::from_raw_os_error(2)).raw_os_error(),
            Some(2)
        );
        assert_eq!(
            Error::Spawn(io::Error::from_raw_os_error(13)).raw_os_error(),
            Some(13)
        );
        assert_eq!(
            Error::unavailable("seccomp", "disabled").raw_os_error(),
            None
        );
        assert_eq!(Error::InvalidProfile("bad".into()).raw_os_error(), None);
    }

    #[test]
    fn converts_to_io_error() {
        let child_io: io::Error = Error::Child {
            step: "exec",
            errno: 2,
        }
        .into();
        assert_eq!(child_io.raw_os_error(), Some(2));

        let invalid_io: io::Error = Error::InvalidProfile("empty".into()).into();
        assert_eq!(invalid_io.kind(), io::ErrorKind::Other);
        assert_eq!(invalid_io.to_string(), "invalid profile: empty");
    }

    #[test]
    fn errno_reads_last_os_error() {
        let _ = errno();
    }
}
