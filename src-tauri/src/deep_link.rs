//! Browser-to-app deep-link handling (`whatsapp://`, `wa://`, `api.whatsapp.com`, `wa.me`),
//! single-instance forwarding, and OS protocol registration.

use std::sync::Arc;

use tauri::{AppHandle, Url};
use tauri_runtime_cef::CefRuntime;
use tracing::{debug, info, warn};

use crate::accounts::AccountManager;

#[cfg(target_os = "windows")]
const PIPE_NAME: &str = r"\\.\pipe\io.github.arwhatsappmanager.single_instance";

/// Convert any supported WhatsApp link (`whatsapp://`, `wa://`, `api.whatsapp.com/send`,
/// `wa.me/...`, `chat.whatsapp.com/...`, `web.whatsapp.com/...`) into a `https://web.whatsapp.com/...`
/// URL that can be loaded directly inside an account webview.
pub fn parse_whatsapp_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    if trimmed.is_empty() {
        return None;
    }

    let url = Url::parse(trimmed).ok()?;
    let scheme = url.scheme().to_ascii_lowercase();

    match scheme.as_str() {
        "whatsapp" => parse_whatsapp_scheme(&url),
        "wa" => parse_wa_scheme(&url),
        "http" | "https" => parse_https_whatsapp(&url),
        _ => None,
    }
}

