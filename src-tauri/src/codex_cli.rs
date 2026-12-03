//! Reads account limits through Codex's stdio app-server; authentication stays in the CLI.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::codex::{RateLimitReading, RateLimits};
use crate::snapshot::{LimitsError, LimitsErrorCode};

#[derive(Default)]
pub struct Source {
    pub home: Option<PathBuf>,
    pub reading: Option<RateLimitReading>,
    pub error: Option<LimitsError>,
    pub(crate) failures: u32,
}

impl Source {
    pub fn apply(&mut self, result: Result<RateLimitReading, LimitsError>) {
        match result {
            Ok(reading) => {
                self.reading = Some(reading);
                self.error = None;
                self.failures = 0;
            }
            Err(error) => {
                self.error = Some(error);
                self.failures = self.failures.saturating_add(1);
            }
        }
    }

    pub fn interval(&self, base: u64) -> Duration {
        Duration::from_secs(
            base.saturating_mul(1 << self.failures.saturating_sub(2).min(4))
                .min(1800),
        )
    }
}

pub fn resolve() -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|v| std::env::split_paths(&v).collect())
        .unwrap_or_default();
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let home = PathBuf::from(home);
        dirs.extend([home.join(".local/bin"), home.join(".bun/bin")]);
        let versions: Vec<_> = std::fs::read_dir(home.join(".nvm/versions/node"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        dirs.extend(
            newest_first(versions)
                .into_iter()
                .map(|dir| dir.join("bin")),
        );
    }
    dirs.extend([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]);
    #[cfg(windows)]
    let names = ["codex.exe", "codex.cmd"];
    #[cfg(not(windows))]
    let names = ["codex"];
    dirs.into_iter()
        .flat_map(|dir| names.map(|name| dir.join(name)))
        .find(|path| {
            let Ok(meta) = path.metadata() else {
                return false;
            };
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                meta.is_file() && meta.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                meta.is_file()
            }
        })
}

/// nvm names its folders `v<major>.<minor>.<patch>`. The first match wins, and
/// an older Node may carry a Codex that predates `app-server`, so the newest
/// goes first; a plain string sort would also put v9 after v22.
fn newest_first(mut dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    fn version(dir: &Path) -> Vec<u64> {
        dir.file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.trim_start_matches('v'))
            .map(|name| {
                name.split('.')
                    .map(|part| part.parse().unwrap_or(0))
                    .collect()
            })
            .unwrap_or_default()
    }
    dirs.sort_by_key(|dir| std::cmp::Reverse(version(dir)));
    dirs
}

fn failed(message: impl Into<String>) -> LimitsError {
    LimitsError::with_detail(LimitsErrorCode::CommandFailed, message)
}

pub fn parse_result(result: &Value, now: i64) -> Result<RateLimitReading, LimitsError> {
    // A multi-bucket response must select Codex, never an unrelated quota.
    let bucket =
        if let Some(buckets) = result.get("rateLimitsByLimitId").filter(|v| !v.is_null()) {
            buckets.get("codex")
        } else {
            result.get("rateLimits")
        }
        .ok_or_else(|| failed("Codex rate-limit bucket is unavailable"))?;
    let limits: RateLimits = serde_json::from_value(bucket.clone())
        .map_err(|_| LimitsError::new(LimitsErrorCode::UnreadableOutput))?;
    limits
        .reading(now)
        .ok_or_else(|| failed("Codex returned no usable rate-limit windows"))
}

