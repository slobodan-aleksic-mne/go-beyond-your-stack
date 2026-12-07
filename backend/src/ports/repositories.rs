//! Repository ports, one file per stored entity (backend/CLAUDE.md "Naming across layers"),
//! and the one error type they all return.

/// What a repository can report. Adapters map their driver errors into it; services map it on.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// The row is missing, or it belongs to another user (reported the same way: 404).
    #[error("{0} not found")]
    NotFound(&'static str),
    /// A concurrent write won: a stale version, a lock timeout or a unique violation (409).
    #[error("conflict: {0}")]
    Conflict(String),
    /// Stored data the domain cannot read (an unknown enum text, an out-of-range number).
    #[error("stored data is invalid: {0}")]
    Corrupt(String),
    /// The database failed. Details go to the logs only.
    #[error("storage failure: {0}")]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}
