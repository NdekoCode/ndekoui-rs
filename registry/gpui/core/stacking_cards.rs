use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::motion::{ScrollContainer, ScrollOffset, map_range, use_scroll_through};
use ndekoui_gpui::prelude::*;

/// From the first card at the top of the view to the last one at its bottom.
const SINK: ScrollOffset = ["start start", "end end"];

const SMALLEST_SCALE: f64 = 0.9;

const SCALE_STEP: f64 = 0.04;

const DIM_STEP: f64 = 0.12;

const DEEPEST_DIM: f64 = 0.48;

/// What a card knows of the pile it is in.
#[derive(Clone)]
struct StackingCardContext {
    index: usize,
    last_index: usize,
    progress: f64,
    peek: f64,
    frame_look: Look,
    is_still: bool,
}

impl StackingCardContext {
    /// How far the card has sunk under the ones that came after it.
    fn sink(&self, target: f64, from: f64) -> f32 {
        if self.is_still {
            return from as f32;
        }
        let steps = self.last_index.max(1) as f64;
        let start = self.index as f64 / steps;
        map_range(self.progress, [start, 1.0], [from, target]) as f32
    }

    fn scale(&self) -> f32 {
        let depth = (self.last_index - self.index) as f64;
        let steps = self.last_index.max(1) as f64;
        let even_step = (1.0 - SMALLEST_SCALE) / steps;
        let step = SCALE_STEP.min(even_step);
        self.sink(1.0 - depth * step, 1.0)
    }

    fn dim(&self) -> f32 {
        let depth = (self.last_index - self.index) as f64;
        let deepest = DEEPEST_DIM.min(depth * DIM_STEP);
        self.sink(deepest, 0.0)
    }
}

/// Its direct children are the cards, each one a `StackingCard`.
pub struct StackingCards {
    key: Key,
    look: Look,
    frame_look: Look,
    container_ref: Option<ScrollContainer>,
    peek: f64,
    children: Vec<AnyElement>,
}

component!(StackingCards);
ndekoui_gpui::default_new!(StackingCards);

impl StackingCards {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            frame_look: Look::new(),
            container_ref: None,
            peek: 16.0,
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

    pub fn container_ref(mut self, container_ref: ScrollContainer) -> Self {
        self.container_ref = Some(container_ref);
        self
    }

    pub fn peek(mut self, peek: f64) -> Self {
        self.peek = peek;
        self
    }
}

impl ParentElement for StackingCards {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StackingCards {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, self.container_ref);
        let through = use_scroll_through(window, cx, container, SINK);
        let progress = through.progress();
        let last_index = self.children.len().saturating_sub(1);
        let peek = self.peek;
        let frame_look = self.frame_look;
        let cards = self.children.into_iter().enumerate();
        let cards = cards.map(move |(index, card)| {
            let context = StackingCardContext {
                index,
                last_index,
                progress,
                peek,
                frame_look: frame_look.clone(),
                is_still,
            };
            provide(context, card)
        });
        div()
            .look(cn([Look::new().relative(), self.look]))
            .child(through.probe())
            .children(cards)
    }
}

fn frame_look(is_still: bool) -> Look {
    let look = Look::new().flex().items_center().justify_center();
    if is_still {
        return look.py_2();
    }
    look.sticky().top_0().h(vh(100.0))
}

pub struct StackingCard {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(StackingCard);
ndekoui_gpui::default_new!(StackingCard);

impl StackingCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for StackingCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StackingCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<StackingCardContext>(window, cx);
        let mut offset = context.index as f64 * context.peek;
        if context.is_still {
            offset = 0.0;
        }
        let card = Look::new()
            .relative()
            .top(px(offset as f32))
            .w_full()
            .overflow_hidden()
            .origin(0.5, 0.0)
            .scale(context.scale());
        let veil = Look::new()
            .absolute()
            .inset_0()
            .bg(theme().background)
            .opacity(context.dim())
            .pointer_events_none();
        let card = div()
            .look(cn([card, self.look]))
            .children(self.children)
            .child(div().look(veil));
        div()
            .look(cn([frame_look(context.is_still), context.frame_look]))
            .child(card)
    }
}
