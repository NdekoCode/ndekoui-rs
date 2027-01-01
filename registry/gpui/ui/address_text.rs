use gpui::Role;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;

const COPY_LABEL: &str = "Copy address";

const HEAD: usize = 8;

const TAIL: usize = 6;

fn address() -> Look {
    Look::new()
        .flex()
        .max_w_full()
        .min_w_0()
        .items_center()
        .gap_1()
}

fn value() -> Look {
    let theme = theme();
    Look::new()
        .min_w_0()
        .rounded(theme.radius_sm)
        .px_1()
        .font_family(MONO)
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

pub fn short_address_of(address: &str) -> String {
    let characters: Vec<char> = address.chars().collect();
    let count = characters.len();
    let shortest = HEAD + TAIL + 1;
    if count <= shortest {
        return address.to_string();
    }
    let tail_start = count - TAIL;
    let head: String = characters[..HEAD].iter().collect();
    let tail: String = characters[tail_start..].iter().collect();
    format!("{head}…{tail}")
}

pub struct AddressText {
    key: Key,
    value: SharedString,
    copy_label: SharedString,
    is_copyable: bool,
    look: Look,
}

component!(AddressText);

#[allow(dead_code, reason = "a project uses only some of them")]
impl AddressText {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            copy_label: COPY_LABEL.into(),
            is_copyable: true,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn copy_label(mut self, copy_label: impl Into<SharedString>) -> Self {
        self.copy_label = copy_label.into();
        self
    }

    pub fn is_copyable(mut self, is_copyable: bool) -> Self {
        self.is_copyable = is_copyable;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AddressText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus_handle(window, cx);
        let focus = focus.tab_index(0).tab_stop(true);
        let is_focused = focus.is_focused(window);
        let mut shown = SharedString::from(short_address_of(&self.value));
        if is_focused {
            shown = self.value.clone();
        }
        let text = div()
            .id("address")
            .look(value())
            .role(Role::Label)
            .aria_label(self.value.clone())
            .track_focus(&focus)
            .when(!is_focused, |text| text.whitespace_nowrap())
            .child(shown);
        let copy = self
            .is_copyable
            .then(|| CopyButton::new().text(self.value).label(self.copy_label));
        div()
            .id("address-text")
            .look(cn([address(), self.look]))
            .child(text)
            .children(copy)
    }
}
