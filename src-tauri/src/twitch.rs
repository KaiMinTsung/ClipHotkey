//! Twitch OAuth (implicit grant) and Helix Create Clip support.

use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use url::form_urlencoded;

/// Local redirect used by the implicit OAuth flow. Twitch must have this exact
/// URI registered on the user's application.
pub const REDIRECT_PORT: u16 = 3000;

pub fn redirect_uri(port: u16) -> String {
    format!("http://localhost:{port}")
}

/// Cached implicit-flow token. Stored as JSON in the app-data directory so a
/// restart does not force a second browser login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwitchToken {
    pub access_token: String,
    pub client_id: String,
    pub login: Option<String>,
    /// Unix seconds; `None` means the token has no known expiry.
    pub expires_at: Option<i64>,
}

impl TwitchToken {
    pub fn new(access_token: String, client_id: String) -> Self {
        Self {
            access_token,
            client_id,
            login: None,
            expires_at: None,
        }
    }

    pub fn path(dir: &Path) -> PathBuf {
        dir.join("twitch_token.json")
    }

    pub fn save(&self, dir: &Path) -> Result<(), AppError> {
        fs::create_dir_all(dir)?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|error| AppError::Other(format!("Could not serialize Twitch token: {error}")))?;
        fs::write(Self::path(dir), json)?;
        Ok(())
    }

    pub fn load(dir: &Path) -> Result<Option<Self>, AppError> {
        let path = Self::path(dir);
        if !path.exists() {
            return Ok(None);
        }
        let contents = fs::read_to_string(path)?;
        Ok(Some(serde_json::from_str(&contents).map_err(|error| {
            AppError::Other(format!("Twitch token file is malformed: {error}"))
        })?))
    }

    pub fn clear(dir: &Path) -> Result<(), AppError> {
        let path = Self::path(dir);
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn is_expired(&self) -> bool {
        match self.expires_at {
            Some(timestamp) => chrono::Utc::now().timestamp() >= timestamp,
            None => false,
        }
    }
}

/// Convert an `expires_in` (seconds) field into an absolute unix timestamp.
/// Twitch omits it for some app configurations, which means "no known expiry".
fn parse_token_expiry(query: &str) -> Result<Option<i64>, AppError> {
    let payload = query.trim().trim_start_matches(|c| c == '#' || c == '?');
    let ttl = form_urlencoded::parse(payload.as_bytes())
        .find(|(key, _)| key == "expires_in")
        .and_then(|(_, value)| value.parse::<i64>().ok());
    Ok(ttl.map(|seconds| chrono::Utc::now().timestamp() + seconds))
}

fn parse_user_id_response(json: &str) -> Result<String, AppError> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| AppError::Twitch(format!("Invalid Twitch users response: {error}")))?;
    value["data"][0]["id"]
        .as_str()
        .map(|id| id.to_string())
        .ok_or_else(|| AppError::Twitch("Twitch returned no user for that channel".to_string()))
}

fn parse_create_clip_response(json: &str) -> Result<String, AppError> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| AppError::Twitch(format!("Invalid Twitch clip response: {error}")))?;
    let clip = &value["data"][0];
    // Create Clip replies 202 with `id` and `edit_url`, not `url`; the public
    // `url` only appears later via Get Clips. `edit_url` is already a usable
    // twitch.tv/.../clip/... link, so surface it when `url` is absent.
    clip["url"]
        .as_str()
        .or_else(|| clip["edit_url"].as_str())
        .map(|url| url.to_string())
        .ok_or_else(|| AppError::Twitch("Twitch did not return a clip URL".to_string()))
}

fn helix_client() -> Result<reqwest::blocking::Client, AppError> {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|error| AppError::Twitch(format!("Could not create HTTP client: {error}")))
}

const CALLBACK_TIMEOUT_SECONDS: u64 = 300;

fn write_page(stream: &mut std::net::TcpStream, body: &str) -> std::io::Result<()> {
    use std::io::Write;
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
}

/// Bind the local redirect before opening a browser so no callback can be
/// missed while the listener thread starts.
pub fn bind_callback() -> Result<std::net::TcpListener, AppError> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", REDIRECT_PORT)).map_err(|error| {
        AppError::Twitch(format!(
            "Could not start the local sign-in server on port {REDIRECT_PORT}: {error}. Close other sign-in windows and try again."
        ))
    })?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// Serve the local redirect until Twitch hands back the implicit token. The
