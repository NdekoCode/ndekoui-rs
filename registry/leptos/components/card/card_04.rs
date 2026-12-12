use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{
    BookmarkIcon, CheckIcon, ChevronLeftIcon, ChevronRightIcon, HeartIcon, MessageCircleIcon,
    ShareIcon,
};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::deck::{Deck, depth_of, use_deck};
use super::parts::keys::{hold_focus_outside_cards, is_on_control, side_step_of};
use super::parts::people::{AMARA, INGRID, JONAS, MEI, Person, RAFAEL};
use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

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
    pub visual: fn() -> AnyView,
    /// Likes from everyone else: the viewer's own like is added on top.
    pub like_count: u32,
    pub replies: Vec<PostReply>,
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

const SWIPE_PX: i32 = 72;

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

const DRAGGING: &str = "data-dragging";

const DRAG_X: &str = "--drag-x";

const DRAG_TILT: &str = "--drag-tilt";

#[derive(Clone, Copy)]
struct DeckActions {
    show_next: Callback<()>,
    toggle_like: Callback<()>,
}

/// Turns the deck or likes from outside, for a demonstration or a shortcut
/// of the page.
#[derive(Clone, Copy)]
pub struct PostDeckHandle {
    actions: StoredValue<Option<DeckActions>>,
}

impl Default for PostDeckHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl PostDeckHandle {
    /// The front post leaves to the back.
    pub fn next(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.show_next.run(());
    }

    /// Likes the front post, or takes the like back.
    pub fn toggle_like(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.toggle_like.run(());
    }
}

/// A drag that holds the front card.
#[derive(Clone, Copy)]
struct Drag {
    pointer_id: i32,
    start_x: i32,
}

/// The drag of a finger is added to the place of the card through two
/// custom properties, so no render runs while it moves.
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

fn announcement_of(posts: &[Post], front: usize) -> String {
    let count = posts.len();
    let Some(post) = posts.get(front) else {
        return String::new();
    };
    let position = front + 1;
    format!(
        "Post {position} of {count}, by {}: {}",
        post.author.name, post.text
    )
}

/// The card a pointer event reached.
fn card_of(event: &ev::PointerEvent) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

/// The drag `event` belongs to, if the card is held by that pointer.
fn held_by(drag: Option<Drag>, event: &ev::PointerEvent) -> Option<Drag> {
    let held = drag?;
    if held.pointer_id != event.pointer_id() {
        return None;
    }
    Some(held)
}

/// Puts the card back where the deck holds it.
fn let_go(card: &HtmlElement) {
    let _ = card.remove_attribute(DRAGGING);
    let style = card.style();
    let _ = style.remove_property(DRAG_X);
    let _ = style.remove_property(DRAG_TILT);
}

