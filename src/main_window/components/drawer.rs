use crate::main_window::{
    DIRECTION_LABELS, DIRECTION_OPTIONS, DraftRule, FINGER_LABELS, FINGER_OPTIONS,
    FOUR_FINGER_WARNING_MESSAGE, GESTURE_TYPE_LABELS, GESTURE_TYPE_OPTIONS, Message,
};
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;

pub fn drawer_content<'a>(draft: &'a DraftRule) -> Element<'a, Message> {
    let type_dropdown = widget::dropdown(
        GESTURE_TYPE_LABELS.as_slice(),
        Some(index_of_type(draft)),
        Message::DraftTypeSelected,
    );

    let direction_dropdown = widget::dropdown(
        DIRECTION_LABELS.as_slice(),
        Some(index_of_direction(draft)),
        Message::DraftDirectionSelected,
    );

    let fingers_dropdown = widget::dropdown(
        FINGER_LABELS.as_slice(),
        Some(index_of_fingers(draft)),
        Message::DraftFingersSelected,
    );

    let enabled_toggle = widget::settings::item(
        "Enabled",
        widget::toggler(draft.enabled).on_toggle(Message::DraftEnabledToggled),
    );

    let payload_input = widget::text_input("Command or ydotool key macro", &draft.payload)
        .on_input(Message::DraftPayloadChanged)
        .on_submit(|_| Message::SaveRule);

    let mut content = widget::column::with_capacity(10)
        .push(widget::text("Gesture Type"))
        .push(type_dropdown)
        .push(widget::text("Direction"))
        .push(direction_dropdown)
        .push(widget::text("Fingers"))
        .push(fingers_dropdown)
        .push(enabled_toggle)
        .push(widget::text("Action Payload"))
        .push(payload_input)
        .spacing(10)
        .width(Length::Fill);

    if draft.fingers == 4 {
        content = content.push(widget::warning(FOUR_FINGER_WARNING_MESSAGE));
    }

    widget::container(content).width(Length::Fill).into()
}

pub fn drawer_footer_actions<'a>(save_label: &'a str) -> Element<'a, Message> {
    widget::row::with_capacity(2)
        .push(widget::button::text("Cancel").on_press(Message::CloseDrawer))
        .push(widget::button::text(save_label).on_press(Message::SaveRule))
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

fn index_of_type(draft: &DraftRule) -> usize {
    GESTURE_TYPE_OPTIONS
        .iter()
        .position(|gesture_type| *gesture_type == draft.g_type)
        .unwrap_or(0)
}

fn index_of_direction(draft: &DraftRule) -> usize {
    DIRECTION_OPTIONS
        .iter()
        .position(|direction| *direction == draft.direction)
        .unwrap_or(0)
}

fn index_of_fingers(draft: &DraftRule) -> usize {
    FINGER_OPTIONS
        .iter()
        .position(|fingers| *fingers == draft.fingers)
        .unwrap_or(0)
}