/// browser never sends the URL fragment to a server, so the first response is
/// a tiny page that forwards the fragment to `/token?...` as a query string.
pub fn wait_for_callback(
    listener: std::net::TcpListener,
    dir: &Path,
    client_id: &str,
) -> Result<(), AppError> {
    use std::io::Read;
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(CALLBACK_TIMEOUT_SECONDS);

    loop {
        if Instant::now() >= deadline {
            return Err(AppError::Twitch(
                "Twitch sign-in timed out after 5 minutes".to_string(),
            ));
        }
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
                continue;
            }
            Err(error) => {
                return Err(AppError::Twitch(format!(
                    "Sign-in connection failed: {error}"
                )))
            }
        };

        let mut buffer = [0u8; 16_384];
        let read = stream.read(&mut buffer)?;
        let request = String::from_utf8_lossy(&buffer[..read]);
        let target = request
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/")
            .to_string();

        if let Some(query) = target.strip_prefix("/token?") {
            let access_token = parse_implicit_token(query)?;
            let mut token = TwitchToken::new(access_token, client_id.to_string());
            token.expires_at = parse_token_expiry(query)?;
            token.save(dir)?;
            write_page(
                &mut stream,
                "<!doctype html><meta charset=\"utf-8\"><title>ClipHotkey</title><h2>Signed in</h2><p>You can close this window and return to ClipHotkey.</p>",
            )?;
            return Ok(());
        }

        write_page(
            &mut stream,
            "<!doctype html><meta charset=\"utf-8\"><title>ClipHotkey</title><h2>Finishing Twitch sign-in…</h2><p id=\"s\">You can close this window when done.</p><script>var q=location.hash.substring(1);fetch('/token?'+q).then(function(){document.getElementById('s').textContent='Signed in. You can close this window.'}).catch(function(){document.getElementById('s').textContent='Sign-in failed. Please try again.'});</script>",
        )?;
    }
}

/// Resolve a Twitch login name to the numeric broadcaster id Helix requires.
pub fn get_user_id(login: &str, token: &TwitchToken) -> Result<String, AppError> {
    let response = helix_client()?
        .get("https://api.twitch.tv/helix/users")
        .query(&[("login", login)])
        .header("Client-ID", &token.client_id)
        .bearer_auth(&token.access_token)
        .send()
        .map_err(|error| AppError::Twitch(format!("Could not reach Twitch: {error}")))?;
    let status = response.status();
    let body = response
        .text()
        .map_err(|error| AppError::Twitch(format!("Could not read Twitch response: {error}")))?;
    if !status.is_success() {
        return Err(AppError::Twitch(format!(
            "Twitch users request failed ({status}): {body}"
        )));
    }
    parse_user_id_response(&body)
}

/// Ask Helix to create an official clip. The URL is returned for the caller to
/// surface; failure must never invalidate the local MP4 already on disk.
pub fn create_clip(broadcaster_id: &str, token: &TwitchToken) -> Result<String, AppError> {
    let response = helix_client()?
        .post("https://api.twitch.tv/helix/clips")
        .query(&[("broadcaster_id", broadcaster_id)])
        .header("Client-ID", &token.client_id)
        .bearer_auth(&token.access_token)
        .send()
        .map_err(|error| AppError::Twitch(format!("Could not reach Twitch: {error}")))?;
    let status = response.status();
    let body = response
        .text()
        .map_err(|error| AppError::Twitch(format!("Could not read Twitch response: {error}")))?;
    if !status.is_success() {
        return Err(AppError::Twitch(format!(
            "Twitch create-clip request failed ({status}): {body}"
        )));
    }
    parse_create_clip_response(&body)
}

pub fn build_authorize_url(client_id: &str, port: u16) -> String {
    let mut url = url::Url::parse("https://id.twitch.tv/oauth2/authorize")
        .expect("the authorize endpoint is a valid URL");
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", &redirect_uri(port))
        .append_pair("response_type", "token")
        .append_pair("scope", "clips:edit");
    url.to_string()
}

