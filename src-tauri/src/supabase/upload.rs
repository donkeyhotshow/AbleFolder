use reqwest::blocking::{Client, RequestBuilder};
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
        let req = builder.try_clone().ok_or("Request is not cloneable")?;
        match req.send() {
            Ok(resp) => {
                let status = resp.status();
                if status.is_success() {
                    return Ok(resp);
                }
                last_error = format!("Status {}: {}", status, resp.text().unwrap_or_default());
                if !status.is_server_error() && status.as_u16() != 429 {
                    return Err(last_error);
                }
            }
            Err(e) => {
                last_error = e.to_string();
            }
        }
        if attempt < 3 {
            log::warn!("Upload request failed (attempt {}): {}. Retrying...", attempt, last_error);
            thread::sleep(delay);
            delay *= 2;
        }
    }
    Err(format!("Upload request failed after 3 attempts: {}", last_error))
}

/// Upload a file to Supabase Storage.
pub fn upload_file(
    client: &SupabaseClient,
    bucket: &str,
    path: &str,
    data: Vec<u8>,
    content_type: &str,
) -> Result<String, String> {
    let http = get_http_client();
    let url = client.storage_url(&format!("/object/{}/{}", bucket, path));

    let mut req = http.post(&url)
        .header("apikey", &client.anon_key)
        .header("Content-Type", content_type)
        .header("x-upsert", "true"); // Overwrite if exists

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    send_with_retry(req.body(data))
        .map_err(|e| format!("Upload to {}/{} failed: {}", bucket, path, e))?;

    // Return the public URL
    let public_url = client.storage_url(&format!("/object/public/{}/{}", bucket, path));
    Ok(public_url)
}

/// Delete a file from Supabase Storage.
#[allow(dead_code)]
pub fn delete_file(
    client: &SupabaseClient,
    bucket: &str,
    path: &str,
) -> Result<(), String> {
    let http = get_http_client();
    let url = client.storage_url(&format!("/object/{}/{}", bucket, path));

    let mut req = http.delete(&url)
        .header("apikey", &client.anon_key);

    if let Some(ref token) = client.access_token {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    send_with_retry(req)
        .map_err(|e| format!("Delete from {}/{} failed: {}", bucket, path, e))?;

    Ok(())
}
