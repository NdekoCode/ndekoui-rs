use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{
    BookmarkIcon, CheckIcon, ChevronLeftIcon, ChevronRightIcon, HeartIcon, MessageCircleIcon,
    ShareIcon,
};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::deck::{depth_of, use_deck};
use super::parts::keys::{hold_focus_outside_cards, side_step_of};
use super::parts::people::{AMARA, INGRID, JONAS, MEI, Person, RAFAEL};
use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PostReply {
    pub id: &'static str,
    pub author: &'static str,
    pub text: &'static str,
}

#[derive(Clone)]
pub struct Post {
    pub id: &'static str,
    pub author: Person,
    pub age: &'static str,
    pub text: &'static str,
    pub visual: fn() -> AnyElement,
    pub like_count: u32,
    pub replies: Vec<PostReply>,
}

impl PartialEq for Post {
    fn eq(&self, other: &Self) -> bool {
        let words = (self.id, self.author, self.age, self.text);
        let other_words = (other.id, other.author, other.age, other.text);
        let reactions = (self.like_count, &self.replies);
        let other_reactions = (other.like_count, &other.replies);
        let reads_same = words == other_words;
        let counts_same = reactions == other_reactions;
        reads_same && counts_same
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostDeckPress {
    Like,
    Next,
}

const LAST_LAYER: usize = 2;

const PEEK_PX: i32 = 8;

const SCALE_STEP: f64 = 0.04;

const OUT_SHIFT: f32 = -0.6;

const OUT_DROP_PX: i32 = 12;

const OUT_TILT_DEG: f32 = -8.0;

const LEAVE_MS: u64 = 260;

const TILT_PER_PX: f64 = 0.04;

const SWIPE_PX: f64 = 72.0;

const SHARED_FOR_MS: u64 = 1600;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .h(rems(18.75))
        .origin(0.5, 0.0)
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition_curve(Curve::OutStrong)
        .select_none()
        .below_container(px(320.0), |look| look.h_80())
}

fn front_look() -> Look {
    Look::new()
        .cursor_grab()
        .when_data("dragging=true", |look| {
            look.cursor_grabbing().no_transition()
        })
}

fn travelling_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::OPACITY, 300, Curve::Default)
}

fn placed_look() -> Look {
    Look::new().no_transition()
}

fn action_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mx_neg_1()
        .gap_1p5()
        .px_2()
        .tabular()
}

fn deck_look() -> Look {
    Look::new()
        .container()
        .flex()
        .w_full()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
}

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .h(rems(18.75))
        .w_full()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .border_dashed()
        .text_size(px(13.0))
}

fn panel_look() -> Look {
    Look::new()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
}

#[derive(Clone)]
struct DeckActions {
    show_next: Callback<()>,
    toggle_like: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct PostDeckHandle {
    actions: CopyValue<Option<DeckActions>>,
}

impl PostDeckHandle {
    pub fn next(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.show_next.call(());
    }

    pub fn toggle_like(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_like.call(());
    }
}

#[track_caller]
fn use_post_deck_handle(window: &mut Window, cx: &mut App) -> PostDeckHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    PostDeckHandle { actions }
}

#[derive(Clone, Copy)]
struct Drag {
    start_x: f64,
    offset_x: f64,
}

#[derive(Clone)]
struct PostPlace {
    id: &'static str,
    post: Post,
    position: usize,
    placement: Look,
    is_front: bool,
    is_placed: bool,
    is_liked: bool,
    is_saved: bool,
    is_shared: bool,
    shows_replies: bool,
    is_like_pressed: bool,
    link: Option<String>,
}

fn pose_of(shift: f32, offset_y: i32, scale: f64, tilt: f32) -> Look {
    Look::new()
        .using(move |look, vars| {
            let dragged = vars.px_or("drag-x", px(0.0));
            let dragged_tilt = vars.number_or("drag-tilt", 0.0);
            look.translate_x_calc(shift, dragged)
                .rotate(tilt + dragged_tilt)
        })
        .translate_y(px(offset_y as f32))
        .scale(scale as f32)
}

fn opacity_of(is_shown: bool) -> f32 {
    if is_shown {
        return 1.0;
    }
    0.0
}

