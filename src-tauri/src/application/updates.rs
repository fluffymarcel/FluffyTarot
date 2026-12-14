use std::{cmp::Ordering, collections::HashSet, time::Duration};

use chrono::DateTime;
use futures_util::StreamExt;
use reqwest::{Client, Response, StatusCode, Url, header, redirect::Policy};
use semver::Version;
use serde::{Deserialize, Serialize};

const REPOSITORY_PATH: &str = "/fluffymarcel/FluffyTarot";
const LEGACY_PATH: &str = "/fluffymarcel/FluffyTarrot";
const REPOSITORY: &str = "https://github.com/fluffymarcel/FluffyTarot";
const MANIFEST_NAME: &str = "FluffyTarrot-release-manifest.json";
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
    UnsafeRedirect,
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
    current: ApplicationBuild,
    result: UpdateResult,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationBuild {
    version: String,
    identity: Option<BuildIdentity>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum UpdateResult {
    Current,
    NoReleases,
    UnverifiedBuild,
    Available { release: Release },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    version_label: String,
    published_at: Option<i64>,
    notes: String,
    url: String,
    build: Option<BuildIdentity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildIdentity {
    source_commit: String,
    build_id: String,
    built_at: String,
}

impl BuildIdentity {
    fn new(source_commit: &str, build_id: &str, built_at: &str) -> Result<Self, ErrorKind> {
        if !valid_digest(source_commit, 40) || !valid_token(build_id, 80) {
            return Err(ErrorKind::InvalidMetadata);
        }
        timestamp(built_at)?;
        Ok(Self {
            source_commit: source_commit.to_owned(),
            build_id: build_id.to_owned(),
            built_at: built_at.to_owned(),
        })
    }
}

fn embedded_build() -> Option<BuildIdentity> {
    let marker = option_env!("FLUFFYTARROT_RELEASE_BUILD")?;
    let ["FluffyTarrotBuildV1", commit, id, built_at, ""] =
        marker.split('|').collect::<Vec<_>>()[..]
    else {
        return None;
    };
    BuildIdentity::new(commit, id, built_at).ok()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    version: String,
    schema_version: Option<u32>,
    built_at: Option<String>,
    source_commit: Option<String>,
    build_id: Option<String>,
    notes: Option<String>,
    release_url: Option<String>,
    #[serde(default)]
    packages: Vec<Package>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    file: String,
    format: String,
    platform: String,
    version: String,
    bytes: u64,
    sha256: String,
    download_url: Option<String>,
}

fn valid_token(value: &str, limit: usize) -> bool {
    !value.is_empty()
        && value.len() <= limit
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn valid_digest(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn timestamp(value: &str) -> Result<i64, ErrorKind> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.timestamp_millis())
        .filter(|value| *value > 0)
        .ok_or(ErrorKind::InvalidMetadata)
}

fn tagged_version(tag: &str) -> Result<Version, ErrorKind> {
    Version::parse(tag.strip_prefix(['v', 'V']).unwrap_or(tag))
        .map_err(|_| ErrorKind::InvalidMetadata)
}

fn plain_tag(tag: &str) -> String {
    tag.replace("%2B", "+").replace("%2b", "+")
}

fn https_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}

fn github_path(url: &Url) -> Option<(bool, &str)> {
    if !https_url(url) || url.host_str() != Some("github.com") || url.query().is_some() {
        return None;
    }
    url.path()
        .strip_prefix(REPOSITORY_PATH)
        .map(|path| (true, path))
        .or_else(|| {
            url.path()
                .strip_prefix(LEGACY_PATH)
                .map(|path| (false, path))
        })
}

fn github_manifest(url: &Url) -> Option<(bool, Option<String>)> {
    let (canonical, path) = github_path(url)?;
    let suffix = format!("/{MANIFEST_NAME}");
    let path = path.strip_suffix(&suffix)?;
    if path == "/releases/latest/download" {
        return Some((canonical, None));
    }
    let tag = plain_tag(path.strip_prefix("/releases/download/")?);
    tagged_version(&tag).ok()?;
    Some((canonical, Some(tag)))
}

fn redirect_target(from: &Url, location: &str) -> Result<Url, ErrorKind> {
    let target = from.join(location).map_err(|_| ErrorKind::UnsafeRedirect)?;
    let (canonical, tag) = github_manifest(from).ok_or(ErrorKind::UnsafeRedirect)?;
    if let Some((next_canonical, next_tag)) = github_manifest(&target) {
        // Accept latest -> version and the old repository spelling -> canonical.
        if next_canonical && (tag.is_none() && next_tag.is_some() || !canonical && tag == next_tag)
        {
            return Ok(target);
        }
    } else if canonical && tag.is_some() && https_url(&target) {
        // GitHub's signed CDN URLs are only valid as the terminal hop from a
        // versioned manifest URL and must belong to this repository's asset path.
        let path = target.path();
        match target.host_str() {
            Some("release-assets.githubusercontent.com")
                if path.starts_with("/github-production-release-asset/1485437306/") =>
            {
                return Ok(target);
            }
            Some("objects.githubusercontent.com")
                if path.starts_with("/github-production-release-asset-2e65be/1485437306/") =>
            {
                return Ok(target);
            }
            _ => {}
        }
    }
    Err(ErrorKind::UnsafeRedirect)
}

fn validate_packages(packages: &[Package], version: &Version, tag: &str) -> Result<(), ErrorKind> {
    let mut formats = HashSet::new();
    let mut files = HashSet::new();
    for package in packages {
        let (platform, extension) = match package.format.as_str() {
            "windows-zip" => ("windows-x64", ".zip"),
            "appimage" => ("linux-x86_64", ".AppImage"),
            "deb" => ("linux-x86_64", ".deb"),
            "rpm" => ("linux-x86_64", ".rpm"),
            "pacman" => ("linux-x86_64", ".pkg.tar.zst"),
            _ => return Err(ErrorKind::InvalidMetadata),
        };
        if package.platform != platform
            || !package.file.ends_with(extension)
            || !valid_token(&package.file, 180)
            || !valid_digest(&package.sha256, 64)
            || package.bytes == 0
            || &tagged_version(&package.version)? != version
            || !formats.insert(&package.format)
            || !files.insert(&package.file)
        {
            return Err(ErrorKind::InvalidMetadata);
        }
        if let Some(download) = &package.download_url {
            let url = Url::parse(download).map_err(|_| ErrorKind::InvalidMetadata)?;
            let official = format!("/releases/download/{tag}/{}", package.file);
            if !github_path(&url).is_some_and(|(_, path)| plain_tag(path) == official) {
                return Err(ErrorKind::InvalidMetadata);
            }
        }
    }
    Ok(())
}

fn parse_manifest(
    bytes: &[u8],
    current: &Version,
    installed_build: Option<&BuildIdentity>,
    download_tag: &str,
    platform: &str,
) -> Result<UpdateResult, ErrorKind> {
    let manifest: Manifest =
        serde_json::from_slice(bytes).map_err(|_| ErrorKind::InvalidMetadata)?;
    let version = tagged_version(&manifest.version)?;
    if tagged_version(download_tag)? != version {
        return Err(ErrorKind::InvalidMetadata);
    }
    if !version.pre.is_empty() {
        return Ok(UpdateResult::NoReleases);
    }
    if let Some(release) = &manifest.release_url {
        let url = Url::parse(release).map_err(|_| ErrorKind::InvalidMetadata)?;
        if !github_path(&url)
            .is_some_and(|(_, path)| plain_tag(path) == format!("/releases/tag/{download_tag}"))
        {
            return Err(ErrorKind::InvalidMetadata);
        }
    }
    let published_at = manifest.built_at.as_deref().map(timestamp).transpose()?;
    let notes = manifest.notes.unwrap_or_default();
    if notes.chars().count() > MAX_NOTES_CHARS
        || !matches!(manifest.schema_version, None | Some(1))
        || manifest.schema_version == Some(1)
            && (published_at.is_none()
                || notes.trim().is_empty()
                || manifest.release_url.is_none()
                || manifest.packages.is_empty())
        || manifest
            .source_commit
            .as_deref()
            .is_some_and(|value| !valid_digest(value, 40))
    {
        return Err(ErrorKind::InvalidMetadata);
    }
    validate_packages(&manifest.packages, &version, download_tag)?;
    let build = manifest
        .build_id
        .as_deref()
        .map(|id| {
            BuildIdentity::new(
                manifest
                    .source_commit
                    .as_deref()
                    .ok_or(ErrorKind::InvalidMetadata)?,
                id,
                manifest
                    .built_at
                    .as_deref()
                    .ok_or(ErrorKind::InvalidMetadata)?,
            )
        })
        .transpose()?;
    match version.cmp_precedence(current) {
        Ordering::Less => return Ok(UpdateResult::Current),
        Ordering::Equal => {
            let (Some(candidate), Some(installed)) = (&build, installed_build) else {
                return Ok(UpdateResult::UnverifiedBuild);
            };
            if candidate.build_id == installed.build_id {
                if candidate != installed {
                    return Err(ErrorKind::InvalidMetadata);
                }
                return Ok(UpdateResult::Current);
            }
            if timestamp(&candidate.built_at)? <= timestamp(&installed.built_at)?
                || !manifest
                    .packages
                    .iter()
                    .any(|package| package.platform == platform)
            {
                return Ok(UpdateResult::Current);
            }
        }
        Ordering::Greater => {}
    }
    Ok(UpdateResult::Available {
        release: Release {
            version_label: version.to_string(),
            published_at,
            notes,
            url: format!("{REPOSITORY}/releases/tag/{download_tag}"),
            build,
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

async fn find_update(
    current: &Version,
    installed: Option<&BuildIdentity>,
) -> Result<UpdateResult, UpdateError> {
    // Keep reqwest's system-proxy support enabled.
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
            .header(header::CACHE_CONTROL, "no-cache")
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status();
        if status == StatusCode::OK {
            let tag = tag.as_deref().ok_or(ErrorKind::InvalidMetadata)?;
            let platform = if cfg!(windows) {
                "windows-x64"
            } else {
                "linux-x86_64"
            };
            return Ok(parse_manifest(
                &response_bytes(response).await?,
                current,
                installed,
                tag,
                platform,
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
            .ok_or(ErrorKind::UnsafeRedirect)?;
        url = redirect_target(&url, location)?;
        if let Some((_, target_tag)) = github_manifest(&url) {
            tag = target_tag;
        }
    }
    Err(ErrorKind::UnsafeRedirect.into())
}

#[tauri::command]
pub fn get_application_build(app: tauri::AppHandle) -> ApplicationBuild {
    ApplicationBuild {
        version: app.package_info().version.to_string(),
        identity: embedded_build(),
    }
}

#[tauri::command]
pub async fn check_for_updates(app: tauri::AppHandle) -> Result<UpdateCheck, UpdateError> {
    let current = get_application_build(app.clone());
    let result = tokio::time::timeout(
        TIMEOUT,
        find_update(&app.package_info().version, current.identity.as_ref()),
    )
    .await
    .map_err(|_| ErrorKind::Timeout)??;
    Ok(UpdateCheck { current, result })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const SOURCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const INSTALLED_TIME: &str = "2026-12-10T12:00:00Z";

    fn manifest() -> Value {
        json!({
            "schemaVersion": 1, "version": "0.1.1", "sourceCommit": SOURCE,
            "builtAt": "2026-12-11T12:00:00Z", "buildId": "published-2",
            "notes": "<b>Plain text</b>", "releaseUrl": format!("{REPOSITORY}/releases/tag/v0.1.1"),
            "packages": [{
                "file": "FluffyTarrot-Windows-x64.zip", "format": "windows-zip",
                "platform": "windows-x64", "version": "0.1.1", "bytes": 10, "sha256": "b".repeat(64),
                "downloadUrl": format!("{REPOSITORY}/releases/download/v0.1.1/FluffyTarrot-Windows-x64.zip")
            }]
        })
    }

    fn parse(
        value: &Value,
        installed: Option<&BuildIdentity>,
        platform: &str,
    ) -> Result<UpdateResult, ErrorKind> {
        parse_manifest(
            value.to_string().as_bytes(),
            &Version::new(0, 1, 1),
            installed,
            "v0.1.1",
            platform,
        )
    }

    #[test]
    fn compares_build_id_and_time_for_same_version_and_platform() {
        let published = manifest();
        let installed = BuildIdentity::new(SOURCE, "published-1", INSTALLED_TIME).unwrap();
        let UpdateResult::Available { release } =
            parse(&published, Some(&installed), "windows-x64").unwrap()
        else {
            panic!("same-version refresh not detected");
        };
        assert_eq!(release.notes, "<b>Plain text</b>");
        assert_eq!(release.build.unwrap().build_id, "published-2");
        assert!(matches!(
            parse(&published, Some(&installed), "linux-x86_64"),
            Ok(UpdateResult::Current)
        ));
        let matching = BuildIdentity::new(SOURCE, "published-2", "2026-12-11T12:00:00Z").unwrap();
        assert!(matches!(
            parse(&published, Some(&matching), "windows-x64"),
            Ok(UpdateResult::Current)
        ));
        let newer = BuildIdentity::new(SOURCE, "published-3", "2026-12-12T12:00:00Z").unwrap();
        assert!(matches!(
            parse(&published, Some(&newer), "windows-x64"),
            Ok(UpdateResult::Current)
        ));
        let inconsistent = BuildIdentity::new(SOURCE, "published-2", INSTALLED_TIME).unwrap();
        assert!(parse(&published, Some(&inconsistent), "windows-x64").is_err());
    }

    #[test]
    fn handles_partial_legacy_identity_and_compares_semver() {
        let mut published = manifest();
        published.as_object_mut().unwrap().remove("buildId");
        assert!(matches!(
            parse(&published, None, "windows-x64"),
            Ok(UpdateResult::UnverifiedBuild)
        ));
        let earlier = Version::new(0, 0, 10);
        assert!(matches!(
            parse_manifest(
                published.to_string().as_bytes(),
                &earlier,
                None,
                "v0.1.1",
                "windows-x64"
            ),
            Ok(UpdateResult::Available { .. })
        ));
        assert!(matches!(
            parse_manifest(
                br#"{"version":"1.0.0-rc.1"}"#,
                &earlier,
                None,
                "v1.0.0-rc.1",
                "windows-x64"
            ),
            Ok(UpdateResult::NoReleases)
        ));
    }

    #[test]
    fn validates_manifest_tag_and_download_urls() {
        let mut published = manifest();
        published["releaseUrl"] =
            json!("https://github.com/fluffymarcel/FluffyTarrot/releases/tag/v0.1.1");
        assert!(parse(&published, None, "windows-x64").is_ok());
        for field in [
            "http://github.com",
            "https://github.com.evil.example",
            "https://github.com/another/project/releases/download/v0.1.1/FluffyTarrot-Windows-x64.zip",
            "https://github.com/fluffymarcel/FluffyTarot/releases/download/v0.1.1/../x.zip",
        ] {
            published["packages"][0]["downloadUrl"] = json!(field);
            assert!(parse(&published, None, "windows-x64").is_err());
        }
        let mut published = manifest();
        published["buildId"] = json!("unexpected|value");
        assert!(parse(&published, None, "windows-x64").is_err());
        assert!(
            parse_manifest(
                b"<html>",
                &Version::new(0, 1, 1),
                None,
                "v0.1.1",
                "windows-x64"
            )
            .is_err()
        );
    }

    #[test]
    fn only_follows_the_repository_rename_and_its_asset_chain() {
        let old = Url::parse(&format!(
            "https://github.com{LEGACY_PATH}/releases/latest/download/{MANIFEST_NAME}"
        ))
        .unwrap();
        let latest = redirect_target(
            &old,
            &format!("{REPOSITORY}/releases/latest/download/{MANIFEST_NAME}"),
        )
        .unwrap();
        let tagged = redirect_target(
            &latest,
            &format!("{REPOSITORY_PATH}/releases/download/v0.1.1/{MANIFEST_NAME}"),
        )
        .unwrap();
        let cdn = "https://release-assets.githubusercontent.com/github-production-release-asset/1485437306/asset?sig=test";
        assert!(redirect_target(&tagged, cdn).is_ok());
        assert!(redirect_target(&latest, cdn).is_err());
        for invalid in [
            "http://github.com",
            "https://github.com:444",
            "https://name@github.com",
            "https://github.com/another/project",
            "https://github.com.evil.example",
            "https://release-assets.githubusercontent.com/github-production-release-asset/123/asset",
        ] {
            assert!(redirect_target(&tagged, invalid).is_err());
        }
        assert!(redirect_target(&Url::parse(cdn).unwrap(), tagged.as_str()).is_err());
    }

    #[test]
    fn classifies_http_errors_and_rate_limits() {
        let mut headers = header::HeaderMap::new();
        for (status, expected) in [
            (StatusCode::NOT_FOUND, ErrorKind::ManifestMissing),
            (StatusCode::BAD_GATEWAY, ErrorKind::Http),
        ] {
            assert_eq!(
                std::mem::discriminant(&response_error(status, &headers, 1_000).kind),
                std::mem::discriminant(&expected)
            );
        }
        headers.insert(header::RETRY_AFTER, "120".parse().unwrap());
        headers.insert("x-ratelimit-reset", "200".parse().unwrap());
        let limited = response_error(StatusCode::TOO_MANY_REQUESTS, &headers, 1_000);
        assert!(matches!(limited.kind, ErrorKind::RateLimited));
        assert_eq!(limited.retry_at, Some(200_000));
    }

    #[tokio::test]
    #[ignore = "requires the public GitHub release asset"]
    async fn public_manifest_is_retrievable_and_valid() {
        let installed = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        let result =
            tokio::time::timeout(TIMEOUT, find_update(&installed, embedded_build().as_ref()))
                .await
                .unwrap()
                .unwrap();
        assert!(matches!(
            result,
            UpdateResult::Current | UpdateResult::UnverifiedBuild | UpdateResult::Available { .. }
        ));
    }
}