fn parse_whatsapp_scheme(url: &Url) -> Option<String> {
    let action = url
        .host_str()
        .filter(|h| !h.is_empty())
        .map(|h| h.to_ascii_lowercase())
        .unwrap_or_else(|| {
            url.path()
                .trim_start_matches('/')
                .split('/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
        });

    if action == "chat" {
        if let Some(code) = query_param(url, "code") {
            return build_accept_url(&code);
        }
    }

    let phone = query_param(url, "phone").map(|p| normalize_phone(&p));
    let text = query_param(url, "text");

    if action == "send" || action.is_empty() || phone.is_some() || text.is_some() {
        return build_send_url(phone.as_deref(), text.as_deref());
    }

    None
}

fn parse_wa_scheme(url: &Url) -> Option<String> {
    let host = url.host_str().unwrap_or("");
    if host.eq_ignore_ascii_case("send") {
        let phone = query_param(url, "phone").map(|p| normalize_phone(&p));
        let text = query_param(url, "text");
        return build_send_url(phone.as_deref(), text.as_deref());
    }

    let raw_target = if !host.is_empty() {
        host
    } else {
        url.path().trim_start_matches('/')
    };
    let digits = normalize_phone(raw_target);
    let text = query_param(url, "text");
    if !digits.is_empty() || text.is_some() {
        return build_send_url((!digits.is_empty()).then_some(digits.as_str()), text.as_deref());
    }

    None
}

fn parse_https_whatsapp(url: &Url) -> Option<String> {
    let host = url.host_str()?.to_ascii_lowercase();
    let path = url.path();

    if host == "api.whatsapp.com" {
        if path.starts_with("/send") {
            let phone = query_param(url, "phone").map(|p| normalize_phone(&p));
            let text = query_param(url, "text");
            return build_send_url(phone.as_deref(), text.as_deref());
        }
        return None;
    }

    if host == "wa.me" {
        let first_seg = path.trim_start_matches('/').split('/').next().unwrap_or("");
        if first_seg.eq_ignore_ascii_case("send") {
            let phone = query_param(url, "phone").map(|p| normalize_phone(&p));
            let text = query_param(url, "text");
            return build_send_url(phone.as_deref(), text.as_deref());
        }
        let digits = normalize_phone(first_seg);
        let text = query_param(url, "text");
        if !digits.is_empty() || text.is_some() {
            return build_send_url((!digits.is_empty()).then_some(digits.as_str()), text.as_deref());
        }
        return None;
    }

    if host == "chat.whatsapp.com" {
        let code = path.trim_start_matches('/').split('/').next().unwrap_or("");
        if !code.is_empty() {
            return build_accept_url(code);
        }
        return None;
    }

    if host == "web.whatsapp.com" {
        let mut out = url.clone();
        let _ = out.set_scheme("https");
        return Some(out.to_string());
    }

    None
}

fn query_param(url: &Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
}

fn normalize_phone(raw: &str) -> String {
    raw.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn build_send_url(phone: Option<&str>, text: Option<&str>) -> Option<String> {
    let phone = phone.map(str::trim).filter(|p| !p.is_empty());
    let text = text.filter(|t| !t.is_empty());
    if phone.is_none() && text.is_none() {
        return Some("https://web.whatsapp.com/".to_string());
    }

    let mut out = Url::parse("https://web.whatsapp.com/send").ok()?;
    {
        let mut pairs = out.query_pairs_mut();
        if let Some(p) = phone {
            pairs.append_pair("phone", p);
        }
        if let Some(t) = text {
            pairs.append_pair("text", t);
        }
    }
    Some(out.to_string())
}

fn build_accept_url(code: &str) -> Option<String> {
    let code = code.trim();
    if code.is_empty() {
        return None;
    }
    let mut out = Url::parse("https://web.whatsapp.com/accept").ok()?;
    out.query_pairs_mut().append_pair("code", code);
    Some(out.to_string())
}

/// Inspect CLI arguments (excluding argv[0] and flags) for a supported WhatsApp URL.
pub fn extract_deep_link_from_args<I, S>(args: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter()
        .skip(1)
        .filter(|arg| !arg.as_ref().starts_with('-'))
        .find_map(|arg| parse_whatsapp_url(arg.as_ref()))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SingleInstancePayload {
    url: Option<String>,
}

/// Try forwarding a deep-link (or focus request) to an already-running instance.
/// Returns `true` if another instance received the message and this process should exit.
#[cfg(target_os = "windows")]
pub fn try_forward_to_running_instance(url: Option<&str>) -> bool {
    use std::io::Write;

    let payload = match serde_json::to_string(&SingleInstancePayload {
        url: url.map(|s| s.to_string()),
    }) {
        Ok(p) => format!("{}\n", p),
        Err(_) => return false,
    };

    for attempt in 0..10 {
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(PIPE_NAME)
        {
            Ok(mut pipe) => {
                if pipe.write_all(payload.as_bytes()).is_ok() && pipe.flush().is_ok() {
                    info!("Forwarded invocation to running instance");
                    return true;
                }
                return false;
            }
            Err(err) if err.raw_os_error() == Some(231) && attempt < 9 => {
                // ERROR_PIPE_BUSY: server is rotating to a new pipe instance; retry briefly.
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            Err(_) => return false,
        }
    }

    false
}

#[cfg(target_os = "linux")]
fn linux_socket_path() -> std::path::PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime_dir.is_empty() {
            return std::path::PathBuf::from(runtime_dir).join("ar-whatsapp-manager.sock");
        }
    }
    std::env::temp_dir().join("ar-whatsapp-manager.sock")
}

#[cfg(target_os = "linux")]
pub fn try_forward_to_running_instance(url: Option<&str>) -> bool {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let sock = linux_socket_path();
    let payload = match serde_json::to_string(&SingleInstancePayload {
        url: url.map(|s| s.to_string()),
    }) {
        Ok(p) => format!("{}\n", p),
        Err(_) => return false,
    };

    if let Ok(mut stream) = UnixStream::connect(&sock) {
        if stream.write_all(payload.as_bytes()).is_ok() && stream.flush().is_ok() {
            info!("Forwarded invocation to running instance via {:?}", sock);
            return true;
        }
    }
    false
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn try_forward_to_running_instance(_url: Option<&str>) -> bool {
    false
}

/// Spawn the single-instance IPC listener that wakes the main window and opens
/// any incoming WhatsApp deep-link URLs.
#[cfg(target_os = "windows")]
pub fn spawn_instance_listener(
    app: AppHandle<CefRuntime>,
    account_manager: Arc<AccountManager>,
) {
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::net::windows::named_pipe::ServerOptions;

    tauri::async_runtime::spawn(async move {
        let mut first = true;
        loop {
            let mut opts = ServerOptions::new();
            opts.access_inbound(true).access_outbound(true);
            if first {
                opts.first_pipe_instance(true);
                first = false;
            }

            let server = match opts.create(PIPE_NAME) {
                Ok(s) => s,
                Err(err) => {
                    warn!("Failed to create single-instance pipe {}: {}", PIPE_NAME, err);
                    break;
                }
            };

            if let Err(err) = server.connect().await {
                warn!("Single-instance pipe connect failed: {}", err);
                continue;
            }

            let app_clone = app.clone();
            let mgr_clone = account_manager.clone();
            tauri::async_runtime::spawn(async move {
                let mut reader = BufReader::new(server);
                let mut line = String::new();
                if reader.read_line(&mut line).await.is_ok() {
                    handle_ipc_line(&line, &app_clone, &mgr_clone).await;
                }
            });
        }
    });
}

#[cfg(target_os = "linux")]
pub fn spawn_instance_listener(
    app: AppHandle<CefRuntime>,
    account_manager: Arc<AccountManager>,
) {
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::net::UnixListener;

    tauri::async_runtime::spawn(async move {
        let sock = linux_socket_path();
        let _ = std::fs::remove_file(&sock);
        let listener = match UnixListener::bind(&sock) {
            Ok(l) => l,
            Err(err) => {
                warn!("Failed to bind single-instance socket {:?}: {}", sock, err);
                return;
            }
        };

        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let app_clone = app.clone();
                    let mgr_clone = account_manager.clone();
                    tauri::async_runtime::spawn(async move {
                        let mut reader = BufReader::new(stream);
                        let mut line = String::new();
                        if reader.read_line(&mut line).await.is_ok() {
                            handle_ipc_line(&line, &app_clone, &mgr_clone).await;
                        }
                    });
                }
                Err(err) => {
                    warn!("Single-instance socket accept error: {}", err);
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            }
        }
    });
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn spawn_instance_listener(
    _app: AppHandle<CefRuntime>,
    _account_manager: Arc<AccountManager>,
) {
}

async fn handle_ipc_line(
    line: &str,
    _app: &AppHandle<CefRuntime>,
    account_manager: &Arc<AccountManager>,
) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return;
    }

    let url = serde_json::from_str::<SingleInstancePayload>(trimmed)
        .ok()
        .and_then(|p| p.url)
        .and_then(|u| parse_whatsapp_url(&u).or(Some(u)));

    if let Some(target_url) = url {
        info!("Received deep link from second instance: {}", target_url);
        if let Err(err) = account_manager.open_whatsapp_url(&target_url).await {
            warn!("Failed to open deep link {}: {}", target_url, err);
        }
    } else {
        debug!("Received focus ping from second instance");
        account_manager.focus_main_window();
    }
}

