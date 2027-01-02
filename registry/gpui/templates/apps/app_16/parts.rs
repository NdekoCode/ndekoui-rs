use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::AvatarArt;

use super::model::{Choice, Studio};

fn tab_look() -> Look {
    Look::new()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn option_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_2p5()
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::Default,
        )
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .motion_reduce(|look| look.no_transition())
}

fn tab_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn option_look_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .ring(px(2.0), theme().primary);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

pub struct PartTabs {
    key: Key,
    studio: Signal<Studio>,
}

component!(PartTabs);

#[allow(dead_code)]
impl PartTabs {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for PartTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let tabs = studio.read().tabs();
        let current = studio.read().tab;
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .gap_0p5()
                    .overflow_x_scroll()
                    .px_3()
                    .py_1()
                    .at_container(px(768.0), |look| look.flex_col().px_0()),
            )
            .role(Role::Navigation)
            .aria_label("Parts")
            .children(tabs.into_iter().map(|tab| {
                html::button()
                    .key(tab.label())
                    .look(cn([tab_look(), tab_look_of(tab == current)]))
                    .when_some(current_of(tab == current), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let studio = studio.clone();
                        let tab = tab.clone();
                        move |_| studio.write().tab = tab
                    })
                    .child(tab.label())
            }))
    }
}

struct PartOption {
    key: Key,
    choice: Choice,
    studio: Signal<Studio>,
}

component!(PartOption);

impl PartOption {
    #[track_caller]
    pub fn new(choice: Choice, studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            choice,
            studio,
        }
    }
}

impl RenderOnce for PartOption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { choice, studio, .. } = self;

        let studio = studio;
        let index = choice.index;
        html::button()
            .look(cn([option_look(), option_look_of(choice.is_chosen)]))
            .aria_pressed(choice.is_chosen)
            .on_click(move |_| studio.write().choose(index))
            .child(
                AvatarArt::new()
                    .look(Look::new().size(rems(3.5)))
                    .options(choice.art),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .w_full()
                            .truncate()
                            .text_center()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(choice.label.clone()),
            )
    }
}

pub struct PartOptions {
    key: Key,
    studio: Signal<Studio>,
}

component!(PartOptions);

#[allow(dead_code)]
impl PartOptions {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for PartOptions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let choices = studio.read().choices();
        let title = studio.read().tab.label();
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(3)
                    .gap_2()
                    .p_1()
                    .at_container(px(512.0), |look| look.grid_cols(4))
                    .at_container(px(768.0), |look| look.grid_cols(2))
                    .at_container(px(1024.0), |look| look.grid_cols(3)),
            )
            .role(Role::Group)
            .aria_label(title)
            .children(choices.into_iter().map(|choice| {
                PartOption::new(choice.clone(), studio).key(format!("{title}-{}", choice.index))
            }))
    }
}
