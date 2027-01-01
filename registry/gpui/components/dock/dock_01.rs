use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CalendarIcon, FolderIcon, Icon, ImageIcon, MailIcon, MusicIcon, SettingsIcon, StickyNoteIcon,
    XIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;

const TILE_PX: f64 = 44.0;

const REACH: [f64; 3] = [1.45, 1.22, 1.08];

fn stage_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h_80()
        .w_full()
        .flex_col()
        .items_center()
        .justify_between()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_4()
}

fn window_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_full()
        .max_w_72()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_3()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(1.5)).scale(0.95).opacity(0.0))
}

fn shelf_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .items_end()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1p5()
}

fn tile_look() -> Look {
    Look::new()
        .group("tile")
        .relative()
        .flex()
        .size_11()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .max_sm(|look| look.size_9())
}

fn face_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .transition(Moves::MOVE, 150, Curve::Default)
        .group_focus_visible("tile", |look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .group_active("tile", |look| look.scale(0.9))
        .svg_look(|look| look.size_5())
}

fn name_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .text_color(theme().background)
        .pointer_events_none()
        .absolute()
        .top_neg_8()
        .rounded(theme().radius_md)
        .px_1p5()
        .py_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("tile", |look| look.opacity(1.0))
        .group_focus_visible("tile", |look| look.opacity(1.0))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.6))
        .absolute()
        .bottom_neg_1()
        .size_1()
        .rounded_full()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
        .starting(|look| look.scale(0.0).opacity(0.0))
}

struct AppEntry {
    name: &'static str,
    icon: Icon,
    note: &'static str,
}

const APPS: [AppEntry; 7] = [
    AppEntry {
        name: "Files",
        icon: FolderIcon,
        note: "Six folders, the last one opened on Tuesday.",
    },
    AppEntry {
        name: "Mail",
        icon: MailIcon,
        note: "Two letters wait for an answer.",
    },
    AppEntry {
        name: "Calendar",
        icon: CalendarIcon,
        note: "The oven check is at three.",
    },
    AppEntry {
        name: "Notes",
        icon: StickyNoteIcon,
        note: "Your last note is the flour order.",
    },
    AppEntry {
        name: "Music",
        icon: MusicIcon,
        note: "Paused in the middle of a waltz.",
    },
    AppEntry {
        name: "Photos",
        icon: ImageIcon,
        note: "Forty new pictures of the shop window.",
    },
    AppEntry {
        name: "Settings",
        icon: SettingsIcon,
        note: "Everything is up to date.",
    },
];

fn scale_of(index: usize, near: Option<usize>) -> f64 {
    let Some(near) = near else {
        return 1.0;
    };
    let distance = index.abs_diff(near);
    REACH.get(distance).copied().unwrap_or(1.0)
}

fn shift_of(index: usize, near: Option<usize>) -> f64 {
    let Some(near) = near else {
        return 0.0;
    };
    let first = index.min(near);
    let last = index.max(near);
    let growth_at = |place: usize| (scale_of(place, Some(near)) - 1.0) * TILE_PX;
    let between: f64 = (first..=last).map(growth_at).sum();
    let ends = growth_at(index) + growth_at(near);
    let shift = between - ends / 2.0;
    if index < near {
        return -shift;
    }
    if index == near {
        return 0.0;
    }
    shift
}

fn tile_style_of(index: usize, near: Option<usize>) -> Look {
    let scale = scale_of(index, near);
    let shift = shift_of(index, near);
    Look::new()
        .translate_x(px(shift as f32))
        .scale(scale as f32)
        .origin(0.5, 1.0)
}

