use web_sys::Storage;

use super::frameworks::Framework;

// NOTE: GPUI draws no page of the site, so its choice is kept apart from the framework that draws the pages.
const CHOICE_KEY: &str = "code-framework";

fn storage() -> Option<Storage> {
    let window = web_sys::window()?;
    window.local_storage().ok().flatten()
}

fn stored_slug() -> Option<String> {
    let storage = storage()?;
    storage.get_item(CHOICE_KEY).ok().flatten()
}

pub fn stored_choice(drawn_with: Framework) -> Framework {
    let slug = stored_slug();
    let is_gpui = slug.as_deref() == Some(Framework::Gpui.slug());
    if is_gpui {
        return Framework::Gpui;
    }
    drawn_with
}

pub fn store_choice(framework: Framework) {
    let Some(storage) = storage() else {
        return;
    };
    if framework == Framework::Gpui {
        let _ = storage.set_item(CHOICE_KEY, framework.slug());
        return;
    }
    let _ = storage.remove_item(CHOICE_KEY);
}
