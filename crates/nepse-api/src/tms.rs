/// TMS (Trading Management System) client for broker-specific operations.
///
/// Handles captcha fetching, authentication, and session management.

use base64::Engine;
use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, CONTENT_TYPE, ORIGIN, REFERER, USER_AGENT,
};
use serde::{Deserialize, Serialize};

use crate::broker::Broker;
use crate::session::Session;
use crate::NepseError;

/// Authentication cookies extracted from TMS login response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthCookies {
    pub rid: String,
    pub aid: String,
    pub xsrf_token: String,
}

/// Response from a successful TMS login.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    /// The parsed JSON body from the TMS response.
    pub body: serde_json::Value,
    /// Authentication cookies extracted from Set-Cookie headers.
    pub cookies: AuthCookies,
    /// The internal user ID (often used as 'request-owner' header)
    pub user_id: String,
    /// The sessionId (used to generate 'host-session-id' header)
    pub tms_session_id: String,
    /// The internal client ID for the user
    pub client_id: Option<u64>,
    /// The client's member code (e.g., "PT382102")
    pub client_member_code: Option<String>,
}

/// Client for interacting with a specific broker's TMS instance.
#[derive(Debug, Clone)]
pub struct TmsClient {
    client: reqwest::Client,
    broker: Broker,
}

impl TmsClient {
    /// Create a new `TmsClient` for the given broker.
    pub fn new(broker: Broker) -> Self {
        Self {
            client: reqwest::Client::builder()
                .cookie_store(true)
                .build()
                .expect("failed to build reqwest client"),
            broker,
        }
    }

    /// Returns a reference to the underlying broker.
    pub fn broker(&self) -> &Broker {
        &self.broker
    }

