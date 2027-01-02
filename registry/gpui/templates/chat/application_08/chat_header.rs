use ndekoui_gpui::icons::{ListChecksIcon, PanelLeftIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::ModelId;
use super::model_picker::ModelPicker;
use super::session::Stage;

fn dot_tone_of(stage: Stage) -> Option<Look> {
    match stage {
        Stage::Thinking | Stage::Working | Stage::Answering => {
            Some(Look::new().bg(theme().info).animate(Animation::Pulse))
        }
        Stage::Asking => Some(Look::new().bg(theme().warning)),
        _ => None,
    }
}

fn sidebar_label_of(has_sheet: bool, is_shown: bool) -> &'static str {
    if has_sheet {
        return "Open the chats";
    }
    if is_shown {
        return "Hide the chats";
    }
    "Show the chats"
}

fn is_shown_beside(has_sheet: bool, is_shown: bool) -> bool {
    !has_sheet && is_shown
}

fn popup_of(has_sheet: bool) -> Option<&'static str> {
    if has_sheet {
        return Some("dialog");
    }
    None
}

fn details_tone_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

pub struct ChatHeader {
    key: Key,
    title: &'static str,
    stage: Stage,
    model: ModelId,
    has_sidebar_sheet: bool,
    has_details_sheet: bool,
    is_sidebar_shown: bool,
    is_details_shown: bool,
    can_replay: bool,
    on_toggle_sidebar: EventHandler<()>,
    on_toggle_details: EventHandler<()>,
    on_model_change: EventHandler<ModelId>,
    on_replay: EventHandler<()>,
}

component!(ChatHeader);

#[allow(dead_code)]
impl ChatHeader {
    #[track_caller]
    pub fn new(stage: Stage, model: ModelId) -> Self {
        Self {
            key: Key::here(),
            title: "",
            stage,
            model,
            has_sidebar_sheet: false,
            has_details_sheet: false,
            is_sidebar_shown: false,
            is_details_shown: false,
            can_replay: false,
            on_toggle_sidebar: Callback::new(|_| {}),
            on_toggle_details: Callback::new(|_| {}),
            on_model_change: Callback::new(|_| {}),
            on_replay: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn has_sidebar_sheet(mut self, has_sidebar_sheet: bool) -> Self {
        self.has_sidebar_sheet = has_sidebar_sheet;
        self
    }

    pub fn has_details_sheet(mut self, has_details_sheet: bool) -> Self {
        self.has_details_sheet = has_details_sheet;
        self
    }

    pub fn is_sidebar_shown(mut self, is_sidebar_shown: bool) -> Self {
        self.is_sidebar_shown = is_sidebar_shown;
        self
    }

    pub fn is_details_shown(mut self, is_details_shown: bool) -> Self {
        self.is_details_shown = is_details_shown;
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_toggle_sidebar(mut self, on_toggle_sidebar: impl Fn(()) + 'static) -> Self {
        self.on_toggle_sidebar = Callback::new(on_toggle_sidebar);
        self
    }

    pub fn on_toggle_details(mut self, on_toggle_details: impl Fn(()) + 'static) -> Self {
        self.on_toggle_details = Callback::new(on_toggle_details);
        self
    }

    pub fn on_model_change(mut self, on_model_change: impl Fn(ModelId) + 'static) -> Self {
        self.on_model_change = Callback::new(on_model_change);
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }
}

impl RenderOnce for ChatHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            stage,
            model,
            has_sidebar_sheet,
            has_details_sheet,
            is_sidebar_shown,
            is_details_shown,
            can_replay,
            on_toggle_sidebar,
            on_toggle_details,
            on_model_change,
            on_replay,
            ..
        } = self;

        let dot_tone = dot_tone_of(stage);
        let details_look = cn([
            Look::new().gap_1p5().px_2(),
            details_tone_of(is_details_shown),
        ]);
        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_1p5()
                    .px_3()
                    .at_container(px(576.0), |look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .data("sidebar-toggle", true)
                    .aria_label(sidebar_label_of(has_sidebar_sheet, is_sidebar_shown))
                    .aria_expanded(is_shown_beside(has_sidebar_sheet, is_sidebar_shown))
                    .when_some(popup_of(has_sidebar_sheet), |parent, text| {
                        parent.aria_haspopup(text)
                    })
                    .on_click(move |_| on_toggle_sidebar.call(()))
                    .child(PanelLeftIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .pl_1()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                ReplayButton::new()
                    .is_shown(can_replay)
                    .on_replay(move |event| on_replay.call(event))
                    .label("Replay"),
            )
            .child(
                ModelPicker::new(model).on_value_change(move |event| on_model_change.call(event)),
            )
            .child(
                Button::new()
                    .look(details_look)
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .data("details-toggle", true)
                    .aria_pressed(is_shown_beside(has_details_sheet, is_details_shown))
                    .when_some(popup_of(has_details_sheet), |parent, text| {
                        parent.aria_haspopup(text)
                    })
                    .on_click(move |_| on_toggle_details.call(()))
                    .child(ListChecksIcon::new())
                    .child(
                        div()
                            .look(Look::new().sr_only().at_container(px(672.0), |look| {
                                look.relative()
                                    .w_auto()
                                    .h_auto()
                                    .overflow_visible()
                                    .visible()
                            }))
                            .child("Run details"),
                    )
                    .when_some(dot_tone, |parent, tone| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().size_1p5().flex_shrink_0().rounded_full(),
                                    tone,
                                ]))
                                .data("aria-hidden", true),
                        )
                    }),
            )
    }
}
