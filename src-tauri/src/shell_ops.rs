use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::types::ActionResult;

/// Write a file via a sibling temp file + rename, falling back to in-place write on Windows
/// if the destination is momentarily held open.
pub fn write_file_atomic(file_path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = file_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory {}: {}", parent.display(), e))?;
        }
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let tmp_path = file_path.with_extension(format!(
        "{}.{}.{}.tmp",
        file_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("tmp"),
        std::process::id(),
        stamp
    ));
    fs::write(&tmp_path, content.as_bytes())
        .map_err(|e| format!("Failed to write temp file {}: {}", tmp_path.display(), e))?;

    if fs::rename(&tmp_path, file_path).is_err() {
        let write_res = fs::write(file_path, content.as_bytes())
            .map_err(|e| format!("Failed to write {}: {}", file_path.display(), e));
        let _ = fs::remove_file(&tmp_path);
        return write_res;
    }
    Ok(())
}

/// Copy an unreadable config file aside so it is not lost on subsequent saves.
pub fn backup_unreadable_file(file_path: &Path) -> Option<String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = format!("{}.corrupt-{}.bak", file_path.display(), stamp);
    match fs::copy(file_path, &backup) {
        Ok(_) => Some(backup),
        Err(_) => None,
    }
}

/// Normalize multi-line service commands into a single chained shell command.
pub fn normalize_shell_command(command: &str) -> String {
    let lines: Vec<&str> = command
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();

    if lines.len() <= 1 {
        return lines
            .first()
            .map(|s| (*s).to_owned())
            .unwrap_or_else(|| command.trim().to_owned());
    }

    let continuation = if cfg!(windows) { '^' } else { '\\' };
    let mut combined = String::new();

    for (i, line) in lines.iter().enumerate() {
        if i == 0 {
            combined.push_str(line);
            continue;
        }

        if combined.ends_with(continuation) {
            let trimmed = combined[..combined.len() - continuation.len_utf8()].trim_end();
            combined = format!("{} {}", trimmed, line);
        } else if combined.ends_with("&&")
            || combined.ends_with("||")
            || combined.ends_with('&')
            || combined.ends_with(';')
            || line.starts_with("&&")
            || line.starts_with("||")
        {
            combined = format!("{} {}", combined, line);
        } else {
            combined = format!("{} && {}", combined, line);
        }
    }

    combined
}

/// Resolve the baseline process environment (loading login-shell env on macOS/Linux when
/// launched from Finder/Dock without a terminal session).
pub fn load_login_shell_env() -> HashMap<String, String> {
    #[allow(unused_mut)]
    let mut env_map: HashMap<String, String> = std::env::vars().collect();

    #[cfg(not(windows))]
    {
        use std::collections::HashSet;
        let from_terminal = env_map.contains_key("SHLVL") || env_map.contains_key("TERM");
        if !from_terminal {
            let shell = env_map
                .get("SHELL")
                .cloned()
                .unwrap_or_else(|| {
                    if cfg!(target_os = "macos") {
                        "/bin/zsh".to_owned()
                    } else {
                        "/bin/sh".to_owned()
                    }
                });

            let mark = format!("__MSC_ENV_{:08x}__", rand::random::<u32>());
            let script = format!("printf '{}'; env; printf '{}'", mark, mark);
            if let Ok(output) = Command::new(&shell).args(["-ilc", &script]).output() {
                let text = String::from_utf8_lossy(&output.stdout);
                if let (Some(start), Some(end)) = (text.find(&mark), text.rfind(&mark)) {
                    if end > start + mark.len() {
                        let block = &text[start + mark.len()..end];
                        for line in block.lines() {
                            if let Some((k, v)) = line.split_once('=') {
                                if matches!(k, "PWD" | "OLDPWD" | "SHLVL" | "_") || k.is_empty() {
                                    continue;
                                }
                                env_map.insert(k.to_owned(), v.to_owned());
                            }
                        }
                    }
                }
            }
        }

        // Ensure common Homebrew / MacPorts / standard Unix bin dirs are present on PATH.
        let common_dirs = [
            "/opt/homebrew/bin",
            "/opt/homebrew/sbin",
            "/usr/local/bin",
            "/opt/local/bin",
            "/usr/bin",
            "/bin",
            "/usr/sbin",
            "/sbin",
        ];
        let existing = env_map.get("PATH").cloned().unwrap_or_default();
        let mut seen: HashSet<String> = existing
            .split(':')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_owned())
            .collect();
        let mut parts: Vec<String> = existing
            .split(':')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_owned())
            .collect();
        for dir in common_dirs {
            if !seen.contains(dir) {
                seen.insert(dir.to_owned());
                parts.push(dir.to_owned());
            }
        }
        env_map.insert("PATH".to_owned(), parts.join(":"));
    }

    env_map
}

