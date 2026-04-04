use reqwest::blocking::{Client, RequestBuilder};
use serde_json::Value;
use std::time::Duration;
use std::thread;
use super::SupabaseClient;

/// Get a shared HTTP client configured with project rules.
fn get_http_client() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap_or_else(|_| Client::new())
}

/// Helper to execute a request with retries.
fn send_with_retry(builder: RequestBuilder) -> Result<reqwest::blocking::Response, String> {
    let mut last_error = String::new();
    let mut delay = Duration::from_millis(500);

    for attempt in 1..=3 {
        // We need to clone the builder because send() consumes it.
        // reqwest RequestBuilder doesn't implement Clone easily, so we usually rebuild or use a factory.
        // For simplicity in this blocking context, we'll recreate the request or accept the risk.
        // Actually, let's use a closure or just try-catch the send.
        
        let req = builder.try_clone().ok_or("Request is not cloneable")?;
        match req.send() {
            Ok(resp) => {
                let status = resp.status();
                if status.is_success() {
                    return Ok(resp);
                }
                
                last_error = format!("Status {}: {}", status, resp.text().unwrap_or_default());
                
                // Only retry on server errors (5xx) or rate limits (429)
                if !status.is_server_error() && status.as_u16() != 429 {
                    return Err(last_error);
                }
            }
            Err(e) => {
                last_error = e.to_string();
            }
        }

        if attempt < 3 {
            log::warn!("Request failed (attempt {}): {}. Retrying in {:?}...", attempt, last_error, delay);
            thread::sleep(delay);
            delay *= 2; // Exponential backoff
        }
    }

    Err(format!("Request failed after 3 attempts: {}", last_error))
}

/// Generic GET request to Supabase REST API.
pub fn get(
    client: &SupabaseClient,
    table: &str,
    query_params: &str,
) -> Result<Vec<Value>, String> {
    let http = get_http_client();
    let url = format!("{}?{}", client.rest_url(table), query_params);

    let mut req = http.get(&url)
        .header("apikey", &client.anon_key);

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = send_with_retry(req)?;
    resp.json::<Vec<Value>>()
        .map_err(|e| format!("Failed to parse GET {} response: {}", table, e))
}

/// Upsert (insert or update) a record via POST with Prefer: resolution=merge-duplicates.
pub fn upsert(
    client: &SupabaseClient,
    table: &str,
    body: &Value,
) -> Result<Value, String> {
    let http = get_http_client();
    let url = client.rest_url(table);

    let mut req = http.post(&url)
        .header("apikey", &client.anon_key)
        .header("Content-Type", "application/json")
        .header("Prefer", "return=representation,resolution=merge-duplicates");

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = send_with_retry(req.json(body))?;
    let results: Vec<Value> = resp.json()
        .map_err(|e| format!("Failed to parse UPSERT {} response: {}", table, e))?;

    results.into_iter().next()
        .ok_or_else(|| format!("UPSERT {} returned empty response", table))
}

/// Insert a single record via POST (no upsert).
pub fn insert(
    client: &SupabaseClient,
    table: &str,
    body: &Value,
) -> Result<Value, String> {
    let http = get_http_client();
    let url = client.rest_url(table);

    let mut req = http.post(&url)
        .header("apikey", &client.anon_key)
        .header("Content-Type", "application/json")
        .header("Prefer", "return=representation");

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = send_with_retry(req.json(body))?;
    let results: Vec<Value> = resp.json()
        .map_err(|e| format!("Failed to parse INSERT {} response: {}", table, e))?;

    results.into_iter().next()
        .ok_or_else(|| format!("INSERT {} returned empty response", table))
}

/// Update a record via PATCH.
pub fn update(
    client: &SupabaseClient,
    table: &str,
    remote_id: i64,
    body: &Value,
) -> Result<Value, String> {
    let http = get_http_client();
    let url = format!("{}?id=eq.{}", client.rest_url(table), remote_id);

    let mut req = http.patch(&url)
        .header("apikey", &client.anon_key)
        .header("Content-Type", "application/json")
        .header("Prefer", "return=representation");

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = send_with_retry(req.json(body))?;
    let results: Vec<Value> = resp.json()
        .map_err(|e| format!("Failed to parse UPDATE {} response: {}", table, e))?;

    results.into_iter().next()
        .ok_or_else(|| format!("UPDATE {} returned empty response", table))
}

/// Delete a record via DELETE.
pub fn delete(
    client: &SupabaseClient,
    table: &str,
    remote_id: i64,
) -> Result<(), String> {
    let http = get_http_client();
    let url = format!("{}?id=eq.{}", client.rest_url(table), remote_id);

    let mut req = http.delete(&url)
        .header("apikey", &client.anon_key);

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    send_with_retry(req)?;
    Ok(())
}
