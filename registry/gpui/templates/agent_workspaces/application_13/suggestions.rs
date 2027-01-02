use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CodeIcon, PencilIcon, SearchIcon, TableIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{SUGGESTIONS, Suggestion, SuggestionKind};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring_width(theme().hairline)
        .flex()
        .min_h(rems(3.5))
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_2p5()
        .text_left()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
        .active(|look| look.scale(0.97))
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn kind_icon_of(kind: SuggestionKind) -> AnyElement {
    match kind {
        SuggestionKind::Data => TableIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        SuggestionKind::Writing => PencilIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        SuggestionKind::Search => SearchIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        SuggestionKind::Code => CodeIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn picked_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().ring_color(theme().primary.opacity(0.45));
    }
    Look::new()
        .ring_color(theme().border)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn is_pressed_in(pressed: Option<&str>, suggestion: &Suggestion) -> bool {
    let press_key = format!("suggestion-{}", suggestion.id);
    pressed == Some(press_key.as_str())
}

struct SuggestionCard {
    key: Key,
    suggestion: Suggestion,
    is_picked: bool,
    is_pressed: bool,
    on_pick: EventHandler<String>,
}

component!(SuggestionCard);

impl SuggestionCard {
    #[track_caller]
    pub fn new(suggestion: Suggestion) -> Self {
        Self {
            key: Key::here(),
            suggestion,
            is_picked: false,
            is_pressed: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for SuggestionCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            suggestion,
            is_picked,
            is_pressed,
            on_pick,
            ..
        } = self;

        let picked = picked_of(is_picked);
        let pressed = pressed_quiet_of(is_pressed);
        let look = cn([card_look(), picked, pressed]);
        div().look(Look::new().flex()).child(
            html::button()
                .look(look)
                .data(format!("solid={}", suggestion.id), true)
                .aria_pressed(is_picked)
                .on_click({
                    let suggestion = suggestion.clone();
                    move |_| on_pick.call(suggestion.prompt.to_string())
                })
                .child(
                    div()
                        .look(
                            Look::new()
                                .keycap_3d()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .size_8()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_lg),
                        )
                        .data("aria-hidden", true)
                        .child(kind_icon_of(suggestion.kind)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_col()
                                .line_height(relative(1.25)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(suggestion.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(suggestion.hint),
                        ),
                ),
        )
    }
}

pub struct Suggestions {
    key: Key,
    draft: String,
    pressed: Option<&'static str>,
    on_pick: EventHandler<String>,
}

component!(Suggestions);
ndekoui_gpui::default_new!(Suggestions);

#[allow(dead_code)]
impl Suggestions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for Suggestions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            draft,
            pressed,
            on_pick,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(1)
                    .gap_2()
                    .at_container(px(448.0), |look| look.grid_cols(2)),
            )
            .role(Role::List)
            .aria_label("Suggested tasks")
            .children(SUGGESTIONS.into_iter().map(|suggestion| {
                SuggestionCard::new(suggestion)
                    .key(suggestion.id)
                    .is_picked(draft == suggestion.prompt)
                    .is_pressed(is_pressed_in(pressed, &suggestion))
                    .on_pick({
                        let on_pick = on_pick.clone();
                        move |event| on_pick.call(event)
                    })
            }))
    }
}
