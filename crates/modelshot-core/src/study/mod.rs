//! Immutable, self-contained runs for the live evaluation workflow (schema 2).

mod bbeh;
mod diagnostic;
mod grade;
pub use diagnostic::Diagnostic;
mod model;
mod money;
mod record;

pub use grade::*;
pub use model::*;
pub use money::*;
pub use record::*;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Benchmark(#[from] crate::bench::Error),
    #[error("{0}")]
    Settings(&'static str),
    #[error(
        "the server address must be http://, then 127.0.0.1, localhost or [::1], then a port and nothing after it, such as http://127.0.0.1:8080"
    )]
    Endpoint,
    #[error("a newer version of Modelshot wrote this file. Update Modelshot")]
    Version,
    #[error("invalid snapshot JSON")]
    Json(#[from] serde_json::Error),
    #[error("snapshot I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("system clock cannot provide a Unix timestamp")]
    Clock,
    #[error("snapshot exceeds the 64 MiB limit")]
    TooLarge,
    #[error("snapshot SHA-256 mismatch")]
    Integrity,
    #[error("inconsistent evidence, execution cases, configuration or scoring")]
    Inconsistent,
    #[error(
        "invalid review. It needs a complete answer, the name of a reviewer, and one mark with its evidence for each criterion"
    )]
    Review,
    #[error("unknown task or attempt")]
    Task,
}