/// The replies of a post, or a line saying there are none.
#[component]
fn Replies(replies: Vec<PostReply>) -> impl IntoView {
    if replies.is_empty() {
        return view! { <p class="text-muted-foreground text-xs">"No replies yet"</p> }.into_any();
    }
    let items = replies
        .into_iter()
        .map(|reply| {
            view! {
                <li class="flex items-start gap-2 text-xs">
                    <Avatar seed=reply.author.to_string() class="size-5" />
                    <p class="min-w-0 leading-5">
                        <span class="font-medium">{reply.author}</span>
                        " "
                        <span class="text-muted-foreground">{reply.text}</span>
                    </p>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="flex w-full flex-col gap-2.5 self-start">{items}</ul> }.into_any()
}

fn panel_of(shows_replies: bool, replies: Vec<PostReply>, visual: fn() -> AnyView) -> AnyView {
    if shows_replies {
        return view! { <Replies replies=replies /> }.into_any();
    }
    visual()
}

/// The inner panel of a card: the replies or the visual, one fading into
/// the other.
#[component]
fn CardPanel(
    shows_replies: bool,
    replies: Vec<PostReply>,
    visual: fn() -> AnyView,
    presence: PresenceRow,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let content = panel_of(shows_replies, replies, visual);
    view! {
        <div class=PANEL style=move || presence.style() node_ref=presence.node()>
            {content}
        </div>
    }
}

/// One post of the deck, placed by its depth. The front card follows a
/// finger sideways, and a long enough drag turns the deck.
#[component]
fn PostCard(
    post: Post,
    index: usize,
    count: usize,
    deck: Deck,
    is_liked: Signal<bool>,
    is_saved: Signal<bool>,
    is_shared: Signal<bool>,
    shows_replies: Signal<bool>,
    is_like_down: Signal<bool>,
    can_share: bool,
    on_toggle_like: Callback<()>,
    on_toggle_saved: Callback<()>,
    on_toggle_replies: Callback<()>,
    on_share: Callback<()>,
    on_swipe: Callback<isize>,
) -> impl IntoView {
    let drag = StoredValue::new(None::<Drag>);
    let can_turn = count > 1;
    let position = index + 1;
    let like_count = post.like_count;
    let depth = move || depth_of(index, deck.front(), count);
    let is_out = move || deck.out() == Some(index);
    let is_front = move || depth() == 0;
    let answers_drag = move || is_front() && can_turn;
    let placement = move || placement_of(depth(), is_out(), count);
    let classes = move || {
        let is_placed = is_out() && deck.is_returning();
        let travel = travel_of(is_placed);
        let front = front_of(answers_drag());
        cn(&[CARD, travel, front])
    };
    let is_behind = move || !is_front();
    let hidden = move || is_behind().to_string();
    let likes = Signal::derive(move || likes_of(like_count, is_liked.get()));
    let likes_value = Signal::derive(move || f64::from(likes.get()));
    let like_label = move || {
        let count = likes.get();
        let word = like_word_of(count);
        format!("Like, {count} {word}")
    };
    let liked_text = move || is_liked.get().to_string();
    let liked_key = Signal::derive(liked_text);
    let like_class = Signal::derive(move || {
        let is_like_pressed = is_front() && is_like_down.get();
        let pressed = pressed_quiet_of(is_like_pressed);
        cn(&[ACTION, pressed])
    });
    let reply_count = post.replies.len();
    let reply_word = reply_word_of(reply_count);
    let reply_label = format!("{reply_count} {reply_word}");
    let expanded_text = move || shows_replies.get().to_string();
    let share_label = Signal::derive(move || share_label_of(is_shared.get()).to_string());
    let saved_text = move || is_saved.get().to_string();
    let saved_key = Signal::derive(saved_text);
    let panels = use_swap(shows_replies, |shows: &bool| *shows);
    let replies = post.replies;
    let visual = post.visual;
    let grab = move |event: ev::PointerEvent| {
        let is_main_button = event.button() == 0;
        let starts_on_card = !is_on_control(event.target());
        let can_drag = answers_drag();
        let can_grab = can_drag && is_main_button && starts_on_card;
        if !can_grab {
            return;
        }
        let Some(card) = card_of(&event) else {
            return;
        };
        let pointer_id = event.pointer_id();
        let start_x = event.client_x();
        drag.set_value(Some(Drag {
            pointer_id,
            start_x,
        }));
        let _ = card.set_pointer_capture(pointer_id);
        let _ = card.set_attribute(DRAGGING, "true");
    };
    let follow = move |event: ev::PointerEvent| {
        let Some(held) = held_by(drag.get_value(), &event) else {
            return;
        };
        let Some(card) = card_of(&event) else {
            return;
        };
        let offset = event.client_x() - held.start_x;
        let tilt = f64::from(offset) * TILT_PER_PX;
        let shift = format!("{offset}px");
        let turn = format!("{tilt}deg");
        let style = card.style();
        let _ = style.set_property(DRAG_X, &shift);
        let _ = style.set_property(DRAG_TILT, &turn);
    };
    let release = move |event: ev::PointerEvent| {
        let Some(held) = held_by(drag.get_value(), &event) else {
            return;
        };
        drag.set_value(None);
        let offset = event.client_x() - held.start_x;
        if let Some(card) = card_of(&event) {
            let_go(&card);
        }
        if offset <= -SWIPE_PX {
            on_swipe.run(1);
            return;
        }
        if offset >= SWIPE_PX {
            on_swipe.run(-1);
        }
    };
    // A drag the browser takes back, to scroll the page for instance,
    // turns nothing.
    let cancel = move |event: ev::PointerEvent| {
        let held = held_by(drag.get_value(), &event);
        if held.is_none() {
            return;
        }
        drag.set_value(None);
        if let Some(card) = card_of(&event) {
            let_go(&card);
        }
    };
    let like_click = Callback::new(move |_: ev::MouseEvent| on_toggle_like.run(()));
    let replies_click = Callback::new(move |_: ev::MouseEvent| on_toggle_replies.run(()));
    let share_click = Callback::new(move |_: ev::MouseEvent| on_share.run(()));
    let saved_click = Callback::new(move |_: ev::MouseEvent| on_toggle_saved.run(()));
    view! {
        <li
            style=placement
            inert=is_behind
            aria-hidden=hidden
            on:pointerdown=grab
            on:pointermove=follow
            on:pointerup=release
            on:pointercancel=cancel
            class=classes
        >
            <div class="flex items-center gap-2.5">
                <Avatar seed=post.author.name.to_string() />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{post.author.name}</p>
                    <p class="text-muted-foreground truncate text-xs">
                        {post.author.role} " · " {post.age}
                    </p>
                </div>
                <p class="text-muted-foreground text-xs tabular-nums">{position} "/" {count}</p>
            </div>
            <div class="bg-foreground/[0.04] relative flex h-32 items-center justify-center overflow-hidden rounded-md p-3">
                <For each=move || panels.rows() key=|row| row.key let:row>
                    <CardPanel
                        shows_replies=row.item
                        replies=replies.clone()
                        visual=visual
                        presence=row.presence
                    />
                </For>
            </div>
            <p class="line-clamp-2 h-10 text-[13px] leading-5 @max-xs:line-clamp-3 @max-xs:h-[3.75rem]">
                {post.text}
            </p>
            <div class="flex items-center gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-pressed=liked_text
                    attr:aria-label=like_label
                    on_click=like_click
                    class=like_class
                >
                    <Swap swap_key=liked_key>
                        <Show when=move || is_liked.get()>
                            <HeartIcon fill="currentColor" class="text-primary-ink" />
                        </Show>
                        <Show when=move || !is_liked.get()>
                            <HeartIcon />
                        </Show>
                    </Swap>
                    <MotionNumber value=likes_value />
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-expanded=expanded_text
                    attr:aria-label=reply_label
                    on_click=replies_click
                    class=ACTION
                >
                    <MessageCircleIcon />
                    {reply_count}
                </Button>
                <Show when=move || can_share>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=share_label
                        on_click=share_click
                        class="text-muted-foreground"
                    >
                        <Swap swap_key=share_label>
                            <Show when=move || is_shared.get()>
                                <CheckIcon class="text-success-foreground" />
                            </Show>
                            <Show when=move || !is_shared.get()>
                                <ShareIcon />
                            </Show>
                        </Swap>
                    </Button>
                </Show>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-pressed=saved_text
                    attr:aria-label="Bookmark"
                    on_click=saved_click
                    class="text-muted-foreground ms-auto -me-1"
                >
                    <Swap swap_key=saved_key>
                        <Show when=move || is_saved.get()>
                            <BookmarkIcon fill="currentColor" class="text-foreground" />
                        </Show>
                        <Show when=move || !is_saved.get()>
                            <BookmarkIcon />
                        </Show>
                    </Swap>
                </Button>
            </div>
        </li>
    }
}

/// A deck of posts: the front one sits lowest and largest, the next two
/// peek above it. A drag, an arrow key or Next turns the deck; each card
/// likes, opens its replies, copies its link and bookmarks.
#[component]
fn PostDeck(
    posts: Vec<Post>,
    #[prop(into)] liked_ids: Signal<Vec<String>>,
    #[prop(into)] saved_ids: Signal<Vec<String>>,
    on_liked_change: Callback<(String, bool)>,
    on_saved_change: Callback<(String, bool)>,
    /// The link Share copies. The mark turns into a check once the
    /// clipboard takes it. Without it, no share control is drawn.
    #[prop(optional)]
    link_of: Option<fn(&Post) -> String>,
    /// Turns the deck or likes from outside.
    #[prop(optional)]
    handle: Option<PostDeckHandle>,
    /// Shows Like or Next held down, for a demonstration that presses it.
    #[prop(into, optional)]
    pressed: Signal<Option<PostDeckPress>>,
    /// Keeps the live region quiet while a demonstration turns the deck.
    #[prop(into, optional)]
    is_silent: Signal<bool>,
    /// Says the posts are made up. Leave it out for real posts.
    #[prop(into, optional)]
    note: Option<String>,
) -> impl IntoView {
    let hint_id = use_id();
    let count = posts.len();
    let deck = use_deck(count, LEAVE_MS);
    let replies_post_id = RwSignal::new(None::<&'static str>);
    let shared_post_id = RwSignal::new(None::<&'static str>);
    let timeouts = use_timeouts();
    let can_turn = count > 1;
    let can_share = link_of.is_some();
    let all = StoredValue::new(posts);
    let show_next = move || {
        replies_post_id.set(None);
        deck.next();
    };
    let show_previous = move || {
        replies_post_id.set(None);
        deck.previous();
    };
    let turn = Callback::new(move |step: isize| {
        if step == 1 {
            show_next();
            return;
        }
        show_previous();
    });
    let toggle_like = move |post_id: &'static str| {
        let is_liked = liked_ids.with_untracked(|ids| is_in(ids, post_id));
        on_liked_change.run((post_id.to_string(), !is_liked));
    };
    let toggle_saved = move |post_id: &'static str| {
        let is_saved = saved_ids.with_untracked(|ids| is_in(ids, post_id));
        on_saved_change.run((post_id.to_string(), !is_saved));
    };
    let toggle_replies = move |post_id: &'static str| {
        let is_open = replies_post_id.get_untracked() == Some(post_id);
        if is_open {
            replies_post_id.set(None);
            return;
        }
        replies_post_id.set(Some(post_id));
    };
    let share = move |post_id: &'static str, link: String| {
        spawn_local(async move {
            let is_copied = write_text(&link).await;
            if !is_copied {
                return;
            }
            timeouts.clear_all();
            shared_post_id.set(Some(post_id));
            timeouts.schedule(move || shared_post_id.set(None), SHARED_FOR_MS);
        });
    };
    let toggle_front_like = Callback::new(move |_: ()| {
        let front = all.with_value(|posts| posts.get(deck.front()).map(|post| post.id));
        if let Some(post_id) = front {
            toggle_like(post_id);
        }
    });
    if let Some(handle) = handle {
        let actions = DeckActions {
            show_next: Callback::new(move |_: ()| show_next()),
            toggle_like: toggle_front_like,
        };
        handle.actions.set_value(Some(actions));
    }
    if count == 0 {
        return view! { <p class=EMPTY>"No posts yet"</p> }.into_any();
    }
    let turn_with_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let step = side_step_of(&key);
        if step == 0 {
            return;
        }
        event.prevent_default();
        let current = event.current_target();
        let group = current.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        if let Some(group) = group {
            hold_focus_outside_cards(&group);
        }
        turn.run(step as isize);
    };
    let announcement = Signal::derive(move || {
        let front = deck.front();
        let message = all.with_value(|posts| announcement_of(posts, front));
        let silent = is_silent.get();
        spoken_unless(silent, &message).to_string()
    });
    let is_like_down = Signal::derive(move || pressed.get() == Some(PostDeckPress::Like));
    let cards = all
        .get_value()
        .into_iter()
        .enumerate()
        .map(|(index, post)| {
            let post_id = post.id;
            let is_liked = Signal::derive(move || liked_ids.with(|ids| is_in(ids, post_id)));
            let is_saved = Signal::derive(move || saved_ids.with(|ids| is_in(ids, post_id)));
            let is_shared = Signal::derive(move || shared_post_id.get() == Some(post_id));
            let shows_replies = Signal::derive(move || replies_post_id.get() == Some(post_id));
            let link = link_of.map(|link_of| link_of(&post));
            let on_toggle_like = Callback::new(move |_: ()| toggle_like(post_id));
            let on_toggle_saved = Callback::new(move |_: ()| toggle_saved(post_id));
            let on_toggle_replies = Callback::new(move |_: ()| toggle_replies(post_id));
            let on_share = Callback::new(move |_: ()| {
                let Some(link) = link.clone() else {
                    return;
                };
                share(post_id, link);
            });
            view! {
                <PostCard
                    post=post
                    index=index
                    count=count
                    deck=deck
                    is_liked=is_liked
                    is_saved=is_saved
                    is_shared=is_shared
                    shows_replies=shows_replies
                    is_like_down=is_like_down
                    can_share=can_share
                    on_toggle_like=on_toggle_like
                    on_toggle_saved=on_toggle_saved
                    on_toggle_replies=on_toggle_replies
                    on_share=on_share
                    on_swipe=turn
                />
            }
        })
        .collect_view();
    let previous = Callback::new(move |_: ev::MouseEvent| show_previous());
    let next = Callback::new(move |_: ev::MouseEvent| show_next());
    let next_class = Signal::derive(move || {
        let is_next_down = pressed.get() == Some(PostDeckPress::Next);
        let pressed_class = pressed_quiet_of(is_next_down);
        cn(&["text-muted-foreground", pressed_class])
    });
    let deck_class = cn(&[DECK, FOCUS_RING]);
    let described_by = hint_id.clone();
    view! {
        <div
            role="group"
            aria-roledescription="carousel"
            aria-label="Posts"
            aria-describedby=described_by
            tabindex="0"
            on:keydown=turn_with_keys
            class=deck_class
        >
            <ul class="relative h-[19.75rem] @max-xs:h-[21rem]">{cards}</ul>
            <div class="flex h-7 items-center justify-between gap-2 ps-1">
                <span class="min-w-0 truncate">
                    {note.map(|text| view! { <SampleNote text=text /> })}
                </span>
                <Show when=move || can_turn>
                    <div class="flex items-center gap-1">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Previous post"
                            on_click=previous
                            class="text-muted-foreground"
                        >
                            <ChevronLeftIcon />
                        </Button>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label="Next post"
                            on_click=next
                            class=next_class
                        >
                            <ChevronRightIcon />
                        </Button>
                    </div>
                </Show>
            </div>
            <span id=hint_id class="sr-only">
                "Left and Right arrows turn the deck"
            </span>
            <LiveRegion message=announcement />
        </div>
    }
    .into_any()
}