/// Check whether `whatsapp://` and `wa://` point to this executable on Windows.
#[cfg(target_os = "windows")]
pub fn is_protocol_registered() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe_str = exe.to_string_lossy().to_ascii_lowercase();
    query_protocol_command("whatsapp")
        .map(|cmd| cmd.to_ascii_lowercase().contains(&exe_str))
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
pub fn is_protocol_registered() -> bool {
    true
}

/// Register per-user (`HKCU\Software\Classes`) `whatsapp://` and `wa://` protocol handlers
/// on Windows. When `force` is `false`, leaves any third-party handler intact unless no
/// handler exists or the existing handler already belongs to `ar-whatsapp-manager`.
#[cfg(target_os = "windows")]
pub fn ensure_protocol_registered(force: bool) -> anyhow::Result<bool> {
    let exe = std::env::current_exe()?;
    let exe_str = exe.to_string_lossy();

    if !force {
        if let Some(existing) = query_protocol_command("whatsapp") {
            let lower = existing.to_ascii_lowercase();
            if lower.contains(&exe_str.to_ascii_lowercase()) {
                return Ok(true);
            }
            if !lower.contains("ar-whatsapp-manager") {
                debug!(
                    "Existing whatsapp:// handler points elsewhere ({}); skipping auto-overwrite",
                    existing
                );
                return Ok(false);
            }
        }
    }

    for scheme in ["whatsapp", "wa"] {
        register_windows_scheme(scheme, &exe_str)?;
    }
    info!("Registered whatsapp:// and wa:// protocol handlers for {}", exe_str);
    Ok(true)
}

