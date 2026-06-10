use crate::models::GestureRule;
use crate::writer::{self, WriteError};
use std::io;
use std::path::Path;
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyStatus {
    pub libinput_gestures: bool,
    pub ydotool: bool,
}

impl DependencyStatus {
    #[must_use]
    pub const fn is_ready(self) -> bool {
        self.libinput_gestures && self.ydotool
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandStatus {
    pub success: bool,
    pub code: Option<i32>,
}

impl From<std::process::ExitStatus> for CommandStatus {
    fn from(status: std::process::ExitStatus) -> Self {
        Self {
            success: status.success(),
            code: status.code(),
        }
    }
}

pub trait CommandExecutor {
    fn run(&self, program: &str, args: &[&str]) -> io::Result<CommandStatus>;
}

impl<T> CommandExecutor for std::sync::Arc<T>
where
    T: CommandExecutor + ?Sized,
{
    fn run(&self, program: &str, args: &[&str]) -> io::Result<CommandStatus> {
        (**self).run(program, args)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemCommandExecutor;

impl CommandExecutor for SystemCommandExecutor {
    fn run(&self, program: &str, args: &[&str]) -> io::Result<CommandStatus> {
        Command::new(program)
            .args(args)
            .status()
            .map(CommandStatus::from)
    }
}

#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("failed to run command `{program}`")]
    CommandIo {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("command `{command}` failed with status {status}")]
    CommandFailed { command: String, status: String },
}

#[derive(Debug, Error)]
pub enum ApplyConfigError {
    #[error(transparent)]
    Write(#[from] WriteError),
    #[error(transparent)]
    Daemon(#[from] DaemonError),
}

#[derive(Debug, Clone, Copy)]
pub struct DaemonController<E: CommandExecutor = SystemCommandExecutor> {
    dry_run: bool,
    executor: E,
}

impl Default for DaemonController<SystemCommandExecutor> {
    fn default() -> Self {
        Self {
            dry_run: false,
            executor: SystemCommandExecutor,
        }
    }
}

impl DaemonController<SystemCommandExecutor> {
    #[must_use]
    pub fn new(dry_run: bool) -> Self {
        Self {
            dry_run,
            executor: SystemCommandExecutor,
        }
    }
}

impl<E: CommandExecutor> DaemonController<E> {
    #[must_use]
    pub fn with_executor(executor: E, dry_run: bool) -> Self {
        Self { dry_run, executor }
    }

    #[must_use]
    pub const fn dry_run(&self) -> bool {
        self.dry_run
    }

    pub fn check_dependencies(&self) -> Result<DependencyStatus, DaemonError> {
        Ok(DependencyStatus {
            libinput_gestures: self.command_exists("libinput-gestures")?,
            ydotool: self.command_exists("ydotool")?,
        })
    }

    pub fn start_service(&self) -> Result<(), DaemonError> {
        self.systemctl_action("start")
    }

    pub fn stop_service(&self) -> Result<(), DaemonError> {
        self.systemctl_action("stop")
    }

    pub fn restart_service(&self) -> Result<(), DaemonError> {
        self.systemctl_action("restart")
    }

    pub fn run_ydotool(&self, args: &[&str]) -> Result<(), DaemonError> {
        self.run_or_dry_run("ydotool", args)
    }

    fn systemctl_action(&self, action: &str) -> Result<(), DaemonError> {
        self.run_or_dry_run(
            "systemctl",
            &["--user", action, "libinput-gestures.service"],
        )
    }

    fn command_exists(&self, command: &str) -> Result<bool, DaemonError> {
        let status = self.execute("which", &[command])?;
        Ok(status.success)
    }

    fn run_or_dry_run(&self, program: &str, args: &[&str]) -> Result<(), DaemonError> {
        if self.dry_run {
            println!("DRY-RUN: {}", format_command(program, args));
            return Ok(());
        }

        let status = self.execute(program, args)?;
        if status.success {
            Ok(())
        } else {
            Err(DaemonError::CommandFailed {
                command: format_command(program, args),
                status: format_status(status.code),
            })
        }
    }

    fn execute(&self, program: &str, args: &[&str]) -> Result<CommandStatus, DaemonError> {
        self.executor
            .run(program, args)
            .map_err(|source| DaemonError::CommandIo {
                program: program.to_string(),
                source,
            })
    }
}

pub fn check_dependencies() -> Result<DependencyStatus, DaemonError> {
    DaemonController::default().check_dependencies()
}

pub fn write_config_and_restart<E: CommandExecutor>(
    controller: &DaemonController<E>,
    path: impl AsRef<Path>,
    rules: &[GestureRule],
) -> Result<(), ApplyConfigError> {
    writer::write_config_file(path, rules)?;
    controller.restart_service()?;
    Ok(())
}

fn format_command(program: &str, args: &[&str]) -> String {
    if args.is_empty() {
        return program.to_string();
    }

    format!("{program} {}", args.join(" "))
}

fn format_status(code: Option<i32>) -> String {
    match code {
        Some(code) => code.to_string(),
        None => "terminated by signal".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ActionPayload, Direction, GestureRule, GestureType};
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use tempfile::tempdir;

    #[derive(Debug, Default)]
    struct FakeCommandExecutor {
        calls: Mutex<Vec<(String, Vec<String>)>>,
        responses: Mutex<VecDeque<io::Result<CommandStatus>>>,
    }

    impl FakeCommandExecutor {
        fn new(responses: Vec<io::Result<CommandStatus>>) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                responses: Mutex::new(responses.into()),
            }
        }

        fn calls(&self) -> Vec<(String, Vec<String>)> {
            self.calls
                .lock()
                .expect("calls mutex should be lockable")
                .clone()
        }
    }

    impl CommandExecutor for FakeCommandExecutor {
        fn run(&self, program: &str, args: &[&str]) -> io::Result<CommandStatus> {
            self.calls
                .lock()
                .expect("calls mutex should be lockable")
                .push((
                    program.to_string(),
                    args.iter().map(std::string::ToString::to_string).collect(),
                ));

            self.responses
                .lock()
                .expect("responses mutex should be lockable")
                .pop_front()
                .unwrap_or(Ok(CommandStatus {
                    success: true,
                    code: Some(0),
                }))
        }
    }

    #[test]
    fn check_dependencies_reports_ready_when_binaries_exist() {
        let executor = Arc::new(FakeCommandExecutor::new(vec![
            Ok(CommandStatus {
                success: true,
                code: Some(0),
            }),
            Ok(CommandStatus {
                success: true,
                code: Some(0),
            }),
        ]));
        let controller = DaemonController::with_executor(Arc::clone(&executor), false);

        let status = controller
            .check_dependencies()
            .expect("dependency check should succeed");

        assert!(status.libinput_gestures);
        assert!(status.ydotool);
        assert!(status.is_ready());

        assert_eq!(
            executor.calls(),
            vec![
                ("which".to_string(), vec!["libinput-gestures".to_string()]),
                ("which".to_string(), vec!["ydotool".to_string()]),
            ]
        );
    }

    #[test]
    fn check_dependencies_reports_not_ready_when_binary_missing() {
        let executor = Arc::new(FakeCommandExecutor::new(vec![
            Ok(CommandStatus {
                success: true,
                code: Some(0),
            }),
            Ok(CommandStatus {
                success: false,
                code: Some(1),
            }),
        ]));
        let controller = DaemonController::with_executor(Arc::clone(&executor), false);

        let status = controller
            .check_dependencies()
            .expect("dependency check should succeed");

        assert!(status.libinput_gestures);
        assert!(!status.ydotool);
        assert!(!status.is_ready());
    }

    #[test]
    fn restart_service_executes_expected_systemctl_command() {
        let executor = Arc::new(FakeCommandExecutor::new(vec![Ok(CommandStatus {
            success: true,
            code: Some(0),
        })]));
        let controller = DaemonController::with_executor(Arc::clone(&executor), false);

        controller
            .restart_service()
            .expect("service restart should succeed");

        assert_eq!(
            executor.calls(),
            vec![(
                "systemctl".to_string(),
                vec![
                    "--user".to_string(),
                    "restart".to_string(),
                    "libinput-gestures.service".to_string(),
                ],
            )]
        );
    }

    #[test]
    fn dry_run_skips_service_command_execution() {
        let executor = Arc::new(FakeCommandExecutor::default());
        let controller = DaemonController::with_executor(Arc::clone(&executor), true);

        controller
            .restart_service()
            .expect("dry-run restart should succeed");

        assert!(executor.calls().is_empty());
    }

    #[test]
    fn write_config_and_restart_runs_restart_after_successful_write() {
        let dir = tempdir().expect("temp dir should be created");
        let path = dir.path().join("libinput-gestures.conf");

        let rules = vec![GestureRule {
            id: "id-42".to_string(),
            g_type: GestureType::Swipe,
            fingers: 3,
            direction: Direction::Up,
            payload: ActionPayload::from_command("notify-send swipe-up"),
            enabled: true,
        }];

        let executor = Arc::new(FakeCommandExecutor::new(vec![Ok(CommandStatus {
            success: true,
            code: Some(0),
        })]));
        let controller = DaemonController::with_executor(Arc::clone(&executor), false);

        write_config_and_restart(&controller, &path, &rules)
            .expect("write and restart should succeed");

        let written = std::fs::read_to_string(&path).expect("written config should exist");
        assert!(written.contains("gesture swipe up 3 notify-send swipe-up"));

        assert_eq!(
            executor.calls(),
            vec![(
                "systemctl".to_string(),
                vec![
                    "--user".to_string(),
                    "restart".to_string(),
                    "libinput-gestures.service".to_string(),
                ],
            )]
        );
    }

    #[test]
    fn run_ydotool_in_dry_run_does_not_execute_command() {
        let executor = Arc::new(FakeCommandExecutor::default());
        let controller = DaemonController::with_executor(Arc::clone(&executor), true);

        controller
            .run_ydotool(&["key", "125:1", "125:0"])
            .expect("dry-run ydotool should succeed");

        assert!(executor.calls().is_empty());
    }
}
