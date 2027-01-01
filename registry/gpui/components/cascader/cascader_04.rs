use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowLeftIcon, CheckIcon, ChevronRightIcon, CircleAlertIcon, RotateCcwIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;

use super::parts::places::{
    Path, child_of, is_leaf, key_of, leaves_under, place_at, places_at, text_of,
};

const LOAD_MS: u64 = 700;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_96()
        .w_full()
        .min_w_0()
        .max_w_96()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_3()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .inset_ring(px(2.0), theme().ring.opacity(0.4))
        })
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn slide_look() -> Look {
    Look::new()
        .flex()
        .flex_1()
        .flex_col()
        .gap_px()
        .overflow_y_scroll()
        .p_1p5()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_x(rems(1.0)).opacity(0.0))
}

fn crumb_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .disabled(|look| {
            look.text_color(theme().foreground)
                .cursor_default()
                .font_weight(FontWeight::MEDIUM)
        })
}

const FAILING: [usize; 2] = [2, 0];

const GHOSTS: [fn() -> Look; 4] = [
    || Look::new().w(rems(7.0)),
    || Look::new().w(rems(9.0)),
    || Look::new().w_24(),
    || Look::new().w_32(),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Load {
    Waiting,
    Failed,
    Ready,
}

#[derive(Clone, Debug, PartialEq)]
struct Browser {
    path: Path,
    load: Load,
    seen: Vec<Path>,
    has_failed_once: bool,
    chosen: Option<Path>,
}

impl Browser {
    fn new() -> Self {
        Self {
            path: Vec::new(),
            load: Load::Ready,
            seen: vec![Vec::new()],
            has_failed_once: false,
            chosen: None,
        }
    }

    fn go_to(&mut self, path: Path) {
        self.load = Load::Waiting;
        if self.seen.contains(&path) {
            self.load = Load::Ready;
        }
        self.path = path;
    }

    fn step(&mut self, index: usize) {
        let path = child_of(&self.path, index);
        if is_leaf(&path) {
            self.chosen = Some(path);
            return;
        }
        self.go_to(path);
    }

    fn go_up(&mut self) {
        let mut path = self.path.clone();
        path.pop();
        self.go_to(path);
    }

    fn settle(&mut self) {
        let fails_now = self.path == FAILING && !self.has_failed_once;
        if fails_now {
            self.has_failed_once = true;
            self.load = Load::Failed;
            return;
        }
        self.load = Load::Ready;
        self.seen.push(self.path.clone());
    }

    fn title(&self) -> &'static str {
        name_at(&self.path)
    }

    fn crumbs(&self) -> Vec<usize> {
        (0..=self.path.len()).collect()
    }

    fn crumb_name(&self, depth: usize) -> &'static str {
        let path = self.path.get(..depth).unwrap_or_default();
        name_at(path)
    }

    fn cut_to(&mut self, depth: usize) {
        let mut path = self.path.clone();
        path.truncate(depth);
        self.go_to(path);
    }

    fn is_chosen(&self, index: usize) -> bool {
        let path = child_of(&self.path, index);
        self.chosen.as_ref() == Some(&path)
    }

    fn message(&self) -> String {
        match &self.chosen {
            Some(path) => format!("{} is chosen", text_of(path)),
            None => "Go down until you reach a shop".to_string(),
        }
    }
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path)
        .map(|place| place.name)
        .unwrap_or("All places")
}

fn inside_text_of(path: &[usize]) -> String {
    match leaves_under(path).len() {
        1 if is_leaf(path) => String::new(),
        count => count.to_string(),
    }
}

struct Level {
    key: Key,
    path: Path,
    browser: Signal<Browser>,
}

component!(Level);

impl Level {
    #[track_caller]
    pub fn new(path: Path, browser: Signal<Browser>) -> Self {
        Self {
            key: Key::here(),
            path,
            browser,
        }
    }
}

impl RenderOnce for Level {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { path, browser, .. } = self;

        let count = places_at(&path).len();
        let path = use_signal(window, cx, || path);
        div()
            .look(slide_look())
            .role(Role::List)
            .aria_label(name_at(&path.peek()))
            .children((0..count).map(|index| {
                div().id(index).child(
                    html::button()
                        .look(row_look())
                        .on_click({
                            let browser = browser.clone();
                            let index = index.clone();
                            move |_| browser.write().step(index)
                        })
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1().truncate())
                                .child(name_at(&child_of(&path.peek(), index))),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(inside_text_of(&child_of(&path.peek(), index))),
                        )
                        .map(|parent| {
                            if is_leaf(&child_of(&path.read(), index)) {
                                return parent.when(browser.read().is_chosen(index), |parent| {
                                    parent.child(
                                        CheckIcon::new()
                                            .look(Look::new().text_color(theme().primary_ink)),
                                    )
                                });
                            }
                            parent.child(
                                ChevronRightIcon::new()
                                    .look(Look::new().text_color(theme().muted_foreground)),
                            )
                        }),
                )
            }))
    }
}

