use gpui::Role;
use ndekoui_gpui::frames::{BoxProbe, use_box, use_page_scroll};
use ndekoui_gpui::motion::{Carry, ScrollContainer, use_scroll_container, use_scroll_through};
use ndekoui_gpui::prelude::*;

const FOCUS_INSET: f64 = 24.0;

fn frame_look() -> Look {
    Look::new()
        .sticky()
        .top_0()
        .flex()
        .h(vh(100.0))
        .flex_col()
        .justify_center()
        .gap_6()
}

/// Without motion the frame no longer sticks: the cards scroll sideways in an ordinary box.
fn still_frame_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .justify_center()
        .gap_6()
        .py_8()
}

fn progress_bar(progress: f64) -> impl IntoElement {
    let filled = Look::new()
        .h_full()
        .bg(theme().primary)
        .origin(0.0, 0.5)
        .scale_x(progress as f32);
    div()
        .mx_6()
        .h_0p5()
        .overflow_hidden()
        .rounded_full()
        .bg(theme().foreground.opacity(0.1))
        .child(div().look(filled))
}

#[derive(Clone, Copy)]
struct Slide {
    container: ScrollContainer,
    root: BoxProbe,
    viewport: BoxProbe,
    travel: f64,
    distance: f64,
}

impl Slide {
    /// Scrolls the page until the card that took the focus is in sight.
    fn reveal(self, card: BoxProbe) {
        let (Some(root), Some(frame), Some(card)) =
            (self.root.get(), self.viewport.get(), card.get())
        else {
            return;
        };
        let starts_before = card.left() < frame.left();
        let ends_after = card.right() > frame.right();
        let is_fully_visible = !starts_before && !ends_after;
        if is_fully_visible || self.distance == 0.0 {
            return;
        }
        let shift = f64::from(card.left() - frame.left()) - FOCUS_INSET;
        let wanted_travel = (self.travel + shift).clamp(0.0, self.distance);
        let sight = self.container.handle().bounds();
        let scroll_range = f64::from(root.size.height - sight.size.height);
        let pace = scroll_range / self.distance;
        let missing = (wanted_travel - self.travel) * pace;
        let top = self.container.scroll_top() + missing;
        self.container.scroll_to_top(top);
    }
}

pub struct HorizontalScroll {
    key: Key,
    look: Look,
    frame_look: Look,
    track_look: Look,
    container_ref: Option<ScrollContainer>,
    show_progress: bool,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

component!(HorizontalScroll);
ndekoui_gpui::default_new!(HorizontalScroll);

impl HorizontalScroll {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            frame_look: Look::new(),
            track_look: Look::new(),
            container_ref: None,
            show_progress: false,
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn frame_look(mut self, frame_look: Look) -> Self {
        self.frame_look = frame_look;
        self
    }

    pub fn track_look(mut self, track_look: Look) -> Self {
        self.track_look = track_look;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }

    pub fn show_progress(mut self, show_progress: bool) -> Self {
        self.show_progress = show_progress;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl ParentElement for HorizontalScroll {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HorizontalScroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, self.container_ref);
        let sideways = use_scroll_container(window, cx);
        let through = use_scroll_through(window, cx, container, ["start start", "end end"]);
        let root = use_box(window, cx);
        let viewport = use_box(window, cx);
        let track = use_box(window, cx);
        let mut distance = 0.0;
        if let (Some(track), Some(viewport)) = (track.get(), viewport.get()) {
            let overflow = f64::from(track.size.width - viewport.size.width);
            distance = overflow.max(0.0);
        }
        let mut progress = through.progress();
        let mut travel = progress * distance;
        if should_reduce_motion {
            progress = sideways.x_progress();
            travel = 0.0;
        }
        let slide = Slide {
            container,
            root,
            viewport,
            travel,
            distance,
        };
        let mut cards = Vec::new();
        for (index, child) in self.children.into_iter().enumerate() {
            let card = Card {
                key: Key::here().named(index),
                slide: (!should_reduce_motion).then_some(slide),
                child,
            };
            cards.push(card);
        }
        let track_look = Look::new().relative().flex().flex_none().gap_4().px_6();
        let place = Look::new().left(px(-travel as f32));
        let cards = div()
            .look(cn([track_look, self.track_look, place]))
            .children(cards)
            .child(track.probe());
        let window_look = Look::new().relative().flex();
        let mut sight = div().id("viewport");
        if should_reduce_motion {
            sight = sight.overflow_x_scroll().track_scroll(&sideways.handle());
        } else {
            sight = sight.overflow_hidden();
        }
        let sight = sight.look(window_look).child(cards).child(viewport.probe());
        let mut own_frame = cn([frame_look(), self.frame_look.clone()]);
        if should_reduce_motion {
            let free_height = Look::new().h_auto();
            own_frame = cn([still_frame_look(), self.frame_look, free_height]);
        }
        let bar = self.show_progress.then(|| progress_bar(progress));
        let frame = div().look(own_frame).child(sight).children(bar);
        let spacer = div().h(px(distance as f32));
        let look = Look::new().relative();
        div()
            .id("section")
            .role(Role::Region)
            .when_some(self.aria_label, |section, label| section.aria_label(label))
            .look(cn([look, self.look]))
            .child(frame)
            .when(!should_reduce_motion, |section| section.child(spacer))
            .child(root.probe())
            .carried(through)
    }
}

/// A child of the track, which comes in sight when something in it takes the focus.
struct Card {
    key: Key,
    slide: Option<Slide>,
    child: AnyElement,
}

component!(Card);

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let place = use_box(window, cx);
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let had_focus = use_hook(window, cx, || CopyValue::new(false));
        let has_focus = focus.contains_focused(window, cx);
        let has_just_focused = has_focus && !had_focus.get();
        had_focus.set(has_focus);
        if let Some(slide) = self.slide.filter(|_| has_just_focused) {
            window.defer(cx, move |_, _| slide.reveal(place));
        }
        div()
            .relative()
            .flex()
            .flex_none()
            .track_focus(&focus)
            .child(self.child)
            .child(place.probe())
    }
}
