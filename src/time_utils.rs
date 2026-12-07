use std::io::Error;
use std::path::Path;
use std::time::SystemTime;

use time::format_description::well_known::Rfc3339;

const DEFAULT_TIMESTAMP: &str = "1970-01-01T00:00:00Z";

/// Filesystem time in nanoseconds.
pub fn fs_time(file: &Path) -> Result<SystemTime, Error> {
    Ok(file.metadata()?.modified()?)
}

pub fn systemtime_to_rfc3339(timestamp: Option<SystemTime>) -> String {
    timestamp
        .map(time::OffsetDateTime::from)
        .map(|time| time.format(&Rfc3339))
        .transpose()
        .unwrap_or(None)
        .unwrap_or_else(|| DEFAULT_TIMESTAMP.to_owned())
}