pub struct Cascader04 {
    key: Key,
}

component!(Cascader04);
ndekoui_gpui::default_new!(Cascader04);

#[allow(dead_code)]
impl Cascader04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cascader04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let browser = use_signal(window, cx, Browser::new);
        use_cleanup_effect(window, cx, {
            let browser = browser.clone();
            move || {
                if browser.read().load != Load::Waiting {
                    return;
                }
                let timer = start_timeout(
                    {
                        let browser = browser.clone();
                        move || browser.write().settle()
                    },
                    LOAD_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let press_key = {
            let browser = browser.clone();
            move |event: KeyDownEvent| {
                let is_leaving = matches!(
                    html::key_of(&event).to_string().as_str(),
                    "Backspace" | "ArrowLeft"
                );
                let can_leave = !browser.peek().path.is_empty();
                if is_leaving && can_leave {
                    prevent_default();
                    browser.write().go_up();
                }
            }
        };
        html::tag()
            .look(panel_look())
            .role(Role::Region)
            .aria_label("Choose a place")
            .on_key_down(press_key)
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h_12()
                            .flex_shrink_0()
                            .items_center()
                            .gap_1()
                            .px_2(),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Go up one level")
                            .disabled(browser.read().path.is_empty())
                            .on_click({
                                let browser = browser.clone();
                                move |_| browser.write().go_up()
                            })
                            .child(ArrowLeftIcon::new()),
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
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(browser.read().title()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h_8()
                            .flex_shrink_0()
                            .items_center()
                            .gap_0p5()
                            .overflow_hidden()
                            .px_2(),
                    )
                    .role(Role::Navigation)
                    .aria_label("Levels")
                    .children(browser.read().crumbs().into_iter().map(|depth| {
                        div()
                            .id(depth)
                            .look(Look::new().flex().items_center())
                            .when(depth > 0, |parent| {
                                parent.child(
                                    ChevronRightIcon::new().look(
                                        Look::new()
                                            .text_color(theme().muted_foreground.opacity(0.6))
                                            .size_3(),
                                    ),
                                )
                            })
                            .child(
                                html::button()
                                    .look(crumb_look())
                                    .disabled(browser.read().path.len() == depth)
                                    .on_click({
                                        let browser = browser.clone();
                                        let depth = depth.clone();
                                        move |_| browser.write().cut_to(depth)
                                    })
                                    .child(browser.read().crumb_name(depth)),
                            )
                    })),
            )
            .when(browser.read().load == Load::Ready, |parent| {
                parent.children(
                    [browser.read().path.clone()]
                        .into_iter()
                        .map(|path| Level::new(path.clone(), browser).key(key_of(&path))),
                )
            })
            .when(browser.read().load == Load::Waiting, |parent| {
                parent.child(
                    div()
                        .look(slide_look())
                        .role(Role::Status)
                        .aria_label("Loading the places")
                        .children(GHOSTS.into_iter().map(|ghost| {
                            div()
                                .look(Look::new().flex().h_11().items_center().px_3())
                                .child(
                                    Skeleton::new()
                                        .look(cn([Look::new().h_3().rounded_full(), ghost()])),
                                )
                        })),
                )
            })
            .when(browser.read().load == Load::Failed, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_1()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_3()
                                .p_6()
                                .text_center(),
                        )
                        .role(Role::Alert)
                        .child(
                            CircleAlertIcon::new()
                                .look(Look::new().text_color(theme().destructive_ink).size_5()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .max_w_56()
                                        .text_size(px(13.0)),
                                )
                                .child("This list did not arrive. The connection may be slow."),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let browser = browser.clone();
                                    move |_| browser.write().load = Load::Waiting
                                })
                                .child(RotateCcwIcon::new())
                                .child("Try again"),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .h_10()
                            .flex_shrink_0()
                            .items_center()
                            .px_3(),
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
                            .role(Role::Status)
                            .child(browser.read().message()),
                    ),
            )
    }
}
