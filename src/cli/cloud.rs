//! Sign in to Repro Cloud from the terminal, the way `gh auth login` does.
//!
//! The CLI asks the server for a short code, the user approves it in the
//! browser, and the CLI keeps the token it is given. Requests go through
//! `curl`, which ships with Windows 10 and later, macOS and most Linux, so
//! Repro still needs no third-party crates.
//!
//! The token never appears on a command line: `curl` reads its settings from
//! standard input.

use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, fs, thread};

use repro::json::Value;

use super::ui::Ui;

/// Where Repro Cloud lives. `REPRO_CLOUD_URL` points the CLI somewhere else,
/// for example `http://localhost:3000` while testing.
const DEFAULT_URL: &str = "https://repro.mantitup.tech";

fn base_url() -> String {
    env::var("REPRO_CLOUD_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_URL.to_owned())
        .trim_end_matches('/')
        .to_owned()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

// ---- Talking to the server through curl -----------------------------------

enum CallError {
    /// The server said no: a missing, expired or revoked token.
    Denied,
    Failed(String),
}

impl From<String> for CallError {
    fn from(message: String) -> Self {
        CallError::Failed(message)
    }
}

/// A string for curl's `--config` format: quoted, with `\` and `"` escaped.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Plain `http` is only for talking to your own computer while testing.
fn check_url(url: &str) -> Result<(), String> {
    let local = ["http://localhost", "http://127.0.0.1", "http://[::1]"]
        .iter()
        .any(|prefix| {
            url.strip_prefix(prefix).is_some_and(|rest| {
                rest.is_empty() || rest.starts_with(':') || rest.starts_with('/')
            })
        });
    if url.starts_with("https://") || local {
        Ok(())
    } else {
        Err(format!("Repro Cloud needs an https address, not {url}."))
    }
}

/// POST `body` as JSON. Returns the status code and the JSON reply.
fn post(
    base: &str,
    path: &str,
    bearer: Option<&str>,
    body: &Value,
) -> Result<(u16, Value), String> {
    post_text(base, path, bearer, &body.write(""))
}

/// POST text that is already JSON. The body goes through a temporary file that
/// only this user can read, which is removed afterwards.
fn post_text(
    base: &str,
    path: &str,
    bearer: Option<&str>,
    body: &str,
) -> Result<(u16, Value), String> {
    check_url(base)?;
    let file = env::temp_dir().join(format!(
        "repro-{}-{}.json",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos())
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(&file)
        .and_then(|mut f| f.write_all(body.as_bytes()))
        .map_err(|err| format!("Could not prepare the request: {err}"))?;
    let result = send(base, path, bearer, &file);
    let _ = fs::remove_file(&file);
    result
}

fn send(
    base: &str,
    path: &str,
    bearer: Option<&str>,
    body: &std::path::Path,
) -> Result<(u16, Value), String> {
    let mut config = format!(
        "url = {}\nrequest = \"POST\"\n",
        quote(&format!("{base}{path}"))
    );
    config.push_str("header = \"content-type: application/json\"\n");
    if let Some(token) = bearer {
        config.push_str(&format!(
            "header = {}\n",
            quote(&format!("authorization: Bearer {token}"))
        ));
    }
    config.push_str(&format!(
        "data-binary = {}\n",
        quote(&format!("@{}", body.display()))
    ));

    let mut child = Command::new("curl")
        .args(["--silent", "--show-error", "--max-time", "30", "--proto", "=http,https"])
        .args(["--write-out", "\n%{http_code}", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| match err.kind() {
            io::ErrorKind::NotFound => {
                "Repro Cloud needs curl, and it was not found on your PATH.\nInstall curl and run the command again.".to_owned()
            }
            _ => format!("Could not run curl: {err}"),
        })?;
    child
        .stdin
        .take()
        .ok_or("Could not talk to curl.")?
        .write_all(config.as_bytes())
        .map_err(|err| format!("Could not talk to curl: {err}"))?;
    let output = child.wait_with_output().map_err(|err| err.to_string())?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Could not reach Repro Cloud at {base}.\n{}",
            why.trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let (reply, status) = text
        .rsplit_once('\n')
        .ok_or("Repro Cloud sent an unreadable reply.")?;
    let status = status
        .trim()
        .parse()
        .map_err(|_| "Repro Cloud sent an unreadable reply.")?;
    let value = Value::parse(reply)
        .map_err(|_| format!("Repro Cloud sent an unreadable reply (status {status})."))?;
    Ok((status, value))
}

fn object(members: &[(&str, &str)]) -> Value {
    Value::Object(
        members
            .iter()
            .map(|(key, value)| ((*key).to_owned(), Value::String((*value).to_owned())))
            .collect(),
    )
}

fn text(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "Repro Cloud sent an unexpected reply.".to_owned())
}

fn number(value: &Value, key: &str) -> Option<u64> {
    match value.get(key) {
        Some(Value::Number(digits)) => digits.parse().ok(),
        _ => None,
    }
}

// ---- Saved sign-in ---------------------------------------------------------

struct Credentials {
    url: String,
    access: String,
    refresh: String,
    /// Seconds since 1970 when the access token stops working.
    expires: u64,
}

fn credentials_path() -> Option<PathBuf> {
    let folder = if cfg!(windows) {
        PathBuf::from(env::var_os("APPDATA")?)
    } else if let Some(dir) = env::var_os("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty()) {
        PathBuf::from(dir)
    } else {
        PathBuf::from(env::var_os("HOME")?).join(".config")
    };
    Some(folder.join("repro").join("credentials.json"))
}

fn load() -> Option<Credentials> {
    let value = Value::parse(&fs::read_to_string(credentials_path()?).ok()?).ok()?;
    Some(Credentials {
        url: text(&value, "url").ok()?,
        access: text(&value, "access").ok()?,
        refresh: text(&value, "refresh").ok()?,
        expires: number(&value, "expires")?,
    })
}

fn save(credentials: &Credentials) -> io::Result<()> {
    let path = credentials_path()
        .ok_or_else(|| io::Error::other("Could not find a place to keep your sign-in."))?;
    fs::create_dir_all(path.parent().unwrap())?;
    let value = Value::Object(vec![
        ("url".to_owned(), Value::String(credentials.url.clone())),
        (
            "access".to_owned(),
            Value::String(credentials.access.clone()),
        ),
        (
            "refresh".to_owned(),
            Value::String(credentials.refresh.clone()),
        ),
        (
            "expires".to_owned(),
            Value::Number(credentials.expires.to_string()),
        ),
    ]);
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // Only you may read the file.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(value.write("  ").as_bytes())
}

fn forget() -> Result<(), String> {
    let path = credentials_path().ok_or("Cannot locate the saved sign-in.")?;
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("Could not remove the saved sign-in: {err}")),
    }
}

fn from_tokens(base: &str, reply: &Value) -> Result<Credentials, String> {
    Ok(Credentials {
        url: base.to_owned(),
        access: text(reply, "access")?,
        refresh: text(reply, "refresh")?,
        expires: now() + number(reply, "expires_in").unwrap_or(3600),
    })
}

// ---- Server calls ----------------------------------------------------------

struct Me {
    email: String,
    /// The GitHub username, when the server knows it.
    username: Option<String>,
    plan: String,
}

fn me(credentials: &Credentials) -> Result<Me, CallError> {
    let (status, reply) = post(
        &credentials.url,
        "/api/d/me",
        Some(&credentials.access),
        &object(&[]),
    )?;
    match status {
        200 => Ok(Me {
            email: text(&reply, "email")?,
            username: text(&reply, "username").ok(),
            plan: text(&reply, "plan")?,
        }),
        401 => Err(CallError::Denied),
        other => Err(CallError::Failed(format!(
            "Repro Cloud answered with status {other}."
        ))),
    }
}

/// Trade the refresh token for a new pair, without saving it.
fn renew(credentials: &Credentials) -> Result<Credentials, CallError> {
    let (status, reply) = post(
        &credentials.url,
        "/api/d/refresh",
        None,
        &object(&[("refresh", &credentials.refresh)]),
    )?;
    match status {
        200 => Ok(from_tokens(&credentials.url, &reply)?),
        401 => Err(CallError::Denied),
        other => Err(CallError::Failed(format!(
            "Repro Cloud answered with status {other}."
        ))),
    }
}

fn refresh(credentials: &Credentials) -> Result<Credentials, CallError> {
    let fresh = renew(credentials)?;
    save(&fresh).map_err(|err| err.to_string())?;
    Ok(fresh)
}

/// End a sign-in on the server. Says whether the server confirmed it.
fn revoke(credentials: &Credentials) -> bool {
    let call = |current: &Credentials| {
        post(
            &current.url,
            "/api/d/revoke",
            Some(&current.access),
            &object(&[]),
        )
    };
    match call(credentials) {
        Ok((200, _)) => true,
        // A short-lived access token may have expired while the device is still signed in.
        Ok((401, _)) => renew(credentials).is_ok_and(|fresh| matches!(call(&fresh), Ok((200, _)))),
        _ => false,
    }
}

// ---- Commands --------------------------------------------------------------

fn computer_name() -> String {
    ["COMPUTERNAME", "HOSTNAME", "HOST"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "this computer".to_owned())
}

fn open_browser(url: &str) {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/c", "start", ""]);
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let _ = command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Ask the user to approve this computer in the browser. Saves and returns the sign-in.
fn login_flow(ui: &Ui) -> Result<Credentials, String> {
    let base = base_url();
    let (status, start) = post(
        &base,
        "/api/d/start",
        None,
        &object(&[("name", &computer_name())]),
    )?;
    if status != 200 {
        return Err(format!(
            "Repro Cloud would not start a sign-in (status {status}). Try again in a minute."
        ));
    }
    let device_code = text(&start, "device_code")?;
    let code = text(&start, "user_code")?;
    let page = text(&start, "verification_url")?;
    let direct = text(&start, "verification_url_complete")?;
    let mut interval = number(&start, "interval").unwrap_or(5).max(2);
    let deadline =
        Instant::now() + Duration::from_secs(number(&start, "expires_in").unwrap_or(600));

    repro::note!("Your code: {}", ui.paint(super::ui::Color::Bold, &code));
    if io::stdin().is_terminal() {
        repro::note!("Press Enter to open {page} in your browser...");
        let _ = io::stdin().read_line(&mut String::new());
        open_browser(&direct);
        repro::note!("If it did not open, go to {page} and type the code.");
    } else {
        repro::note!("Open {page} in a browser and type the code.");
    }
    repro::note!("Waiting for you to approve...");

    while Instant::now() < deadline {
        thread::sleep(Duration::from_secs(interval));
        let (status, reply) = post(
            &base,
            "/api/d/poll",
            None,
            &object(&[("device_code", &device_code)]),
        )?;
        if status == 429 {
            interval += 5;
            continue;
        }
        if status != 200 {
            return Err(
                "The sign-in was cancelled or has expired. Run the command again.".to_owned(),
            );
        }
        match text(&reply, "status")?.as_str() {
            "ok" => {
                let credentials = from_tokens(&base, &reply)?;
                let previous = load();
                save(&credentials)
                    .map_err(|err| format!("Signed in, but could not save it: {err}"))?;
                // Otherwise this computer would be listed twice. The new sign-in works
                // either way, and the old one can still be disconnected in the dashboard.
                if let Some(previous) = previous {
                    revoke(&previous);
                }
                return Ok(credentials);
            }
            "slow_down" => interval += 5,
            "denied" => {
                return Err(
                    "You denied the request in the browser. Nothing was connected.".to_owned(),
                );
            }
            "expired" => break,
            _ => {}
        }
    }
    Err("The code expired before it was approved. Run the command again.".to_owned())
}

/// Report who the saved sign-in belongs to.
fn announce(ui: &Ui, who: &Me) {
    let name = match &who.username {
        Some(username) => format!("@{username} ({})", who.email),
        None => who.email.clone(),
    };
    ui.ok(format!("Connected as {name}, {} plan", who.plan));
}

pub fn login(ui: &Ui) -> Result<(), String> {
    ui.banner("login", "");
    let credentials = login_flow(ui)?;
    announce(ui, &me(&credentials).map_err(describe)?);
    Ok(())
}

pub fn logout(ui: &Ui) -> Result<(), String> {
    let Some(credentials) = load() else {
        ui.info("You were not connected.");
        return Ok(());
    };
    let revoked = revoke(&credentials);
    forget()?;
    if revoked {
        ui.ok("Signed out of Repro Cloud.");
    } else {
        ui.warn("Signed out locally. Cloud revocation was not confirmed. Remove this device in your dashboard.");
    }
    Ok(())
}

pub fn whoami(ui: &Ui) -> Result<(), String> {
    let Some(credentials) = load().filter(|saved| saved.url == base_url()) else {
        return Err("You are not connected. Run `repro login`.".to_owned());
    };
    match use_signed_in(credentials) {
        Ok((_, who)) => {
            announce(ui, &who);
            Ok(())
        }
        Err(CallError::Denied) => Err("Your sign-in has ended. Run `repro login`.".to_owned()),
        Err(err) => Err(describe(err)),
    }
}

/// Check a saved sign-in, renewing it when it is about to run out.
fn use_signed_in(mut credentials: Credentials) -> Result<(Credentials, Me), CallError> {
    if credentials.expires <= now() + 60 {
        credentials = refresh(&credentials)?;
    }
    match me(&credentials) {
        Err(CallError::Denied) => {
            credentials = refresh(&credentials)?;
            let who = me(&credentials)?;
            Ok((credentials, who))
        }
        other => other.map(|who| (credentials, who)),
    }
}

fn describe(err: CallError) -> String {
    match err {
        CallError::Denied => {
            "Repro Cloud did not accept your sign-in. Run `repro login`.".to_owned()
        }
        CallError::Failed(message) => message,
    }
}

/// What every Pro command starts with: be signed in, asking to connect if not.
fn ensure_signed_in(ui: &Ui) -> Result<(Credentials, Me), String> {
    let saved = load().filter(|saved| saved.url == base_url());
    if let Some(credentials) = saved {
        match use_signed_in(credentials) {
            Ok(signed_in) => return Ok(signed_in),
            Err(CallError::Denied) => {}
            Err(err) => return Err(describe(err)),
        }
    }
    ui.info("Not connected to Repro Cloud yet.");
    let credentials = login_flow(ui)?;
    let who = me(&credentials).map_err(describe)?;
    Ok((credentials, who))
}

/// Check the sign-in and the plan, then point to what Repro Cloud can do.
pub fn cloud(ui: &Ui) -> Result<(), String> {
    ui.banner("cloud", "");
    let (_, who) = ensure_signed_in(ui)?;
    announce(ui, &who);
    if who.plan != "pro" {
        return Err(format!(
            "Repro Cloud is part of Repro Pro.\nSee the plans at {}/pricing",
            base_url()
        ));
    }
    ui.info("Share a reproduction: repro share <folder>");
    ui.info(format!("Your links and devices: {}/app", base_url()));
    Ok(())
}

// ---- Sharing ---------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareOptions {
    pub folder: PathBuf,
    /// `1d`, `7d`, `30d` or `never`.
    pub expires: String,
    /// GitHub usernames allowed to open the link. Empty means anyone with it.
    pub only: Vec<String>,
    /// Skip the question. Uploads still list what they send.
    pub yes: bool,
}

const MAX_FILES: usize = 300;
const MAX_FILE: u64 = 200 * 1024;
const MAX_TOTAL: usize = 1024 * 1024;
const SKIPPED_FOLDERS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "dist",
    "build",
    ".next",
    ".turbo",
    "coverage",
    ".cache",
];

