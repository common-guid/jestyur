pub mod update;
pub mod view;
pub mod watcher;

use crate::models::GestureRule;
use crate::{daemon::DaemonController, parser};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Limits, Subscription, window::Id};
use cosmic::prelude::*;

pub struct AppletModel {
    core: cosmic::Core,
    popup: Option<Id>,
    daemon_enabled: bool,
    rules: Vec<GestureRule>,
    status_message: Option<String>,
    config_path: std::path::PathBuf,
    daemon: DaemonController,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    DaemonToggleChanged(bool),
    LaunchConfiguration,
    WatcherEvent(watcher::WatcherEvent),
    ClearStatus,
}

impl cosmic::Application for AppletModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.github.common-guid.jestyur";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let config_path = parser::default_config_path();
        let daemon = DaemonController::new(dry_run_from_env());

        let (rules, mut status_message) = match update::reload_rules(&config_path) {
            Ok(rules) => (rules, None),
            Err(error) => (
                Vec::new(),
                Some(format!(
                    "Failed to parse gesture configuration: {error}. Using empty preview."
                )),
            ),
        };

        if let Ok(deps) = daemon.check_dependencies()
            && !deps.is_ready()
        {
            status_message = Some(
                "Missing dependencies: ensure libinput-gestures and ydotool are installed."
                    .to_string(),
            );
        }

        (
            Self {
                core,
                popup: None,
                daemon_enabled: true,
                rules,
                status_message,
                config_path,
                daemon,
            },
            Task::none(),
        )
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        view::panel_icon(&self.core)
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        view::popover(
            &self.core,
            self.daemon_enabled,
            &self.rules,
            self.status_message.as_deref(),
        )
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch(vec![
            watcher::watch_config(self.config_path.clone()).map(Message::WatcherEvent),
        ])
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::TogglePopup => {
                return if let Some(popup_id) = self.popup.take() {
                    destroy_popup(popup_id)
                } else {
                    let new_id = Id::unique();
                    self.popup = Some(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );

                    popup_settings.positioner.size_limits = Limits::NONE
                        .min_width(320.0)
                        .max_width(420.0)
                        .min_height(220.0)
                        .max_height(1080.0);

                    get_popup(popup_settings)
                };
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Message::DaemonToggleChanged(enabled) => {
                match update::apply_daemon_toggle(&self.daemon, enabled) {
                    Ok(()) => {
                        self.daemon_enabled = enabled;
                        self.status_message = Some(if enabled {
                            "Daemon started.".to_string()
                        } else {
                            "Daemon stopped.".to_string()
                        });
                    }
                    Err(error) => {
                        self.status_message = Some(error);
                    }
                }
            }
            Message::LaunchConfiguration => {
                if let Err(error) = update::spawn_configuration_window() {
                    self.status_message = Some(error);
                }
            }
            Message::WatcherEvent(event) => match event {
                watcher::WatcherEvent::ConfigChanged => {
                    if let Ok(rules) = update::reload_rules(&self.config_path) {
                        self.rules = rules;
                    }
                }
                watcher::WatcherEvent::Error(error) => {
                    self.status_message = Some(error);
                }
            },
            Message::ClearStatus => {
                self.status_message = None;
            }
        }

        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn dry_run_from_env() -> bool {
    std::env::var("COSMIC_GESTURE_MANAGER_DRY_RUN")
        .map(|value| {
            let lowered = value.to_ascii_lowercase();
            lowered == "1" || lowered == "true" || lowered == "yes"
        })
        .unwrap_or(false)
}
