// SPDX-License-Identifier: MIT

mod i18n;
mod main_window;

fn main() -> cosmic::iced::Result {
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();
    i18n::init(&requested_languages);

    cosmic::app::run::<main_window::MainWindowApp>(cosmic::app::Settings::default(), ())
}
