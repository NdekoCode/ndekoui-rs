use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{
    BookmarkIcon, CheckIcon, ChevronLeftIcon, ChevronRightIcon, HeartIcon, MessageCircleIcon,
    ShareIcon,
};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::motion_presets::fade_presence;
use crate::components::recipes::FOCUS_RING;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

use self::parts::deck::{depth_of, use_deck};
use self::parts::keys::{hold_focus_outside_cards, side_step_of};
use self::parts::people::{AMARA, INGRID, JONAS, MEI, Person, RAFAEL};
use self::parts::sample_note::SampleNote;
use self::parts::use_card_demo::use_card_demo;

/// One reply under a post.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PostReply {
    pub id: &'static str,
    pub author: &'static str,
    pub text: &'static str,
}

/// One post of the deck.
#[derive(Clone)]
pub struct Post {
    pub id: &'static str,
    pub author: Person,
    /// How long ago it was posted, as the card shows it: "2h".
    pub age: &'static str,
    pub text: &'static str,
    /// What the inner panel shows: a picture, a chart, any drawing.
    pub visual: fn() -> Element,
    /// Likes from everyone else: the viewer's own like is added on top.
    pub like_count: u32,
    pub replies: Vec<PostReply>,
}

/// Two posts are the same when everything but the visual matches: the
/// visual goes with the post.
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

/// The control a demonstration holds down before it acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostDeckPress {
    Like,
    Next,
}

const LAST_LAYER: usize = 2;

const PEEK_PX: i32 = 8;

const SCALE_STEP: f64 = 0.04;

const OUT_SHIFT_PERCENT: i32 = -60;

const OUT_DROP_PX: i32 = 12;

const OUT_TILT_DEG: i32 = -8;

const LEAVE_MS: u64 = 260;

/// A drag turns the card a little as it moves, and past this distance a
/// release turns the deck.
const TILT_PER_PX: f64 = 0.04;

const SWIPE_PX: f64 = 72.0;

const SHARED_FOR_MS: u64 = 1600;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// Under 20rem a post needs a third line of text, so the cards and the
/// deck grow by one line there.
const CARD: &str = "bg-card hairline-ring ring-border absolute inset-x-0 bottom-0 flex h-[18.75rem] origin-top flex-col gap-3 rounded-xl p-4 @max-xs:h-[20rem] shadow-[0_1px_2px_rgb(0_0_0/0.04)] ease-(--ease-out-strong) select-none";

const FRONT: &str = "cursor-grab touch-pan-y data-[dragging=true]:cursor-grabbing data-[dragging=true]:transition-none";

const TRAVELLING: &str = "transition-[transform,opacity] duration-300";

const PLACED: &str = "transition-none";

const ACTION: &str = "text-muted-foreground -mx-1 gap-1.5 px-2 tabular-nums";

const DECK: &str = "@container flex w-full flex-col gap-3 rounded-xl";

const EMPTY: &str = "hairline-border border-foreground/20 text-muted-foreground flex h-[18.75rem] w-full items-center justify-center rounded-xl border-dashed text-[13px]";

const PANEL: &str = "flex size-full items-center justify-center";

/// Where the script takes the mark of the card a pointer holds.
const MARK_SLOT: &str = "__MARK__";

const POINTER_SLOT: &str = "__POINTER__";

/// Keeps the pointer on the card while it drags, even off its edges.
const CAPTURE: &str = r#"
const card = document.querySelector(`[data-ndekoui-card="__MARK__"]`);
card?.setPointerCapture(__POINTER__);
"#;

#[derive(Clone, Copy)]
struct DeckActions {
    show_next: Callback<()>,
    toggle_like: Callback<()>,
}

/// Turns the deck or likes from outside, for a demonstration or a shortcut
/// of the page.
#[derive(Clone, Copy, PartialEq)]
pub struct PostDeckHandle {
    actions: CopyValue<Option<DeckActions>>,
}

impl PostDeckHandle {
    /// The front post leaves to the back.
    pub fn next(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.show_next.call(());
    }

    /// Likes the front post, or takes the like back.
    pub fn toggle_like(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_like.call(());
    }
}