fn placement_of(depth: usize, is_out: bool, count: usize) -> Look {
    if is_out {
        let above_all = count + 1;
        return pose_of(OUT_SHIFT, OUT_DROP_PX, 1.0, OUT_TILT_DEG)
            .opacity(0.0)
            .z(above_all as i32);
    }
    let layer = depth.min(LAST_LAYER);
    let layer_number = layer as i32;
    let lift = layer_number * -PEEK_PX;
    let layer_share = layer as f64;
    let shrink = layer_share * SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_shown = depth <= LAST_LAYER;
    let stack_order = count - depth;
    pose_of(0.0, lift, scale, 0.0)
        .opacity(opacity_of(is_shown))
        .z(stack_order as i32)
}

fn dragged_style_of(placement: Look, drag: Option<Drag>) -> Look {
    let Some(held) = drag else {
        return placement;
    };
    let offset = held.offset_x;
    let tilt = offset * TILT_PER_PX;
    cn([
        placement,
        Look::new()
            .var("drag-x", px(offset as f32))
            .var("drag-tilt", tilt as f32),
    ])
}

fn travel_of(is_placed: bool) -> Look {
    if is_placed {
        return placed_look();
    }
    travelling_look()
}

fn front_of(answers_drag: bool) -> Look {
    if answers_drag {
        return front_look();
    }
    Look::new()
}

fn likes_of(like_count: u32, is_liked: bool) -> u32 {
    if is_liked {
        return like_count + 1;
    }
    like_count
}

fn like_word_of(count: u32) -> &'static str {
    if count == 1 {
        return "like";
    }
    "likes"
}

fn reply_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "reply";
    }
    "replies"
}

fn share_label_of(is_shared: bool) -> &'static str {
    if is_shared {
        return "Link copied";
    }
    "Copy the link"
}

fn is_in(ids: &[String], id: &str) -> bool {
    ids.iter().any(|candidate| candidate == id)
}

struct Replies {
    key: Key,
    replies: Vec<PostReply>,
}

component!(Replies);

impl Replies {
    #[track_caller]
    pub fn new(replies: Vec<PostReply>) -> Self {
        Self {
            key: Key::here(),
            replies,
        }
    }
}

impl RenderOnce for Replies {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { replies, .. } = self;

        if replies.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("No replies yet")
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .gap_2p5()
                    .self_start(),
            )
            .role(Role::List)
            .children(replies.into_iter().map(|reply| {
                div()
                    .id(reply.id)
                    .look(
                        Look::new()
                            .flex()
                            .items_start()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        Avatar::new()
                            .look(Look::new().size_5())
                            .seed(reply.author.to_string()),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().min_w_0().line_height(rems(1.25)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(reply.author),
                            )
                            .child(" ")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(reply.text),
                            ),
                    )
            }))
            .into_any_element()
    }
}

fn panel_of(shows_replies: bool, replies: &[PostReply], visual: fn() -> AnyElement) -> AnyElement {
    if shows_replies {
        let replies = replies.to_vec();
        return Replies::new(replies).into_any_element();
    }
    visual()
}

struct CardPanel {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(CardPanel);

impl CardPanel {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for CardPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div()
            .look(cn([panel_look(), presence.look()]))
            .child(content)
            .carried(presence)
    }
}

struct PostCard {
    key: Key,
    post: Post,
    position: usize,
    count: usize,
    placement: Look,
    is_front: bool,
    is_placed: bool,
    is_liked: bool,
    is_saved: bool,
    is_shared: bool,
    shows_replies: bool,
    is_like_pressed: bool,
    can_share: bool,
    on_toggle_like: EventHandler<()>,
    on_toggle_saved: EventHandler<()>,
    on_toggle_replies: EventHandler<()>,
    on_share: EventHandler<()>,
    on_swipe: EventHandler<isize>,
}

component!(PostCard);

