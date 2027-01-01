use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{BellIcon, CheckIcon, CircleCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, RowText, enter_look, panel_foot_look, row_look,
};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::progress::Progress;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

const MEMBERS: usize = 14;

const FIRST_GRACE: &str = "14";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Person {
    name: &'static str,
    line: &'static str,
}

const MISSING: [Person; 4] = [
    Person {
        name: "Oskar Lindqvist-Moreau",
        line: "Admin, signs in with a password only",
    },
    Person {
        name: "Tomas Reyle",
        line: "Viewer, signs in with a password only",
    },
    Person {
        name: "Amara Dunfield",
        line: "Member, started the set-up and did not finish",
    },
    Person {
        name: "Juno Hask",
        line: "Viewer, has not signed in yet",
    },
];

type Reminded = [bool; MISSING.len()];

fn grace_segments() -> Vec<Segment> {
    vec![
        Segment::new("7", "7 days"),
        Segment::new(FIRST_GRACE, "14 days"),
        Segment::new("30", "30 days"),
    ]
}

fn protected_count() -> usize {
    MEMBERS - MISSING.len()
}

fn reminded_count_of(reminded: &Reminded) -> usize {
    reminded.iter().filter(|is_reminded| **is_reminded).count()
}

fn consequence_of(is_required: bool, grace: &str) -> String {
    if is_required {
        return format!("Without it after {grace} days, a member can only open the set-up screen");
    }
    "Members choose for themselves, nobody is blocked".to_string()
}

fn remind_line_of(waiting: usize) -> String {
    if waiting == 0 {
        return "Everyone here has been reminded".to_string();
    }
    count_of(waiting, "person to remind", Some("people to remind"))
}

struct MissingRow {
    key: Key,
    person: Person,
    is_reminded: bool,
    on_remind: EventHandler<()>,
}

component!(MissingRow);

impl MissingRow {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            is_reminded: false,
            on_remind: Callback::new(|_| {}),
        }
    }

    pub fn is_reminded(mut self, is_reminded: bool) -> Self {
        self.is_reminded = is_reminded;
        self
    }

    pub fn on_remind(mut self, on_remind: impl Fn(()) + 'static) -> Self {
        self.on_remind = Callback::new(on_remind);
        self
    }
}

impl RenderOnce for MissingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            person,
            is_reminded,
            on_remind,
            ..
        } = self;

        div()
            .look(row_look())
            .child(
                Avatar::new()
                    .look(Look::new().size_8().flex_shrink_0())
                    .seed(person.name),
            )
            .child(RowText::new().title(person.name).line(person.line))
            .map(|parent| {
                if is_reminded {
                    return parent.child(
                        div()
                            .look(cn([
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .flex()
                                    .h_7()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                                enter_look(),
                            ]))
                            .role(Role::Status)
                            .child(CheckIcon::new().look(Look::new().size_3p5()))
                            .child("Reminded"),
                    );
                }
                parent.child(
                    Button::new()
                        .look(Look::new().rounded(theme().radius_md))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .aria_label(format!("Remind {}", person.name))
                        .on_click(move |_| on_remind.call(()))
                        .child("Remind"),
                )
            })
    }
}

pub struct AuthKit43 {
    key: Key,
}

component!(AuthKit43);
ndekoui_gpui::default_new!(AuthKit43);

#[allow(dead_code)]
impl AuthKit43 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit43 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_required = use_signal(window, cx, || true);
        let grace = use_signal(window, cx, || FIRST_GRACE.to_string());
        let reminded = use_signal(window, cx, || [false; MISSING.len()]);
        let current = reminded();
        let waiting = MISSING.len() - reminded_count_of(&current);
        let protected = protected_count();
        let remind_all = {
            let reminded = reminded.clone();
            move |_: ClickEvent| {
                reminded.set([true; MISSING.len()]);
                toast::success("Reminders sent", ToastOptions::new());
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Two-factor sign in")
            .line("A code or a passkey on top of the password, for all of Fernhollow")
            .action(
                Switch::new()
                    .aria_label("Require two-factor sign in")
                    .checked(is_required())
                    .on_checked_change({
                        let is_required = is_required.clone();
                        move |is_on: bool| is_required.set(is_on)
                    })
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .px_4()
                            .pb_4()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(consequence_of(is_required(), &grace.read())),
                    )
                    .child(
                        Fold::new().open(is_required()).child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .pt_3(),
                                )
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child("Time to set it up"),
                                )
                                .child(
                                    Segments::new()
                                        .value(grace())
                                        .segments(grace_segments())
                                        .label("Time to set it up")
                                        .on_value_change(move |days: String| grace.set(days)),
                                ),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .mx_4()
                            .mb_3()
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .p_3()
                            .sm(|look| look.mx_5()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                CircleCheckIcon::new().look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(format!("{protected} of {MEMBERS} members are set up")),
                            ),
                    )
                    .child(
                        Progress::new()
                            .aria_label("Members with two-factor sign in")
                            .value(protected as f64)
                            .max(MEMBERS as f64),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_4()
                            .pt_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .sm(|look| look.px_5()),
                    )
                    .child("Still missing it"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(MISSING.into_iter().enumerate().map(|(index, person)| {
                        MissingRow::new(person)
                            .key(person.name)
                            .is_reminded(current[index])
                            .on_remind({
                                let reminded = reminded.clone();
                                move |_: ()| reminded.write()[index] = true
                            })
                    })),
            )
            .child(
                div()
                    .look(panel_foot_look())
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child(remind_line_of(waiting)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().rounded(theme().radius_md))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .disabled(waiting == 0)
                            .on_click(remind_all)
                            .child(BellIcon::new().look(Look::new().size_3p5()))
                            .child("Remind everyone"),
                    ),
            )
    }
}
