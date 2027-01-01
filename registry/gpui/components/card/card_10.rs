use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, PinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::people::{AMARA, JONAS, Person};
use super::parts::pressed_shape::pressed_shape_of;
use super::parts::use_card_demo::use_card_demo;
use super::parts::use_peek::{use_hover, use_peek};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaperFile {
    pub name: &'static str,
    pub kind: &'static str,
    pub size: &'static str,
    pub edited: &'static str,
}

fn file_gem_look() -> Look {
    Look::new().var("gem", theme().primary)
}

fn stack_look() -> Look {
    Look::new()
        .group("stack")
        .container()
        .relative()
        .block()
        .h(rems(15.0))
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_xl)
        .text_left()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(4.0), theme().background)
        })
        .active(|look| look.scale(0.98))
}

fn moving_look() -> Look {
    Look::new()
        .origin(0.5, 1.0)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .transition_delay(70)
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left(rems(3.5))
        .right(rems(3.5))
        .bottom_4()
        .flex()
        .h_32()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn profile_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .bottom_24()
        .flex()
        .h(rems(3.5))
        .w(rems(9.0))
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .below_container(px(320.0), |look| look.w_32())
}

const SHEETS: [(&str, fn() -> Look); 3] = [
    ("left", || {
        Look::new()
            .translate_y(rems(-0.75))
            .rotate(-2.0)
            .group_data("stack", "fanned=true", |look| {
                look.translate(rems(-1.5), rems(-4.0)).rotate(-8.0)
            })
    }),
    ("right", || {
        Look::new().translate_y(rems(-0.75)).rotate(2.0).group_data(
            "stack",
            "fanned=true",
            |look| look.translate(rems(1.5), rems(-4.0)).rotate(8.0),
        )
    }),
    ("middle", || {
        Look::new()
            .translate_y(rems(-1.25))
            .group_data("stack", "fanned=true", |look| look.translate_y(rems(-5.0)))
    }),
];

const PROFILE_POSES: [fn() -> Look; 2] = [
    || {
        Look::new()
            .left_7()
            .rotate(-6.0)
            .group_data("stack", "fanned=true", |look| {
                look.translate(rems(-1.25), rems(-3.0)).rotate(-10.0)
            })
            .below_container(px(256.0), |look| look.left_5())
    },
    || {
        Look::new()
            .right_7()
            .rotate(6.0)
            .group_data("stack", "fanned=true", |look| {
                look.translate(rems(1.25), rems(-3.0)).rotate(10.0)
            })
            .below_container(px(256.0), |look| look.right_5())
    },
];

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

struct Sheet {
    key: Key,
    pose: Look,
}

component!(Sheet);

impl Sheet {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pose: Look::new(),
        }
    }

    pub fn pose(mut self, pose: Look) -> Self {
        self.pose = pose;
        self
    }
}

impl RenderOnce for Sheet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { pose, .. } = self;

        let sheet = cn([sheet_look(), moving_look()]);
        let looks = cn([sheet, pose]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .w_2_3()
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .w_5_6()
                        .rounded_full(),
                ),
            )
    }
}

struct ProfileCard {
    key: Key,
    person: Person,
    pose: Look,
}

component!(ProfileCard);

impl ProfileCard {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            pose: Look::new(),
        }
    }

    pub fn pose(mut self, pose: Look) -> Self {
        self.pose = pose;
        self
    }
}

impl RenderOnce for ProfileCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, pose, .. } = self;

        let profile = cn([profile_look(), moving_look()]);
        let looks = cn([profile, pose]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .child(
                Avatar::new()
                    .look(
                        Look::new()
                            .size_7()
                            .below_container(px(320.0), |look| look.size_6()),
                    )
                    .seed(person.name),
            )
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(person.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(person.role),
                    ),
            )
    }
}

fn shared_with_of(people: &[Person]) -> String {
    if people.is_empty() {
        return "not shared yet".to_string();
    }
    let names: Vec<&str> = people.iter().map(|person| person.name).collect();
    let list = names.join(" and ");
    format!("shared with {list}")
}

struct PaperStack {
    key: Key,
    file: PaperFile,
    people: Vec<Person>,
    is_pinned: bool,
    on_pinned_change: EventHandler<bool>,
    is_fanned: bool,
    is_pressed: bool,
    look: Option<Look>,
}

component!(PaperStack);

