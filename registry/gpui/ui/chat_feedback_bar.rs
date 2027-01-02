use ndekoui_gpui::icons::{ThumbsUpIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const DEFAULT_TITLE: &str = "Was this reply helpful?";

const DEFAULT_THANKS: &str = "Thanks for telling us";

const HALF_TURN: f32 = 180.0;

fn bar_look() -> Look {
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .flex()
        .w_fit()
        .items_center()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .text_size(px(13.0))
        .ring(theme().hairline, theme().border)
        .shadow_css(&[shade])
}

fn quiet_look() -> Look {
    Look::new().text_color(theme().muted_foreground)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedbackChoice {
    Helpful,
    NotHelpful,
}

fn shown_text_of(has_chosen: bool, title: SharedString, thanks: SharedString) -> SharedString {
    if has_chosen {
        return thanks;
    }
    title
}

fn call_if_given(handler: &Option<Callback<()>>) {
    if let Some(handler) = handler {
        handler.call(());
    }
}

struct ChoiceButton {
    key: Key,
    aria_label: SharedString,
    icon_look: Look,
    on_click: Option<Callback<()>>,
}

component!(ChoiceButton);

impl ChoiceButton {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            aria_label: SharedString::default(),
            icon_look: Look::new(),
            on_click: None,
        }
    }

    fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = aria_label.into();
        self
    }

    fn icon_look(mut self, icon_look: Look) -> Self {
        self.icon_look = icon_look;
        self
    }

    fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl RenderOnce for ChoiceButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let on_click = self.on_click;
        Button::new()
            .r#type("button")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .aria_label(self.aria_label)
            .on_click(move |_| call_if_given(&on_click))
            .look(quiet_look())
            .child(ThumbsUpIcon::new().look(self.icon_look))
    }
}

pub struct FeedbackBar {
    key: Key,
    look: Look,
    title: SharedString,
    icon: Option<AnyElement>,
    thanks: SharedString,
    on_helpful: Option<Callback<()>>,
    on_not_helpful: Option<Callback<()>>,
    on_close: Option<Callback<()>>,
}

component!(FeedbackBar);
ndekoui_gpui::default_new!(FeedbackBar);

impl FeedbackBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            title: SharedString::from(DEFAULT_TITLE),
            icon: None,
            thanks: SharedString::from(DEFAULT_THANKS),
            on_helpful: None,
            on_not_helpful: None,
            on_close: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn thanks(mut self, thanks: impl Into<SharedString>) -> Self {
        self.thanks = thanks.into();
        self
    }

    pub fn on_helpful(mut self, on_helpful: impl Fn(()) + 'static) -> Self {
        self.on_helpful = Some(Callback::new(on_helpful));
        self
    }

    pub fn on_not_helpful(mut self, on_not_helpful: impl Fn(()) + 'static) -> Self {
        self.on_not_helpful = Some(Callback::new(on_not_helpful));
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Some(Callback::new(on_close));
        self
    }
}

impl RenderOnce for FeedbackBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = use_signal(window, cx, || None::<FeedbackChoice>);
        let has_chosen = choice.read().is_some();
        let is_asking = !has_chosen;
        let shown_text = shown_text_of(has_chosen, self.title, self.thanks);
        let on_helpful = self.on_helpful;
        let choose_helpful = move |_| {
            choice.set(Some(FeedbackChoice::Helpful));
            call_if_given(&on_helpful);
        };
        let on_not_helpful = self.on_not_helpful;
        let choose_not_helpful = move |_| {
            choice.set(Some(FeedbackChoice::NotHelpful));
            call_if_given(&on_not_helpful);
        };
        let swap = Swap::new()
            .swap_key(has_chosen.to_string())
            .content(move || shown_text.clone());
        let question = div()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme().foreground)
            .whitespace_nowrap()
            .child(swap);
        let sentence = div()
            .flex()
            .items_center()
            .gap_3()
            .py(px(10.0))
            .pl_4()
            .pr_2()
            .children(self.icon)
            .child(question);
        let choices = is_asking.then(|| {
            let helpful = ChoiceButton::new()
                .aria_label("Helpful")
                .on_click(choose_helpful);
            let not_helpful = ChoiceButton::new()
                .aria_label("Not helpful")
                .icon_look(Look::new().rotate(HALF_TURN))
                .on_click(choose_not_helpful);
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .pr_2()
                .child(helpful)
                .child(not_helpful)
        });
        let content = AnimatedSize::new()
            .axis(SizeAxis::Width)
            .content_look(Look::new().flex().items_center())
            .child(sentence)
            .children(choices);
        let close = self.on_close.map(|on_close| {
            Button::new()
                .r#type("button")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .aria_label("Close")
                .on_click(move |_| on_close.call(()))
                .look(quiet_look().mr(px(6.0)))
                .child(XIcon::new())
        });
        div()
            .look(cn([bar_look(), self.look]))
            .child(content)
            .children(close)
    }
}
