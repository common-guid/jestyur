use crate::main_window::Message;
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic_gesture_manager::models::{ActionPayload, Direction, GestureRule, GestureType};

pub fn gesture_card<'a>(rule: &'a GestureRule) -> Element<'a, Message> {
    let title = format!(
        "{} • {} fingers • {}",
        gesture_type_label(rule.g_type),
        rule.fingers,
        direction_label(rule.direction)
    );

    let action_label = match &rule.payload {
        ActionPayload::KeyboardMacro(payload) => format!("Keyboard Macro: {payload}"),
        ActionPayload::Command(payload) => format!("Command: {payload}"),
    };

    let status_label = if rule.enabled { "Enabled" } else { "Disabled" };

    let details = widget::column::with_capacity(3)
        .push(widget::text(title).size(18))
        .push(widget::text(action_label))
        .push(widget::text(status_label))
        .spacing(6)
        .width(Length::Fill);

    let actions = widget::row::with_capacity(2)
        .push(
            widget::button::text("Edit")
                .on_press(Message::EditRule(rule.id.clone()))
                .padding([6, 14]),
        )
        .push(
            widget::button::text("Delete")
                .on_press(Message::DeleteRule(rule.id.clone()))
                .padding([6, 14]),
        )
        .spacing(8)
        .align_y(Alignment::Center);

    widget::container(
        widget::row::with_capacity(2)
            .push(details)
            .push(actions)
            .spacing(12),
    )
    .width(Length::Fill)
    .padding(12)
    .into()
}

fn gesture_type_label(gesture_type: GestureType) -> &'static str {
    match gesture_type {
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