pub fn read(
    program: &Path,
    home: &Path,
    cwd: &Path,
    timeout: Duration,
) -> Result<RateLimitReading, LimitsError> {
    let mut command = crate::usage_cli::command(program);
    command
        .args([
            "app-server",
            "--listen",
            "stdio://",
            "-c",
            "analytics.enabled=false",
        ])
        .env("CODEX_HOME", home)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            LimitsError::new(LimitsErrorCode::CommandNotFound)
        } else {
            failed(format!("Could not start Codex: {e}"))
        }
    })?;
    let mut input = child.stdin.take().expect("piped stdin");
    let output = child.stdout.take().expect("piped stdout");
    let (tx, rx) = mpsc::sync_channel(8);
    let _reader = std::thread::spawn(move || {
        let mut output = BufReader::new(output);
        loop {
            // Bound a protocol line even when a broken CLI never writes a newline.
            let mut line = Vec::new();
            let read = std::io::Read::take(&mut output, 1024 * 1024).read_until(b'\n', &mut line);
            match read {
                Ok(0) | Err(_) => break,
                Ok(_) if line.len() >= 1024 * 1024 => break,
                _ => {
                    if tx.send(serde_json::from_slice::<Value>(&line)).is_err() {
                        break;
                    }
                }
            }
        }
    });
    let deadline = Instant::now() + timeout;
    let result = (|| {
        writeln!(input, "{}", json!({"id":1,"method":"initialize","params":{"clientInfo":{"name":"ai_usage_widget","version":env!("CARGO_PKG_VERSION")}}}))
            .map_err(|_| failed("Could not initialize Codex"))?;
        let mut initialized = false;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let value = rx
                .recv_timeout(remaining)
                .map_err(|e| match e {
                    mpsc::RecvTimeoutError::Timeout => LimitsError::new(LimitsErrorCode::TimedOut),
                    _ => failed("Codex closed its output before reporting limits"),
                })?
                .map_err(|_| LimitsError::new(LimitsErrorCode::UnreadableOutput))?;
            let expected = if initialized { 2 } else { 1 };
            if value.get("id").and_then(Value::as_i64) != Some(expected) {
                continue;
            }
            if value.get("error").is_some() {
                // Avoid forwarding arbitrary server payloads, which may contain account details.
                return Err(failed(
                    "Codex rejected the request; check CLI version and sign-in",
                ));
            }
            if initialized {
                return parse_result(&value["result"], crate::collector::now());
            }
            if value.get("result").is_none() {
                return Err(failed("Invalid Codex initialization response"));
            }
            writeln!(input, "{}", json!({"method":"initialized"}))
                .map_err(|_| failed("Codex input closed"))?;
            writeln!(
                input,
                "{}",
                json!({"id":2,"method":"account/rateLimits/read"})
            )
            .map_err(|_| failed("Codex input closed"))?;
            initialized = true;
        }
    })();
    drop(input);
    drop(rx);
    let _ = child.kill();
    let _ = child.wait();
    // Descendants can inherit stdout; do not let their pipe lifetime defeat the timeout.
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response() -> Value {
        json!({"rateLimitsByLimitId":{"codex":{"primary":{"usedPercent":42,"windowDurationMins":10080,"resetsAt":2000},"secondary":null}}})
    }

    #[test]
    fn nvm_versions_are_tried_newest_first() {
        let dirs = ["v9.11.2", "v22.3.0", "v18.20.4", "v22.10.0"]
            .map(PathBuf::from)
            .to_vec();
        let names: Vec<_> = newest_first(dirs)
            .into_iter()
            .map(|dir| dir.display().to_string())
            .collect();
        assert_eq!(names, ["v22.10.0", "v22.3.0", "v18.20.4", "v9.11.2"]);
    }

    #[test]
    fn weekly_primary_is_weekly_and_expired_windows_are_cleared() {
        let reading = parse_result(&response(), 1000).unwrap();
        assert!(reading.limits(1000).session.is_none());
        assert_eq!(reading.limits(1000).week_all.unwrap().percent_used, 42.0);
        assert_eq!(reading.limits(2001).week_all.unwrap().percent_used, 0.0);
    }

    #[test]
    fn unrelated_empty_and_invalid_buckets_do_not_replace_limits() {
        for value in [
            json!({"rateLimitsByLimitId":{"other":{}}, "rateLimits":{"primary":{"usedPercent":5,"windowDurationMins":300}}}),
            json!({"rateLimits":{}}),
            json!({"rateLimits":{"primary":{"usedPercent":-1,"windowDurationMins":300}}}),
            json!({"rateLimits":{"primary":{"usedPercent":1,"windowDurationMins":0}}}),
        ] {
            assert!(parse_result(&value, 1000).is_err());
        }
        let legacy = json!({"rateLimits":{"primary":{"usedPercent":5,"windowDurationMins":300}}});
        assert_eq!(
            parse_result(&legacy, 1000)
                .unwrap()
                .limits(1000)
                .session
                .unwrap()
                .resets_at,
            0
        );
    }

    #[test]
    fn failure_keeps_the_last_reading_and_success_resets_backoff() {
        let mut source = Source::default();
        source.apply(parse_result(&response(), 1000));
        for _ in 0..10 {
            source.apply(Err(failed("offline")));
        }
        assert_eq!(source.reading.as_ref().unwrap().read_at, 1000);
        assert_eq!(source.interval(180), Duration::from_secs(1800));
        source.apply(parse_result(&response(), 2000));
        assert!(source.error.is_none());
        assert_eq!(source.interval(180), Duration::from_secs(180));
    }

    #[cfg(unix)]
    fn fake(script: &str) -> (tempfile::TempDir, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("codex");
        std::fs::write(&path, format!("#!/bin/sh\n{script}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        (dir, path)
    }

    #[test]
    #[cfg(unix)]
    fn handshake_ignores_notifications_and_cleans_up_a_persistent_server() {
        let (dir, program) = fake(
            r#"
read -r init
case "$init" in *initialize*) ;; *) exit 1 ;; esac
printf '%s\n' '{"method":"notice"}' '{"id":1,"result":{}}'
read -r initialized
read -r request
case "$request" in *account/rateLimits/read*) ;; *) exit 2 ;; esac
printf '%s\n' '{"id":2,"result":{"rateLimits":{"primary":{"usedPercent":7,"windowDurationMins":300}}}}'
while read -r line; do :; done
"#,
        );
        let reading = read(&program, dir.path(), dir.path(), Duration::from_secs(2)).unwrap();
        assert_eq!(reading.limits(0).session.unwrap().percent_used, 7.0);
    }

    #[test]
    #[cfg(unix)]
    fn timeout_kills_and_reaps_the_server() {
        let (dir, program) = fake("while read -r line; do :; done\n");
        let start = Instant::now();
        let error = read(&program, dir.path(), dir.path(), Duration::from_millis(50)).unwrap_err();
        assert_eq!(error.code, LimitsErrorCode::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    #[ignore = "runs the installed Codex CLI and reads account limits"]
    fn real_cli_reports_limits() {
        let program = resolve().expect("Codex CLI");
        let home = crate::codex::sessions_dir(None)
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let cwd = tempfile::tempdir().unwrap();
        let reading =
            read(&program, &home, cwd.path(), Duration::from_secs(30)).expect("Codex limits");
        println!(
            "Codex CLI limits: {:?}",
            reading.limits(crate::collector::now())
        );
    }
}
