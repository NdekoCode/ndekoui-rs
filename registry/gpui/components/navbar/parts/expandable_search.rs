use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn surface_look() -> Look {
    Look::new()
        .m_0()
        .rounded(theme().radius_md)
        .transition(Moves::SHADOW | Moves::COLORS, 150, Curve::OutStrong)
        .has_focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn open_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .has_focus_visible(|look| {
            look.ring(px(3.0), theme().ring.opacity(0.25))
                .ring_offset_width(px(0.0))
        })
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn input_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .text_color(theme().foreground)
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn surface_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([surface_look(), open_surface_look()]);
    }
    surface_look()
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

struct ClosedSearch {
    key: Key,
    presence: PresenceRow,
    should_restore_focus: Signal<bool>,
    on_open: EventHandler<()>,
}

component!(ClosedSearch);

impl ClosedSearch {
    #[track_caller]
    pub fn new(presence: PresenceRow, should_restore_focus: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            presence,
            should_restore_focus,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for ClosedSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            should_restore_focus,
            on_open,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_VARIANTS);
        let should_restore_focus = should_restore_focus;
        let restore_focus = move |event: FocusHandle| {
            if !should_restore_focus() {
                return;
            }
            should_restore_focus.set(false);
            focus_mounted(event);
        };
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .focus_visible(|look| {
                                look.ring_width(px(0.0)).ring_offset_width(px(0.0))
                            }),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Open search")
                    .on_click(move |_| on_open.call(()))
                    .on_mounted(restore_focus)
                    .child(SearchIcon::new()),
            )
            .carried(presence)
    }
}

struct OpenSearch {
    key: Key,
    presence: PresenceRow,
    query: Signal<String>,
    is_open: Signal<bool>,
    should_restore_focus: Signal<bool>,
}

component!(OpenSearch);

impl OpenSearch {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        query: Signal<String>,
        is_open: Signal<bool>,
        should_restore_focus: Signal<bool>,
    ) -> Self {
        Self {
            key: Key::here(),
            presence,
            query,
            is_open,
            should_restore_focus,
        }
    }
}

impl RenderOnce for OpenSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            query,
            is_open,
            should_restore_focus,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_VARIANTS);
        let query = query;
        let is_open = is_open;
        let should_restore_focus = should_restore_focus;
        let close_on_escape = {
            let is_open = is_open.clone();
            let query = query.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                should_restore_focus.set(true);
                query.set(String::new());
                is_open.set(false);
            }
        };
        let close_when_empty = {
            let query = query.clone();
            move |_: ()| {
                let is_empty = query.read().trim().is_empty();
                if is_empty {
                    is_open.set(false);
                }
            }
        };
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .h_8()
                    .w_56()
                    .items_center()
                    .gap_2()
                    .pl_2()
                    .pr_2p5(),
                presence.look(),
            ]))
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground.opacity(0.8))
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
            .child(
                html::input()
                    .look(input_look())
                    .r#type("search")
                    .value(query.to_string())
                    .on_input(move |event| query.set(event.value()))
                    .on_key_down(close_on_escape)
                    .on_blur(close_when_empty)
                    .on_mounted(focus_mounted)
                    .placeholder("Search…")
                    .aria_label("Search"),
            )
            .carried(presence)
    }
}

pub struct ExpandableSearch {
    key: Key,
}

component!(ExpandableSearch);
ndekoui_gpui::default_new!(ExpandableSearch);

#[allow(dead_code)]
impl ExpandableSearch {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ExpandableSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let query = use_signal(window, cx, String::new);
        let should_restore_focus = use_signal(window, cx, || false);
        let swap = use_swap(window, cx, &is_open(), |open: &bool| *open);
        let swap_rows = swap.rows();
        let own_surface_look = surface_look_of(is_open());
        AnimatedSize::new()
            .look(own_surface_look)
            .axis(SizeAxis::Width)
            .role(Role::Search)
            .content_look(Look::new().relative().flex().p_0())
            .children(swap_rows.into_iter().map(|row| {
                if row.key {
                    return OpenSearch::new(row.presence, query, is_open, should_restore_focus)
                        .key(row.key.to_string())
                        .into_any_element();
                }
                ClosedSearch::new(row.presence, should_restore_focus)
                    .key(row.key.to_string())
                    .on_open({
                        let is_open = is_open.clone();
                        move |()| is_open.set(true)
                    })
                    .into_any_element()
            }))
    }
}
