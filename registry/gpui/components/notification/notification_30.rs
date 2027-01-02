use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, LoaderIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::switch::Switch;

use super::parts::sender_avatar::{NotificationKind, kind_meta_of};
use super::parts::swap::Swap;

#[derive(Clone, Copy, PartialEq)]
struct Preference {
    kind: NotificationKind,
    title: &'static str,
    trigger: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

const PREFERENCES: [Preference; 5] = [
    Preference {
        kind: NotificationKind::Mention,
        title: "Mentions",
        trigger: "Someone writes your name in a task, a comment or a document",
    },
    Preference {
        kind: NotificationKind::Assigned,
        title: "Assignments",
        trigger: "A task is assigned to you or taken off your plate",
    },
    Preference {
        kind: NotificationKind::Comment,
        title: "Comments on your tasks",
        trigger: "Someone replies on a task you created or follow",
    },
    Preference {
        kind: NotificationKind::Status,
        title: "Status changes",
        trigger: "A task you follow moves to another column",
    },
    Preference {
        kind: NotificationKind::Invite,
        title: "Invitations",
        trigger: "You are invited to a team or a project",
    },
];

#[derive(Clone, Copy, PartialEq)]
struct Enabled {
    mention: bool,
    assigned: bool,
    comment: bool,
    status: bool,
    invite: bool,
}

const INITIAL_ENABLED: Enabled = Enabled {
    mention: true,
    assigned: true,
    comment: true,
    status: false,
    invite: true,
};

const SAVE_DELAY_MS: u64 = 600;

fn badge_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w(rems(28.0))
        .rounded(theme().radius_xl)
        .px_4()
        .pt_4()
        .pb_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn is_enabled_in(enabled: &Enabled, kind: NotificationKind) -> bool {
    match kind {
        NotificationKind::Mention => enabled.mention,
        NotificationKind::Assigned => enabled.assigned,
        NotificationKind::Comment => enabled.comment,
        NotificationKind::Status => enabled.status,
        NotificationKind::Invite => enabled.invite,
    }
}

fn with_kind(enabled: Enabled, kind: NotificationKind, is_enabled: bool) -> Enabled {
    let mut next = enabled;
    match kind {
        NotificationKind::Mention => next.mention = is_enabled,
        NotificationKind::Assigned => next.assigned = is_enabled,
        NotificationKind::Comment => next.comment = is_enabled,
        NotificationKind::Status => next.status = is_enabled,
        NotificationKind::Invite => next.invite = is_enabled,
    }
    next
}

fn enabled_count_of(enabled: &Enabled) -> usize {
    let is_on = |preference: &&Preference| is_enabled_in(enabled, preference.kind);
    PREFERENCES.iter().filter(is_on).count()
}

fn save_label_of(state: SaveState) -> &'static str {
    if state == SaveState::Saving {
        return "Saving";
    }
    if state == SaveState::Saved {
        return "Saved";
    }
    "Saved automatically"
}

fn enabled_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 kind on".to_string();
    }
    format!("{count} kinds on")
}

fn faded_of(is_enabled: bool) -> Look {
    if is_enabled {
        return Look::new();
    }
    Look::new().opacity(0.45)
}

fn stop(timer: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(task) = running {
        task.cancel();
    }
}

async fn finish_saving(state: Signal<SaveState>, timer: CopyValue<Option<Task>>) {
    wait_ms(SAVE_DELAY_MS).await;
    timer.set(None);
    state.set(SaveState::Saved);
}

#[track_caller]
fn use_save_state(window: &mut Window, cx: &mut App) -> (SaveState, impl Fn() + Copy + use<>) {
    let state = use_signal(window, cx, || SaveState::Idle);
    let timer = use_hook(window, cx, || CopyValue::new(None::<Task>));
    use_drop(window, cx, {
        let timer = timer.clone();
        move || stop(timer)
    });
    let save = {
        let state = state.clone();
        move || {
            stop(timer);
            state.set(SaveState::Saving);
            let task = spawn(finish_saving(state, timer));
            timer.set(Some(task));
        }
    };
    (state(), save)
}

struct PreferenceRow {
    key: Key,
    preference: Preference,
    is_enabled: bool,
    on_toggle: EventHandler<(NotificationKind, bool)>,
}

component!(PreferenceRow);

impl PreferenceRow {
    #[track_caller]
    pub fn new(preference: Preference) -> Self {
        Self {
            key: Key::here(),
            preference,
            is_enabled: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_enabled(mut self, is_enabled: bool) -> Self {
        self.is_enabled = is_enabled;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn((NotificationKind, bool)) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for PreferenceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            preference,
            is_enabled,
            on_toggle,
            ..
        } = self;

        let meta = kind_meta_of(preference.kind);
        let badge_style = Look::new().var("chip", css_color(meta.color));
        let faded = faded_of(is_enabled);
        let own_badge_look = cn([badge_look(), faded]);
        let kind = preference.kind;
        div()
            .look(Look::new().flex().items_center().gap_3().py_2p5())
            .child(
                div()
                    .look(cn([badge_style, own_badge_look]))
                    .data("aria-hidden", true)
                    .child((meta.glyph)(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(preference.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(preference.trigger),
                    ),
            )
            .child(
                Switch::new()
                    .checked(is_enabled)
                    .on_checked_change(move |checked: bool| on_toggle.call((kind, checked))),
            )
    }
}

pub struct Notification30 {
    key: Key,
}

component!(Notification30);
ndekoui_gpui::default_new!(Notification30);

#[allow(dead_code)]
impl Notification30 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification30 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let enabled = use_signal(window, cx, || INITIAL_ENABLED);
        let (save_state, save) = use_save_state(window, cx);
        let is_saving = save_state == SaveState::Saving;
        let enabled_count = enabled_count_of(&enabled.read());
        let enabled_count_label = enabled_count_label_of(enabled_count);
        let save_label = save_label_of(save_state);
        let swap_key = is_saving.to_string();
        let toggle = {
            let enabled = enabled.clone();
            move |(kind, is_enabled): (NotificationKind, bool)| {
                let next = with_kind(*enabled.peek(), kind, is_enabled);
                enabled.set(next);
                save();
            }
        };
        div()
            .look(panel_look())
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Notify me about"),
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
                                    .child(enabled_count_label),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .h_5()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Status)
                            .child(Swap::new().swap_key(swap_key).content(move || {
                                Roots::new()
                                    .when(is_saving, |parent| {
                                        parent.child(
                                            LoaderIcon::new().look(
                                                Look::new().size_3p5().animate(Animation::Spin),
                                            ),
                                        )
                                    })
                                    .when(!is_saving, |parent| {
                                        parent.child(CheckIcon::new().look(Look::new().size_3p5()))
                                    })
                            }))
                            .child(save_label),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_2())
                    .role(Role::List)
                    .aria_label("Kinds of notification")
                    .children(PREFERENCES.into_iter().map(|preference| {
                        PreferenceRow::new(preference)
                            .key(preference.title)
                            .is_enabled(is_enabled_in(&enabled.read(), preference.kind))
                            .on_toggle(toggle)
                    })),
            )
    }
}
