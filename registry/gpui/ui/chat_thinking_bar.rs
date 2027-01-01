use gpui::Role;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::TextLoader;

const LABEL_GROUP: &str = "thinking";

fn bar_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_3()
}

fn label_look() -> Look {
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .group(LABEL_GROUP)
        .ml(px(-4.0))
        .flex()
        .cursor_pointer()
        .items_center()
        .gap(px(2.0))
        .rounded(theme().radius_md)
        .px_1()
        .focus_visible(move |look| look.ring(px(3.0), halo))
}

fn chevron_look() -> Look {
    let ink = theme().foreground;
    Look::new()
        .size(px(14.0))
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover(LABEL_GROUP, move |look| look.text_color(ink))
}

fn label_button(text: SharedString, on_click: Callback<()>) -> impl IntoElement {
    div()
        .id("label")
        .role(Role::Button)
        .aria_label(text.clone())
        .tab_index(0)
        .on_click(move |_, _, _| on_click.call(()))
        .look(label_look())
        .child(TextLoader::new().text(text))
        .child(ChevronRightIcon::new().look(chevron_look()))
}

fn stop_button(label: SharedString, on_stop: Callback<()>) -> impl IntoElement {
    Button::new()
        .r#type("button")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .on_click(move |_| on_stop.call(()))
        .look(Look::new().text_color(theme().muted_foreground))
        .child(label)
}

pub struct ThinkingBar {
    key: Key,
    look: Look,
    text: SharedString,
    on_stop: Option<Callback<()>>,
    stop_label: SharedString,
    on_click: Option<Callback<()>>,
}

component!(ThinkingBar);
ndekoui_gpui::default_new!(ThinkingBar);

impl ThinkingBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            text: SharedString::from("Thinking"),
            on_stop: None,
            stop_label: SharedString::from("Answer now"),
            on_click: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Some(Callback::new(on_stop));
        self
    }

    pub fn stop_label(mut self, stop_label: impl Into<SharedString>) -> Self {
        self.stop_label = stop_label.into();
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl RenderOnce for ThinkingBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let label = match self.on_click {
            Some(on_click) => label_button(self.text, on_click).into_any_element(),
            None => TextLoader::new().text(self.text).into_any_element(),
        };
        let stop_label = self.stop_label;
        let stop = self.on_stop.map(|on_stop| stop_button(stop_label, on_stop));
        div()
            .look(cn([bar_look(), self.look]))
            .child(label)
            .children(stop)
    }
}
