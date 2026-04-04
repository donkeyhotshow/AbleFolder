use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const SESSION_TIMEOUT: Duration = Duration::from_secs(30 * 60); // 30 minutes

#[derive(Debug, Clone)]
struct ActiveSession {
    session_id: i64,
    last_activity: Instant,
}

/// In-memory tracker for automatic work sessions.
///
/// - Opens a session on first activity for a project.
/// - Updates last_activity on subsequent events.
/// - Closes sessions after SESSION_TIMEOUT without activity.
pub struct WorkSessionTracker {
    active: HashMap<i64, ActiveSession>,
}

impl WorkSessionTracker {
    pub fn new() -> Self {
        Self {
            active: HashMap::new(),
        }
    }

    pub fn on_project_activity(&mut self, conn: &Connection, project_id: i64) {
        let now = Instant::now();
        if let Some(s) = self.active.get_mut(&project_id) {
            s.last_activity = now;
            return;
        }

        let session_id: i64 = conn
            .query_row(
                "INSERT INTO work_sessions (project_id, started_at) VALUES (?1, unixepoch()) RETURNING id",
                params![project_id],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if session_id <= 0 {
            // best-effort: если INSERT не удался (старые sqlite), не падаем.
            return;
        }

        self.active.insert(
            project_id,
            ActiveSession {
                session_id,
                last_activity: now,
            },
        );
    }

    pub fn close_expired(&mut self, conn: &Connection) {
        let now = Instant::now();
        let expired: Vec<i64> = self
            .active
            .iter()
            .filter(|(_, s)| now.duration_since(s.last_activity) >= SESSION_TIMEOUT)
            .map(|(project_id, _)| *project_id)
            .collect();

        for project_id in expired {
            if let Some(s) = self.active.remove(&project_id) {
                conn.execute(
                    "UPDATE work_sessions
                     SET ended_at = unixepoch(),
                         duration_sec = unixepoch() - started_at
                     WHERE id = ?1",
                    params![s.session_id],
                )
                .ok();
            }
        }
    }
}