struct Collected {
    files: Vec<(String, String)>,
    /// Left out, and why.
    skipped: Vec<(String, &'static str)>,
}

fn collect(root: &std::path::Path) -> io::Result<Collected> {
    let mut found = Collected {
        files: Vec::new(),
        skipped: Vec::new(),
    };
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let mut entries: Vec<_> = fs::read_dir(&dir)?.collect::<Result<_, _>>()?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                found.skipped.push((relative, "a link"));
            } else if repro::project::looks_like_credentials(&name) {
                found.skipped.push((relative, "may contain secrets"));
            } else if kind.is_dir() {
                if SKIPPED_FOLDERS.contains(&name.to_ascii_lowercase().as_str()) {
                    found.skipped.push((
                        format!("{relative}/"),
                        "a folder that is not part of the bug",
                    ));
                } else {
                    pending.push(path);
                }
            } else if !kind.is_file() {
                found.skipped.push((relative, "not a regular file"));
            } else if entry.metadata()?.len() > MAX_FILE {
                found.skipped.push((relative, "over 200 KB"));
            } else {
                match fs::read_to_string(&path) {
                    Ok(content) => found.files.push((relative, content)),
                    Err(_) => found.skipped.push((relative, "not a text file")),
                }
            }
        }
    }
    found.files.sort();
    Ok(found)
}

