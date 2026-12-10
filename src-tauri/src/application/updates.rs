use std::{cmp::Ordering, time::Duration};

use chrono::DateTime;
use futures_util::StreamExt;
use reqwest::{Client, StatusCode, Url, header, redirect::Policy};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const RELEASES_API: &str = "https://api.github.com/repos/fluffymarcel/FluffyTarrot/releases";
const RELEASE_TAG_URL: &str = "https://github.com/fluffymarcel/FluffyTarrot/releases/tag/";
const TIMEOUT: Duration = Duration::from_secs(8);
const PAGE_SIZE: usize = 50;
const MAX_PAGES: u32 = 20;
const MAX_PAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_NOTES_CHARS: usize = 32_000;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateError {
    Offline,
    Timeout,
    RateLimited,
    Http,
    InvalidMetadata,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    current_version: String,
    result: UpdateResult,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum UpdateResult {
    Current,
    NoReleases,
    Available { release: Release },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    #[serde(skip)]
    version: Version,
    version_label: String,
    published_at: i64,
    notes: String,
    url: String,
}

#[derive(Deserialize)]
struct ReleaseFlags {
    draft: bool,
    prerelease: bool,
}

#[derive(Deserialize)]
struct StableMetadata {
    tag_name: String,
    published_at: String,
    html_url: String,
    body: Option<String>,
}

fn parse_tag(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix(['v', 'V']).unwrap_or(tag)).ok()
}

fn parse_release(row: Value) -> Result<Option<Release>, UpdateError> {
    let flags = ReleaseFlags::deserialize(&row).map_err(|_| UpdateError::InvalidMetadata)?;
    if flags.draft || flags.prerelease {
        return Ok(None);
    }
    let metadata: StableMetadata =
        serde_json::from_value(row).map_err(|_| UpdateError::InvalidMetadata)?;
    let version = parse_tag(&metadata.tag_name).ok_or(UpdateError::InvalidMetadata)?;
    if !version.pre.is_empty() {
        return Ok(None);
    }
    let published_at = DateTime::parse_from_rfc3339(&metadata.published_at)
        .map_err(|_| UpdateError::InvalidMetadata)?
        .timestamp_millis();
    let expected_url = format!("{RELEASE_TAG_URL}{}", metadata.tag_name);
    let published_url = Url::parse(&metadata.html_url).map_err(|_| UpdateError::InvalidMetadata)?;
    // Build metadata uses ASCII plus signs, which may be escaped in a release URL.
    if published_url
        .as_str()
        .replace("%2B", "+")
        .replace("%2b", "+")
        != expected_url
    {
        return Err(UpdateError::InvalidMetadata);
    }
    let notes = metadata.body.unwrap_or_default();
    let mut chars = notes.trim().chars();
    let mut display_notes: String = chars.by_ref().take(MAX_NOTES_CHARS).collect();
    if chars.next().is_some() {
        display_notes.push('…');
    }
    Ok(Some(Release {
        version_label: version.to_string(),
        version,
        published_at,
        notes: display_notes,
        url: expected_url,
    }))
}

#[derive(Default)]
struct ReleaseSelection {
    highest: Option<Release>,
    malformed: bool,
}

impl ReleaseSelection {
    fn consider(&mut self, rows: Vec<Value>) {
        for row in rows {
            match parse_release(row) {
                Ok(Some(release)) => {
                    if self.highest.as_ref().is_none_or(|highest| {
                        release
                            .version
                            .cmp_precedence(&highest.version)
                            .then_with(|| release.published_at.cmp(&highest.published_at))
                            == Ordering::Greater
                    }) {
                        self.highest = Some(release);
                    }
                }
                Ok(None) => {}
                Err(_) => self.malformed = true,
            }
        }
    }

    fn finish(self, current: &Version) -> Result<UpdateResult, UpdateError> {
        match self.highest {
            Some(release) if release.version.cmp_precedence(current) == Ordering::Greater => {
                Ok(UpdateResult::Available { release })
            }
            Some(_) => Ok(UpdateResult::Current),
            None if self.malformed => Err(UpdateError::InvalidMetadata),
            None => Ok(UpdateResult::NoReleases),
        }
    }
}

fn transport_error(error: reqwest::Error) -> UpdateError {
    if error.is_timeout() {
        UpdateError::Timeout
    } else {
        UpdateError::Offline
    }
}

