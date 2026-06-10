use super::{
    DIRECTION_OPTIONS, DraftRule, FINGER_OPTIONS, GESTURE_TYPE_OPTIONS, MainWindowApp, Message,
};
use cosmic::ApplicationExt;
use cosmic::app::Task;
use cosmic_gesture_manager::daemon;
use cosmic_gesture_manager::models::{ActionPayload, GestureRule};

impl MainWindowApp {
    pub fn update_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FilterSelected(id) => {
                self.nav_model.activate(id);
            }
            Message::OpenAddDrawer => {
                self.draft_rule = DraftRule::default();
                self.show_drawer = true;
                self.set_show_context(true);
            }
            Message::CloseDrawer => {
                self.show_drawer = false;
                self.set_show_context(false);
            }
            Message::DraftTypeSelected(index) => {
                if let Some(gesture_type) = GESTURE_TYPE_OPTIONS.get(index).copied() {
                    self.draft_rule.g_type = gesture_type;
                }
            }
            Message::DraftDirectionSelected(index) => {
                if let Some(direction) = DIRECTION_OPTIONS.get(index).copied() {
                    self.draft_rule.direction = direction;
                }
            }
            Message::DraftFingersSelected(index) => {
                if let Some(fingers) = FINGER_OPTIONS.get(index).copied() {
                    self.draft_rule.fingers = fingers;
                }
            }
            Message::DraftPayloadChanged(value) => {
                self.draft_rule.payload = value;
            }
            Message::DraftEnabledToggled(enabled) => {
                self.draft_rule.enabled = enabled;
            }
            Message::SaveRule => {
                if let Err(error) = self.save_draft_rule() {
                    self.status_message = Some(error);
                }
            }
            Message::EditRule(id) => {
                if let Some(rule) = self.rules.iter().find(|rule| rule.id == id) {
                    self.draft_rule = DraftRule::from_rule(rule);
                    self.show_drawer = true;
                    self.set_show_context(true);
                }
            }
            Message::DeleteRule(id) => {
                self.rules.retain(|rule| rule.id != id);
                if let Err(error) = self.persist_rules() {
                    self.status_message = Some(error);
                } else {
                    self.status_message = Some("Gesture removed and daemon restarted.".to_string());
                }
            }
            Message::ClearStatus => {
                self.status_message = None;
            }
        }

        Task::none()
    }

    fn save_draft_rule(&mut self) -> Result<(), String> {
        let payload = self.draft_rule.payload.trim();
        if payload.is_empty() {
            return Err("Action payload cannot be empty.".to_string());
        }

        if let Some(editing_id) = self.draft_rule.editing_id.as_ref() {
            if let Some(existing_rule) = self.rules.iter_mut().find(|rule| &rule.id == editing_id) {
                existing_rule.g_type = self.draft_rule.g_type;
                existing_rule.fingers = self.draft_rule.fingers;
                existing_rule.direction = self.draft_rule.direction;
                existing_rule.payload = ActionPayload::from_command(payload.to_string());
                existing_rule.enabled = self.draft_rule.enabled;
            }
        } else {
            let mut new_rule = GestureRule::new(
                self.draft_rule.g_type,
                self.draft_rule.fingers,
                self.draft_rule.direction,
                ActionPayload::from_command(payload.to_string()),
            );
            new_rule.enabled = self.draft_rule.enabled;
            self.rules.push(new_rule);
        }

        self.persist_rules()?;

        self.show_drawer = false;
        self.set_show_context(false);
        self.draft_rule = DraftRule::default();
        self.status_message = Some("Configuration saved and daemon restarted.".to_string());

        Ok(())
    }

    fn persist_rules(&mut self) -> Result<(), String> {
        daemon::write_config_and_restart(&self.daemon, &self.config_path, &self.rules)
            .map_err(|error| format!("Failed to persist configuration: {error}"))
    }
}