impl PostCard {
    #[track_caller]
    pub fn new(post: Post) -> Self {
        Self {
            key: Key::here(),
            post,
            position: 0,
            count: 0,
            placement: Look::new(),
            is_front: false,
            is_placed: false,
            is_liked: false,
            is_saved: false,
            is_shared: false,
            shows_replies: false,
            is_like_pressed: false,
            can_share: false,
            on_toggle_like: Callback::new(|_| {}),
            on_toggle_saved: Callback::new(|_| {}),
            on_toggle_replies: Callback::new(|_| {}),
            on_share: Callback::new(|_| {}),
            on_swipe: Callback::new(|_| {}),
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn placement(mut self, placement: Look) -> Self {
        self.placement = placement;
        self
    }

    pub fn is_front(mut self, is_front: bool) -> Self {
        self.is_front = is_front;
        self
    }

    pub fn is_placed(mut self, is_placed: bool) -> Self {
        self.is_placed = is_placed;
        self
    }

    pub fn is_liked(mut self, is_liked: bool) -> Self {
        self.is_liked = is_liked;
        self
    }

    pub fn is_saved(mut self, is_saved: bool) -> Self {
        self.is_saved = is_saved;
        self
    }

    pub fn is_shared(mut self, is_shared: bool) -> Self {
        self.is_shared = is_shared;
        self
    }

    pub fn shows_replies(mut self, shows_replies: bool) -> Self {
        self.shows_replies = shows_replies;
        self
    }

    pub fn is_like_pressed(mut self, is_like_pressed: bool) -> Self {
        self.is_like_pressed = is_like_pressed;
        self
    }

    pub fn can_share(mut self, can_share: bool) -> Self {
        self.can_share = can_share;
        self
    }

    pub fn on_toggle_like(mut self, on_toggle_like: impl Fn(()) + 'static) -> Self {
        self.on_toggle_like = Callback::new(on_toggle_like);
        self
    }

    pub fn on_toggle_saved(mut self, on_toggle_saved: impl Fn(()) + 'static) -> Self {
        self.on_toggle_saved = Callback::new(on_toggle_saved);
        self
    }

    pub fn on_toggle_replies(mut self, on_toggle_replies: impl Fn(()) + 'static) -> Self {
        self.on_toggle_replies = Callback::new(on_toggle_replies);
        self
    }

    pub fn on_share(mut self, on_share: impl Fn(()) + 'static) -> Self {
        self.on_share = Callback::new(on_share);
        self
    }

    pub fn on_swipe(mut self, on_swipe: impl Fn(isize) + 'static) -> Self {
        self.on_swipe = Callback::new(on_swipe);
        self
    }
}

impl RenderOnce for PostCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            post,
            position,
            count,
            placement,
            is_front,
            is_placed,
            is_liked,
            is_saved,
            is_shared,
            shows_replies,
            is_like_pressed,
            can_share,
            on_toggle_like,
            on_toggle_saved,
            on_toggle_replies,
            on_share,
            on_swipe,
            ..
        } = self;