impl PaperStack {
    #[track_caller]
    pub fn new(file: PaperFile, people: Vec<Person>) -> Self {
        Self {
            key: Key::here(),
            file,
            people,
            is_pinned: false,
            on_pinned_change: Callback::new(|_| {}),
            is_fanned: false,
            is_pressed: false,
            look: None,
        }
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn on_pinned_change(mut self, on_pinned_change: impl Fn(bool) + 'static) -> Self {
        self.on_pinned_change = Callback::new(on_pinned_change);
        self
    }

    pub fn is_fanned(mut self, is_fanned: bool) -> Self {
        self.is_fanned = is_fanned;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PaperStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            people,
            is_pinned,
            on_pinned_change,
            is_fanned,
            is_pressed,
            look,
            ..
        } = self;

        let peek = use_peek(window, cx);
        let is_held_open = is_fanned || is_pinned;
        let shows_fan = peek.is_peeking() || is_held_open;
        let shared_with = shared_with_of(&people);
        let label = format!("{}, {shared_with}. Keep the papers fanned out", file.name);
        let pressed_shape = pressed_shape_of(is_pressed);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([stack_look(), pressed_shape, caller_looks]);
        let swap_key = is_pinned.to_string();
        let kind_and_size = format!("{} · {}", file.kind, file.size);
        let shown_people = people.iter().copied().zip(PROFILE_POSES);
        html::button()
            .look(looks)
            .aria_pressed(is_pinned)
            .aria_label(label)
            .data("fanned=true", shows_fan)
            .on_click({
                let is_pinned = is_pinned.clone();
                move |_| on_pinned_change.call(!is_pinned)
            })
            .on_pointer_enter({
                let peek = peek.clone();
                move |event| peek.hover.starts(&event)
            })
            .on_pointer_leave({
                let peek = peek.clone();
                move |_| peek.hover.ends()
            })
            .on_focus({
                let peek = peek.clone();
                move |_| peek.focus_enters()
            })
            .on_blur(move |_| peek.focus_leaves())
            .children(
                SHEETS
                    .into_iter()
                    .map(|(id, pose)| Sheet::new().key(id).pose(pose())),
            )
            .children(
                shown_people
                    .map(|(person, pose)| ProfileCard::new(person).key(person.id).pose(pose())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .absolute()
                            .left_10()
                            .right_10()
                            .bottom_0()
                            .flex()
                            .h(rems(9.0))
                            .flex_col()
                            .justify_between()
                            .rounded(theme().radius_xl)
                            .p_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))])
                            .below_container(px(320.0), |look| look.left_4().right_4()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_3())
                            .child(
                                div()
                                    .look(cn([
                                        file_gem_look(),
                                        Look::new()
                                            .using(|look, vars| {
                                                look.gem_plate(vars.color_or("gem", vars.current()))
                                            })
                                            .flex()
                                            .size_9()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    ]))
                                    .child(FileTextIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .line_clamp(2)
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(file.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .block()
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(kind_and_size),
                                    ),
                            )
                            .child(
                                Swap::new()
                                    .look(Look::new().mt_0p5())
                                    .swap_key(swap_key)
                                    .content(move || {
                                        Roots::new()
                                            .when(is_pinned, |parent| {
                                                parent.child(
                                                    PinIcon::new()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().primary_ink)
                                                                .size_4(),
                                                        )
                                                        .filled(),
                                                )
                                            })
                                            .when(!is_pinned, |parent| {
                                                parent.child(
                                                    PinIcon::new().look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .size_4(),
                                                    ),
                                                )
                                            })
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(div().look(Look::new().flex().items_center()).children(
                                people.into_iter().map(|person| {
                                    Avatar::new()
                                        .key(person.id)
                                        .look(
                                            Look::new()
                                                .ring(px(2.0), theme().card)
                                                .ml_neg_1p5()
                                                .size_5()
                                                .first(|look| look.ml_0()),
                                        )
                                        .seed(person.name)
                                }),
                            ))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(file.edited),
                            ),
                    ),
            )
    }
}

const FILE: PaperFile = PaperFile {
    name: "Board report, third quarter.pdf",
    kind: "PDF",
    size: "2.4 MB",
    edited: "Edited 2h ago",
};

fn announcement_of(is_pinned: bool) -> String {
    if is_pinned {
        return "The papers stay fanned out".to_string();
    }
    "The papers are back behind the card".to_string()
}

pub struct Card10 {
    key: Key,
}

component!(Card10);
ndekoui_gpui::default_new!(Card10);

#[allow(dead_code)]
impl Card10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_pinned = use_signal(window, cx, || false);
        let is_fanned = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let (pressed, press) = use_press::<()>(window, cx);
        let hover = use_hover(window, cx);
        let is_hovered = hover.is_hovered();
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(1500.0, {
                    let is_fanned = is_fanned.clone();
                    move || is_fanned.set(true)
                }),
                AutoplayStep::new(1700.0, {
                    let press = press.clone();
                    move || press.call(())
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let is_pinned = is_pinned.clone();
                    move || is_pinned.set(true)
                }),
                AutoplayStep::new(500.0, {
                    let is_fanned = is_fanned.clone();
                    move || is_fanned.set(false)
                }),
                AutoplayStep::new(1900.0, move || press.call(())),
                AutoplayStep::new(PRESS_LEAD, {
                    let is_pinned = is_pinned.clone();
                    move || is_pinned.set(false)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(1400.0)
                .on_reset({
                    let is_fanned = is_fanned.clone();
                    let is_pinned = is_pinned.clone();
                    move || {
                        is_pinned.set(false);
                        is_fanned.set(false);
                    }
                })
                .enabled(!is_hovered),
        );
        let pin_from_stack = {
            let announcement = announcement.clone();
            let is_pinned = is_pinned.clone();
            move |next_is_pinned: bool| {
                is_pinned.set(next_is_pinned);
                let message = announcement_of(next_is_pinned);
                announcement.set(message);
            }
        };
        let holds_demo_pose = demo.is_autoplaying() || is_hovered;
        let is_demo_fanned = is_fanned() && holds_demo_pose;
        let is_pressed = pressed().is_some();
        html::tag()
            .look(cn([
                Look::new().min_h(rems(15.0)).w_full().max_w_80(),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(&event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                PaperStack::new(FILE, vec![AMARA, JONAS])
                    .is_pinned(is_pinned())
                    .on_pinned_change(pin_from_stack)
                    .is_fanned(is_demo_fanned)
                    .is_pressed(is_pressed),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