#[cfg(not(target_os = "windows"))]
pub fn ensure_protocol_registered(_force: bool) -> anyhow::Result<bool> {
    Ok(true)
}

#[cfg(target_os = "windows")]
fn query_protocol_command(scheme: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let key = format!(r"HKCU\Software\Classes\{}\shell\open\command", scheme);
    let output = std::process::Command::new("reg")
        .args(["query", &key, "/ve"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .find(|line| line.contains("REG_SZ"))
        .map(|line| line.trim().to_string())
}

#[cfg(target_os = "windows")]
fn register_windows_scheme(scheme: &str, exe_path: &str) -> anyhow::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let base = format!(r"HKCU\Software\Classes\{}", scheme);
    let icon_key = format!(r"{}\DefaultIcon", base);
    let cmd_key = format!(r"{}\shell\open\command", base);
    let icon_val = format!("{},0", exe_path);
    let cmd_val = format!("\"{}\" \"%1\"", exe_path);

    let entries: &[(&str, &[&str])] = &[
        (&base, &["/ve", "/d", "URL:WhatsApp Protocol", "/f"]),
        (&base, &["/v", "URL Protocol", "/d", "", "/f"]),
        (&icon_key, &["/ve", "/d", &icon_val, "/f"]),
        (&cmd_key, &["/ve", "/d", &cmd_val, "/f"]),
    ];

    for (key, args) in entries {
        let status = std::process::Command::new("reg")
            .arg("add")
            .arg(key)
            .args(*args)
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
        if !status.success() {
            anyhow::bail!("reg add failed for {}", key);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{extract_deep_link_from_args, parse_whatsapp_url};

    #[test]
    fn test_parse_api_whatsapp_send_url() {
        let input = "https://api.whatsapp.com/send/?phone=%2B919680156978&text=Antigravity+Models&type=phone_number&app_absent=0";
        let out = parse_whatsapp_url(input).unwrap();
        assert_eq!(
            out,
            "https://web.whatsapp.com/send?phone=919680156978&text=Antigravity+Models"
        );
    }

    #[test]
    fn test_parse_whatsapp_scheme_send_url() {
        let input = "whatsapp://send/?phone=%2B919680156978&text=Antigravity+Models&type=phone_number&app_absent=0";
        let out = parse_whatsapp_url(input).unwrap();
        assert_eq!(
            out,
            "https://web.whatsapp.com/send?phone=919680156978&text=Antigravity+Models"
        );
    }

    #[test]
    fn test_parse_wa_me_and_wa_scheme() {
        assert_eq!(
            parse_whatsapp_url("https://wa.me/+919680156978?text=Hello%20World").unwrap(),
            "https://web.whatsapp.com/send?phone=919680156978&text=Hello+World"
        );
        assert_eq!(
            parse_whatsapp_url("wa://919680156978?text=Hi").unwrap(),
            "https://web.whatsapp.com/send?phone=919680156978&text=Hi"
        );
    }

    #[test]
    fn test_parse_chat_invite() {
        assert_eq!(
            parse_whatsapp_url("https://chat.whatsapp.com/AbCdEf123").unwrap(),
            "https://web.whatsapp.com/accept?code=AbCdEf123"
        );
        assert_eq!(
            parse_whatsapp_url("whatsapp://chat?code=AbCdEf123").unwrap(),
            "https://web.whatsapp.com/accept?code=AbCdEf123"
        );
    }

    #[test]
    fn test_extract_deep_link_from_args_skips_exe_and_flags() {
        let args = [
            "ar-whatsapp-manager.exe",
            "--minimized",
            "whatsapp://send?phone=919680156978",
        ];
        assert_eq!(
            extract_deep_link_from_args(args).unwrap(),
            "https://web.whatsapp.com/send?phone=919680156978"
        );
    }
}
