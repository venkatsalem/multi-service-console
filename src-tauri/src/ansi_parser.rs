use std::sync::OnceLock;

use regex::Regex;

use crate::types::{AnsiSpan, LogLevel, LogStream};

pub struct ParsedAnsi {
    pub raw: String,
    pub spans: Vec<AnsiSpan>,
}

fn non_sgr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b\[[0-9;?]*[A-LN-Za-ln-z=><]|\x1b[()][AB012]|\x07")
            .unwrap()
    })
}

fn sgr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\x1b\[([0-9;]*)m").unwrap())
}

fn fg_color(code: u32) -> Option<&'static str> {
    match code {
        30 => Some("#4b5563"),
        31 => Some("#ef4444"),
        32 => Some("#22c55e"),
        33 => Some("#eab308"),
        34 => Some("#3b82f6"),
        35 => Some("#c084fc"),
        36 => Some("#06b6d4"),
        37 => Some("#e5e7eb"),
        90 => Some("#6b7280"),
        91 => Some("#f87171"),
        92 => Some("#4ade80"),
        93 => Some("#facc15"),
        94 => Some("#60a5fa"),
        95 => Some("#d8b4fe"),
        96 => Some("#22d3ee"),
        97 => Some("#ffffff"),
        _ => None,
    }
}

fn bg_color(code: u32) -> Option<&'static str> {
    match code {
        40 => Some("#1f2937"),
        41 => Some("rgba(239, 68, 68, 0.25)"),
        42 => Some("rgba(34, 197, 94, 0.25)"),
        43 => Some("rgba(234, 179, 8, 0.25)"),
        44 => Some("rgba(59, 130, 246, 0.25)"),
        45 => Some("rgba(192, 132, 252, 0.25)"),
        46 => Some("rgba(6, 182, 212, 0.25)"),
        47 => Some("rgba(229, 231, 235, 0.25)"),
        100 => Some("rgba(107, 114, 128, 0.3)"),
        101 => Some("rgba(248, 113, 113, 0.28)"),
        102 => Some("rgba(74, 222, 128, 0.28)"),
        103 => Some("rgba(250, 204, 21, 0.28)"),
        104 => Some("rgba(96, 165, 250, 0.28)"),
        105 => Some("rgba(216, 180, 254, 0.28)"),
        106 => Some("rgba(34, 211, 238, 0.28)"),
        107 => Some("rgba(255, 255, 255, 0.22)"),
        _ => None,
    }
}

fn ansi256_to_hex(n: u32) -> String {
    const TABLE16: [&str; 16] = [
        "#4b5563", "#ef4444", "#22c55e", "#eab308", "#3b82f6", "#c084fc", "#06b6d4", "#e5e7eb",
        "#6b7280", "#f87171", "#4ade80", "#facc15", "#60a5fa", "#d8b4fe", "#22d3ee", "#ffffff",
    ];
    if n < 16 {
        return TABLE16[n as usize].to_owned();
    }
    if n >= 232 {
        let v = (8 + (n.min(255) - 232) * 10) as u8;
        return format!("#{:02x}{:02x}{:02x}", v, v, v);
    }
    let idx = n - 16;
    let r = idx / 36;
    let g = (idx % 36) / 6;
    let b = idx % 6;
    let to_val = |c: u32| -> u8 { if c == 0 { 0 } else { (55 + c * 40) as u8 } };
    format!("#{:02x}{:02x}{:02x}", to_val(r), to_val(g), to_val(b))
}

pub fn parse_ansi_line(input: &str) -> ParsedAnsi {
    let cleaned = non_sgr_re().replace_all(input, "");
    let sgr = sgr_re();

    let mut spans: Vec<AnsiSpan> = Vec::new();
    let mut raw = String::new();
    let mut fg: Option<String> = None;
    let mut bg: Option<String> = None;
    let mut bold = false;
    let mut dim = false;
    let mut last_index = 0usize;

    for cap in sgr.captures_iter(&cleaned) {
        let full = cap.get(0).unwrap();
        if full.start() > last_index {
            let text = &cleaned[last_index..full.start()];
            raw.push_str(text);
            spans.push(AnsiSpan {
                text: text.to_owned(),
                fg: fg.clone(),
                bg: bg.clone(),
                bold: if bold { Some(true) } else { None },
                dim: if dim { Some(true) } else { None },
            });
        }

        let params_raw = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let codes: Vec<u32> = if params_raw.is_empty() {
            vec![0]
        } else {
            params_raw
                .split(';')
                .map(|part| part.parse::<u32>().unwrap_or(0))
                .collect()
        };

        let mut i = 0usize;
        while i < codes.len() {
            let code = codes[i];
            match code {
                0 => {
                    fg = None;
                    bg = None;
                    bold = false;
                    dim = false;
                }
                1 => bold = true,
                2 => dim = true,
                22 => {
                    bold = false;
                    dim = false;
                }
                39 => fg = None,
                49 => bg = None,
                38 | 48 => {
                    let mut color: Option<String> = None;
                    let mode = codes.get(i + 1).copied();
                    if mode == Some(5) {
                        if let Some(&c) = codes.get(i + 2) {
                            color = Some(ansi256_to_hex(c));
                        }
                        i += 2;
                    } else if mode == Some(2) {
                        if let (Some(&r), Some(&g), Some(&b)) =
                            (codes.get(i + 2), codes.get(i + 3), codes.get(i + 4))
                        {
                            color = Some(format!(
                                "#{:02x}{:02x}{:02x}",
                                r.min(255),
                                g.min(255),
                                b.min(255)
                            ));
                        }
                        i += 4;
                    } else {
                        i += 1;
                    }
                    if let Some(c) = color {
                        if code == 38 {
                            fg = Some(c);
                        } else {
                            bg = Some(c);
                        }
                    }
                }
                _ => {
                    if let Some(c) = fg_color(code) {
                        fg = Some(c.to_owned());
                    } else if let Some(c) = bg_color(code) {
                        bg = Some(c.to_owned());
                    }
                }
            }
            i += 1;
        }

        last_index = full.end();
    }

    if last_index < cleaned.len() {
        let text = &cleaned[last_index..];
        raw.push_str(text);
        spans.push(AnsiSpan {
            text: text.to_owned(),
            fg,
            bg,
            bold: if bold { Some(true) } else { None },
            dim: if dim { Some(true) } else { None },
        });
    }

    if spans.is_empty() {
        spans.push(AnsiSpan {
            text: String::new(),
            fg: None,
            bg: None,
            bold: None,
            dim: None,
        });
    }

    ParsedAnsi { raw, spans }
}

