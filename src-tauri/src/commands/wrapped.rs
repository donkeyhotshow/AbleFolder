use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::State;
use chrono::TimeZone;

use crate::db::DbState;

#[derive(Debug, Serialize)]
pub struct WrappedTopItem {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct WrappedMonthStat {
    pub month: String, // "01".."12"
    pub hours: f64,
}

#[derive(Debug, Serialize)]
pub struct WrappedStats {
    pub year: i32,
    pub projects_created: i64,
    pub total_hours: f64,
    pub most_productive_month: Option<WrappedMonthStat>,
    pub top_plugins: Vec<WrappedTopItem>,
    pub top_keys: Vec<WrappedTopItem>,
    pub top_amxd: Vec<WrappedTopItem>,
    pub bpm_distribution: Vec<WrappedTopItem>, // bucket name -> count
    pub projects_done: i64,
}

fn year_range_unix(year: i32) -> (i64, i64) {
    let range = year_range(year);
    let start = range.start();
    let end = range.end();
    (start.timestamp(), end.timestamp())
}

fn year_range(year: i32) -> std::ops::Range<chrono::DateTime<chrono::Utc>> {
    let start = chrono::Utc
        .with_ymd_and_hms(year, 1, 1, 0, 0, 0)
        .single()
        .unwrap();
    let end = chrono::Utc
        .with_ymd_and_hms(year + 1, 1, 1, 0, 0, 0)
        .single()
        .unwrap();
    start..end
}

fn query_i64(conn: &Connection, sql: &str, p1: i64, p2: i64) -> Result<i64, String> {
    conn.query_row(sql, params![p1, p2], |row| row.get::<_, i64>(0))
        .map_err(|e| e.to_string())
}

fn query_top_items(
    conn: &Connection,
    sql: &str,
    p1: i64,
    p2: i64,
    limit: i64,
) -> Result<Vec<WrappedTopItem>, String> {
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![p1, p2, limit], |row| {
            Ok(WrappedTopItem {
                name: row.get(0)?,
                count: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

fn query_most_productive_month(
    conn: &Connection,
    start_ts: i64,
    end_ts: i64,
) -> Result<Option<WrappedMonthStat>, String> {
    let sql = "SELECT strftime('%m', started_at) AS month,
                      COALESCE(
                          SUM(
                              COALESCE(
                                  duration_seconds,
                                  CAST(
                                      (strftime('%s', COALESCE(ended_at, 'now')) - strftime('%s', started_at))
                                      AS INTEGER
                                  )
                              )
                          ),
                          0
                      ) / 3600.0 AS hours
               FROM sessions
               WHERE source = 'auto'
                 AND started_at >= datetime(?1, 'unixepoch')
                 AND started_at < datetime(?2, 'unixepoch')
               GROUP BY month
               ORDER BY hours DESC
               LIMIT 1";
    conn.query_row(sql, params![start_ts, end_ts], |row| {
        Ok(WrappedMonthStat {
            month: row.get::<_, String>(0)?,
            hours: row.get::<_, f64>(1)?,
        })
    })
    .optional()
    .map_err(|e| e.to_string())
}

use rusqlite::OptionalExtension;



#[tauri::command]
pub fn get_wrapped_stats(year: i32, state: State<DbState>) -> Result<WrappedStats, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (start_ts, end_ts) = year_range_unix(year);

    // Projects created in year (projects.created_at is TEXT datetime).
    let projects_created: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE created_at >= datetime(?1, 'unixepoch') AND created_at < datetime(?2, 'unixepoch')",
            params![start_ts, end_ts],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Total hours in DAW (auto sessions).
    let total_hours: f64 = conn
        .query_row(
            "SELECT COALESCE(
                 SUM(
                   COALESCE(
                     duration_seconds,
                     CAST(
                       (strftime('%s', COALESCE(ended_at, 'now')) - strftime('%s', started_at))
                       AS INTEGER
                     )
                   )
                 ),
                 0
               ) / 3600.0
             FROM sessions
             WHERE source = 'auto'
               AND started_at >= datetime(?1, 'unixepoch')
               AND started_at < datetime(?2, 'unixepoch')",
            params![start_ts, end_ts],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    let most_productive_month = query_most_productive_month(&conn, start_ts, end_ts)?;

    // Top plugins by usage across projects touched in the year (auto sessions).
    let top_plugins = query_top_items(
        &conn,
        "SELECT pp.name, COUNT(*) AS cnt
         FROM sessions s
         INNER JOIN project_plugins pp ON pp.project_id = s.project_id
         WHERE s.source = 'auto'
           AND s.started_at >= datetime(?1, 'unixepoch')
           AND s.started_at < datetime(?2, 'unixepoch')
         GROUP BY pp.name
         ORDER BY cnt DESC
         LIMIT ?3",
        start_ts,
        end_ts,
        5,
    )?;

    // Favorite BPM distribution (10 BPM buckets).
    let bpm_distribution = query_top_items(
        &conn,
        "SELECT printf('%d-%d', (CAST(COALESCE(p.bpm_auto, p.bpm) AS INT) / 10) * 10, ((CAST(COALESCE(p.bpm_auto, p.bpm) AS INT) / 10) * 10) + 9) AS bucket,
                COUNT(*) AS cnt
         FROM sessions s
         INNER JOIN projects p ON p.id = s.project_id
         WHERE s.source = 'auto'
           AND s.started_at >= datetime(?1, 'unixepoch')
           AND s.started_at < datetime(?2, 'unixepoch')
           AND COALESCE(p.bpm_auto, p.bpm) IS NOT NULL
         GROUP BY bucket
         ORDER BY cnt DESC
         LIMIT ?3",
        start_ts,
        end_ts,
        12,
    )?;

    // Top keys (prefer key_auto then musical_key).
    let top_keys = query_top_items(
        &conn,
        "SELECT COALESCE(NULLIF(p.key_auto, ''), NULLIF(p.musical_key, ''), 'Unknown') AS key,
                COUNT(*) AS cnt
         FROM sessions s
         INNER JOIN projects p ON p.id = s.project_id
         WHERE s.source = 'auto'
           AND s.started_at >= datetime(?1, 'unixepoch')
           AND s.started_at < datetime(?2, 'unixepoch')
         GROUP BY key
         ORDER BY cnt DESC
         LIMIT ?3",
        start_ts,
        end_ts,
        5,
    )?;

    // Top AMXD devices (by name) for projects touched in year.
    let top_amxd = query_top_items(
        &conn,
        "SELECT COALESCE(d.name, u.device_name) AS name,
                COUNT(*) AS cnt
         FROM sessions s
         INNER JOIN project_amxd_usage u ON u.project_id = s.project_id
         LEFT JOIN amxd_devices d ON d.id = u.device_id
         WHERE s.source = 'auto'
           AND s.started_at >= datetime(?1, 'unixepoch')
           AND s.started_at < datetime(?2, 'unixepoch')
         GROUP BY name
         ORDER BY cnt DESC
         LIMIT ?3",
        start_ts,
        end_ts,
        3,
    )?;

    // Projects done in year (updated_at TEXT datetime).
    let projects_done: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM projects
             WHERE LOWER(status) = 'done'
               AND updated_at >= datetime(?1, 'unixepoch')
               AND updated_at < datetime(?2, 'unixepoch')",
            params![start_ts, end_ts],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    Ok(WrappedStats {
        year,
        projects_created,
        total_hours,
        most_productive_month,
        top_plugins,
        top_keys,
        top_amxd,
        bpm_distribution,
        projects_done,
    })
}

