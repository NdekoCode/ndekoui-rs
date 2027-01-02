use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::abilities::{demo_card_look, small_label_look};
use super::data::{COMMITMENTS, Commitment, NEW_COMMITMENT};
use super::use_resting_state::use_resting_state;

#[derive(Clone, Debug, PartialEq)]
struct NotesState {
    has_new: bool,
    done_ids: Vec<&'static str>,
}

const NEW_AFTER_MS: f64 = 1500.0;

const QUOTE_AFTER_MS: f64 = 1700.0;

const CONTRACT_AFTER_MS: f64 = 1500.0;

const HOLD_MS: f64 = 3400.0;

const LOOP_AFTER_MS: f64 = 1200.0;

fn first() -> NotesState {
    NotesState {
        has_new: false,
        done_ids: Vec::new(),
    }
}

fn with_new() -> NotesState {
    NotesState {
        has_new: true,
        ..first()
    }
}

fn resting() -> NotesState {
    NotesState {
        has_new: true,
        done_ids: vec!["quote", "contract"],
    }
}

fn list_of(state: &NotesState) -> Vec<Commitment> {
    let mut list = Vec::new();
    if state.has_new {
        list.push(NEW_COMMITMENT);
    }
    list.extend(COMMITMENTS);
    list
}

fn is_done_in(state: &NotesState, id: &str) -> bool {
    state.done_ids.contains(&id)
}

fn toggled(state: &NotesState, id: &'static str) -> NotesState {
    let mut done_ids = state.done_ids.clone();
    if is_done_in(state, id) {
        done_ids.retain(|done_id| *done_id != id);
        return NotesState {
            done_ids,
            ..state.clone()
        };
    }
    done_ids.push(id);
    NotesState {
        done_ids,
        ..state.clone()
    }
}

fn open_count_of(state: &NotesState) -> usize {
    let list = list_of(state);
    let open = list.iter().filter(|item| !is_done_in(state, item.id));
    open.count()
}

fn promise_text_look(is_done: bool) -> Look {
    let text = Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default);
    if is_done {
        return text.text_color(theme().muted_foreground).line_through();
    }
    text
}

fn promise_check(
    item: Commitment,
    is_done: bool,
    on_toggle: impl Fn() + 'static,
) -> impl IntoElement {
    let circle = Look::new()
        .absolute()
        .size(px(18.0))
        .rounded_full()
        .ring(theme().hairline, theme().foreground.opacity(0.25));
    let look = Look::new()
        .relative()
        .flex()
        .size_5()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        });
    html::button()
        .look(look)
        .role(Role::CheckBox)
        .aria_checked(is_done)
        .aria_label(format!("Mark \"{}\" as done", item.text))
        .on_click(move |_| on_toggle())
        .child(div().look(circle).data("aria-hidden", true))
        .when(is_done, |button| {
            let check = DrawnCheck::new()
                .tone(DrawnCheckTone::Success)
                .look(Look::new().absolute());
            button.child(check)
        })
}

struct PromiseItem {
    key: Key,
    item: Commitment,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: Signal<NotesState>,
}

component!(PromiseItem);

impl RenderOnce for PromiseItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = self.item;
        let state = self.state;
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let is_done = is_done_in(&state.read(), item.id);
        let toggle = move || state.with_mut(|current| *current = toggled(current, item.id));
        let row = Look::new().flex().items_center().gap_3().px_2p5().py_2p5();
        let due = Look::new().text_color(theme().muted_foreground);
        div()
            .look(cn([row, presence.look()]))
            .child(promise_check(item, is_done, toggle))
            .child(div().look(promise_text_look(is_done)).child(item.text))
            .child(
                Badge::new()
                    .variant(BadgeVariant::Secondary)
                    .look(due)
                    .child(item.due),
            )
            .carried(presence)
    }
}

fn head(open_count: usize) -> impl IntoElement {
    let count = Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_1()
        .text_xs()
        .line_height(rems(1.0));
    let number = Look::new()
        .text_color(theme().foreground)
        .font_weight(FontWeight::MEDIUM);
    div()
        .look(
            Look::new()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_1()
                .pt_1(),
        )
        .child(div().look(small_label_look()).child("Promises this week"))
        .child(
            div()
                .look(count)
                .child(MotionNumber::new().value(open_count as f64).look(number))
                .child("open"),
        )
}

pub struct NotesDemo {
    key: Key,
}

component!(NotesDemo);
ndekoui_gpui::default_new!(NotesDemo);

impl NotesDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NotesDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, first);
        let is_still = prefers_reduced_motion(cx);
        let toggle_in = move |id: &'static str| {
            state.with_mut(|current| *current = toggled(current, id));
        };
        let steps = vec![
            AutoplayStep::new(NEW_AFTER_MS, move || state.set(with_new())),
            AutoplayStep::new(QUOTE_AFTER_MS, move || toggle_in("quote")),
            AutoplayStep::new(CONTRACT_AFTER_MS, move || toggle_in("contract")),
            AutoplayStep::new(HOLD_MS, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || state.set(first()));
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        use_resting_state(window, cx, is_still, resting(), state);
        let motion = row_presence_of(is_still);
        let current = state.get();
        let list = list_of(&current);
        let presence_list = use_presence_list(
            window,
            cx,
            &list,
            |item: &Commitment| item.id,
            PresenceMode::Sync,
        );
        let rows = presence_list.rows().into_iter().map(|row| {
            let promise = PromiseItem {
                key: Key::here(),
                item: row.item,
                presence: row.presence,
                motion,
                state,
            };
            promise.key(row.key)
        });
        let list_look = Look::new()
            .bg(theme().foreground.opacity(0.04))
            .flex()
            .flex_col()
            .rounded(theme().radius_lg);
        div()
            .look(demo_card_look().min_h(kept.min_height()))
            .child(head(open_count_of(&current)))
            .child(div().look(list_look).role(Role::List).children(rows))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
