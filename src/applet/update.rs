use crate::daemon::DaemonController;
use crate::models::GestureRule;
use crate::parser;
use std::path::Path;
use std::process::Command;

pub fn spawn_configuration_window() -> Result<(), String> {
    Command::new("cosmic-gesture-manager")
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Failed to launch configuration window: {error}"))
}

pub fn apply_daemon_toggle(daemon: &DaemonController, enabled: bool) -> Result<(), String> {
    let result = if enabled {
        daemon.start_service()
    } else {
        daemon.stop_service()
    };

    result.map_err(|error| format!("Failed to update daemon state: {error}"))
}

pub fn reload_rules(path: &Path) -> Result<Vec<GestureRule>, String> {
    parser::parse_config_file(path)
        .map_err(|error| format!("Failed to reload gesture configuration: {error}"))
}