        let drag = use_signal(window, cx, || None::<Drag>);
        let panels = use_swap(window, cx, &shows_replies, |shows: &bool| *shows);
        let rows = panels.rows();
        let can_turn = count > 1;
        let answers_drag = is_front && can_turn;
        let held = drag();
        let style = dragged_style_of(placement, held);
        let is_dragging = held.is_some();
        let travel = travel_of(is_placed);
        let front = front_of(answers_drag);
        let looks = cn([card_look(), travel, front]);
        let hidden = !is_front;
        let likes = likes_of(post.like_count, is_liked);
        let like_word = like_word_of(likes);
        let like_label = format!("Like, {likes} {like_word}");
        let reply_count = post.replies.len();
        let reply_word = reply_word_of(reply_count);
        let reply_label = format!("{reply_count} {reply_word}");
        let share_label = share_label_of(is_shared);
        let pressed = pressed_quiet_of(is_like_pressed);
        let like_look = cn([action_look(), pressed]);
        let grab = {
            let drag = drag.clone();
            move |event: PointerEvent| {
                let is_main_button = event.trigger_button() == Some(MouseButton::Left);
                let can_grab = answers_drag && is_main_button;
                if !can_grab {
                    return;
                }
                let start_x = event.client_coordinates().x;
                drag.set(Some(Drag {
                    start_x,
                    offset_x: 0.0,
                }));
            }
        };
        let follow = {
            let drag = drag.clone();
            move |event: PointerEvent| {
                let Some(held) = drag() else {
                    return;
                };
                let pointer_x = event.client_coordinates().x;
                let offset_x = pointer_x - held.start_x;
                drag.set(Some(Drag { offset_x, ..held }));
            }
        };
        let release = {
            let drag = drag.clone();
            move |event: PointerEvent| {
                let Some(held) = drag() else {
                    return;
                };
                drag.set(None);
                let pointer_x = event.client_coordinates().x;
                let offset = pointer_x - held.start_x;
                if offset <= -SWIPE_PX {
                    on_swipe.call(1);
                    return;
                }
                if offset >= SWIPE_PX {
                    on_swipe.call(-1);
                }
            }
        };
        let keep_press = move |_: PointerEvent| stop_propagation();
        html::tag()
            .look(cn([style, looks]))
            .inert(hidden)
            .data("aria-hidden", hidden)
            .data("dragging=true", is_dragging)
            .captures_pointer(true)
            .on_pointer_down(grab)
            .on_pointer_move(follow)
            .on_pointer_up(release)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(Avatar::new().seed(post.author.name.to_string()))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(post.author.name),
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
                                    .child(format!("{} · {}", post.author.role, post.age)),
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
                            .child(format!("{position}/{count}")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .relative()
                            .flex()
                            .h_32()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .rounded(theme().radius_md)
                            .p_3(),
                    )
                    .children(rows.into_iter().map(|row| {
                        CardPanel::new(row.presence)
                            .key(row.key.to_string())
                            .content(panel_of(row.item, &post.replies, post.visual))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .line_clamp(2)
                            .h_10()
                            .text_size(px(13.0))
                            .line_height(rems(1.25))
                            .below_container(px(320.0), |look| look.line_clamp(3).h(rems(3.75))),
                    )
                    .child(post.text),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().items_center().gap_1())
                    .on_pointer_down(keep_press)
                    .child(
                        Button::new()
                            .look(like_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_pressed(is_liked)
                            .aria_label(like_label)
                            .on_click(move |_| on_toggle_like.call(()))
                            .child(Swap::new().swap_key(is_liked.to_string()).content(move || {
                                Roots::new()
                                    .when(is_liked, |parent| {
                                        parent.child(
                                            HeartIcon::new()
                                                .look(Look::new().text_color(theme().primary_ink))
                                                .filled(),
                                        )
                                    })
                                    .when(!is_liked, |parent| parent.child(HeartIcon::new()))
                            }))
                            .child(MotionNumber::new().value(f64::from(likes))),
                    )
                    .child(
                        Button::new()
                            .look(action_look())
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_expanded(shows_replies)
                            .aria_label(reply_label)
                            .on_click(move |_| on_toggle_replies.call(()))
                            .child(MessageCircleIcon::new())
                            .child(reply_count.to_string()),
                    )
                    .when(can_share, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(share_label)
                                .on_click(move |_| on_share.call(()))
                                .child(Swap::new().swap_key(share_label).content(move || {
                                    Roots::new()
                                        .when(is_shared, |parent| {
                                            parent.child(CheckIcon::new().look(
                                                Look::new().text_color(theme().success_foreground),
                                            ))
                                        })
                                        .when(!is_shared, |parent| parent.child(ShareIcon::new()))
                                })),
                        )
                    })
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .mr_neg_1(),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_pressed(is_saved)
                            .aria_label("Bookmark")
                            .on_click(move |_| on_toggle_saved.call(()))
                            .child(Swap::new().swap_key(is_saved.to_string()).content(move || {
                                Roots::new()
                                    .when(is_saved, |parent| {
                                        parent.child(
                                            BookmarkIcon::new()
                                                .look(Look::new().text_color(theme().foreground))
                                                .filled(),
                                        )
                                    })
                                    .when(!is_saved, |parent| parent.child(BookmarkIcon::new()))
                            })),
                    ),
            )
    }
}