fn neighbour_of(index: usize, key: &str) -> Option<usize> {
    let last = APPS.len() - 1;
    match key {
        "ArrowLeft" => Some(index.saturating_sub(1)),
        "ArrowRight" => Some((index + 1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

fn tab_stop_of(is_stop: bool) -> &'static str {
    if is_stop {
        return "0";
    }
    "-1"
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Desk {
    open: Vec<usize>,
}

impl Desk {
    fn front(&self) -> Option<usize> {
        self.open.last().copied()
    }

    fn is_open(&self, index: usize) -> bool {
        self.open.contains(&index)
    }

    fn bring_up(&mut self, index: usize) {
        self.open.retain(|kept| *kept != index);
        self.open.push(index);
    }

    fn close_front(&mut self) {
        self.open.pop();
    }
}

fn tile_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

pub struct Dock01 {
    key: Key,
}

component!(Dock01);
ndekoui_gpui::default_new!(Dock01);

#[allow(dead_code)]
impl Dock01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dock01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, || Desk { open: vec![3] });
        let near = use_signal(window, cx, || None::<usize>);
        let stop = use_signal(window, cx, || 0_usize);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let focus_tile = {
            let near = near.clone();
            let stop = stop.clone();
            move |index: usize| {
                stop.set(index);
                near.set(Some(index));
            }
        };
        let press_key = {
            let base = base.clone();
            let stop = stop.clone();
            move |event: KeyDownEvent| {
                let next = neighbour_of(*stop.peek(), &html::key_of(&event).to_string());
                let Some(next) = next else {
                    return;
                };
                prevent_default();
                stop.set(next);
                focus_on(&tile_id_of(&base.peek(), next));
            }
        };
        div()
            .look(Look::new().w_full().max_w(rems(42.0)))
            .role(Role::Region)
            .aria_label("Desk with a dock")
            .child(
                div()
                    .look(stage_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_0()
                                    .w_full()
                                    .flex_1()
                                    .items_center()
                                    .justify_center(),
                            )
                            .role(Role::Status)
                            .map(|parent| {
                                if desk.read().front().is_some() {
                                    return parent.children(desk.read().front().into_iter().map(
                                        |index| {
                                            div()
                                                .id(index)
                                                .look(window_look())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_center()
                                                                .gap_2(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .min_w_0()
                                                                        .flex_1()
                                                                        .truncate()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        ),
                                                                )
                                                                .child(APPS[index].name),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Ghost)
                                                                .size(ButtonSize::IconSm)
                                                                .aria_label(format!(
                                                                    "Close {}",
                                                                    APPS[index].name
                                                                ))
                                                                .on_click({
                                                                    let desk = desk.clone();
                                                                    move |_| {
                                                                        desk.write().close_front()
                                                                    }
                                                                })
                                                                .child(XIcon::new()),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child(APPS[index].note),
                                                )
                                        },
                                    ));
                                }
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("Every window is closed. Pick one from the dock."),
                                )
                            }),
                    )
                    .child(
                        html::tag()
                            .look(shelf_look())
                            .role(Role::Toolbar)
                            .aria_label("Dock")
                            .on_key_down(press_key)
                            .on_pointer_leave({
                                let near = near.clone();
                                move |_| near.set(None)
                            })
                            .children((0..APPS.len()).map(|index| {
                                html::button()
                                    .key(index)
                                    .look(cn([tile_look(), tile_style_of(index, *near.read())]))
                                    .id(tile_id_of(&base.peek(), index))
                                    .tabindex(
                                        (html::number(tab_stop_of(*stop.read() == index))) as i32,
                                    )
                                    .aria_label(APPS[index].name)
                                    .aria_pressed(desk.read().is_open(index))
                                    .on_pointer_enter({
                                        let index = index.clone();
                                        let near = near.clone();
                                        move |_| near.set(Some(index))
                                    })
                                    .on_focus({
                                        let focus_tile = focus_tile.clone();
                                        let index = index.clone();
                                        move |_| focus_tile(index)
                                    })
                                    .on_blur({
                                        let near = near.clone();
                                        move |_| near.set(None)
                                    })
                                    .on_click({
                                        let desk = desk.clone();
                                        let index = index.clone();
                                        move |_| desk.write().bring_up(index)
                                    })
                                    .child(
                                        div()
                                            .look(name_look())
                                            .data("aria-hidden", true)
                                            .child(APPS[index].name),
                                    )
                                    .child(
                                        div()
                                            .look(face_look())
                                            .child((APPS[index].icon).draw().into_any_element()),
                                    )
                                    .when(desk.read().is_open(index), |parent| {
                                        parent.child(div().look(dot_look()))
                                    })
                            })),
                    ),
            )
    }
}