/// Extract the bearer token from an implicit-flow response. Accepts either a
/// URL fragment (`#access_token=...`) or a query string (`?access_token=...`)
/// because the local callback page forwards the fragment as a query.
pub fn parse_implicit_token(response: &str) -> Result<String, AppError> {
    let payload = response.trim().trim_start_matches(|c| c == '#' || c == '?');
    let pairs: Vec<(String, String)> = form_urlencoded::parse(payload.as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();

    if let Some((_, code)) = pairs.iter().find(|(key, _)| key == "error") {
        let detail = pairs
            .iter()
            .find(|(key, _)| key == "error_description")
            .map(|(_, value)| value.as_str())
            .unwrap_or("Twitch denied the login request");
        return Err(AppError::Twitch(format!("{code}: {detail}")));
    }

    pairs
        .into_iter()
        .find(|(key, _)| key == "access_token")
        .map(|(_, value)| value)
        .filter(|token| !token.is_empty())
        .ok_or_else(|| AppError::Twitch("No access token in the Twitch response".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorize_url_contains_clips_edit_scope_and_local_redirect() {
        let url = build_authorize_url("my_client_id", 3000);
        assert!(url.starts_with("https://id.twitch.tv/oauth2/authorize?"));
        assert!(url.contains("client_id=my_client_id"));
        assert!(url.contains("redirect_uri=http%3A%2F%2Flocalhost%3A3000"));
        assert!(url.contains("response_type=token"));
        assert!(url.contains("scope=clips%3Aedit"));
    }

    #[test]
    fn implicit_fragment_token_is_parsed_and_errors_are_typed() {
        let token = parse_implicit_token("access_token=abc123&scope=clips%3Aedit&token_type=bearer")
            .unwrap();
        assert_eq!(token, "abc123");

        let missing = parse_implicit_token("scope=clips%3Aedit");
        assert!(matches!(missing, Err(crate::error::AppError::Twitch(_))));

        let denied = parse_implicit_token("error=access_denied&error_description=User+denied");
        assert!(matches!(denied, Err(crate::error::AppError::Twitch(_))));
    }

    #[test]
    fn implicit_token_accepts_leading_marker_and_decodes_escapes() {
        let token = parse_implicit_token("#access_token=abc%2B123%3D&scope=clips%3Aedit").unwrap();
        assert_eq!(token, "abc+123=");
        let token = parse_implicit_token("?access_token=xyz&token_type=bearer").unwrap();
        assert_eq!(token, "xyz");
    }

    fn temp_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cliphotkey_twitch_test_{}_{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn token_storage_round_trips_and_clear_removes_it() {
        let dir = temp_dir();
        let token = TwitchToken::new("abc".to_string(), "client".to_string());
        token.save(&dir).unwrap();
        let loaded = TwitchToken::load(&dir).unwrap().unwrap();
        assert_eq!(loaded, token);
        assert!(!loaded.is_expired());
        TwitchToken::clear(&dir).unwrap();
        assert!(TwitchToken::load(&dir).unwrap().is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expired_token_is_detected() {
        let mut token = TwitchToken::new("abc".to_string(), "client".to_string());
        token.expires_at = Some(0);
        assert!(token.is_expired());
        token.expires_at = None;
        assert!(!token.is_expired());
    }

    #[test]
    fn user_id_response_is_parsed_from_helix_payload() {
        let json = r#"{"data":[{"id":"12345","login":"pixelpulse"}]}"#;
        assert_eq!(parse_user_id_response(json).unwrap(), "12345");
        assert!(matches!(
            parse_user_id_response(r#"{"data":[]}"#),
            Err(crate::error::AppError::Twitch(_))
        ));
    }

    #[test]
    fn create_clip_response_returns_the_clip_url() {
        let json = r#"{"data":[{"id":"abc","url":"https://clips.twitch.tv/abc","edit_url":"https://clips.twitch.tv/abc/edit"}]}"#;
        assert_eq!(
            parse_create_clip_response(json).unwrap(),
            "https://clips.twitch.tv/abc"
        );
        assert!(matches!(
            parse_create_clip_response(r#"{"data":[]}"#),
            Err(crate::error::AppError::Twitch(_))
        ));
    }

    #[test]
    fn create_clip_response_without_url_uses_edit_url() {
        // Create Clip answers 202 with only `id` and `edit_url`.
        let json = r#"{"data":[{"id":"InspiringSucculentKaleMcaT-GNl4Hdo1nnFD1Zqu","edit_url":"https://www.twitch.tv/derzko69/clip/InspiringSucculentKaleMcaT-GNl4Hdo1nnFD1Zqu"}]}"#;
        assert_eq!(
            parse_create_clip_response(json).unwrap(),
            "https://www.twitch.tv/derzko69/clip/InspiringSucculentKaleMcaT-GNl4Hdo1nnFD1Zqu"
        );
    }

    #[test]
    fn token_ttl_produces_a_future_expiry() {
        let query = "access_token=abc&expires_in=3600&scope=clips%3Aedit";
        let expiry = parse_token_expiry(query).unwrap().unwrap();
        let now = chrono::Utc::now().timestamp();
        assert!(expiry > now && expiry <= now + 3600);
        assert!(parse_token_expiry("access_token=abc").unwrap().is_none());
    }
}
