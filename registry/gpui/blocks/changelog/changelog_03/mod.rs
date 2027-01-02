pub mod data;
pub mod news_row;
pub mod session;

use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::dismiss::{DismissOptions, DismissPlace, use_dismiss};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowRightIcon, BellIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Presence, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{APP, NOTES};
use self::news_row::NewsRow;
use self::session::{
    LOOP_AFTER_MS, NewsAction, NewsState, initial, reducer, resting, script, unread_count_of,
};

fn panel_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .right_0()
        .top_full()
        .z(10)
        .mt_2()
        .using(|look, vars| look.w(px(352.0).min(vars.cqw(100.0) + px(-32.0))))
        .origin(1.0, 0.0)
        .rounded(theme().radius_xl)
}

fn pill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .mx_auto()
        .min_h(rems(30.0))
        .max_w(rems(48.0))
        .rounded(theme().radius_2xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

const PANEL_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const PANEL_FADED: Target = Target {
    opacity: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const PANEL_ARRIVE: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const PANEL_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    ..Target::NONE
};

const PILL_EASE: CubicBezier = CubicBezier::new(0.2, 0.0, 0.0, 1.0);

const PILL_TRANSITION: Transition = Transition::tween(0.15, PILL_EASE);

fn panel_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return PANEL_FADED;
    }
    PANEL_HIDDEN
}

fn pill_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return PANEL_FADED;
    }
    PILL_HIDDEN
}

fn panel_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = panel_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: PANEL_SHOWN,
        exit: start,
        transition: PANEL_ARRIVE,
        delay: 0.0,
        exit_transition: PANEL_LEAVE,
        exit_delay: 0.0,
    }
}

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = pill_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: PANEL_SHOWN,
        exit: start,
        transition: PILL_TRANSITION,
        delay: 0.0,
        exit_transition: PILL_TRANSITION,
        exit_delay: 0.0,
    }
}

fn spoken_line_of(unread: usize) -> String {
    if unread == 0 {
        return "You are up to date".to_string();
    }
    if unread == 1 {
        return "1 note unread".to_string();
    }
    format!("{unread} notes unread")
}

fn is_note_pressed(pressed: Option<&str>, note_id: &str) -> bool {
    let pressed_id = pressed.and_then(|control| control.strip_prefix("note-"));
    pressed_id == Some(note_id)
}

#[track_caller]
fn use_kept_count(window: &mut Window, cx: &mut App, unread: usize) -> usize {
    let kept = use_hook(window, cx, || CopyValue::new(unread));
    if unread > 0 {
        kept.set(unread);
    }
    kept.cloned()
}

type NewsSession = Session<NewsState, NewsAction>;

fn news_panel_of(
    presence: Presence,
    place_id: String,
    read_ids: Vec<&'static str>,
    has_unread: bool,
    pressed: Option<&'static str>,
    session: NewsSession,
) -> AnyElement {
    let is_mark_all_pressed = pressed == Some("mark-all");
    let pressed_look = pressed_quiet_of(is_mark_all_pressed);
    let mark_all_look = cn([Look::new().text_color(theme().primary_ink), pressed_look]);
    div()
        .look(cn([panel_look(), presence.look()]))
        .role(Role::Dialog)
        .aria_label("What’s new")
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .px_3p5()
                        .pt_3()
                        .pb_1(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("What’s new"),
                )
                .child(
                    Button::new()
                        .look(mark_all_look)
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .disabled(!has_unread)
                        .on_click({
                            let session = session.clone();
                            move |_| session.act(NewsAction::AllRead)
                        })
                        .child("Mark all read"),
                ),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col().p_1p5())
                .role(Role::List)
                .children(NOTES.iter().map(|note| {
                    NewsRow::new(*note)
                        .key(note.id)
                        .is_unread(!read_ids.contains(&note.id))
                        .is_pressed(is_note_pressed(pressed, note.id))
                        .on_read({
                            let session = session.clone();
                            move |id: &'static str| session.act(NewsAction::Read { id })
                        })
                })),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .min_h_11()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .px_3p5()
                        .pb_3(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .when(!has_unread, |parent| {
                            parent
                                .child(
                                    DrawnCheck::new()
                                        .tone(DrawnCheckTone::Success)
                                        .entrance(DrawnCheckEntrance::Draw),
                                )
                                .child("You are up to date")
                        }),
                )
                .child(
                    Button::new()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .href(APP.all_notes_href)
                        .child("All release notes")
                        .child(ArrowRightIcon::new()),
                ),
        )
        .child(DismissPlace::new(place_id))
        .carried(presence)
        .into_any_element()
}