fn error_regexes() -> &'static [Regex] {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        vec![
            Regex::new(r"\b(ERROR|FATAL|SEVERE|CRITICAL|PANIC)\b").unwrap(),
            Regex::new(r"\b[A-Za-z0-9_.$]*(Exception|Error)\b(?::|\s|$)").unwrap(),
            Regex::new(r"\bTraceback \(most recent call last\):").unwrap(),
            Regex::new(r"^\s*Caused by:").unwrap(),
            Regex::new(r"\[ERROR\]").unwrap(),
            Regex::new(r"\bERR!\b").unwrap(),
            Regex::new(r"(?i)\bFailed to\b").unwrap(),
            Regex::new(r"\bUnhandledPromiseRejection\b").unwrap(),
            Regex::new(r"\bEADDRINUSE\b").unwrap(),
            Regex::new(r"\bECONNREFUSED\b").unwrap(),
        ]
    })
}

fn warn_regexes() -> &'static [Regex] {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        vec![
            Regex::new(r"\b(WARN|WARNING)\b").unwrap(),
            Regex::new(r"\[WARNING\]").unwrap(),
            Regex::new(r"(?i)\bDEPRECATION\b").unwrap(),
        ]
    })
}

fn debug_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(DEBUG|TRACE)\b").unwrap())
}

fn info_word_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\bINFO\b").unwrap())
}

fn stack_regexes() -> &'static [Regex] {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        vec![
            Regex::new(r"^\s+at\s+").unwrap(),
            Regex::new(r"^\s+\.\.\.\s+\d+\s+more\b").unwrap(),
            Regex::new(r"^\s*Caused by:").unwrap(),
            Regex::new(r"^\s*Suppressed:").unwrap(),
            Regex::new(r#"^\s+File\s+"[^"]+",\s+line\s+\d+"#).unwrap(),
            Regex::new(r"^\s+\^+\s*$").unwrap(),
            Regex::new(r"^\s+node:internal/").unwrap(),
            Regex::new(r"^\s+\|\s+").unwrap(),
        ]
    })
}

pub fn classify_log_level(raw: &str, stream: LogStream) -> LogLevel {
    if stream == LogStream::System {
        return LogLevel::System;
    }
    for re in error_regexes() {
        if re.is_match(raw) {
            return LogLevel::Error;
        }
    }
    for re in warn_regexes() {
        if re.is_match(raw) {
            return LogLevel::Warn;
        }
    }
    if debug_regex().is_match(raw) {
        return LogLevel::Debug;
    }
    if stream == LogStream::Stderr {
        if info_word_regex().is_match(raw) {
            return LogLevel::Info;
        }
        return LogLevel::Error;
    }
    LogLevel::Info
}

pub fn is_stack_trace_continuation(raw: &str) -> bool {
    stack_regexes().iter().any(|re| re.is_match(raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sgr_colors_and_resets() {
        let parsed = parse_ansi_line("\x1b[31;1mERR\x1b[0m ok \x1b[38;2;10;20;30mrgb\x1b[39m");
        assert_eq!(parsed.raw, "ERR ok rgb");
        assert_eq!(parsed.spans.len(), 3);
        assert_eq!(parsed.spans[0].fg.as_deref(), Some("#ef4444"));
        assert_eq!(parsed.spans[0].bold, Some(true));
        assert_eq!(parsed.spans[1].text, " ok ");
        assert_eq!(parsed.spans[1].fg, None);
        assert_eq!(parsed.spans[2].fg.as_deref(), Some("#0a141e"));
    }

    #[test]
    fn classifies_levels_and_stack_traces() {
        assert_eq!(classify_log_level("2026 INFO Ready", LogStream::Stderr), LogLevel::Info);
        assert_eq!(classify_log_level("Something failed", LogStream::Stderr), LogLevel::Error);
        assert_eq!(classify_log_level("NullPointerException: boom", LogStream::Stdout), LogLevel::Error);
        assert_eq!(classify_log_level("WARN cache miss", LogStream::Stdout), LogLevel::Warn);
        assert!(is_stack_trace_continuation("    at com.example.App.main(App.java:10)"));
        assert!(is_stack_trace_continuation("Caused by: java.io.IOException"));
    }
}