struct PostDeck {
    key: Key,
    posts: Vec<Post>,
    liked_ids: Vec<String>,
    saved_ids: Vec<String>,
    on_liked_change: EventHandler<(String, bool)>,
    on_saved_change: EventHandler<(String, bool)>,
    link_of: Option<Callback<Post, String>>,
    handle: Option<PostDeckHandle>,
    pressed: Option<PostDeckPress>,
    is_silent: bool,
    note: Option<String>,
}

component!(PostDeck);

impl PostDeck {
    #[track_caller]
    pub fn new(posts: Vec<Post>, liked_ids: Vec<String>, saved_ids: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            posts,
            liked_ids,
            saved_ids,
            on_liked_change: Callback::new(|_| {}),
            on_saved_change: Callback::new(|_| {}),
            link_of: None,
            handle: None,
            pressed: None,
            is_silent: false,
            note: None,
        }
    }

    pub fn on_liked_change(mut self, on_liked_change: impl Fn((String, bool)) + 'static) -> Self {
        self.on_liked_change = Callback::new(on_liked_change);
        self
    }

    pub fn on_saved_change(mut self, on_saved_change: impl Fn((String, bool)) + 'static) -> Self {
        self.on_saved_change = Callback::new(on_saved_change);
        self
    }

    pub fn link_of(mut self, link_of: impl Fn(Post) -> String + 'static) -> Self {
        self.link_of = Some(Callback::new(link_of));
        self
    }

    pub fn handle(mut self, handle: PostDeckHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn pressed(mut self, pressed: PostDeckPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_silent(mut self, is_silent: bool) -> Self {
        self.is_silent = is_silent;
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

impl RenderOnce for PostDeck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            posts,
            liked_ids,
            saved_ids,
            on_liked_change,
            on_saved_change,
            link_of,
            handle,
            pressed,
            is_silent,
            note,
            ..
        } = self;

        let group_id = use_id(window, cx);
        let cards_id = format!("{group_id}-cards");
        let count = posts.len();
        let deck = use_deck(window, cx, count, LEAVE_MS);
        let replies_post_id = use_signal(window, cx, || None::<&'static str>);
        let shared_post_id = use_signal(window, cx, || None::<&'static str>);
        let timeouts = use_timeouts(window, cx);
        let can_turn = count > 1;
        let can_share = link_of.is_some();
        let front = deck.front();
        let front_post = posts.get(front).cloned();
        let front_id = front_post.as_ref().map(|post| post.id);
        let is_front_liked = front_id.is_some_and(|post_id| is_in(&liked_ids, post_id));
        let show_next = {
            let deck = deck.clone();
            let replies_post_id = replies_post_id.clone();
            move || {
                replies_post_id.set(None);
                deck.next();
            }
        };
        let show_previous = {
            let deck = deck.clone();
            let replies_post_id = replies_post_id.clone();
            move || {
                replies_post_id.set(None);
                deck.previous();
            }
        };
        let turn = {
            let show_next = show_next.clone();
            let show_previous = show_previous.clone();
            move |step: isize| {
                if step == 1 {
                    show_next();
                    return;
                }
                show_previous();
            }
        };
        let show_next_callback = use_callback(window, cx, {
            let show_next = show_next.clone();
            move |_: ()| show_next()
        });
        let toggle_front_like = use_callback(window, cx, {
            let on_liked_change = on_liked_change.clone();
            move |_: ()| {
                let Some(post_id) = front_id else {
                    return;
                };
                on_liked_change.call((post_id.to_string(), !is_front_liked));
            }
        });
        if let Some(handle) = handle {
            let kept = handle.actions;
            let actions = DeckActions {
                show_next: show_next_callback,
                toggle_like: toggle_front_like,
            };
            kept.set(Some(actions));
        }
        let Some(shown) = front_post else {
            return div()
                .look(empty_look())
                .child("No posts yet")
                .into_any_element();
        };
        let toggle_replies = {
            let replies_post_id = replies_post_id.clone();
            move |post_id: &'static str| {
                let is_open = *replies_post_id.peek() == Some(post_id);
                if is_open {
                    replies_post_id.set(None);
                    return;
                }
                replies_post_id.set(Some(post_id));
            }
        };
        let share = {
            let shared_post_id = shared_post_id.clone();
            move |post_id: &'static str, link: Option<String>| {
                let Some(link) = link else {
                    return;
                };
                spawn({
                    let shared_post_id = shared_post_id.clone();
                    let timeouts = timeouts.clone();
                    async move {
                        let is_copied = write_text(link).await;
                        if !is_copied {
                            return;
                        }
                        timeouts.clear_all();
                        shared_post_id.set(Some(post_id));
                        timeouts.schedule(move || shared_post_id.set(None), SHARED_FOR_MS);
                    }
                });
            }
        };
        let turn_with_keys = {
            let cards_id = cards_id.clone();
            let group_id = group_id.clone();
            let turn = turn.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let step = side_step_of(&key);
                if step == 0 {
                    return;
                }
                prevent_default();
                hold_focus_outside_cards(&cards_id, &group_id);
                turn(step as isize);
            }
        };
        let position = front + 1;
        let announcement = format!(
            "Post {position} of {count}, by {}: {}",
            shown.author.name, shown.text
        );
        let message = spoken_unless(is_silent, &announcement).to_string();
        let is_like_down = pressed == Some(PostDeckPress::Like);
        let is_next_down = pressed == Some(PostDeckPress::Next);
        let out = deck.out();
        let is_returning = deck.is_returning();
        let shared_now = shared_post_id();
        let replies_now = replies_post_id();
        let mut places = Vec::new();
        for (index, post) in posts.iter().enumerate() {
            let depth = depth_of(index, front, count);
            let is_out = out == Some(index);
            let is_front = depth == 0;
            let link = link_of.clone().map(|link_of| link_of.call(post.clone()));
            let place = PostPlace {
                id: post.id,
                post: post.clone(),
                position: index + 1,
                placement: placement_of(depth, is_out, count),
                is_front,
                is_placed: is_out && is_returning,
                is_liked: is_in(&liked_ids, post.id),
                is_saved: is_in(&saved_ids, post.id),
                is_shared: shared_now == Some(post.id),
                shows_replies: replies_now == Some(post.id),
                is_like_pressed: is_front && is_like_down,
                link,
            };
            places.push(place);
        }
        let next_pressed = pressed_quiet_of(is_next_down);
        let next_look = cn([
            Look::new().text_color(theme().muted_foreground),
            next_pressed,
        ]);
        let own_deck_look = cn([deck_look(), focus_ring()]);
        html::tag()
            .id(group_id)
            .look(own_deck_look)
            .role(Role::Group)
            .aria_label("Posts")
            .title("Left and Right arrows turn the deck")
            .tabindex(0)
            .on_key_down(turn_with_keys)
            .child(
                html::tag()
                    .id(cards_id)
                    .tabindex(-1)
                    .look(
                        Look::new()
                            .relative()
                            .h(rems(19.75))
                            .below_container(px(320.0), |look| look.h(rems(21.0))),
                    )
                    .role(Role::List)
                    .children(places.into_iter().map(|place| {
                        PostCard::new(place.post.clone())
                            .key(place.id)
                            .position(place.position)
                            .count(count)
                            .placement(place.placement.clone())
                            .is_front(place.is_front)
                            .is_placed(place.is_placed)
                            .is_liked(place.is_liked)
                            .is_saved(place.is_saved)
                            .is_shared(place.is_shared)
                            .shows_replies(place.shows_replies)
                            .is_like_pressed(place.is_like_pressed)
                            .can_share(can_share)
                            .on_toggle_like({
                                let on_liked_change = on_liked_change.clone();
                                let place = place.clone();
                                move |_| {
                                    on_liked_change.call((place.id.to_string(), !place.is_liked))
                                }
                            })
                            .on_toggle_saved({
                                let on_saved_change = on_saved_change.clone();
                                let place = place.clone();
                                move |_| {
                                    on_saved_change.call((place.id.to_string(), !place.is_saved))
                                }
                            })
                            .on_toggle_replies({
                                let place = place.clone();
                                let toggle_replies = toggle_replies.clone();
                                move |_| toggle_replies(place.id)
                            })
                            .on_share({
                                let share = share.clone();
                                move |_| share(place.id, place.link.clone())
                            })
                            .on_swipe(turn)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pl_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .when_some(note, |parent, text| {
                                parent.child(SampleNote::new().text(text))
                            }),
                    )
                    .when(can_turn, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().items_center().gap_1())
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Previous post")
                                        .on_click(move |_| show_previous())
                                        .child(ChevronLeftIcon::new()),
                                )
                                .child(
                                    Button::new()
                                        .look(next_look)
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Next post")
                                        .on_click(move |_| show_next())
                                        .child(ChevronRightIcon::new()),
                                ),
                        )
                    }),
            )
            .child(LiveRegion::new().message(message))
            .into_any_element()
    }
}

