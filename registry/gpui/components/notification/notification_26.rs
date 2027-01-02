use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::parts::people::{PEOPLE, Person};
use super::parts::sender_avatar::{NotificationKind, SenderAvatar};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InviteState {
    Pending,
    Joining,
    Joined,
    Declined,
}

#[derive(Clone, Copy, PartialEq)]
struct Answer {
    key: &'static str,
    state: InviteState,
}

const JOIN_DELAY_MS: u64 = 900;

const TEAM_MEMBERS: [Person; 4] = [PEOPLE.amara, PEOPLE.leo, PEOPLE.mei, PEOPLE.tomas];

const MORPH: Transition = Transition::spring(0.3, 0.0);

const INSTANT: Transition = Transition::Instant;

const BLUR_EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const BLUR_IN: Transition = Transition::tween(0.18, BLUR_EASE);

const BLUR_OUT: Transition = Transition::tween(0.12, BLUR_EASE);

const BLURRED: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const RESULT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLURRED,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLURRED,
    transition: BLUR_IN,
    delay: 0.0,
    exit_transition: BLUR_OUT,
    exit_delay: 0.0,
};

const SPINNER_CLOSED: Target = Target {
    opacity: Some(0.0),
    width: Some(Length::Px(0.0)),
    ..Target::NONE
};

const SPINNER_OPEN: Target = Target {
    opacity: Some(1.0),
    width: Some(Length::Auto),
    ..Target::NONE
};

fn team_chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .ring(theme().hairline, theme().border)
        .flex()
        .hugs()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .py_1p5()
        .pl_1p5()
        .pr_2p5()
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(26.0))
        .items_start()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const ACTIONS_KEY: &str = "actions";

const JOINED_KEY: &str = "joined";

const DECLINED_KEY: &str = "declined";

fn result_key_of(state: InviteState) -> &'static str {
    match state {
        InviteState::Joined => JOINED_KEY,
        InviteState::Declined => DECLINED_KEY,
        InviteState::Pending | InviteState::Joining => ACTIONS_KEY,
    }
}

fn answer_of(state: InviteState) -> Answer {
    let key = result_key_of(state);
    Answer { key, state }
}

fn key_of_answer(answer: &Answer) -> &'static str {
    answer.key
}

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    MORPH
}

fn accept_label_of(state: InviteState) -> &'static str {
    if state == InviteState::Joining {
        return "Joining";
    }
    "Accept"
}

fn spinner_motion_of(morph: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: SPINNER_CLOSED,
        animate: SPINNER_OPEN,
        exit: SPINNER_CLOSED,
        transition: morph,
        delay: 0.0,
        exit_transition: morph,
        exit_delay: 0.0,
    }
}

fn stop(timer: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(task) = running {
        task.cancel();
    }
}

async fn finish_joining(state: Signal<InviteState>, timer: CopyValue<Option<Task>>) {
    wait_ms(JOIN_DELAY_MS).await;
    timer.set(None);
    state.set(InviteState::Joined);
}

struct MemberStack {
    key: Key,
}

component!(MemberStack);

impl MemberStack {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MemberStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_1p5())),
            )
            .children(TEAM_MEMBERS.into_iter().map(|member| {
                Avatar::new()
                    .key(member.id)
                    .look(Look::new().ring(px(2.0), theme().card).size_5())
                    .seed(member.name)
            }))
    }
}

struct TeamChip {
    key: Key,
}

component!(TeamChip);

impl TeamChip {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(team_chip_look())
            .child(
                MeshTile::new()
                    .look(Look::new().size_6().rounded(theme().radius_md))
                    .seed("Atlas Redesign")
                    .color(theme().info),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Atlas Redesign"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Design team · 6 members"),
                    ),
            )
            .child(div().look(Look::new().ml_2()).child(MemberStack::new()))
    }
}

struct AcceptLabel {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
    label: &'static str,
}

component!(AcceptLabel);

impl AcceptLabel {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
            label: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for AcceptLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel,
            transition,
            label,
            ..
        } = self;

        let moved = use_travel(window, cx, travel, transition);
        div().child(label).carried(moved)
    }
}

struct InviteActions {
    key: Key,
    state: InviteState,
    on_accept: EventHandler<()>,
    on_decline: EventHandler<()>,
}

component!(InviteActions);

impl InviteActions {
    #[track_caller]
    pub fn new(state: InviteState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_accept: Callback::new(|_| {}),
            on_decline: Callback::new(|_| {}),
        }
    }

    pub fn on_accept(mut self, on_accept: impl Fn(()) + 'static) -> Self {
        self.on_accept = Callback::new(on_accept);
        self
    }

    pub fn on_decline(mut self, on_decline: impl Fn(()) + 'static) -> Self {
        self.on_decline = Callback::new(on_decline);
        self
    }
}