/// One bar of the sprint goals.
struct GoalBar {
    height: &'static str,
    is_closed: bool,
}

const GOAL_BARS: [GoalBar; 7] = [
    GoalBar {
        height: "54%",
        is_closed: true,
    },
    GoalBar {
        height: "78%",
        is_closed: true,
    },
    GoalBar {
        height: "46%",
        is_closed: true,
    },
    GoalBar {
        height: "92%",
        is_closed: true,
    },
    GoalBar {
        height: "64%",
        is_closed: true,
    },
    GoalBar {
        height: "84%",
        is_closed: true,
    },
    GoalBar {
        height: "38%",
        is_closed: false,
    },
];

const STREAK_WEEKS: [&str; 3] = ["Week 43", "Week 44", "Week 45"];

fn bar_tone_of(is_closed: bool) -> &'static str {
    if is_closed {
        return "bg-primary/75";
    }
    "bg-foreground/15"
}

/// The goals of a sprint as bars, the closed ones in the brand colour.
fn goals_visual() -> AnyView {
    let bars = GOAL_BARS
        .iter()
        .map(|bar| {
            let tone = bar_tone_of(bar.is_closed);
            let classes = cn(&["w-4 rounded-sm", tone]);
            let style = format!("height:{}", bar.height);
            view! { <span style=style class=classes></span> }
        })
        .collect_view();
    view! {
        <div aria-hidden="true" class="flex h-20 items-end gap-2">
            {bars}
        </div>
    }
    .into_any()
}

