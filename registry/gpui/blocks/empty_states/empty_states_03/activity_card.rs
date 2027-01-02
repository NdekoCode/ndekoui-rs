use gpui::{Empty, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{RefreshCwIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::dashboard_card::DashboardCard;
use super::data::{ACTIVITY, ActivityEntry, LOAD_DURATION_MS};
use super::motion_parts::fade_presence;
use super::people::person_of;
use super::working_cards::PersonAvatar;

const SKELETON_ROWS: [&str; 3] = ["first", "second", "third"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoadState {
    Failed,
    Loading,
    Loaded,
}

fn meta_of(state: LoadState) -> &'static str {
    match state {
        LoadState::Failed => "Not loaded",
        LoadState::Loading => "Loading",
        LoadState::Loaded => "Last 24 hours",
    }
}

fn state_key_of(state: &LoadState) -> &'static str {
    match state {
        LoadState::Failed => "failed",
        LoadState::Loading => "loading",
        LoadState::Loaded => "loaded",
    }
}

struct FailedNotice {
    key: Key,
    on_retry: EventHandler<()>,
}

component!(FailedNotice);

impl FailedNotice {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_retry: Callback::new(|_| {}),
        }
    }

    pub fn on_retry(mut self, on_retry: impl Fn(()) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for FailedNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_retry, .. } = self;

        div()
            .look(Look::new().flex().items_start().gap_3().py_1())
            .child(
                StatusOrb::new()
                    .look(Look::new().mt_px())
                    .tone(StatusOrbTone::Error)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Couldn’t load recent activity"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_0p5()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "The activity service took too long to answer, the other cards are up to date",
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().mt_3())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_retry.call(()))
                            .child(RotateCcwIcon::new())
                            .child("Retry"),
                    ),
            )
    }
}

struct ActivitySkeleton {
    key: Key,
}

component!(ActivitySkeleton);

impl ActivitySkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ActivitySkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::tag()
            .look(Look::new().flex().flex_col().gap_3().py_1())
            .aria_busy(true)
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child("Loading recent activity"),
            )
            .children(SKELETON_ROWS.into_iter().map(|row| {
                div()
                    .id(row)
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(Skeleton::new().look(Look::new().size_6().rounded_full()))
                    .child(Skeleton::new().look(Look::new().h_2p5().w_2_5()))
                    .child(Skeleton::new().look(Look::new().ml_auto().h_2p5().w_8()))
            }))
    }
}

struct ActivityRow {
    key: Key,
    entry: &'static ActivityEntry,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(entry: &'static ActivityEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
        }
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, .. } = self;

        let person = person_of(entry.person_id);
        div()
            .look(Look::new().flex().items_center().gap_2p5())
            .child(PersonAvatar::new(person))
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(person.name),
                    )
                    .child(format!(" {}", entry.text)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(entry.age),
            )
    }
}

struct ActivityList {
    key: Key,
}

component!(ActivityList);

impl ActivityList {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ActivityList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3().py_1())
            .role(Role::List)
            .children(
                ACTIVITY
                    .iter()
                    .map(|entry| ActivityRow::new(entry).key(entry.id)),
            )
    }
}

fn state_view_of(state: LoadState, on_load: EventHandler<()>) -> AnyElement {
    match state {
        LoadState::Failed => FailedNotice::new()
            .on_retry(move |event| on_load.call(event))
            .into_any_element(),
        LoadState::Loading => ActivitySkeleton::new().into_any_element(),
        LoadState::Loaded => ActivityList::new().into_any_element(),
    }
}

struct StateSlot {
    key: Key,
    state: LoadState,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_load: EventHandler<()>,
}

component!(StateSlot);

impl StateSlot {
    #[track_caller]
    pub fn new(state: LoadState, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            state,
            presence,
            motion,
            on_load: Callback::new(|_| {}),
        }
    }

    pub fn on_load(mut self, on_load: impl Fn(()) + 'static) -> Self {
        self.on_load = Callback::new(on_load);
        self
    }
}

impl RenderOnce for StateSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            presence,
            motion,
            on_load,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(state_view_of(state, on_load))
            .carried(presence)
    }
}

pub struct ActivityCard {
    key: Key,
    look: Look,
}

component!(ActivityCard);
ndekoui_gpui::default_new!(ActivityCard);

#[allow(dead_code)]
impl ActivityCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ActivityCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let state = use_signal(window, cx, || LoadState::Failed);
        let current = state();
        let is_loaded = current == LoadState::Loaded;
        use_cleanup_effect(window, cx, {
            let state = state.clone();
            move || {
                if state() != LoadState::Loading {
                    return;
                }
                let finish = {
                    let state = state.clone();
                    move || state.set(LoadState::Loaded)
                };
                let timer = start_timeout(finish, LOAD_DURATION_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let load = move |()| state.set(LoadState::Loading);
        let meta = meta_of(current);
        let swap = use_swap(window, cx, &current, state_key_of);
        let swap_rows = swap.rows();
        let swap_motion = fade_presence();
        DashboardCard::new()
            .look(look)
            .title("Recent activity")
            .meta(meta)
            .action(if is_loaded {
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Reload activity")
                    .on_click({
                        let load = load.clone();
                        move |_| load(())
                    })
                    .child(RefreshCwIcon::new())
                    .into_any_element()
            } else {
                Empty.into_any_element()
            })
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    swap_rows.into_iter().map(|row| {
                        StateSlot::new(row.item, row.presence, swap_motion)
                            .key(row.key)
                            .on_load(load)
                    }),
                )),
            )
    }
}
