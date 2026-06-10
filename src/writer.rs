use crate::models::GestureRule;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WriteError {
    #[error("failed to read existing configuration file `{path}`")]
    ReadExisting {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to create parent directory for `{path}`")]
    CreateParent {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to write temporary configuration file `{path}`")]
    WriteTemp {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to replace configuration file `{path}`")]
    ReplaceFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

pub fn write_config_file(path: impl AsRef<Path>, rules: &[GestureRule]) -> Result<(), WriteError> {
    let path = path.as_ref();

    let preserved_lines = match fs::read_to_string(path) {
        Ok(existing) => preserved_non_gesture_lines(&existing),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(source) => {
            return Err(WriteError::ReadExisting {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    let mut output_lines = preserved_lines;
    if !output_lines.is_empty() && !output_lines.last().is_some_and(String::is_empty) {
        output_lines.push(String::new());
    }

    output_lines.extend(rules.iter().map(serialize_rule));

    let mut rendered = output_lines.join("\n");
    if !rendered.is_empty() {
        rendered.push('\n');
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| WriteError::CreateParent {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let tmp_path = temporary_path(path);
    fs::write(&tmp_path, rendered).map_err(|source| WriteError::WriteTemp {
        path: tmp_path.clone(),
        source,
    })?;

    fs::rename(&tmp_path, path).map_err(|source| WriteError::ReplaceFile {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(())
}

#[must_use]
pub fn serialize_rules(rules: &[GestureRule]) -> String {
    rules
        .iter()
        .map(serialize_rule)
        .collect::<Vec<_>>()
        .join("\n")
}

fn serialize_rule(rule: &GestureRule) -> String {
    let command = format!(
        "gesture {} {} {} {}",
        rule.g_type.as_str(),
        rule.direction.as_str(),
        rule.fingers,
        rule.payload.as_command()
    );

    if rule.enabled {
        command
    } else {
        format!("# {command}")
    }
}

fn preserved_non_gesture_lines(content: &str) -> Vec<String> {
    content
        .lines()
        .filter(|line| !is_gesture_rule_line(line))
        .map(std::string::ToString::to_string)
        .collect()
}

fn is_gesture_rule_line(line: &str) -> bool {
    let trimmed = line.trim_start();

    if let Some(without_hash) = trimmed.strip_prefix('#') {
        return without_hash.trim_start().starts_with("gesture ");
    }

    trimmed.starts_with("gesture ")
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map_or_else(String::new, std::string::ToString::to_string);

    if !extension.is_empty() {
        extension.push('.');
    }

    extension.push_str(&format!("tmp-{}", std::process::id()));
    path.with_extension(extension)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ActionPayload, Direction, GestureRule, GestureType};
    use tempfile::tempdir;

    #[test]
    fn serializes_disabled_rule_as_commented_line() {
        let rule = GestureRule {
            id: "id-1".to_string(),
            g_type: GestureType::Swipe,
            fingers: 3,
            direction: Direction::Left,
            payload: ActionPayload::from_command("notify-send left"),
            enabled: false,
        };

        let output = serialize_rules(&[rule]);
        assert_eq!(output, "# gesture swipe left 3 notify-send left");
    }

    #[test]
    fn preserves_existing_comments_and_replaces_rules() {
        let dir = tempdir().expect("temp dir should exist");
        let path = dir.path().join("libinput-gestures.conf");

        fs::write(
            &path,
            "# user comment\ngesture swipe up 3 old-command\n# gesture pinch in 4 old-disabled\n",
        )
        .expect("seed file should be written");

        let rules = vec![GestureRule {
            id: "id-2".to_string(),
            g_type: GestureType::Pinch,
            fingers: 4,
            direction: Direction::Out,
            payload: ActionPayload::from_command("notify-send pinch-out"),
            enabled: true,
        }];

        write_config_file(&path, &rules).expect("write should succeed");

        let written = fs::read_to_string(&path).expect("written file should exist");

        assert!(written.contains("# user comment"));
        assert!(written.contains("gesture pinch out 4 notify-send pinch-out"));
        assert!(!written.contains("old-command"));
        assert!(!written.contains("old-disabled"));
    }
}