#[derive(Clone)]
struct GoalBar {
    id: &'static str,
    height: f32,
    is_closed: bool,
}

const GOAL_BARS: [GoalBar; 7] = [
    GoalBar {
        id: "export",
        height: 0.54,
        is_closed: true,
    },
    GoalBar {
        id: "search",
        height: 0.78,
        is_closed: true,
    },
    GoalBar {
        id: "invites",
        height: 0.46,
        is_closed: true,
    },
    GoalBar {
        id: "billing",
        height: 0.92,
        is_closed: true,
    },
    GoalBar {
        id: "alerts",
        height: 0.64,
        is_closed: true,
    },
    GoalBar {
        id: "roles",
        height: 0.84,
        is_closed: true,
    },
    GoalBar {
        id: "audit",
        height: 0.38,
        is_closed: false,
    },
];

const STREAK_WEEKS: [&str; 3] = ["Week 43", "Week 44", "Week 45"];

fn bar_look_of(is_closed: bool) -> Look {
    let tone = bar_tone_of(is_closed);
    cn([Look::new().w_4().rounded(theme().radius_sm), tone])
}

fn bar_tone_of(is_closed: bool) -> Look {
    if is_closed {
        return Look::new().bg(theme().primary.opacity(0.75));
    }
    Look::new().bg(theme().foreground.opacity(0.15))
}

