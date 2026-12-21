//! Uncached registry operations with bounded credential scope and redacted errors.
use crate::{cli::Options, config::Config, json::Value};
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Method, Response, StatusCode, Url, header::HeaderValue};
use std::io::{self, IsTerminal, Write};

pub(super) fn endpoint(base: &Url, segments: &[&str]) -> Url {
    let mut url = base.clone();
    url.path_segments_mut()
        .expect("HTTP registry URL")
        .pop_if_empty()
        .extend(segments.iter().copied());
    url
}

pub(super) fn base(config: &Config, options: &Options) -> Result<Url> {
    let name = options
        .scope
        .as_deref()
        .map(|s| format!("@{}/package", s.trim_start_matches('@')))
        .unwrap_or_default();
    let mut url = config.registry_url(&name, options.registry.as_deref())?;
    if !name.is_empty() {
        url.path_segments_mut().unwrap().pop().push("");
    }
    Ok(url)
}

pub(super) fn scope(url: &Url) -> String {
    url.as_str()
        .split_once("://")
        .map(|(_, rest)| format!("//{rest}"))
        .expect("HTTP registry URL")
}

pub(super) async fn request(
    config: &Config,
    options: &Options,
    method: Method,
    url: &Url,
    body: Option<&Value>,
    authenticated: bool,
) -> Result<Response> {
    let auth = if authenticated {
        config.authorization(url)?
    } else {
        None
    };
    send(config, options, method, url, body, auth, &[]).await
}

/// Low-level sender with explicit auth and extra headers; `request` resolves configured auth.
pub(super) async fn send(
    config: &Config,
    options: &Options,
    method: Method,
    url: &Url,
    body: Option<&Value>,
    auth: Option<HeaderValue>,
    headers: &[(&str, &str)],
) -> Result<Response> {
    let mut otp = options
        .otp
        .clone()
        .or_else(|| config.get("otp").map(str::to_owned));
    let mut response = send_once(
        config,
        options,
        &method,
        url,
        body,
        auth.clone(),
        headers,
        otp.as_deref(),
    )
    .await?;
    print_notice(&response);
    if method != Method::GET
        && otp.is_none()
        && otp_challenge(&response)
        && let Some(prompted) = prompt_otp()?
    {
        otp = Some(prompted);
        response = send_once(
            config,
            options,
            &method,
            url,
            body,
            auth,
            headers,
            otp.as_deref(),
        )
        .await?;
        print_notice(&response);
    }
    Ok(response)
}

#[allow(clippy::too_many_arguments)]
async fn send_once(
    config: &Config,
    options: &Options,
    method: &Method,
    url: &Url,
    body: Option<&Value>,
    auth: Option<HeaderValue>,
    headers: &[(&str, &str)],
    otp: Option<&str>,
) -> Result<Response> {
    ensure!(
        !options.offline && !config.enabled("offline"),
        "registry operation is unavailable in offline mode"
    );
    let mut request = config
        .registry_write_client(url)?
        .request(method.clone(), url.clone())
        .header("accept", "application/json")
        .header("user-agent", concat!("tnpm/", env!("CARGO_PKG_VERSION")));
    if let Some(auth) = auth {
        request = request.header("authorization", auth);
    }
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    if let Some(otp) = otp {
        let mut value = HeaderValue::from_str(otp).context("invalid OTP header")?;
        value.set_sensitive(true);
        request = request.header("npm-otp", value);
    }
    if let Some(body) = body {
        request = request
            .header("content-type", "application/json")
            .body(body.pretty());
    }
    // Never include URLs (logout paths contain tokens), bodies, or server error text.
    request
        .send()
        .await
        .map_err(|_| anyhow::anyhow!("registry request failed"))
}

fn print_notice(response: &Response) {
    let Some(value) = response.headers().get("npm-notice") else {
        return;
    };
    let text = String::from_utf8_lossy(value.as_bytes());
    let notice: String = text
        .chars()
        .filter(|c| !c.is_control())
        .take(4096)
        .collect();
    if !notice.is_empty() {
        eprintln!("npm notice: {notice}");
    }
}

fn otp_challenge(response: &Response) -> bool {
    response.status() == StatusCode::UNAUTHORIZED
        && response
            .headers()
            .get("www-authenticate")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| {
                value
                    .split(|c: char| c == ',' || c.is_ascii_whitespace())
                    .any(|part| part.eq_ignore_ascii_case("OTP"))
            })
}

fn prompt_otp() -> Result<Option<String>> {
    const LABEL: &str = "Enter one-time password";
    let value = if io::stdin().is_terminal() {
        let config = rpassword::ConfigBuilder::new()
            .password_feedback_mask('*')
            .build();
        rpassword::prompt_password_with_config(format!("{LABEL}: "), config)?
    } else {
        eprint!("{LABEL}: ");
        io::stderr().flush()?;
        let mut value = String::new();
        if io::stdin().read_line(&mut value)? == 0 {
            return Ok(None);
        }
        value.trim_end_matches(['\r', '\n']).to_owned()
    };
    ensure!(
        !value.is_empty() && !value.chars().any(char::is_control),
        "invalid one-time password"
    );
    Ok(Some(value))
}

pub(super) fn check(response: &Response) -> Result<()> {
    let status = response.status();
    if !status.is_success() {
        if status == StatusCode::UNAUTHORIZED && otp_challenge(response) {
            bail!(
                "registry requires a one-time password; complete the security-key URL from npm-notice or pass --otp <code>"
            );
        }
        bail!(
            "registry returned HTTP {}; check credentials, permissions and --otp",
            status.as_u16()
        );
    }
    Ok(())
}

pub(super) async fn json(response: Response) -> Result<Value> {
    check(&response)?;
    let bytes = response
        .bytes()
        .await
        .map_err(|_| anyhow::anyhow!("could not read registry response"))?;
    // Do not expose malformed responses that may contain submitted credentials.
    let text =
        std::str::from_utf8(&bytes).map_err(|_| anyhow::anyhow!("invalid registry response"))?;
    Value::parse(text).map_err(|_| anyhow::anyhow!("invalid registry JSON response"))
}

pub(super) fn require_auth(config: &Config, url: &Url) -> Result<()> {
    ensure!(
        config.authorization(url)?.is_some() || config.client_authenticated(url),
        "authentication required; run tnpm login or configure registry-scoped credentials"
    );
    Ok(())
}