/// A handle for a post deck, kept for the life of the component.
fn use_post_deck_handle() -> PostDeckHandle {
    let actions = use_hook(|| CopyValue::new(None));
    PostDeckHandle { actions }
}

/// A drag that holds the front card.
#[derive(Clone, Copy)]
struct Drag {
    pointer_id: i32,
    start_x: f64,
    offset_x: f64,
}

/// One card of the deck, as the deck places it.
struct PostPlace {
    id: &'static str,
    post: Post,
    position: usize,
    placement: String,
    is_front: bool,
    is_placed: bool,
    is_liked: bool,
    is_saved: bool,
    is_shared: bool,
    shows_replies: bool,
    is_like_pressed: bool,
    link: Option<String>,
}

/// The drag of a finger is added to the place of the card through two
/// custom properties.
fn transform_of(shift_percent: i32, offset_y: i32, scale: f64, tilt: i32) -> String {
    let shift = format!("calc({shift_percent}% + var(--drag-x, 0px))");
    let turn = format!("calc({tilt}deg + var(--drag-tilt, 0deg))");
    format!("translate({shift}, {offset_y}px) scale({scale}) rotate({turn})")
}

fn opacity_of(is_shown: bool) -> u8 {
    if is_shown {
        return 1;
    }
    0
}

/// The front card sits lowest and largest; each card behind it shows a
/// strip above it, and the fourth is hidden. The card on its way out swings
/// off to the left.
fn placement_of(depth: usize, is_out: bool, count: usize) -> String {
    if is_out {
        let swung_out = transform_of(OUT_SHIFT_PERCENT, OUT_DROP_PX, 1.0, OUT_TILT_DEG);
        let above_all = count + 1;
        return format!("transform:{swung_out};opacity:0;z-index:{above_all}");
    }
    let layer = depth.min(LAST_LAYER);
    let layer_number = layer as i32;
    let lift = layer_number * -PEEK_PX;
    let layer_share = layer as f64;
    let shrink = layer_share * SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_shown = depth <= LAST_LAYER;
    let stack_order = count - depth;
    let transform = transform_of(0, lift, scale, 0);
    let opacity = opacity_of(is_shown);
    format!("transform:{transform};opacity:{opacity};z-index:{stack_order}")
}

/// The place of the card, with the drag of a finger on top while it holds
/// the card.
fn dragged_style_of(placement: &str, drag: Option<Drag>) -> String {
    let Some(held) = drag else {
        return placement.to_string();
    };
    let offset = held.offset_x;
    let tilt = offset * TILT_PER_PX;
    format!("{placement};--drag-x:{offset}px;--drag-tilt:{tilt}deg")
}

fn dragging_of(is_dragging: bool) -> Option<&'static str> {
    if is_dragging {
        return Some("true");
    }
    None
}

fn travel_of(is_placed: bool) -> &'static str {
    if is_placed {
        return PLACED;
    }
    TRAVELLING
}

fn front_of(answers_drag: bool) -> &'static str {
    if answers_drag {
        return FRONT;
    }
    ""
}

fn inert_of(is_front: bool) -> Option<bool> {
    if is_front {
        return None;
    }
    Some(true)
}

fn mark_once_mounted(mark: &str, is_mounted: bool) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(mark.to_string())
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

/// The drag `event` belongs to, if the card is held by that pointer.
fn held_by(drag: Option<Drag>, event: &PointerEvent) -> Option<Drag> {
    let held = drag?;
    if held.pointer_id != event.pointer_id() {
        return None;
    }
    Some(held)
}

