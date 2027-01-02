use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;

pub struct KeyedHeight {
    key: Key,
    change_key: String,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(KeyedHeight);
ndekoui_gpui::default_new!(KeyedHeight);

#[allow(dead_code)]
impl KeyedHeight {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            change_key: String::new(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn change_key(mut self, change_key: impl Into<String>) -> Self {
        self.change_key = change_key.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for KeyedHeight {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The height follows the content at any change, not only when the key changes.
impl RenderOnce for KeyedHeight {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new().m(rems(-0.25)).overflow_hidden(),
            self.look.unwrap_or_default(),
        ]);
        let content = div().p(rems(0.25)).children(self.children);
        AnimatedSize::new().look(look).child(content)
    }
}
