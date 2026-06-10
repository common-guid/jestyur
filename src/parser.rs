use crate::models::{ActionPayload, Direction, GestureRule, GestureType};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

const DEFAULT_RELATIVE_CONFIG_PATH: &str = ".config/libinput-gestures.conf";

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("failed to read configuration file `{path}`")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid gesture rule at line {line}: {reason}")]
    InvalidRule { line: usize, reason: String },
}

#[must_use]
pub fn default_config_path() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(DEFAULT_RELATIVE_CONFIG_PATH)
    } else {
        PathBuf::from(DEFAULT_RELATIVE_CONFIG_PATH)
    }
}

pub fn parse_default_config() -> Result<Vec<GestureRule>, ParseError> {
    parse_config_file(default_config_path())
}

pub fn parse_config_file(path: impl AsRef<Path>) -> Result<Vec<GestureRule>, ParseError> {
    let path = path.as_ref();
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(ParseError::ReadFile {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    parse_config(&content)
}

pub fn parse_config(content: &str) -> Result<Vec<GestureRule>, ParseError> {
    let mut rules = Vec::new();

    for (index, raw_line) in content.lines().enumerate() {
        let line_number = index + 1;
        if let Some(rule) = parse_line(raw_line, line_number)? {
            rules.push(rule);
        }
    }

    Ok(rules)
}

fn parse_line(raw_line: &str, line_number: usize) -> Result<Option<GestureRule>, ParseError> {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let (enabled, candidate) = if let Some(comment_stripped) = trimmed.strip_prefix('#') {
        let without_hash = comment_stripped.trim_start();
        if !without_hash.starts_with("gesture ") {
            return Ok(None);
        }
        (false, without_hash)
    } else {
        (true, trimmed)
    };

    if !candidate.starts_with("gesture ") {
        return Ok(None);
    }

    let mut parts = candidate.split_whitespace();
    let _keyword = parts.next();

    let g_type_text = parts.next().ok_or_else(|| ParseError::InvalidRule {
        line: line_number,
        reason: "missing gesture type".to_string(),
    })?;

    let third = parts.next().ok_or_else(|| ParseError::InvalidRule {
        line: line_number,
        reason: "missing direction/finger segment".to_string(),
    })?;

    let fourth = parts.next().ok_or_else(|| ParseError::InvalidRule {
        line: line_number,
        reason: "missing direction/finger segment".to_string(),
    })?;

    let (direction_text, fingers_text) = if third.parse::<u8>().is_ok() {
        (fourth, third)
    } else {
        (third, fourth)
    };

    let payload_text = parts.collect::<Vec<_>>().join(" ");
    if payload_text.is_empty() {
        return Err(ParseError::InvalidRule {
            line: line_number,
            reason: "missing action payload".to_string(),
        });
    }

    let g_type = g_type_text
        .parse::<GestureType>()
        .map_err(|reason| ParseError::InvalidRule {
            line: line_number,
            reason,
        })?;

    let direction =
        direction_text
            .parse::<Direction>()
            .map_err(|reason| ParseError::InvalidRule {
                line: line_number,
                reason,
            })?;

    let fingers = fingers_text
        .parse::<u8>()
        .map_err(|_| ParseError::InvalidRule {
            line: line_number,
            reason: format!("invalid finger count `{fingers_text}`"),
        })?;

    if !matches!(fingers, 3 | 4) {
        return Err(ParseError::InvalidRule {
            line: line_number,
            reason: format!("finger count `{fingers}` is outside supported range (3 or 4)"),
        });
    }

    Ok(Some(GestureRule {
        id: Uuid::new_v4().to_string(),
        g_type,
        fingers,
        direction,
        payload: ActionPayload::from_command(payload_text),
        enabled,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_enabled_and_disabled_rules_while_ignoring_regular_comments() {
        let input = r#"
# This is a comment that should be ignored
gesture swipe up 3 ydotool key 125:1 103:1 103:0 125:0
# gesture pinch in 4 notify-send pinch-event
"#;

        let rules = parse_config(input).expect("parsing should succeed");
        assert_eq!(rules.len(), 2);

        assert!(rules[0].enabled);
        assert_eq!(rules[0].g_type, GestureType::Swipe);
        assert_eq!(rules[0].direction, Direction::Up);
        assert_eq!(rules[0].fingers, 3);
        assert!(matches!(rules[0].payload, ActionPayload::KeyboardMacro(_)));

        assert!(!rules[1].enabled);
        assert_eq!(rules[1].g_type, GestureType::Pinch);
        assert_eq!(rules[1].direction, Direction::In);
        assert_eq!(rules[1].fingers, 4);
        assert!(matches!(rules[1].payload, ActionPayload::Command(_)));
    }

    #[test]
    fn accepts_legacy_order_with_fingers_before_direction() {
        let input = "gesture swipe 3 up notify-send test";
        let rules = parse_config(input).expect("parsing should succeed");
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].direction, Direction::Up);
        assert_eq!(rules[0].fingers, 3);
    }

    #[test]
    fn rejects_out_of_range_finger_count() {
        let input = "gesture swipe up 2 notify-send no";
        let error = parse_config(input).expect_err("parsing should fail");

        match error {
            ParseError::InvalidRule { line, reason } => {
                assert_eq!(line, 1);
                assert!(reason.contains("supported range"));
            }
            ParseError::ReadFile { .. } => panic!("expected parse error"),
        }
    }
}
