use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GestureType {
    Swipe,
    Pinch,
}

impl GestureType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Swipe => "swipe",
            Self::Pinch => "pinch",
        }
    }
}

impl std::str::FromStr for GestureType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "swipe" => Ok(Self::Swipe),
            "pinch" => Ok(Self::Pinch),
            _ => Err(format!("unsupported gesture type `{value}`")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    In,
    Out,
}

impl Direction {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::In => "in",
            Self::Out => "out",
        }
    }
}

impl std::str::FromStr for Direction {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "up" => Ok(Self::Up),
            "down" => Ok(Self::Down),
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            "in" => Ok(Self::In),
            "out" => Ok(Self::Out),
            _ => Err(format!("unsupported direction `{value}`")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionPayload {
    KeyboardMacro(String),
    Command(String),
}

impl ActionPayload {
    #[must_use]
    pub fn from_command(command: impl Into<String>) -> Self {
        let command = command.into();
        if command.trim_start().starts_with("ydotool key ") {
            Self::KeyboardMacro(command)
        } else {
            Self::Command(command)
        }
    }

    #[must_use]
    pub fn as_command(&self) -> &str {
        match self {
            Self::KeyboardMacro(command) | Self::Command(command) => command,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GestureRule {
    pub id: String,
    pub g_type: GestureType,
    pub fingers: u8,
    pub direction: Direction,
    pub payload: ActionPayload,
    pub enabled: bool,
}

impl GestureRule {
    #[must_use]
    pub fn new(
        g_type: GestureType,
        fingers: u8,
        direction: Direction,
        payload: ActionPayload,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            g_type,
            fingers,
            direction,
            payload,
            enabled: true,
        }
    }
}
