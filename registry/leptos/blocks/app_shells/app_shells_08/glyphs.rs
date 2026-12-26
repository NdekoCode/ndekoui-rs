use ndekoui_leptos::icons::{CalendarIcon, FolderIcon, HomeIcon, Icon, UsersRoundIcon};

use super::model::Page;

pub fn icon_of(page: Page) -> Icon {
    match page {
        Page::Today => HomeIcon,
        Page::Projects => FolderIcon,
        Page::Calendar => CalendarIcon,
        Page::People => UsersRoundIcon,
    }
}