pub struct Changelog03 {
    key: Key,
}

component!(Changelog03);
ndekoui_gpui::default_new!(Changelog03);

#[allow(dead_code)]
impl Changelog03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Changelog03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let trigger_id = use_id(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let is_open = state.is_open;
        let unread = unread_count_of(&state.read_ids);
        let has_unread = unread > 0;
        let shown_count = use_kept_count(window, cx, unread);
        let line = spoken_line_of(unread);
        let message = spoken_unless(is_autoplaying, &line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let listens_outside = is_open && !is_autoplaying;
        let place_id = format!("{trigger_id}-news");
        let trigger_place_id = format!("{trigger_id}-bell");
        use_dismiss(
            window,
            cx,
            DismissOptions {
                open: listens_outside,
                popup_id: Some(place_id.clone()),
                trigger_ids: vec![trigger_place_id.clone()],
                escape_key: false,
                on_dismiss: Some(Callback::new(move |_| session.act(NewsAction::Closed))),
                ..DismissOptions::new()
            },
        );
        let panel = use_presence(window, cx, is_open, panel_motion_of(should_reduce_motion()));
        let pill = use_presence(
            window,
            cx,
            has_unread,
            pill_motion_of(should_reduce_motion()),
        );
        let toggle = {
            let is_open = is_open.clone();
            let session = session.clone();
            move |_: ClickEvent| {
                if is_open {
                    session.act(NewsAction::Closed);
                    return;
                }
                session.act(NewsAction::Opened);
            }
        };
        let close_on_escape = {
            let trigger_id = trigger_id.clone();
            let is_open = is_open.clone();
            let session = session.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let closes = is_escape && is_open;
                if !closes {
                    return;
                }
                prevent_default();
                session.act(NewsAction::Closed);
                page::focus_id(&trigger_id);
            }
        };
        let is_trigger_pressed = pressed == Some("trigger");
        let pressed_look = pressed_quiet_of(is_trigger_pressed);
        let trigger_look = pressed_look;
        let pill_value = shown_count as f64;
        let read_ids = state.read_ids.clone();

        div()
            .look(
                Look::new()
                    .container()
                    .px_4()
                    .py_10()
                    .at_container(px(672.0), |look| look.px_6().py_16()),
            )
            .child(
                div()
                    .look(card_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h(rems(3.5))
                                    .items_center()
                                    .gap_2()
                                    .px_4(),
                            )
                            .child(CompanyMark::new().seed(APP.name).size(CompanyMarkSize::Lg))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(APP.name),
                            )
                            .child(
                                div()
                                    .look(Look::new().ml_auto().flex().items_center().gap_2())
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay"),
                                    )
                                    .child(
                                        html::tag()
                                            .look(Look::new().relative())
                                            .on_key_down(close_on_escape)
                                            .child(DismissPlace::new(trigger_place_id))
                                            .child(
                                                Button::new()
                                                    .id(trigger_id.clone())
                                                    .look(trigger_look)
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Outline)
                                                    .aria_expanded(is_open)
                                                    .aria_haspopup("dialog")
                                                    .on_click(toggle)
                                                    .child(BellIcon::new())
                                                    .child("What’s new")
                                                    .when(pill.is_mounted(), |parent| {
                                                        parent.child(
                                                            div()
                                                                .look(cn([
                                                                    pill_look(),
                                                                    pill.look(),
                                                                ]))
                                                                .child(
                                                                    MotionNumber::new()
                                                                        .value(pill_value),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .look(Look::new().sr_only())
                                                                        .child(" unread"),
                                                                )
                                                                .carried(pill),
                                                        )
                                                    }),
                                            )
                                            .when(panel.is_mounted(), |parent| {
                                                parent.child(news_panel_of(
                                                    panel, place_id, read_ids, has_unread, pressed,
                                                    session,
                                                ))
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div().look(Look::new().px_4().pt_2()).child(
                            Badge::new()
                                .variant(BadgeVariant::Secondary)
                                .child(APP.badge),
                        ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}