fn goals_visual() -> AnyElement {
    div()
        .look(Look::new().flex().h_20().items_end().gap_2())
        .data("aria-hidden", true)
        .children(GOAL_BARS.iter().map(|bar| {
            div().id(bar.id).look(cn([
                Look::new().h(relative(bar.height)),
                bar_look_of(bar.is_closed),
            ]))
        }))
        .into_any_element()
}

fn empty_state_visual() -> AnyElement {
    div()
        .look(
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .flex()
                .w_40()
                .flex_col()
                .items_center()
                .gap_2()
                .rounded(theme().radius_md)
                .p_3(),
        )
        .data("aria-hidden", true)
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.1))
                    .size_6()
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.15))
                    .h_1p5()
                    .w_24()
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.1))
                    .h_1p5()
                    .w_16()
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().primary.opacity(0.75))
                    .mt_1()
                    .h_4()
                    .w(rems(3.5))
                    .rounded_full(),
            ),
        )
        .into_any_element()
}

fn build_visual() -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .w_full()
                .max_w_56()
                .flex_col()
                .gap_2p5()
                .text_xs()
                .line_height(rems(1.0))
                .tabular(),
        )
        .data("aria-hidden", true)
        .child(
            div()
                .look(Look::new().flex().items_center().gap_2())
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.15))
                            .h_3()
                            .flex_1()
                            .rounded_full(),
                    ),
                )
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground).w_8())
                        .child("4:00"),
                ),
        )
        .child(
            div()
                .look(Look::new().flex().items_center().gap_2())
                .child(
                    div().look(Look::new().flex_1()).child(
                        div().look(
                            Look::new()
                                .bg(theme().primary.opacity(0.75))
                                .block()
                                .h_3()
                                .w(relative(0.38))
                                .rounded_full(),
                        ),
                    ),
                )
                .child(
                    div()
                        .look(Look::new().w_8().font_weight(FontWeight::MEDIUM))
                        .child("1:30"),
                ),
        )
        .into_any_element()
}