    /// Build common headers that mimic a browser request.
    fn browser_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/json, text/plain, */*"),
        );
        headers.insert(
            REFERER,
            HeaderValue::from_str(&format!("{}/login", self.broker.base_url()))
                .expect("invalid referer"),
        );
        headers.insert(
            ORIGIN,
            HeaderValue::from_str(&self.broker.base_url()).expect("invalid origin"),
        );
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36",
            ),
        );
        headers
    }

    /// Fetch a fresh captcha identifier (UUID) from the TMS API.
    ///
    /// This must be called before `fetch_captcha_image` and the returned
    /// UUID must also be sent in the login request as `captchaIdentifier`.
    pub async fn fetch_captcha_id(&self) -> Result<String, NepseError> {
        let url = format!("{}/authApi/captcha/id", self.broker.api_url());

        let response = self
            .client
            .get(&url)
            .headers(self.browser_headers())
            .send()
            .await?;

        let response_json: serde_json::Value = response.json().await?;

        let uuid = response_json
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| NepseError::Parse("missing 'id' in captcha response".into()))?
            .to_string();

        Ok(uuid)
    }

    /// Fetch the captcha image as raw bytes for the given captcha UUID.
    pub async fn fetch_captcha_image(&self, captcha_id: &str) -> Result<Vec<u8>, NepseError> {
        let url = format!(
            "{}/authApi/captcha/image/{}",
            self.broker.api_url(),
            captcha_id
        );

        let response = self
            .client
            .get(&url)
            .headers(self.browser_headers())
            .send()
            .await?;

        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let bytes = response.bytes().await?;

        // If the response is JSON, it may contain a base64-encoded image
        if content_type.contains("json") {
            if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                // Try common JSON field names for base64 image data
                for key in &["captchaImage", "image", "data", "captcha"] {
                    if let Some(b64) = json.get(key).and_then(|v| v.as_str()) {
                        // Strip data URI prefix if present
                        let b64_clean = b64
                            .strip_prefix("data:image/png;base64,")
                            .or_else(|| b64.strip_prefix("data:image/jpeg;base64,"))
                            .unwrap_or(b64);
                        if let Ok(decoded) =
                            base64::engine::general_purpose::STANDARD.decode(b64_clean)
                        {
                            return Ok(decoded);
                        }
                    }
                }
            }
            // If it's JSON but we couldn't extract an image, return raw bytes anyway
            return Ok(bytes.to_vec());
        }

        // Check if the raw bytes might be a base64 string (not binary image data)
        if bytes.iter().all(|b| b.is_ascii()) {
            let text = String::from_utf8_lossy(&bytes);
            let text = text.trim().trim_matches('"');
            let clean = text
                .strip_prefix("data:image/png;base64,")
                .or_else(|| text.strip_prefix("data:image/jpeg;base64,"))
                .unwrap_or(text);
            if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(clean) {
                if !decoded.is_empty() {
                    return Ok(decoded);
                }
            }
        }

        Ok(bytes.to_vec())
    }

    /// Log in to the broker's TMS.
    ///
    /// Password is automatically base64-encoded before sending.
    /// `captcha_id` is the UUID returned by `fetch_captcha_id`.
    pub async fn login(
        &self,
        username: &str,
        password: &str,
        captcha: &str,
        captcha_id: &str,
    ) -> Result<LoginResponse, NepseError> {
        let url = format!("{}/authApi/authenticate", self.broker.api_url());

        let encoded_password =
            base64::engine::general_purpose::STANDARD.encode(password.as_bytes());

        let body = serde_json::json!({
            "userName": username,
            "password": encoded_password,
            "jwt": "",
            "otp": "",
            "captchaIdentifier": captcha_id,
            "userCaptcha": captcha,
        });

        let mut headers = self.browser_headers();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&body)
            .send()
            .await?;

        // 1. Extract raw cookie strings before consuming the response
        let cookie_headers: Vec<String> = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|h| h.to_str().ok().map(|s| s.to_string()))
            .collect();

        // 2. Consume response to get JSON body
        let status = response.status();
        let response_body: serde_json::Value = response.json().await?;

        // 3. Check for API-level errors
        if !status.is_success() {
            let error_msg = response_body
                .get("message")
                .or_else(|| response_body.get("error"))
                .and_then(|m| m.as_str())
                .unwrap_or("Unknown authentication error");
            return Err(NepseError::Http(status, error_msg.to_string()));
        }

        if let Some(msg) = response_body.get("message").and_then(|m| m.as_str()) {
            let msg_lower = msg.to_lowercase();
            if msg_lower.contains("invalid") || msg_lower.contains("fail") || msg_lower.contains("error") || msg_lower.contains("bad") {
                return Err(NepseError::Parse(format!("Authentication failed: {}", msg)));
            }
        }

        // 4. If successful, parse the cookies
        let cookies = Self::parse_cookies(&cookie_headers)?;
        println!("Response headers: {:#?}", &cookies);

        let client_obj = response_body
            .get("data")
            .and_then(|d| d.get("clientDealerMember"))
            .and_then(|cdm| cdm.get("client"));

        let client_id = client_obj
            .and_then(|c| c.get("id"))
            .and_then(|id| id.as_u64());
        
        let client_member_code = client_obj
            .and_then(|c| c.get("clientMemberCode"))
            .and_then(|code| code.as_str())
            .map(|s| s.to_string());

        let user_id = response_body
            .get("data")
            .and_then(|d| d.get("user"))
            .and_then(|u| u.get("id"))
            .map(|id| id.to_string())
            .ok_or_else(|| NepseError::Parse("missing user id in login response".into()))?;

        let tms_session_id = response_body
            .get("data")
            .and_then(|d| d.get("sessionId"))
            .map(|id| id.to_string())
            .unwrap_or_default();

        Ok(LoginResponse {
            body: response_body,
            cookies,
            user_id,
            tms_session_id,
            client_id,
            client_member_code,
        })
    }

    /// Generate authenticated headers using a stored session.
    pub fn auth_headers(&self, session: &Session) -> HeaderMap {
        let mut headers = self.browser_headers();
        
        let cookie_str = format!(
            "XSRF-TOKEN={}; _aid={}; _rid={}",
            session.xsrf_token, session.aid, session.rid
        );
        let mut cookie_value = HeaderValue::from_str(&cookie_str).unwrap();
        cookie_value.set_sensitive(true);
        headers.insert(reqwest::header::COOKIE, cookie_value);
        
        headers.insert("x-xsrf-token", HeaderValue::from_str(&session.xsrf_token).unwrap());
        headers.insert("membercode", HeaderValue::from_str(&self.broker.number.to_string()).unwrap());

        if !session.user_id.is_empty() {
            headers.insert("request-owner", HeaderValue::from_str(&session.user_id).unwrap());
        }

        if !session.tms_session_id.is_empty() {
            use base64::Engine;
            let encoded_session_id = base64::engine::general_purpose::STANDARD.encode(&session.tms_session_id);
            let uuid = uuid::Uuid::new_v4().to_string();
            let raw_suid = format!("{}-{}", encoded_session_id, uuid);
            let suid = base64::engine::general_purpose::STANDARD.encode(&raw_suid);
            headers.insert("host-session-id", HeaderValue::from_str(&suid).unwrap());
        }

        headers
    }

    /// Fetch DP Holding (free balance) for the user.
    pub async fn get_dp_holding(&self, session: &Session, client_id: u64) -> Result<serde_json::Value, NepseError> {
        let url = format!(
            "{}/dp-holding/client/freebalance/{}/CLI",
            self.broker.api_url(),
            client_id
        );

        let response = self
            .client
            .get(&url)
            .headers(self.auth_headers(session))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(NepseError::Http(status, body));
        }

        let json: serde_json::Value = response.json().await?;
        Ok(json)
    }

    /// Parse _rid, _aid, and XSRF-TOKEN from a list of Set-Cookie header strings.
    fn parse_cookies(cookie_strings: &[String]) -> Result<AuthCookies, NepseError> {
        let mut rid = None;
        let mut aid = None;
        let mut xsrf_token = None;

        for cookie_str in cookie_strings {
            if let Some(value) = extract_cookie_value(cookie_str, "_rid") {
                rid = Some(value);
            }
            if let Some(value) = extract_cookie_value(cookie_str, "_aid") {
                aid = Some(value);
            }
            if let Some(value) = extract_cookie_value(cookie_str, "XSRF-TOKEN") {
                xsrf_token = Some(value);
            }
        }

        Ok(AuthCookies {
            rid: rid.ok_or_else(|| NepseError::Parse("_rid cookie not found in response. Are your credentials correct?".into()))?,
            aid: aid.ok_or_else(|| NepseError::Parse("_aid cookie not found in response".into()))?,
            xsrf_token: xsrf_token.ok_or_else(|| {
                NepseError::Parse("XSRF-TOKEN cookie not found in response".into())
            })?,
        })
    }
}

/// Parse a cookie value from a Set-Cookie header string.
fn extract_cookie_value(cookie_str: &str, name: &str) -> Option<String> {
    let prefix1 = format!("{}=", name);
    let prefix2 = format!("{}=", name.to_lowercase());
    for part in cookie_str.split(';') {
        let trimmed = part.trim();
        if trimmed.starts_with(&prefix1) {
            return Some(trimmed[prefix1.len()..].to_string());
        } else if trimmed.starts_with(&prefix2) {
            return Some(trimmed[prefix2.len()..].to_string());
        }
    }
    None
}
