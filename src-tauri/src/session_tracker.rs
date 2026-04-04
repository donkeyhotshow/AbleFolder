use rusqlite::{params, Connection};
use std::time::{SystemTime, UNIX_EPOCH};

const AUTO_SESSION_TIMEOUT_SECS: i64 = 30 * 60; // 30 minutes

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Best-effort handler for ALS activity: opens or prolongs an automatic session.
pub fn on_als_activity(conn: &Connection, project_id: i64, als_path: &str) {
    let now = now_unix();

    // Try to update an existing open auto-session for this project.
    if let Ok(updated) = conn.execute(
        "UPDATE sessions
         SET last_event_at = ?1
         WHERE project_id = ?2
           AND source = 'auto'
           AND ended_at IS NULL",
        params![now, project_id],
    ) {
        if updated > 0 {
            return;
        }
    }

    // No active auto-session: create a new one.
    let _ = conn.execute(
        "INSERT INTO sessions (
             project_id,
             started_at,
             ended_at,
             duration_seconds,
             note,
             source,
             als_path,
             last_event_at
         )
         VALUES (
             ?1,
             datetime(?2, 'unixepoch'),
             NULL,
             NULL,
             '',
             'auto',
             ?3,
             ?2
         )",
        params![project_id, now, als_path],
    );
}

/// Close auto-sessions that have been inactive longer than `timeout_secs`.
pub fn close_expired_auto_sessions(conn: &Connection, timeout_secs: i64) {
    let now = now_unix();

    let _ = conn.execute(
        "UPDATE sessions
         SET
             ended_at = datetime(?1, 'unixepoch'),
             duration_seconds = COALESCE(
                 duration_seconds,
                 CAST((?1 - strftime('%s', started_at)) AS INTEGER)
             ),
             last_event_at = COALESCE(last_event_at, ?1)
         WHERE source = 'auto'
           AND ended_at IS NULL
           AND COALESCE(last_event_at, strftime('%s', started_at)) <= (?1 - ?2)",
        params![now, timeout_secs],
    );
}

/// Convenience wrapper using the default 30-minute timeout.
pub fn close_expired_with_default_timeout(conn: &Connection) {
    close_expired_auto_sessions(conn, AUTO_SESSION_TIMEOUT_SECS);
}