/// A small empty state: a mark, two lines of text and a button.
fn empty_state_visual() -> AnyView {
    view! {
        <div
            aria-hidden="true"
            class="bg-card hairline-ring ring-border flex w-40 flex-col items-center gap-2 rounded-md p-3"
        >
            <span class="bg-foreground/10 size-6 rounded-full"></span>
            <span class="bg-foreground/15 h-1.5 w-24 rounded-full"></span>
            <span class="bg-foreground/10 h-1.5 w-16 rounded-full"></span>
            <span class="bg-primary/75 mt-1 h-4 w-14 rounded-full"></span>
        </div>
    }
    .into_any()
}

/// The build time before and after, as two bars.
fn build_visual() -> AnyView {
    view! {
        <div aria-hidden="true" class="flex w-full max-w-[14rem] flex-col gap-2.5 text-xs tabular-nums">
            <div class="flex items-center gap-2">
                <span class="bg-foreground/15 h-3 flex-1 rounded-full"></span>
                <span class="text-muted-foreground w-8">"4:00"</span>
            </div>
            <div class="flex items-center gap-2">
                <span class="flex-1">
                    <span class="bg-primary/75 block h-3 w-[38%] rounded-full"></span>
                </span>
                <span class="w-8 font-medium">"1:30"</span>
            </div>
        </div>
    }
    .into_any()
}

