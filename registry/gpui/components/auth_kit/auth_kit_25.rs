use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{
    CheckIcon, ChevronsUpDownIcon, HomeIcon, ImagePlusIcon, InboxIcon, LoaderCircleIcon,
    SettingsIcon, UsersIcon, XIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::account_kit::{enter_look, slug_of};
use crate::components::auth_kit::parts::account_picture::{PicturePicker, PictureShape};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const CHECK_MS: u64 = 600;

const CREATE_MS: u64 = 1200;

const MIN_SLUG: usize = 3;

const TAKEN_SLUGS: [&str; 3] = ["fernhollow", "tarn-and-ash", "studio"];

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .p_1p5()
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)]))
}

fn stage_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .hidden()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_2xl + px(-6.0))
        .p_4()
        .sm(|look| look.flex())
}

fn sketch_line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .h_2()
        .rounded_full()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlugCheck {
    Empty,
    Short,
    Checking,
    Free,
    Taken,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Creating,
    Created,
}

fn check_of(slug: &str, checked: &str) -> SlugCheck {
    if slug.is_empty() {
        return SlugCheck::Empty;
    }
    if slug.len() < MIN_SLUG {
        return SlugCheck::Short;
    }
    if slug != checked {
        return SlugCheck::Checking;
    }
    if TAKEN_SLUGS.contains(&slug) {
        return SlugCheck::Taken;
    }
    SlugCheck::Free
}

fn check_line_of(check: SlugCheck, slug: &str) -> String {
    match check {
        SlugCheck::Empty => "Lowercase letters, numbers and dashes".to_string(),
        SlugCheck::Short => format!("Use at least {MIN_SLUG} characters"),
        SlugCheck::Checking => "Checking this address".to_string(),
        SlugCheck::Free => format!("{slug} is free"),
        SlugCheck::Taken => format!("{slug} is already used"),
    }
}

fn check_tone_of(check: SlugCheck) -> Look {
    match check {
        SlugCheck::Free => Look::new().text_color(theme().success_foreground),
        SlugCheck::Taken => Look::new().text_color(theme().destructive_ink),
        _ => Look::new().text_color(theme().muted_foreground),
    }
}

fn check_key_of(check: SlugCheck) -> &'static str {
    match check {
        SlugCheck::Checking => "checking",
        SlugCheck::Free => "free",
        SlugCheck::Taken => "taken",
        _ => "none",
    }
}

fn suggestion_of(slug: &str) -> String {
    format!("{slug}-team")
}

fn slug_shown_of(edited: Option<String>, name: &str) -> String {
    edited.unwrap_or_else(|| slug_of(name))
}

fn typed_slug_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let dashed = lower.replace([' ', '_', '.'], "-");
    let is_allowed = |character: &char| character.is_ascii_alphanumeric() || *character == '-';
    dashed.chars().filter(is_allowed).collect()
}

fn name_shown_of(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "Your organisation".to_string();
    }
    trimmed.to_string()
}

fn name_problem_of(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("Give your organisation a name".to_string());
    }
    None
}

fn check_glyph(check: SlugCheck) -> AnyElement {
    match check {
        SlugCheck::Checking => LoaderCircleIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        SlugCheck::Free => CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        SlugCheck::Taken => XIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element(),
        _ => Empty.into_any_element(),
    }
}

struct Mark {
    key: Key,
    name: String,
    picture: Option<String>,
    look: Look,
}

component!(Mark);

impl Mark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            picture: None,
            look: Look::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn picture(mut self, picture: impl Into<String>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Mark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            picture,
            look,
            ..
        } = self;

        if let Some(url) = picture {
            img(url).look(look).aria_label("").into_any_element()
        } else {
            CompanyMark::new().look(look).seed(name).into_any_element()
        }
    }
}

struct Sketch {
    key: Key,
    name: String,
    picture: Option<String>,
}

component!(Sketch);

impl Sketch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            picture: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn picture(mut self, picture: impl Into<String>) -> Self {
        self.picture = Some(picture.into());
        self
    }
}

