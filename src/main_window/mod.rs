pub mod components;
mod update;

use std::path::PathBuf;

use cosmic::app::context_drawer::{self, ContextDrawer};
use cosmic::app::{Core, Task};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, nav_bar};
use cosmic::{Element, executor};
use cosmic_gesture_manager::daemon::DaemonController;
use cosmic_gesture_manager::models::{Direction, GestureRule, GestureType};
use cosmic_gesture_manager::parser;

pub(crate) const FINGER_OPTIONS: [u8; 2] = [3, 4];
pub(crate) const GESTURE_TYPE_OPTIONS: [GestureType; 2] = [GestureType::Swipe, GestureType::Pinch];
pub(crate) const DIRECTION_OPTIONS: [Direction; 6] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
    Direction::In,
    Direction::Out,
];

pub(crate) const GESTURE_TYPE_LABELS: [&str; 2] = ["Swipe", "Pinch"];
pub(crate) const DIRECTION_LABELS: [&str; 6] = ["Up", "Down", "Left", "Right", "In", "Out"];
pub(crate) const FINGER_LABELS: [&str; 2] = ["3", "4"];

pub(crate) const FOUR_FINGER_WARNING_MESSAGE: &str = "Warning: COSMIC uses 4-finger gestures natively. Overriding them here may cause both actions to execute simultaneously.";

#[derive(Debug, Clone)]
pub struct DraftRule {
    pub editing_id: Option<String>,
    pub g_type: GestureType,
    pub fingers: u8,
    pub direction: Direction,
    pub payload: String,
    pub enabled: bool,
}

impl Default for DraftRule {
    fn default() -> Self {
        Self {
            editing_id: None,
            g_type: GestureType::Swipe,
            fingers: 3,
            direction: Direction::Up,
            payload: String::new(),
            enabled: true,
        }
    }
}

impl DraftRule {
    #[must_use]
    pub fn from_rule(rule: &GestureRule) -> Self {
        Self {
            editing_id: Some(rule.id.clone()),
            g_type: rule.g_type,
            fingers: rule.fingers,
            direction: rule.direction,
            payload: rule.payload.as_command().to_string(),
            enabled: rule.enabled,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    FilterSelected(nav_bar::Id),
    OpenAddDrawer,
    CloseDrawer,
    DraftTypeSelected(usize),
    DraftDirectionSelected(usize),
    DraftFingersSelected(usize),
    DraftPayloadChanged(String),
    DraftEnabledToggled(bool),
    SaveRule,
    EditRule(String),
    DeleteRule(String),
    ClearStatus,
}

pub struct MainWindowApp {
    core: Core,
    nav_model: nav_bar::Model,
    rules: Vec<GestureRule>,
    draft_rule: DraftRule,
    show_drawer: bool,
    status_message: Option<String>,
    config_path: PathBuf,
    daemon: DaemonController,
}

impl cosmic::Application for MainWindowApp {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.github.common-guid.jestyur";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let mut nav_model = nav_bar::Model::default();
        nav_model.insert().text("Swipe").data(GestureType::Swipe);
        nav_model.insert().text("Pinch").data(GestureType::Pinch);
        nav_model.activate_position(0);

        let config_path = parser::default_config_path();
        let (rules, status_message) = match parser::parse_config_file(&config_path) {
            Ok(rules) => (rules, None),
            Err(error) => (
                Vec::new(),
                Some(format!(
                    "Failed to load existing gesture config: {error}. Starting with an empty rule set."
                )),
            ),
        };

        let daemon = DaemonController::new(dry_run_from_env());

        let mut app = Self {
            core,
            nav_model,
            rules,
            draft_rule: DraftRule::default(),
            show_drawer: false,
            status_message,
            config_path,
            daemon,
        };

        app.set_header_title("COSMIC Gesture Manager".into());
        let task = if let Some(window_id) = app.core.main_window_id() {
            app.set_window_title("COSMIC Gesture Manager".into(), window_id)
        } else {
            Task::none()
        };

        (app, task)
    }

    fn context_drawer(&self) -> Option<ContextDrawer<'_, Self::Message>> {
        self.show_drawer.then(|| {
            let save_label = if self.draft_rule.editing_id.is_some() {
                "Save Changes"
            } else {
                "Save Rule"
            };

            let footer = components::drawer::drawer_footer_actions(save_label);
            context_drawer::context_drawer(
                components::drawer::drawer_content(&self.draft_rule),
                Message::CloseDrawer,
            )
            .title(if self.draft_rule.editing_id.is_some() {
                "Edit Gesture"
            } else {
                "Add Gesture"
            })
            .footer(footer)
        })
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        self.update_message(message)
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let nav_column = widget::nav_bar(&self.nav_model, Message::FilterSelected)
            .into_container()
            .width(Length::Fixed(220.0))
            .height(Length::Fill);

        let active_filter = self.nav_model.active_data::<GestureType>().copied();

        let mut card_list = widget::column::with_capacity(self.rules.len() + 1).spacing(12);

        let mut filtered_count = 0usize;
        for rule in self.rules.iter().filter(|rule| match active_filter {
            Some(filter) => rule.g_type == filter,
            None => true,
        }) {
            filtered_count += 1;
            card_list = card_list.push(components::card::gesture_card(rule));
        }

        if filtered_count == 0 {
            card_list = card_list.push(widget::container(widget::text(
                "No gestures configured for this type yet.",
            )));
        }

        let header_row = widget::row::with_capacity(2)
            .push(widget::text("Configured Gestures").size(24))
            .push(
                widget::button::text("Add Gesture")
                    .on_press(Message::OpenAddDrawer)
                    .padding([8, 16]),
            )
            .align_y(Alignment::Center)
            .spacing(16);

        let mut right_panel = widget::column::with_capacity(4)
            .push(header_row)
            .spacing(12)
            .width(Length::Fill)
            .height(Length::Fill);

        if let Some(message) = &self.status_message {
            right_panel = right_panel.push(widget::warning(message).on_close(Message::ClearStatus));
        }

        right_panel = right_panel.push(card_list.apply(widget::scrollable).height(Length::Fill));

        widget::row::with_capacity(2)
            .push(nav_column)
            .push(
                widget::container(right_panel)
                    .width(Length::Fill)
                    .padding(16),
            )
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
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