#[tauri::command]
pub fn show_in_explorer(app: AppHandle, folder_path: String) -> ActionResult {
    let pb = Path::new(&folder_path);
    if !pb.is_dir() {
        return ActionResult {
            ok: false,
            error: Some(format!("Working directory does not exist: {}", folder_path)),
        };
    }

    match app.opener().open_path(&folder_path, None::<&str>) {
        Ok(_) => ActionResult {
            ok: true,
            error: None,
        },
        Err(e) => ActionResult {
            ok: false,
            error: Some(e.to_string()),
        },
    }
}

#[tauri::command]
pub fn open_terminal(folder_path: String) -> ActionResult {
    let pb = Path::new(&folder_path);
    if !pb.is_dir() {
        return ActionResult {
            ok: false,
            error: Some(format!("Working directory does not exist: {}", folder_path)),
        };
    }

    #[cfg(windows)]
    {
        if Command::new("wt.exe")
            .args(["-d", &folder_path])
            .current_dir(pb)
            .spawn()
            .is_ok()
        {
            return ActionResult {
                ok: true,
                error: None,
            };
        }

        return match Command::new("cmd.exe")
            .args(["/c", "start", "", "cmd.exe"])
            .current_dir(pb)
            .spawn()
        {
            Ok(_) => ActionResult {
                ok: true,
                error: None,
            },
            Err(e) => ActionResult {
                ok: false,
                error: Some(e.to_string()),
            },
        };
    }

    #[cfg(target_os = "macos")]
    {
        return match Command::new("open").args(["-a", "Terminal", &folder_path]).output() {
            Ok(out) if out.status.success() => ActionResult {
                ok: true,
                error: None,
            },
            Ok(out) => ActionResult {
                ok: false,
                error: Some(format!(
                    "Could not open Terminal: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                )),
            },
            Err(e) => ActionResult {
                ok: false,
                error: Some(format!("Could not open Terminal: {}", e)),
            },
        };
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let candidates: Vec<(&str, Vec<String>)> = vec![
            ("x-terminal-emulator", vec![]),
            ("xdg-terminal-exec", vec![]),
            ("gnome-terminal", vec![format!("--working-directory={}", folder_path)]),
            ("konsole", vec!["--workdir".to_owned(), folder_path.clone()]),
            ("xfce4-terminal", vec![format!("--working-directory={}", folder_path)]),
            ("xterm", vec![]),
        ];
        for (cmd, args) in candidates {
            if Command::new(cmd).args(&args).current_dir(pb).spawn().is_ok() {
                return ActionResult {
                    ok: true,
                    error: None,
                };
            }
        }
        ActionResult {
            ok: false,
            error: Some("No terminal emulator found.".to_owned()),
        }
    }
}

#[tauri::command]
pub fn write_clipboard(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| format!("Clipboard error: {}", e))?;
    cb.set_text(text)
        .map_err(|e| format!("Failed to write clipboard: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_multiline_commands_and_comments() {
        let cmd = "# comment\nmvn compile\nmvn spring-boot:run\n";
        assert_eq!(normalize_shell_command(cmd), "mvn compile && mvn spring-boot:run");

        let explicit = "echo one &&\necho two";
        assert_eq!(normalize_shell_command(explicit), "echo one && echo two");
    }
}