/// The text of the first ```text block after `Expected failure:` in the README.
fn expected_failure(readme: &str) -> String {
    readme
        .split_once("Expected failure:")
        .and_then(|(_, rest)| rest.split_once("```text\n"))
        .and_then(|(_, rest)| rest.split_once("\n```"))
        .map(|(text, _)| text.to_owned())
        .unwrap_or_default()
}

fn kilobytes(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

pub fn ask(question: &str) -> bool {
    repro::note!("{question} [y/N]");
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

pub fn share(options: &ShareOptions, ui: &Ui) -> Result<(), String> {
    ui.banner("share", options.folder.display());
    // Derive metadata only from the same reviewed, size-limited files we upload.
    let found =
        collect(&options.folder).map_err(|err| format!("Could not read the folder: {err}"))?;
    let readme = found
        .files
        .iter()
        .find(|(path, _)| path == "README.md")
        .map(|(_, content)| content.as_str())
        .ok_or("Choose a Repro folder with a regular README.md under 200 KB.")?;
    let title = readme
        .strip_prefix("# Reproduction of ")
        .and_then(|rest| rest.lines().next())
        .ok_or("Choose a folder Repro made, with its README.md. Run `repro reduce` or `repro scan` first.")?
        .trim()
        .to_owned();
    let total: usize = found.files.iter().map(|(_, content)| content.len()).sum();
    if found.files.len() > MAX_FILES || total > MAX_TOTAL {
        return Err(format!(
            "This folder is too big to share ({} files, {}). A share holds at most {MAX_FILES} files and 1 MB.",
            found.files.len(),
            kilobytes(total)
        ));
    }

    // Nothing leaves this computer until the person has seen the list.
    ui.info(format!(
        "Files to upload ({}, {}):",
        found.files.len(),
        kilobytes(total)
    ));
    for (path, content) in &found.files {
        repro::note!("  {path}  ({})", kilobytes(content.len()));
    }
    if !found.skipped.is_empty() {
        ui.info("Left out:");
        for (path, why) in &found.skipped {
            repro::note!("  {path}  ({why})");
        }
    }
    let who = match options.only.as_slice() {
        [] => "anyone with the link".to_owned(),
        only => format!(
            "only {}",
            only.iter()
                .map(|name| format!("@{name}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    repro::note!("Who can open it: {who}. Expires: {}.", options.expires);
    if io::stdin().is_terminal() {
        if !options.yes && !ask("Upload these files to Repro Cloud?") {
            return Err("Nothing was uploaded.".to_owned());
        }
    } else if !options.yes {
        return Err(
            "Uploads are always explicit. Run this in a terminal, or add --yes to confirm."
                .to_owned(),
        );
    }

    let (credentials, who) = ensure_signed_in(ui)?;
    if who.plan != "pro" {
        return Err(format!(
            "Sharing is part of Repro Pro.\nSee the plans at {}/pricing",
            base_url()
        ));
    }
    let body = Value::Object(vec![
        ("title".to_owned(), Value::String(title)),
        ("output".to_owned(), Value::String(expected_failure(readme))),
        ("expires".to_owned(), Value::String(options.expires.clone())),
        (
            "files".to_owned(),
            Value::Array(
                found
                    .files
                    .into_iter()
                    .map(|(path, content)| {
                        Value::Object(vec![
                            ("path".to_owned(), Value::String(path)),
                            ("content".to_owned(), Value::String(content)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    let body = if options.only.is_empty() {
        body
    } else if let Value::Object(mut members) = body {
        members.push((
            "only".to_owned(),
            Value::Array(options.only.iter().cloned().map(Value::String).collect()),
        ));
        Value::Object(members)
    } else {
        body
    };
    let (status, reply) = post_text(
        &credentials.url,
        "/api/d/share",
        Some(&credentials.access),
        &body.write(""),
    )?;
    match status {
        200 => {
            ui.ok("Uploaded");
            repro::say!("{}", text(&reply, "url")?);
            Ok(())
        }
        401 => Err("Repro Cloud did not accept your sign-in. Run `repro login`.".to_owned()),
        402 => Err(format!(
            "Sharing is part of Repro Pro.\nSee the plans at {}/pricing",
            base_url()
        )),
        429 => Err("You have shared a lot in the last hour. Try again later.".to_owned()),
        422 => {
            let names: Vec<_> = reply
                .get("users")
                .map(Value::items)
                .unwrap_or_default()
                .iter()
                .filter_map(Value::as_str)
                .map(|name| format!("@{name}"))
                .collect();
            Err(format!(
                "GitHub has no personal account named {}. Nothing was uploaded. Check the names after --only.",
                names.join(" or ")
            ))
        }
        503 => Err(
            "Repro Cloud could not check the names after --only with GitHub. Nothing was uploaded. Try again in a minute."
                .to_owned(),
        ),
        400 => Err(
            "Repro Cloud could not accept these files. Check the limits in the docs.".to_owned(),
        ),
        other => Err(format!("Repro Cloud answered with status {other}.")),
    }
}

/// The request and API answers of an error an app reported.
pub fn crash(id: &str, ui: &Ui) -> Result<Value, String> {
    ui.info(format!(
        "{id} is not in this project, so it is loaded from Repro Cloud"
    ));
    let (credentials, _) = ensure_signed_in(ui)?;
    let (status, reply) = post(
        &credentials.url,
        "/api/d/crash",
        Some(&credentials.access),
        &object(&[("id", id)]),
    )?;
    match status {
        200 => reply
            .get("replay")
            .filter(|replay| replay.get("error").is_some())
            .cloned()
            .ok_or_else(|| {
                "Repro Cloud has this error, but not the request that caused it. \
                 Set REPRO_SEND=replay where the app runs, or copy the file from its \
                 .repro/crashes folder."
                    .to_owned()
            }),
        402 => Err(format!(
            "Production errors are part of Repro Pro.\nSee the plans at {}/pricing",
            base_url()
        )),
        404 => Err(format!("No error of yours has the id {id}.")),
        other => Err(format!("Repro Cloud answered with status {other}.")),
    }
}

/// Stop a link from working. Takes the link or just its last part.
pub fn unshare(link: &str, ui: &Ui) -> Result<(), String> {
    let id = link
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_owned();
    let (credentials, _) = ensure_signed_in(ui)?;
    let (status, _) = post(
        &credentials.url,
        "/api/d/unshare",
        Some(&credentials.access),
        &object(&[("id", &id)]),
    )?;
    match status {
        200 => {
            ui.ok("That link no longer works.");
            Ok(())
        }
        404 | 400 => Err("No link of yours matches that.".to_owned()),
        other => Err(format!("Repro Cloud answered with status {other}.")),
    }
}
