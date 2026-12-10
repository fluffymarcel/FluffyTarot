use std::time::Duration;

use chrono::DateTime;
use futures_util::StreamExt;
use reqwest::{Client, Response, StatusCode, Url, header, redirect::Policy};
use semver::Version;
use serde::{Deserialize, Serialize};

const REPOSITORY: &str = "https://github.com/fluffymarcel/FluffyTarrot";
const MANIFEST_NAME: &str = "FluffyTarrot-release-manifest.json";
const RELEASE_TAG_URL: &str = "https://github.com/fluffymarcel/FluffyTarrot/releases/tag/";
const RELEASE_DOWNLOAD_PATH: &str = "/fluffymarcel/FluffyTarrot/releases/download/";
const TIMEOUT: Duration = Duration::from_secs(8);
const MAX_REDIRECTS: usize = 4;
const MAX_MANIFEST_BYTES: usize = 256 * 1024;
const MAX_NOTES_CHARS: usize = 32_000;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    Offline,
    Timeout,
    RateLimited,
    Http,
    ManifestMissing,
    InvalidMetadata,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateError {
    kind: ErrorKind,
    retry_at: Option<i64>,
}

impl From<ErrorKind> for UpdateError {
    fn from(kind: ErrorKind) -> Self {
        Self {
            kind,
            retry_at: None,
        }
    }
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
    version_label: String,
    published_at: Option<i64>,
    notes: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    version: String,
    schema_version: Option<u32>,
    built_at: Option<String>,
    notes: Option<String>,
    release_url: Option<String>,
}

fn allowed_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}

fn tagged_version(tag: &str) -> Result<Version, ErrorKind> {
    Version::parse(tag.strip_prefix(['v', 'V']).unwrap_or(tag))
        .map_err(|_| ErrorKind::InvalidMetadata)
}

fn download_tag(url: &Url) -> Result<String, ErrorKind> {
    let suffix = format!("/{MANIFEST_NAME}");
    let tag = url
        .path()
        .strip_prefix(RELEASE_DOWNLOAD_PATH)
        .and_then(|path| path.strip_suffix(&suffix))
        .ok_or(ErrorKind::Http)?
        .replace("%2B", "+")
        .replace("%2b", "+");
    tagged_version(&tag)?;
    Ok(tag)
}

fn parse_manifest(
    bytes: &[u8],
    current: &Version,
    download_tag: Option<&str>,
) -> Result<UpdateResult, ErrorKind> {
    let manifest: Manifest =
        serde_json::from_slice(bytes).map_err(|_| ErrorKind::InvalidMetadata)?;
    let version = tagged_version(&manifest.version)?;
    if !version.pre.is_empty() {
        return Ok(UpdateResult::NoReleases);
    }
    let canonical_tag = format!("v{version}");
    let mut url = format!(
        "{RELEASE_TAG_URL}{}",
        download_tag.unwrap_or(&canonical_tag)
    );
    if let Some(tag) = download_tag {
        if tagged_version(tag)? != version {
            return Err(ErrorKind::InvalidMetadata);
        }
    }
    let (published_at, notes) = match (
        manifest.schema_version,
        manifest.built_at,
        manifest.notes,
        manifest.release_url,
    ) {
        (None, None, None, None) => (None, String::new()),
        (Some(1), Some(built_at), Some(notes), Some(release_url)) => {
            let official = release_url.replace("%2B", "+").replace("%2b", "+");
            let tag = official
                .strip_prefix(RELEASE_TAG_URL)
                .ok_or(ErrorKind::InvalidMetadata)?;
            if tagged_version(tag)? != version || download_tag.is_some_and(|actual| actual != tag) {
                return Err(ErrorKind::InvalidMetadata);
            }
            url = official;
            let built_at = DateTime::parse_from_rfc3339(&built_at)
                .map_err(|_| ErrorKind::InvalidMetadata)?
                .timestamp_millis();
            if built_at <= 0 || notes.trim().is_empty() || notes.chars().count() > MAX_NOTES_CHARS {
                return Err(ErrorKind::InvalidMetadata);
            }
            (Some(built_at), notes)
        }
        _ => return Err(ErrorKind::InvalidMetadata),
    };
    if !version.cmp_precedence(current).is_gt() {
        return Ok(UpdateResult::Current);
    }
    Ok(UpdateResult::Available {
        release: Release {
            version_label: version.to_string(),
            published_at,
            notes,
            url,
        },
    })
}

fn response_error(status: StatusCode, headers: &header::HeaderMap, now: i64) -> UpdateError {
    let value = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    let retry_after = value("retry-after").and_then(|raw| {
        raw.parse::<u32>()
            .map(|seconds| now + i64::from(seconds) * 1000)
            .ok()
            .or_else(|| {
                DateTime::parse_from_rfc2822(raw)
                    .ok()
                    .map(|at| at.timestamp_millis())
            })
    });
    let exhausted = value("x-ratelimit-remaining") == Some("0");
    let reset = (exhausted
        || matches!(
            status,
            StatusCode::TOO_MANY_REQUESTS | StatusCode::FORBIDDEN
        ))
    .then(|| {
        value("x-ratelimit-reset")?
            .parse::<i64>()
            .ok()?
            .checked_mul(1000)
    })
    .flatten();
    let limited = status == StatusCode::TOO_MANY_REQUESTS
        || status == StatusCode::FORBIDDEN
            && (exhausted || retry_after.is_some() || reset.is_some());
    let retry_at = retry_after
        .into_iter()
        .chain(reset)
        .filter(|&at| at > now && at <= 8_640_000_000_000_000)
        .max();
    let kind = match status {
        StatusCode::NOT_FOUND | StatusCode::GONE => ErrorKind::ManifestMissing,
        _ if limited => ErrorKind::RateLimited,
        _ => ErrorKind::Http,
    };
    UpdateError {
        kind,
        retry_at: retry_at.or_else(|| limited.then_some(now + 60_000)),
    }
}