impl RenderOnce for Sketch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, picture, .. } = self;

        div()
            .look(stage_look())
            .data("aria-hidden", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_2(),
                    )
                    .child(
                        Mark::new()
                            .look(
                                Look::new()
                                    .size_7()
                                    .flex_shrink_0()
                                    .rounded(theme().radius_md)
                                    .object_fit(ObjectFit::Cover),
                            )
                            .name(name.clone())
                            .when_some(picture, |parent, picture| parent.picture(picture)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_col()
                            .gap_3p5()
                            .px_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(HomeIcon::new().look(Look::new().size_4()))
                            .child(div().look(cn([sketch_line_look(), Look::new().w_20()]))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(InboxIcon::new().look(Look::new().size_4()))
                            .child(div().look(cn([sketch_line_look(), Look::new().w(rems(3.5))]))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(UsersIcon::new().look(Look::new().size_4()))
                            .child(div().look(cn([sketch_line_look(), Look::new().w(rems(4.5))]))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(SettingsIcon::new().look(Look::new().size_4()))
                            .child(div().look(cn([sketch_line_look(), Look::new().w_16()]))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_auto()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("This is how your team will see it in the switcher"),
            )
    }
}

pub struct AuthKit25 {
    key: Key,
}

component!(AuthKit25);
ndekoui_gpui::default_new!(AuthKit25);

#[allow(dead_code)]
impl AuthKit25 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit25 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let edited_slug = use_signal(window, cx, || None::<String>);
        let checked = use_signal(window, cx, String::new);
        let picture = use_signal(window, cx, || None::<String>);
        let phase = use_signal(window, cx, || Phase::Editing);
        let timeouts = use_timeouts(window, cx);
        let slug = use_memo(window, cx, {
            let edited_slug = edited_slug.clone();
            let name = name.clone();
            move || slug_shown_of(edited_slug(), &name.read())
        });
        let shown_slug = slug();
        let check = check_of(&shown_slug, &checked.read());
        let line = check_line_of(check, &shown_slug);
        let shown_name = name_shown_of(&name.read());
        let has_name_error = name_error.read().is_some();
        let is_taken = check == SlugCheck::Taken;
        let is_created = phase() == Phase::Created;
        let suggestion = suggestion_of(&shown_slug);
        let offered = suggestion.clone();
        let line_look = cn([
            Look::new().text_xs().line_height(rems(1.0)),
            check_tone_of(check),
        ]);

        use_cleanup_effect(window, cx, move || {
            let current = slug();
            let finish = {
                let checked = checked.clone();
                move || checked.set(current)
            };
            let timer = start_timeout(finish, CHECK_MS);
            on_cleanup(move || timer.clear());
        });

        let submit = {
            let check = check.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let phase = phase.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = name_problem_of(&name.peek());
                let has_problem = problem.is_some();
                name_error.set(problem);
                let is_free = check == SlugCheck::Free;
                let is_editing = *phase.peek() == Phase::Editing;
                let can_create = !has_problem && is_free && is_editing;
                if can_create {
                    phase.set(Phase::Creating);
                    timeouts.schedule(
                        {
                            let phase = phase.clone();
                            move || phase.set(Phase::Created)
                        },
                        CREATE_MS,
                    );
                }
            }
        };
        let change_slug = {
            let edited_slug = edited_slug.clone();
            move |value: String| {
                let typed = typed_slug_of(&value);
                edited_slug.set(Some(typed));
            }
        };
        let use_suggestion = {
            let edited_slug = edited_slug.clone();
            move |_: ClickEvent| edited_slug.set(Some(offered.clone()))
        };
        let start_again = {
            let name = name.clone();
            let phase = phase.clone();
            let picture = picture.clone();
            move |_: ClickEvent| {
                name.set(String::new());
                edited_slug.set(None);
                picture.set(None);
                phase.set(Phase::Editing);
            }
        };

        div()
            .look(shell_look())
            .role(Role::Region)
            .aria_label("Create an organisation")
            .map(|parent| {
                if is_created {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .justify_center()
                                        .gap_5()
                                        .p_5()
                                        .sm(|look| look.p_6()),
                                )
                                .child(DrawnCheck::new().tone(DrawnCheckTone::Success))
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_col().gap_1())
                                        .role(Role::Status)
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance(),
                                                )
                                                .child(format!("{shown_name} is ready")),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().muted_foreground))
                                                .child(
                                                    format!(
                                                        "You are its owner. It lives at halden.example/{shown_slug}."
                                                    ),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_wrap().gap_2())
                                        .child(
                                            Button::new()
                                                .on_click(move |_| {
                                                    toast::message(
                                                        "The organisation would open here",
                                                        ToastOptions::new(),
                                                    );
                                                })
                                                .child("Open organisation"),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(start_again)
                                                .child("Create another"),
                                        ),
                                ),
                        );
                }
                parent
                    .child(
                        control::form(
                            submit,
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_w_0()
                                        .flex_col()
                                        .gap_5()
                                        .p_4()
                                        .sm(|look| look.p_6()),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance(),
                                                )
                                                .child("Create an organisation"),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().muted_foreground))
                                                .child(
                                                    "A shared home for your projects, people and billing.",
                                                ),
                                        ),
                                )
                                .child(
                                    PicturePicker::new(PictureShape::Square)
                                        .label("Organisation logo")
                                        .on_picture({
                                            let picture = picture.clone();
                                            move |url: Option<String>| picture.set(url)
                                        })
                                        .fallback(
                                            ImagePlusIcon::new()
                                                .look(Look::new().size_5())
                                                .into_any_element(),
                                        ),
                                )
                                .child(
                                    Field::new()
                                        .look(Look::new().gap_0())
                                        .invalid(has_name_error)
                                        .child(
                                            FieldLabel::new().look(Look::new().mb_1p5()).child("Name"),
                                        )
                                        .child(
                                            Input::new()
                                                .placeholder("Fernhollow")
                                                .value(name())
                                                .on_value_change({
                                                    let name_error = name_error.clone();
                                                    move |value: String| {
                                                        name.set(value);
                                                        name_error.set(None);
                                                    }
                                                }),
                                        )
                                        .child(ErrorPresence::new().error(name_error())),
                                )
                                .child(
                                    Field::new()
                                        .look(Look::new().gap_1p5())
                                        .invalid(is_taken)
                                        .child(FieldLabel::new().child("Address"))
                                        .child(
                                            div()
                                                .look(Look::new().relative())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .pointer_events_none()
                                                                .absolute()
                                                                .top_0()
                                                                .bottom_0()
                                                                .left_0()
                                                                .flex()
                                                                .items_center()
                                                                .pl_2p5()
                                                                .text_base()
                                                                .line_height(rems(1.5))
                                                                .md(|look| look.text_size(px(13.0))),
                                                        )
                                                        .child("halden.example/"),
                                                )
                                                .child(
                                                    Input::new()
                                                        .look(
                                                            Look::new()
                                                                .pl(rems(8.25))
                                                                .pr_9()
                                                                .md(|look| look.pl(rems(6.75))),
                                                        )
                                                        .placeholder("fernhollow")
                                                        .value(shown_slug.clone())
                                                        .on_value_change(change_slug),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .absolute()
                                                                .top_0()
                                                                .bottom_0()
                                                                .right_2p5()
                                                                .flex()
                                                                .items_center(),
                                                        )
                                                        .child(
                                                            Swap::new()
                                                                .swap_key(check_key_of(check))
                                                                .content(move || check_glyph(check)),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_h_7()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_2(),
                                                )
                                                .child(div().look(line_look).child(line))
                                                .when(
                                                    is_taken,
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                Button::new()
                                                                    .look(
                                                                        cn([Look::new().rounded(theme().radius_md), enter_look()]),
                                                                    )
                                                                    .r#type("button")
                                                                    .variant(ButtonVariant::Secondary)
                                                                    .size(ButtonSize::Sm)
                                                                    .on_click(use_suggestion)
                                                                    .child(format!("Use {suggestion}")),
                                                            )
                                                    },
                                                ),
                                        ),
                                )
                                .child(
                                    SubmitButton::new()
                                        .label("Create organisation")
                                        .working_label("Creating")
                                        .is_working(phase() == Phase::Creating),
                                ),
                        ),
                    )
            })
            .child(
                Sketch::new()
                    .name(shown_name)
                    .when_some(picture(), |parent, picture| parent.picture(picture)),
            )
    }
}