impl RenderOnce for InviteActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            on_accept,
            on_decline,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let morph = morph_of(should_reduce_motion());
        let is_joining = state == InviteState::Joining;
        let accept_label = accept_label_of(state);
        let spinner = use_presence(window, cx, is_joining, spinner_motion_of(morph));
        let label_travel = use_travel_group(window, cx);
        div()
            .look(Look::new().flex().gap_2())
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .disabled(is_joining)
                    .on_click(move |_| on_decline.call(()))
                    .child("Decline"),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_accept.call(()))
                    .aria_disabled(is_joining)
                    .when(spinner.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().ml_neg_0p5().flex().overflow_hidden(),
                                    spinner.look(),
                                ]))
                                .child(LoaderIcon::new().look(Look::new().animate(Animation::Spin)))
                                .carried(spinner),
                        )
                    })
                    .child({
                        AcceptLabel::new(label_travel, morph)
                            .key(accept_label)
                            .label(accept_label)
                            .into_any_element()
                    }),
            )
    }
}

struct JoinedResult {
    key: Key,
    on_undo: EventHandler<()>,
}

component!(JoinedResult);

impl JoinedResult {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for JoinedResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_undo, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        StatusOrb::new()
                            .tone(StatusOrbTone::Success)
                            .size(StatusOrbSize::Sm),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child("You joined ")
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("Atlas Redesign"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .child("Open team")
                            .child(ArrowRightIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_undo.call(()))
                            .child(RotateCcwIcon::new())
                            .child("Undo"),
                    ),
            )
    }
}

struct DeclinedResult {
    key: Key,
    on_undo: EventHandler<()>,
}

component!(DeclinedResult);

impl DeclinedResult {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for DeclinedResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_undo, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_2p5())
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Neutral)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child("Invite declined, Amara will be told"),
            )
            .child(
                Button::new()
                    .look(Look::new().ml_auto())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_undo.call(()))
                    .child(RotateCcwIcon::new())
                    .child("Undo"),
            )
    }
}

struct AnswerRow {
    key: Key,
    answer: Answer,
    presence: PresenceRow,
    on_accept: EventHandler<()>,
    on_decline: EventHandler<()>,
    on_undo: EventHandler<()>,
}

component!(AnswerRow);

impl AnswerRow {
    #[track_caller]
    pub fn new(answer: Answer, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            answer,
            presence,
            on_accept: Callback::new(|_| {}),
            on_decline: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_accept(mut self, on_accept: impl Fn(()) + 'static) -> Self {
        self.on_accept = Callback::new(on_accept);
        self
    }

    pub fn on_decline(mut self, on_decline: impl Fn(()) + 'static) -> Self {
        self.on_decline = Callback::new(on_decline);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for AnswerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            answer,
            presence,
            on_accept,
            on_decline,
            on_undo,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, RESULT_VARIANTS);
        let content = match answer.key {
            ACTIONS_KEY => InviteActions::new(answer.state)
                .on_accept(move |event| on_accept.call(event))
                .on_decline(move |event| on_decline.call(event))
                .into_any_element(),
            JOINED_KEY => JoinedResult::new()
                .on_undo(move |event| on_undo.call(event))
                .into_any_element(),
            _ => DeclinedResult::new()
                .on_undo(move |event| on_undo.call(event))
                .into_any_element(),
        };
        div().look(presence.look()).child(content).carried(presence)
    }
}

pub struct Notification26 {
    key: Key,
}

component!(Notification26);
ndekoui_gpui::default_new!(Notification26);

#[allow(dead_code)]
impl Notification26 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification26 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || InviteState::Pending);
        let timer = use_hook(window, cx, || CopyValue::new(None::<Task>));
        use_drop(window, cx, {
            let timer = timer.clone();
            move || stop(timer)
        });
        let accept = {
            let state = state.clone();
            move |_: ()| {
                let is_pending = *state.peek() == InviteState::Pending;
                if !is_pending {
                    return;
                }
                state.set(InviteState::Joining);
                let task = spawn(finish_joining(state, timer));
                timer.set(Some(task));
            }
        };
        let decline = {
            let state = state.clone();
            move |_: ()| state.set(InviteState::Declined)
        };
        let undo = {
            let state = state.clone();
            move |_: ()| state.set(InviteState::Pending)
        };
        let answer = answer_of(state());
        let list = use_swap(window, cx, &answer, key_of_answer);
        let rows = list.rows();
        div()
            .look(card_look())
            .role(Role::Article)
            .aria_label("Invitation from Amara Okafor")
            .child(SenderAvatar::new(PEOPLE.amara, NotificationKind::Invite))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Amara Okafor"),
                                    )
                                    .child(" invited you to join a team as a ")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Member"),
                                    ),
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
                                    .child("2m"),
                            ),
                    )
                    .child(div().child(TeamChip::new()))
                    .child(
                        AnimatedSize::new().child(div().look(Look::new().relative()).children(
                            rows.into_iter().map(|row| {
                                AnswerRow::new(row.item, row.presence)
                                    .key(row.key)
                                    .on_accept(accept)
                                    .on_decline(decline)
                                    .on_undo(undo)
                            }),
                        )),
                    ),
            )
    }
}