fn capture_pointer(mark: &str, pointer_id: i32) {
    let pointer = pointer_id.to_string();
    let script = CAPTURE.replace(MARK_SLOT, mark);
    let script = script.replace(POINTER_SLOT, &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// The replies of a post, or a line saying there are none.
#[component]
fn Replies(replies: Vec<PostReply>) -> Element {
    if replies.is_empty() {
        return rsx! {
            p { class: "text-muted-foreground text-xs", "No replies yet" }
        };
    }
    rsx! {
        ul { class: "flex w-full flex-col gap-2.5 self-start",
            for reply in replies {
                li {
                    key: "{reply.id}",
                    class: "flex items-start gap-2 text-xs",
                    Avatar { seed: reply.author.to_string(), class: "size-5" }
                    p { class: "min-w-0 leading-5",
                        span { class: "font-medium", "{reply.author}" }
                        " "
                        span { class: "text-muted-foreground", "{reply.text}" }
                    }
                }
            }
        }
    }
}

fn panel_of(shows_replies: bool, replies: &[PostReply], visual: fn() -> Element) -> Element {
    if shows_replies {
        let replies = replies.to_vec();
        return rsx! {
            Replies { replies }
        };
    }
    visual()
}

/// The inner panel of a card: the replies or the visual, one fading into
/// the other.
#[component]
fn CardPanel(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            class: PANEL,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// One post of the deck, placed by the deck. The front card follows a
/// finger sideways, and a long enough drag turns the deck.
#[component]
fn PostCard(
    post: Post,
    position: usize,
    count: usize,
    placement: String,
    is_front: bool,
    /// The card takes its pose at once, to travel from there on the next
    /// change.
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
) -> Element {
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let mut drag = use_signal(|| None::<Drag>);
    let panels = use_swap(&shows_replies, |shows: &bool| *shows);
    let rows = panels.rows();
    let can_turn = count > 1;
    let answers_drag = is_front && can_turn;
    let held = drag();
    let style = dragged_style_of(&placement, held);
    let dragging = dragging_of(held.is_some());
    let travel = travel_of(is_placed);
    let front = front_of(answers_drag);
    let classes = cn(&[CARD, travel, front]);
    let hidden = !is_front;
    let card_mark = mark_once_mounted(&mark, is_mounted());
    let likes = likes_of(post.like_count, is_liked);
    let like_word = like_word_of(likes);
    let like_label = format!("Like, {likes} {like_word}");
    let reply_count = post.replies.len();
    let reply_word = reply_word_of(reply_count);
    let reply_label = format!("{reply_count} {reply_word}");
    let share_label = share_label_of(is_shared);
    let pressed = pressed_quiet_of(is_like_pressed);
    let like_class = cn(&[ACTION, pressed]);
    let grab = move |event: PointerEvent| {
        let is_main_button = event.trigger_button() == Some(MouseButton::Primary);
        let can_grab = answers_drag && is_main_button;
        if !can_grab {
            return;
        }
        let pointer_id = event.pointer_id();
        let start_x = event.client_coordinates().x;
        drag.set(Some(Drag {
            pointer_id,
            start_x,
            offset_x: 0.0,
        }));
        capture_pointer(&mark, pointer_id);
    };
    let follow = move |event: PointerEvent| {
        let Some(held) = held_by(drag(), &event) else {
            return;
        };
        let pointer_x = event.client_coordinates().x;
        let offset_x = pointer_x - held.start_x;
        drag.set(Some(Drag { offset_x, ..held }));
    };
    let release = move |event: PointerEvent| {
        let Some(held) = held_by(drag(), &event) else {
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
    };
    // A drag the browser takes back, to scroll the page for instance,
    // turns nothing.
    let cancel = move |event: PointerEvent| {
        let held = held_by(drag(), &event);
        if held.is_some() {
            drag.set(None);
        }
    };
    // A press on a control is the control's own: it never grabs the card.
    let keep_press = move |event: PointerEvent| event.stop_propagation();
    rsx! {
        li {
            style,
            inert: inert_of(is_front),
            "aria-hidden": "{hidden}",
            "data-dragging": dragging,
            "data-ndekoui-card": card_mark,
            onmounted: move |_| is_mounted.set(true),
            onpointerdown: grab,
            onpointermove: follow,
            onpointerup: release,
            onpointercancel: cancel,
            class: classes,
            div { class: "flex items-center gap-2.5",
                Avatar { seed: post.author.name.to_string() }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium", "{post.author.name}" }
                    p { class: "text-muted-foreground truncate text-xs",
                        "{post.author.role} · {post.age}"
                    }
                }
                p { class: "text-muted-foreground text-xs tabular-nums", "{position}/{count}" }
            }
            div { class: "bg-foreground/[0.04] relative flex h-32 items-center justify-center overflow-hidden rounded-md p-3",
                for row in rows {
                    CardPanel {
                        key: "{row.key}",
                        content: panel_of(row.item, &post.replies, post.visual),
                        presence: row.presence,
                    }
                }
            }
            p { class: "line-clamp-2 h-10 text-[13px] leading-5 @max-xs:line-clamp-3 @max-xs:h-[3.75rem]",
                "{post.text}"
            }
            div { class: "flex items-center gap-1", onpointerdown: keep_press,
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_pressed: "{is_liked}",
                    aria_label: like_label,
                    onclick: move |_| on_toggle_like.call(()),
                    class: like_class,
                    Swap { swap_key: is_liked.to_string(),
                        if is_liked {
                            HeartIcon {
                                fill: "currentColor",
                                class: "text-primary-ink",
                            }
                        }
                        if !is_liked {
                            HeartIcon {}
                        }
                    }
                    MotionNumber { value: f64::from(likes) }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_expanded: "{shows_replies}",
                    aria_label: reply_label,
                    onclick: move |_| on_toggle_replies.call(()),
                    class: ACTION,
                    MessageCircleIcon {}
                    "{reply_count}"
                }
                if can_share {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: share_label,
                        onclick: move |_| on_share.call(()),
                        class: "text-muted-foreground",
                        Swap { swap_key: share_label,
                            if is_shared {
                                CheckIcon { class: "text-success-foreground" }
                            }
                            if !is_shared {
                                ShareIcon {}
                            }
                        }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_pressed: "{is_saved}",
                    aria_label: "Bookmark",
                    onclick: move |_| on_toggle_saved.call(()),
                    class: "text-muted-foreground ms-auto -me-1",
                    Swap { swap_key: is_saved.to_string(),
                        if is_saved {
                            BookmarkIcon {
                                fill: "currentColor",
                                class: "text-foreground",
                            }
                        }
                        if !is_saved {
                            BookmarkIcon {}
                        }
                    }
                }
            }
        }
    }
}

/// A deck of posts: the front one sits lowest and largest, the next two
/// peek above it. A drag, an arrow key or Next turns the deck; each card
/// likes, opens its replies, copies its link and bookmarks.
#[component]
fn PostDeck(
    posts: Vec<Post>,
    liked_ids: Vec<String>,
    saved_ids: Vec<String>,
    on_liked_change: EventHandler<(String, bool)>,
    on_saved_change: EventHandler<(String, bool)>,
    /// The link Share copies. The mark turns into a check once the
    /// clipboard takes it. Without it, no share control is drawn.
    link_of: Option<Callback<Post, String>>,
    /// Turns the deck or likes from outside.
    handle: Option<PostDeckHandle>,
    /// Shows Like or Next held down, for a demonstration that presses it.
    pressed: Option<PostDeckPress>,
    /// Keeps the live region quiet while a demonstration turns the deck.
    #[props(default)]
    is_silent: bool,
    /// Says the posts are made up. Leave it out for real posts.
    #[props(into)]
    note: Option<String>,
) -> Element {
    let hint_id = use_id();
    let count = posts.len();
    let deck = use_deck(count, LEAVE_MS);
    let mut replies_post_id = use_signal(|| None::<&'static str>);
    let mut shared_post_id = use_signal(|| None::<&'static str>);
    let timeouts = use_timeouts();
    let can_turn = count > 1;
    let can_share = link_of.is_some();
    let front = deck.front();
    let front_post = posts.get(front).cloned();
    let front_id = front_post.as_ref().map(|post| post.id);
    let is_front_liked = front_id.is_some_and(|post_id| is_in(&liked_ids, post_id));
    let mut show_next = move || {
        replies_post_id.set(None);
        deck.next();
    };
    let mut show_previous = move || {
        replies_post_id.set(None);
        deck.previous();
    };
    let mut turn = move |step: isize| {
        if step == 1 {
            show_next();
            return;
        }
        show_previous();
    };
    let show_next_callback = use_callback(move |_: ()| show_next());
    let toggle_front_like = use_callback(move |_: ()| {
        let Some(post_id) = front_id else {
            return;
        };
        on_liked_change.call((post_id.to_string(), !is_front_liked));
    });
    if let Some(handle) = handle {
        let mut kept = handle.actions;
        let actions = DeckActions {
            show_next: show_next_callback,
            toggle_like: toggle_front_like,
        };
        kept.set(Some(actions));
    }
    let Some(shown) = front_post else {
        return rsx! {
            p { class: EMPTY, "No posts yet" }
        };
    };
    let mut toggle_replies = move |post_id: &'static str| {
        let is_open = *replies_post_id.peek() == Some(post_id);
        if is_open {
            replies_post_id.set(None);
            return;
        }
        replies_post_id.set(Some(post_id));
    };
    let share = move |post_id: &'static str, link: Option<String>| {
        let Some(link) = link else {
            return;
        };
        spawn(async move {
            let is_copied = write_text(link).await;
            if !is_copied {
                return;
            }
            timeouts.clear_all();
            shared_post_id.set(Some(post_id));
            timeouts.schedule(move || shared_post_id.set(None), SHARED_FOR_MS);
        });
    };
    let group_selector = format!("[aria-describedby=\"{hint_id}\"]");
    let turn_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let step = side_step_of(&key);
        if step == 0 {
            return;
        }
        event.prevent_default();
        hold_focus_outside_cards(&group_selector);
        turn(step as isize);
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
        let link = link_of.map(|link_of| link_of.call(post.clone()));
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
    let next_class = cn(&["text-muted-foreground", next_pressed]);
    let deck_class = cn(&[DECK, FOCUS_RING]);
    let described_by = hint_id.clone();
    rsx! {
        div {
            role: "group",
            "aria-roledescription": "carousel",
            "aria-label": "Posts",
            "aria-describedby": described_by,
            tabindex: "0",
            onkeydown: turn_with_keys,
            class: deck_class,
            ul { class: "relative h-[19.75rem] @max-xs:h-[21rem]",
                for place in places {
                    PostCard {
                        key: "{place.id}",
                        post: place.post,
                        position: place.position,
                        count,
                        placement: place.placement,
                        is_front: place.is_front,
                        is_placed: place.is_placed,
                        is_liked: place.is_liked,
                        is_saved: place.is_saved,
                        is_shared: place.is_shared,
                        shows_replies: place.shows_replies,
                        is_like_pressed: place.is_like_pressed,
                        can_share,
                        on_toggle_like: move |_| on_liked_change.call((place.id.to_string(), !place.is_liked)),
                        on_toggle_saved: move |_| on_saved_change.call((place.id.to_string(), !place.is_saved)),
                        on_toggle_replies: move |_| toggle_replies(place.id),
                        on_share: move |_| share(place.id, place.link.clone()),
                        on_swipe: turn,
                    }
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2 ps-1",
                span { class: "min-w-0 truncate",
                    if let Some(text) = note {
                        SampleNote { text }
                    }
                }
                if can_turn {
                    div { class: "flex items-center gap-1",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Previous post",
                            onclick: move |_| show_previous(),
                            class: "text-muted-foreground",
                            ChevronLeftIcon {}
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Next post",
                            onclick: move |_| show_next(),
                            class: next_class,
                            ChevronRightIcon {}
                        }
                    }
                }
            }
            span { id: hint_id, class: "sr-only", "Left and Right arrows turn the deck" }
            LiveRegion { message }
        }
    }
}

/// One bar of the sprint goals.
struct GoalBar {
    id: &'static str,
    height: &'static str,
    is_closed: bool,
}

const GOAL_BARS: [GoalBar; 7] = [
    GoalBar {
        id: "export",
        height: "54%",
        is_closed: true,
    },
    GoalBar {
        id: "search",
        height: "78%",
        is_closed: true,
    },
    GoalBar {
        id: "invites",
        height: "46%",
        is_closed: true,
    },
    GoalBar {
        id: "billing",
        height: "92%",
        is_closed: true,
    },
    GoalBar {
        id: "alerts",
        height: "64%",
        is_closed: true,
    },
    GoalBar {
        id: "roles",
        height: "84%",
        is_closed: true,
    },
    GoalBar {
        id: "audit",
        height: "38%",
        is_closed: false,
    },
];

const STREAK_WEEKS: [&str; 3] = ["Week 43", "Week 44", "Week 45"];

fn bar_class_of(is_closed: bool) -> String {
    let tone = bar_tone_of(is_closed);
    cn(&["w-4 rounded-sm", tone])
}

fn bar_tone_of(is_closed: bool) -> &'static str {
    if is_closed {
        return "bg-primary/75";
    }
    "bg-foreground/15"
}

/// The goals of a sprint as bars, the closed ones in the brand colour.
fn goals_visual() -> Element {
    rsx! {
        div { "aria-hidden": "true", class: "flex h-20 items-end gap-2",
            for bar in GOAL_BARS.iter() {
                span {
                    key: "{bar.id}",
                    style: "height:{bar.height}",
                    class: bar_class_of(bar.is_closed),
                }
            }
        }
    }
}

/// A small empty state: a mark, two lines of text and a button.
fn empty_state_visual() -> Element {
    rsx! {
        div {
            "aria-hidden": "true",
            class: "bg-card hairline-ring ring-border flex w-40 flex-col items-center gap-2 rounded-md p-3",
            span { class: "bg-foreground/10 size-6 rounded-full" }
            span { class: "bg-foreground/15 h-1.5 w-24 rounded-full" }
            span { class: "bg-foreground/10 h-1.5 w-16 rounded-full" }
            span { class: "bg-primary/75 mt-1 h-4 w-14 rounded-full" }
        }
    }
}

/// The build time before and after, as two bars.
fn build_visual() -> Element {
    rsx! {
        div {
            "aria-hidden": "true",
            class: "flex w-full max-w-[14rem] flex-col gap-2.5 text-xs tabular-nums",
            div { class: "flex items-center gap-2",
                span { class: "bg-foreground/15 h-3 flex-1 rounded-full" }
                span { class: "text-muted-foreground w-8", "4:00" }
            }
            div { class: "flex items-center gap-2",
                span { class: "flex-1",
                    span { class: "bg-primary/75 block h-3 w-[38%] rounded-full" }
                }
                span { class: "w-8 font-medium", "1:30" }
            }
        }
    }
}

/// Three weeks in a row, each ticked.
fn streak_visual() -> Element {
    rsx! {
        ul { "aria-hidden": "true", class: "flex flex-col gap-1.5 text-xs",
            for week in STREAK_WEEKS {
                li {
                    key: "{week}",
                    class: "bg-card hairline-ring ring-border flex items-center gap-2 rounded-full py-1 ps-1.5 pe-3",
                    span { class: "bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full",
                        CheckIcon { class: "size-3" }
                    }
                    "{week}"
                }
            }
        }
    }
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

/// Keeps `id` in the list, or takes it out.
fn with_id(ids: &mut Vec<String>, id: &str, is_included: bool) {
    ids.retain(|candidate| candidate != id);
    if is_included {
        ids.push(id.to_string());
    }
}

fn link_of(post: Post) -> String {
    format!("https://example.com/posts/{}", post.id)
}

/// A deck of team posts to like, reply to and swipe through. The
/// demonstration likes the front post and turns the deck.
#[component]
pub fn Card04() -> Element {
    let mut liked_ids = use_signal(Vec::<String>::new);
    let mut saved_ids = use_signal(Vec::<String>::new);
    let deck = use_post_deck_handle();
    let (pressed, press) = use_press::<PostDeckPress>();
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(1600.0, move || press.call(PostDeckPress::Like)),
            AutoplayStep::new(PRESS_LEAD, move || deck.toggle_like()),
            AutoplayStep::new(1400.0, move || press.call(PostDeckPress::Next)),
            AutoplayStep::new(PRESS_LEAD, move || deck.next()),
        ],
        AutoplayOptions::new().loop_after(800.0),
    );
    rsx! {
        div {
            class: "min-h-[22.25rem] w-full max-w-[21rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            PostDeck {
                posts: posts(),
                liked_ids: liked_ids(),
                saved_ids: saved_ids(),
                on_liked_change: move |(post_id, is_liked): (String, bool)| {
                    liked_ids.with_mut(|current| with_id(current, &post_id, is_liked));
                },
                on_saved_change: move |(post_id, is_saved): (String, bool)| {
                    saved_ids.with_mut(|current| with_id(current, &post_id, is_saved));
                },
                link_of: move |post: Post| link_of(post),
                handle: deck,
                pressed: pressed(),
                is_silent: demo.is_autoplaying(),
                note: "Sample posts",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
