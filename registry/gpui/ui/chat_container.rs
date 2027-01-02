#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Role, ScrollHandle, canvas, point};
use gpui_base::{Scrollbar, ScrollbarMode};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stick_to_bottom::{
    FrameTime, RunStep, ScrollBehaviour, ScrollElement, ScrollMetrics, ScrollRun, StickBehaviours,
    StickState,
};
use ndekoui_gpui::theme::theme;
use ndekoui_gpui::time::now_ms;

/// The bar floats over the thread, which keeps its whole width.
const TRACK_WIDTH: gpui::Pixels = px(10.0);

const THUMB_WIDTH: gpui::Pixels = px(6.0);

fn root() -> Look {
    Look::new().relative().flex().flex_col().min_h_0()
}

fn content() -> Look {
    Look::new().flex().flex_col().w_full()
}

fn scroll_anchor() -> Look {
    Look::new().h(px(1.0)).w_full().flex_shrink_0()
}

fn scroll_behaviour_of(should_reduce_motion: bool) -> ScrollBehaviour {
    if should_reduce_motion {
        return ScrollBehaviour::Instant;
    }
    ScrollBehaviour::SMOOTH
}

fn behaviours_of(should_reduce_motion: bool) -> StickBehaviours {
    let resize = scroll_behaviour_of(should_reduce_motion);
    StickBehaviours {
        initial: ScrollBehaviour::Instant,
        resize,
    }
}

/// The scroll box, with its position counted from the top as the machine of the core wants it.
#[derive(Clone)]
struct Scroller(ScrollHandle);

impl ScrollElement for Scroller {
    fn metrics(&self) -> ScrollMetrics {
        let offset = self.0.offset();
        let hidden_height = f64::from(self.0.max_offset().y);
        let client_height = f64::from(self.0.bounds().size.height);
        ScrollMetrics {
            scroll_top: f64::from(-offset.y),
            scroll_height: hidden_height + client_height,
            client_height,
        }
    }

    fn jump_to(&mut self, scroll_top: f64) -> f64 {
        let lowest = f64::from(self.0.max_offset().y);
        let reached = scroll_top.min(lowest).max(0.0);
        let offset = self.0.offset();
        let top = px(-reached as f32);
        self.0.set_offset(point(offset.x, top));
        self.metrics().scroll_top
    }
}

struct Follow {
    stick: StickState,
    runs: Vec<ScrollRun>,
    height: Option<f64>,
    scroll_top: f64,
    resize_difference: Option<f64>,
}

impl Follow {
    fn new() -> Self {
        Self {
            stick: StickState::new(true),
            runs: Vec::new(),
            height: None,
            scroll_top: 0.0,
            resize_difference: None,
        }
    }

    fn is_moving(&self) -> bool {
        let has_runs = !self.runs.is_empty();
        let is_resizing = self.resize_difference.is_some();
        has_runs || is_resizing
    }

    fn note_height(&mut self, behaviours: StickBehaviours, now: f64, scroller: &mut Scroller) {
        if let Some(difference) = self.resize_difference.take() {
            self.stick.forget_resize(difference);
        }
        let height = scroller.metrics().scroll_height;
        let is_same = self.height == Some(height);
        if is_same {
            return;
        }
        self.height = Some(height);
        let resize = self.stick.resize(height, behaviours, now, scroller);
        self.resize_difference = Some(resize.difference);
        self.runs.extend(resize.run);
    }

    fn note_position(&mut self, scroller: &mut Scroller) {
        let has_moved = scroller.metrics().scroll_top != self.scroll_top;
        if has_moved {
            let note = self.stick.note_scroll(scroller);
            self.stick.settle_scroll(note, false, scroller);
        }
    }