fn transport_error(error: reqwest::Error) -> UpdateError {
    if error.is_timeout() {
        ErrorKind::Timeout
    } else {
        ErrorKind::Offline
    }
    .into()
}

async fn response_bytes(response: Response) -> Result<Vec<u8>, UpdateError> {
    if response
        .content_length()
        .is_some_and(|size| size > MAX_MANIFEST_BYTES as u64)
    {
        return Err(ErrorKind::InvalidMetadata.into());
    }
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(transport_error)?;
        if chunk.len() > MAX_MANIFEST_BYTES - bytes.len() {
            return Err(ErrorKind::InvalidMetadata.into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn find_update(current: &Version) -> Result<UpdateResult, UpdateError> {
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(TIMEOUT)
        .https_only(true)
        .redirect(Policy::none())
        .user_agent("FluffyTarrot")
        .build()
        .map_err(|_| ErrorKind::Http)?;
    let mut url = Url::parse(&format!(
        "{REPOSITORY}/releases/latest/download/{MANIFEST_NAME}"
    ))
    .map_err(|_| ErrorKind::Http)?;
    let mut tag = None;
    for _ in 0..=MAX_REDIRECTS {
        let response = client
            .get(url.clone())
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status();
        if status == StatusCode::OK {
            return Ok(parse_manifest(
                &response_bytes(response).await?,
                current,
                tag.as_deref(),
            )?);
        }
        if !status.is_redirection() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            return Err(response_error(status, response.headers(), now));
        }
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(ErrorKind::Http)?;
        url = url.join(location).map_err(|_| ErrorKind::Http)?;
        if !allowed_url(&url) {
            return Err(ErrorKind::Http.into());
        }
        if url.host_str() == Some("github.com") {
            tag = Some(download_tag(&url)?);
        }
    }
    Err(ErrorKind::Http.into())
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
        .map_err(|_| ErrorKind::Timeout)??;
    Ok(UpdateCheck {
        current_version: current.to_string(),
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_manifest_detects_current_preview() {
        let manifest = br#"{"version":"0.1.0","packages":[{"format":"windows-zip"}]}"#;
        let installed = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        assert!(matches!(
            parse_manifest(manifest, &installed, Some("v0.1.0")),
            Ok(UpdateResult::Current)
        ));
    }

    #[test]
    fn stable_semver_and_plain_text_notes() {
        let manifest = json!({
            "schemaVersion": 1, "version": "0.10.0", "builtAt": "2026-12-10T12:00:00Z",
            "notes": "<b>Plain text</b>", "releaseUrl": format!("{RELEASE_TAG_URL}v0.10.0"),
        })
        .to_string();
        let version = Version::parse("0.9.0").unwrap();
        let UpdateResult::Available { release } =
            parse_manifest(manifest.as_bytes(), &version, Some("v0.10.0")).unwrap()
        else {
            panic!()
        };
        assert_eq!(release.notes, "<b>Plain text</b>");
        assert!(release.published_at.is_some());
        assert!(parse_manifest(manifest.as_bytes(), &version, Some("v0.11.0")).is_err());
        assert!(matches!(
            parse_manifest(br#"{"version":"1.0.0-rc.1"}"#, &version, None),
            Ok(UpdateResult::NoReleases)
        ));
        assert!(
            parse_manifest(br#"{"version":"1.0.0","schemaVersion":1}"#, &version, None).is_err()
        );
    }

    #[test]
    fn rejects_unexpected_redirect_targets() {
        for invalid in [
            "http://github.com",
            "https://github.com.evil.example",
            "https://github.com:444",
            "https://name@github.com",
        ] {
            assert!(!allowed_url(&Url::parse(invalid).unwrap()));
        }
        assert!(allowed_url(
            &Url::parse("https://release-assets.githubusercontent.com/asset").unwrap()
        ));
        assert!(download_tag(&Url::parse("https://github.com/another/project").unwrap()).is_err());
    }

    #[test]
    fn respects_retry_after_and_rate_reset() {
        let mut headers = header::HeaderMap::new();
        headers.insert(header::RETRY_AFTER, "120".parse().unwrap());
        headers.insert("x-ratelimit-reset", "200".parse().unwrap());
        assert_eq!(
            response_error(StatusCode::TOO_MANY_REQUESTS, &headers, 1_000).retry_at,
            Some(200_000)
        );
        headers.insert(
            header::RETRY_AFTER,
            "Wed, 21 Oct 2015 07:28:00 GMT".parse().unwrap(),
        );
        assert!(
            response_error(StatusCode::SERVICE_UNAVAILABLE, &headers, 1_000)
                .retry_at
                .unwrap()
                > 200_000
        );
        headers.remove(header::RETRY_AFTER);
        assert_eq!(
            response_error(StatusCode::FORBIDDEN, &headers, 1_000).retry_at,
            Some(200_000)
        );
    }

    #[tokio::test]
    #[ignore = "requires the public GitHub release asset"]
    async fn published_latest_manifest_matches_installed_version() {
        let installed = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        assert!(matches!(
            tokio::time::timeout(TIMEOUT, find_update(&installed))
                .await
                .unwrap(),
            Ok(UpdateResult::Current)
        ));
    }
}