async fn response_bytes(response: reqwest::Response) -> Result<Vec<u8>, UpdateError> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_PAGE_BYTES as u64)
    {
        return Err(UpdateError::InvalidMetadata);
    }
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(transport_error)?;
        if chunk.len() > MAX_PAGE_BYTES - bytes.len() {
            return Err(UpdateError::InvalidMetadata);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn find_update(current: &Version) -> Result<UpdateResult, UpdateError> {
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(TIMEOUT)
        .redirect(Policy::none())
        .no_proxy()
        .user_agent("FluffyTarrot")
        .build()
        .map_err(|_| UpdateError::Http)?;
    let mut selection = ReleaseSelection::default();
    for page in 1..=MAX_PAGES {
        let response = client
            .get(format!("{RELEASES_API}?per_page={PAGE_SIZE}&page={page}"))
            .header(header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
            .map_err(transport_error)?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::TOO_MANY_REQUESTS => return Err(UpdateError::RateLimited),
            StatusCode::FORBIDDEN => {
                if response.headers().contains_key(header::RETRY_AFTER)
                    || response
                        .headers()
                        .get("x-ratelimit-remaining")
                        .is_some_and(|value| value == "0")
                {
                    return Err(UpdateError::RateLimited);
                }
                let body = response_bytes(response).await?;
                let message = serde_json::from_slice::<Value>(&body)
                    .ok()
                    .and_then(|json| json["message"].as_str().map(str::to_ascii_lowercase));
                return Err(
                    if message.is_some_and(|message| message.contains("rate limit")) {
                        UpdateError::RateLimited
                    } else {
                        UpdateError::Http
                    },
                );
            }
            _ => return Err(UpdateError::Http),
        }
        let next = response
            .headers()
            .get(header::LINK)
            .and_then(|link| link.to_str().ok())
            .is_some_and(|links| links.split(',').any(|part| part.contains("rel=\"next\"")));
        let rows: Vec<Value> = serde_json::from_slice(&response_bytes(response).await?)
            .map_err(|_| UpdateError::InvalidMetadata)?;
        if rows.len() > PAGE_SIZE {
            return Err(UpdateError::InvalidMetadata);
        }
        selection.consider(rows);
        if !next {
            return selection.finish(current);
        }
    }
    Err(UpdateError::InvalidMetadata)
}

#[tauri::command]
pub fn get_application_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub async fn check_for_updates(app: tauri::AppHandle) -> Result<UpdateCheck, UpdateError> {
    let current = &app.package_info().version;
    let result = tokio::time::timeout(TIMEOUT, find_update(current))
        .await
        .map_err(|_| UpdateError::Timeout)??;
    Ok(UpdateCheck {
        current_version: current.to_string(),
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(tag: &str) -> Value {
        json!({
            "tag_name": tag, "draft": false, "prerelease": false,
            "published_at": "2026-01-01T12:00:00Z",
            "html_url": format!("{RELEASE_TAG_URL}{tag}"),
            "body": "<script>plain text</script>",
        })
    }

    #[test]
    fn selects_highest_stable_release_across_pages() {
        let mut selection = ReleaseSelection::default();
        let mut draft = release("v4.0.0");
        draft["draft"] = json!(true);
        let mut prerelease = release("v3.0.0");
        prerelease["prerelease"] = json!(true);
        selection.consider(vec![release("v1.9.0"), draft, prerelease]);
        selection.consider(vec![
            release("2.0.0-beta.2"),
            release("1.10.0"),
            json!(null),
        ]);
        let checked = selection.finish(&Version::parse("1.5.0").unwrap()).unwrap();
        let UpdateResult::Available { release } = checked else {
            panic!("Expected an update");
        };
        assert_eq!(release.version_label, "1.10.0");
        assert_eq!(release.notes, "<script>plain text</script>");
    }

    #[test]
    fn compares_precedence_without_build_metadata() {
        let mut selection = ReleaseSelection::default();
        selection.consider(vec![release("v2.0.0+build.12")]);
        assert!(matches!(
            selection.finish(&Version::parse("2.0.0+build.1").unwrap()),
            Ok(UpdateResult::Current)
        ));
        let mut selection = ReleaseSelection::default();
        selection.consider(vec![release("v2.0.0")]);
        assert!(matches!(
            selection.finish(&Version::parse("2.0.0-rc.1").unwrap()),
            Ok(UpdateResult::Available { .. })
        ));
    }

    #[test]
    fn distinguishes_empty_from_invalid_metadata() {
        let current = Version::parse("1.0.0").unwrap();
        let mut empty = ReleaseSelection::default();
        empty.consider(vec![json!({ "draft": true, "prerelease": false })]);
        assert!(matches!(
            empty.finish(&current),
            Ok(UpdateResult::NoReleases)
        ));
        let mut invalid = ReleaseSelection::default();
        let mut wrong_url = release("v3.0.0");
        wrong_url["html_url"] =
            json!("https://github.com/lookalike/FluffyTarrot/releases/tag/v3.0.0");
        let mut wrong_date = release("v4.0.0");
        wrong_date["published_at"] = json!("2026-02-30T00:00:00Z");
        invalid.consider(vec![release("v03.0.0"), wrong_url, wrong_date]);
        assert!(matches!(
            invalid.finish(&current),
            Err(UpdateError::InvalidMetadata)
        ));
    }
}
