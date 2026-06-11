use super::Message;
use crate::models::{Direction, GestureRule, GestureType};
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;

pub fn panel_icon(core: &cosmic::Core) -> Element<'_, Message> {
    core.applet
        .icon_button("input-touchpad-symbolic")
        .on_press(Message::TogglePopup)
        .into()
}

pub fn popover<'a>(
    core: &'a cosmic::Core,
    daemon_enabled: bool,
    rules: &'a [GestureRule],
    status_message: Option<&'a str>,
) -> Element<'a, Message> {
    let header = widget::row::with_capacity(2)
        .push(widget::text("Gesture Daemon").size(20))
        .push(widget::toggler(daemon_enabled).on_toggle(Message::DaemonToggleChanged))
        .align_y(Alignment::Center)
        .spacing(12);

    let edit_button = widget::button::text("Edit Configuration")
        .on_press(Message::LaunchConfiguration)
        .padding([8, 14]);

    let mut content = widget::column::with_capacity(6)
        .push(header)
        .push(edit_button)
        .push(widget::divider::horizontal::default())
        .push(widget::text("Loaded Gestures").size(16))
        .spacing(10)
        .width(Length::Fill);

    if let Some(message) = status_message {
        content = content.push(widget::warning(message).on_close(Message::ClearStatus));
    }

    if rules.is_empty() {
        content = content.push(widget::text("No configured gestures found."));
    } else {
        for rule in rules.iter().take(3) {
            content = content.push(widget::text(rule_summary(rule)));
        }
    }

    core.applet
        .popup_container(widget::container(content).padding(12))
        .into()
}

fn rule_summary(rule: &GestureRule) -> String {
    format!(
        "{} {}-finger {}",
        gesture_type_label(rule.g_type),
        rule.fingers,
        direction_label(rule.direction)
    )
}

fn gesture_type_label(g_type: GestureType) -> &'static str {
    match g_type {
        GestureType::Swipe => "Swipe",
        GestureType::Pinch => "Pinch",
    }
}

fn direction_label(direction: Direction) -> &'static str {
    match direction {
        Direction::Up => "Up",
        Direction::Down => "Down",
        Direction::Left => "Left",
        Direction::Right => "Right",
        Direction::In => "In",
        Direction::Out => "Out",
    }
}