/// Three weeks in a row, each ticked.
fn streak_visual() -> AnyView {
    let weeks = STREAK_WEEKS
        .iter()
        .map(|week| {
            view! {
                <li class="bg-card hairline-ring ring-border flex items-center gap-2 rounded-full py-1 ps-1.5 pe-3">
                    <span class="bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full">
                        <CheckIcon class="size-3" />
                    </span>
                    {*week}
                </li>
            }
        })
        .collect_view();
    view! {
        <ul aria-hidden="true" class="flex flex-col gap-1.5 text-xs">
            {weeks}
        </ul>
    }
    .into_any()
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

fn link_of(post: &Post) -> String {
    format!("https://example.com/posts/{}", post.id)
}

/// A deck of team posts to like, reply to and swipe through. The
/// demonstration likes the front post and turns the deck.
#[component]
pub fn Card04() -> impl IntoView {
    let liked_ids = RwSignal::new(Vec::<String>::new());
    let saved_ids = RwSignal::new(Vec::<String>::new());
    let deck = PostDeckHandle::default();
    let (pressed, press) = use_press::<PostDeckPress>();
    let change_liked = Callback::new(move |(post_id, is_liked): (String, bool)| {
        liked_ids.update(|current| with_id(current, &post_id, is_liked));
    });
    let change_saved = Callback::new(move |(post_id, is_saved): (String, bool)| {
        saved_ids.update(|current| with_id(current, &post_id, is_saved));
    });
    let steps = vec![
        AutoplayStep::new(1600.0, move || press.run(PostDeckPress::Like)),
        AutoplayStep::new(PRESS_LEAD, move || deck.toggle_like()),
        AutoplayStep::new(1400.0, move || press.run(PostDeckPress::Next)),
        AutoplayStep::new(PRESS_LEAD, move || deck.next()),
    ];
    let options = AutoplayOptions::new().loop_after(800.0);
    let demo = use_card_demo(steps, options);
    view! {
        <div node_ref=demo.node_ref class="min-h-[22.25rem] w-full max-w-[21rem]">
            <PostDeck
                posts=posts()
                liked_ids=liked_ids
                saved_ids=saved_ids
                on_liked_change=change_liked
                on_saved_change=change_saved
                link_of=link_of
                handle=deck
                pressed=pressed
                is_silent=demo.is_autoplaying
                note="Sample posts"
            />
        </div>
    }
}