    fn play(&mut self, resize: ScrollBehaviour, now: f64, scroller: &mut Scroller) {
        let time = FrameTime {
            now,
            tick: now,
            is_selecting: false,
        };
        let runs = std::mem::take(&mut self.runs);
        for mut run in runs {
            let step = run.frame(&mut self.stick, time, resize, scroller);
            match step {
                RunStep::Next => self.runs.push(run),
                RunStep::Again(next) => self.runs.push(next),
                RunStep::Done(_) => self.stick.rest_after_run(),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct ChatContainerContext {
    at_bottom: Signal<bool>,
    near_bottom: Signal<bool>,
    escaped: Signal<bool>,
    follow: CopyValue<Follow>,
    behaviours: CopyValue<StickBehaviours>,
    scroller: CopyValue<Scroller>,
}

fn set_if_changed(signal: Signal<bool>, value: bool) {
    let is_same = *signal.peek() == value;
    if is_same {
        return;
    }
    signal.set(value);
}

impl ChatContainerContext {
    pub fn is_at_bottom(&self) -> bool {
        self.at_bottom.get()
    }

    pub fn is_near_bottom(&self) -> bool {
        self.near_bottom.get()
    }

    pub fn escaped_from_lock(&self) -> bool {
        self.escaped.get()
    }

    pub fn scroll_to_bottom(&self) {
        self.scroll_to_bottom_with(ScrollBehaviour::SMOOTH);
    }

    pub fn scroll_to_bottom_with(&self, behaviour: ScrollBehaviour) {
        let scroller = self.scroller.get();
        let now = now_ms();
        self.follow.with_mut(|follow| {
            let run = follow.stick.scroll_to_bottom(behaviour, now, &scroller);
            follow.runs.extend(run);
        });
        self.at_bottom.set(true);
    }

    pub fn stop_scroll(&self) {
        self.follow.with_mut(|follow| follow.stick.stop_scroll());
        self.show();
    }

    /// `delta_y` counts down the page, so it is negative when the reader goes back up.
    fn wheel(&self, delta_y: f64) {
        let scroller = self.scroller.get();
        self.follow
            .with_mut(|follow| follow.stick.wheel(delta_y, &scroller));
        self.show();
    }

    /// Follows what the last layout measured. Returns true while a move is still to be drawn.
    fn draw_frame(&self) -> bool {
        let mut scroller = self.scroller.get();
        let behaviours = self.behaviours.get();
        let now = now_ms();
        let is_moving = self.follow.with_mut(|follow| {
            follow.note_height(behaviours, now, &mut scroller);
            follow.note_position(&mut scroller);
            follow.play(behaviours.resize, now, &mut scroller);
            follow.scroll_top = scroller.metrics().scroll_top;
            follow.is_moving()
        });
        self.show();
        is_moving
    }

    fn show(&self) {
        let follow = self.follow.peek();
        let at_bottom = follow.stick.is_at_bottom();
        let near_bottom = follow.stick.is_near_bottom();
        let escaped = follow.stick.escaped_from_lock();
        drop(follow);
        set_if_changed(self.at_bottom, at_bottom);
        set_if_changed(self.near_bottom, near_bottom);
        set_if_changed(self.escaped, escaped);
    }
}

pub struct ChatContainerRoot {
    key: Key,
    look: Look,
    context_ref: Option<Signal<Option<ChatContainerContext>>>,
    children: Vec<AnyElement>,
}

component!(ChatContainerRoot);
ndekoui_gpui::default_new!(ChatContainerRoot);

impl ChatContainerRoot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            context_ref: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn context_ref(
        mut self,
        context_ref: Option<Signal<Option<ChatContainerContext>>>,
    ) -> Self {
        self.context_ref = context_ref;
        self
    }
}

impl ParentElement for ChatContainerRoot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatContainerRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let behaviours = behaviours_of(should_reduce_motion);
        let context = ChatContainerContext {
            at_bottom: use_signal(window, cx, || true),
            near_bottom: use_signal(window, cx, || false),
            escaped: use_signal(window, cx, || false),
            follow: use_hook(window, cx, || CopyValue::new(Follow::new())),
            behaviours: use_hook(window, cx, || CopyValue::new(behaviours)),
            scroller: use_hook(window, cx, || CopyValue::new(Scroller(ScrollHandle::new()))),
        };
        context.behaviours.set(behaviours);
        let context_ref = self.context_ref;
        use_effect(window, cx, move || {
            let Some(context_ref) = context_ref else {
                return;
            };
            let is_same = *context_ref.peek() == Some(context);
            if !is_same {
                context_ref.set(Some(context));
            }
        });
        let log = div()
            .id("log")
            .role(Role::Log)
            .look(cn([root(), self.look]))
            .children(self.children);
        provide(context, log)
    }
}

pub struct ChatContainerContent {
    key: Key,
    look: Look,
    scroll_look: Look,
    children: Vec<AnyElement>,
}

component!(ChatContainerContent);
ndekoui_gpui::default_new!(ChatContainerContent);

impl ChatContainerContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            scroll_look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn scroll_look(mut self, scroll_look: Look) -> Self {
        self.scroll_look = scroll_look;
        self
    }
}

impl ParentElement for ChatContainerContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatContainerContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_chat_container(window, cx);
        let handle = context.scroller.get().0;
        let thumb = theme().foreground.opacity(0.2);
        let scrollbar = Scrollbar::vertical(&handle)
            .mode(ScrollbarMode::Always)
            .styles(move |styles| {
                styles
                    .track(|track| track.width(TRACK_WIDTH))
                    .thumb(move |bar| bar.bg(thumb).width(THUMB_WIDTH).radius(THUMB_WIDTH))
            });
        let follower = canvas(
            move |_, window, _| {
                let is_moving = context.draw_frame();
                if is_moving {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0();
        let scroll_look = Look::new().size_full();
        let scroll = div()
            .id("scroll")
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |event, window, _| {
                let line_height = window.line_height();
                let delta = event.delta.pixel_delta(line_height);
                context.wheel(f64::from(-delta.y));
            })
            .look(cn([scroll_look, self.scroll_look]))
            .child(
                div()
                    .look(cn([content(), self.look]))
                    .children(self.children),
            );
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(scroll)
            .child(div().absolute().inset_0().child(scrollbar))
            .child(follower)
    }
}

pub struct ChatContainerScrollAnchor {
    key: Key,
    look: Look,
}

component!(ChatContainerScrollAnchor);
ndekoui_gpui::default_new!(ChatContainerScrollAnchor);

impl ChatContainerScrollAnchor {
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

impl RenderOnce for ChatContainerScrollAnchor {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().look(cn([scroll_anchor(), self.look]))
    }
}

#[track_caller]
pub fn use_chat_container(window: &mut Window, cx: &mut App) -> ChatContainerContext {
    use_context::<ChatContainerContext>(window, cx)
}