fn streak_visual() -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .flex_col()
                .gap_1p5()
                .text_xs()
                .line_height(rems(1.0)),
        )
        .role(Role::List)
        .data("aria-hidden", true)
        .children(STREAK_WEEKS.into_iter().map(|week| {
            div()
                .id(week)
                .look(
                    Look::new()
                        .bg(theme().card)
                        .ring(theme().hairline, theme().border)
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded_full()
                        .py_1()
                        .pl_1p5()
                        .pr_3(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().success.opacity(0.15))
                                .text_color(theme().success_foreground)
                                .flex()
                                .size_4()
                                .items_center()
                                .justify_center()
                                .rounded_full(),
                        )
                        .child(CheckIcon::new().look(Look::new().size_3())),
                )
                .child(week)
        }))
        .into_any_element()
}

fn posts() -> Vec<Post> {
    vec![
        Post {
            id: "sprint",
            author: AMARA,
            age: "2h",
            text: "Sprint review done. Six of the seven goals are closed and the audit log moves to next week.",
            visual: goals_visual,
            like_count: 24,
            replies: vec![
                PostReply {
                    id: "sprint-1",
                    author: JONAS.name,
                    text: "Good call to move the audit log.",
                },
                PostReply {
                    id: "sprint-2",
                    author: MEI.name,
                    text: "Clear notes, thank you.",
                },
            ],
        },
        Post {
            id: "empty-states",
            author: MEI,
            age: "5h",
            text: "The new empty states are in. Every list now says what to do next.",
            visual: empty_state_visual,
            like_count: 31,
            replies: vec![PostReply {
                id: "empty-1",
                author: RAFAEL.name,
                text: "Support will feel this one.",
            }],
        },
        Post {
            id: "build",
            author: JONAS,
            age: "1d",
            text: "The build went from four minutes to ninety seconds once the icon step was cached.",
            visual: build_visual,
            like_count: 47,
            replies: vec![
                PostReply {
                    id: "build-1",
                    author: AMARA.name,
                    text: "That is a coffee break back, every day.",
                },
                PostReply {
                    id: "build-2",
                    author: INGRID.name,
                    text: "Does it hold on a clean checkout?",
                },
            ],
        },
        Post {
            id: "replies",
            author: RAFAEL,
            age: "2d",
            text: "First replies went out in under an hour for the third week in a row.",
            visual: streak_visual,
            like_count: 18,
            replies: Vec::new(),
        },
    ]
}

fn with_id(ids: &mut Vec<String>, id: &str, is_included: bool) {
    ids.retain(|candidate| candidate != id);
    if is_included {
        ids.push(id.to_string());
    }
}

fn link_of(post: Post) -> String {
    format!("https://example.com/posts/{}", post.id)
}

pub struct Card04 {
    key: Key,
}

component!(Card04);
ndekoui_gpui::default_new!(Card04);

#[allow(dead_code)]
impl Card04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let liked_ids = use_signal(window, cx, Vec::<String>::new);
        let saved_ids = use_signal(window, cx, Vec::<String>::new);
        let deck = use_post_deck_handle(window, cx);
        let (pressed, press) = use_press::<PostDeckPress>(window, cx);
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(1600.0, {
                    let press = press.clone();
                    move || press.call(PostDeckPress::Like)
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let deck = deck.clone();
                    move || deck.toggle_like()
                }),
                AutoplayStep::new(1400.0, move || press.call(PostDeckPress::Next)),
                AutoplayStep::new(PRESS_LEAD, {
                    let deck = deck.clone();
                    move || deck.next()
                }),
            ],
            AutoplayOptions::new().loop_after(800.0),
        );
        div()
            .look(cn([
                Look::new().min_h(rems(22.25)).w_full().max_w(rems(21.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                PostDeck::new(posts(), liked_ids(), saved_ids())
                    .on_liked_change(move |(post_id, is_liked): (String, bool)| {
                        liked_ids.with_mut(|current| with_id(current, &post_id, is_liked));
                    })
                    .on_saved_change(move |(post_id, is_saved): (String, bool)| {
                        saved_ids.with_mut(|current| with_id(current, &post_id, is_saved));
                    })
                    .link_of(move |post: Post| link_of(post))
                    .handle(deck)
                    .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                    .is_silent(demo.is_autoplaying())
                    .note("Sample posts"),
            )
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
