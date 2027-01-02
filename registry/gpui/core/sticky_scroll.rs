use gpui::{Bounds, Pixels, Point, Role};
use ndekoui_gpui::attributes;
use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::frames::{use_box, use_page_scroll};
use ndekoui_gpui::motion::ScrollContainer;
use ndekoui_gpui::prelude::*;

const STEP_GROUP: &str = "step";

const ACTIVE: &str = "state=active";

/// `@xl`: from here the pictures stand beside the steps.
const WIDE: Pixels = px(576.0);

pub struct StickyScrollStep {
    pub title: AnyElement,
    pub description: AnyElement,
    pub media: AnyElement,
}

#[allow(dead_code, reason = "an app puts its panel on one side or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StickyScrollSide {
    Start,
    #[default]
    End,
}

fn step_look() -> Look {
    Look::new()
        .flex()
        .min_h(vh(70.0))
        .flex_col()
        .justify_center()
        .gap_4()
        .py_10()
}

fn title_look() -> Look {
    Look::new()
        .text_size(px(18.0))
        .line_height(px(28.0))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 200, Curve::Default)
        .group_data(STEP_GROUP, ACTIVE, |look| {
            look.text_color(theme().foreground)
        })
}

fn panel_look() -> Look {
    Look::new()
        .sticky()
        .top_0()
        .flex()
        .h(vh(100.0))
        .flex_1()
        .min_w_0()
        .items_center()
        .self_start()
}

/// The new picture shows over the last one, which leaves once it is covered.
fn media_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .opacity(0.0)
        .transition(Moves::OPACITY, 0, Curve::OutStrong)
        .transition_delay(200)
        .when_data(ACTIVE, |look| {
            look.z(10)
                .opacity(1.0)
                .transition_delay(0)
                .transition_duration(200)
        })
}

fn step_at(steps: &[Bounds<Pixels>], line: Pixels) -> Option<usize> {
    steps.iter().position(|step| {
        let starts_above = step.top() <= line;
        let ends_below = step.bottom() > line;
        starts_above && ends_below
    })
}

pub struct StickyScroll {
    key: Key,
    steps: Vec<StickyScrollStep>,
    container_ref: Option<ScrollContainer>,
    media_side: StickyScrollSide,
    look: Look,
    frame_look: Look,
    step_look: Look,
}

component!(StickyScroll);
ndekoui_gpui::default_new!(StickyScroll);

impl StickyScroll {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            steps: Vec::new(),
            container_ref: None,
            media_side: StickyScrollSide::default(),
            look: Look::new(),
            frame_look: Look::new(),
            step_look: Look::new(),
        }
    }

    pub fn steps(mut self, steps: Vec<StickyScrollStep>) -> Self {
        self.steps = steps;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }

    pub fn media_side(mut self, media_side: StickyScrollSide) -> Self {
        self.media_side = media_side;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn frame_look(mut self, frame_look: Look) -> Self {
        self.frame_look = frame_look;
        self
    }

    pub fn step_look(mut self, step_look: Look) -> Self {
        self.step_look = step_look;
        self
    }
}

impl RenderOnce for StickyScroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container = use_page_scroll(window, cx, self.container_ref);
        let active_index = use_signal(window, cx, || 0_usize);
        let shown_index = active_index.get();
        let root = use_box(window, cx);
        let is_wide = root.get().is_some_and(|root| root.size.width >= WIDE);
        let watch_steps = move |steps: Vec<Bounds<Pixels>>, window: &mut Window, _: &mut App| {
            let mut sight = container.handle().bounds();
            let has_no_scroll_box = sight.is_empty();
            if has_no_scroll_box {
                sight = Bounds::new(Point::default(), window.viewport_size());
            }
            let middle = sight.center().y;
            let Some(index) = step_at(&steps, middle) else {
                return;
            };
            let is_new = *active_index.peek() != index;
            if is_new {
                active_index.set(index);
            }
        };
        let mut rows = Vec::new();
        let mut pictures = Vec::new();
        for (index, step) in self.steps.into_iter().enumerate() {
            let is_active = index == shown_index;
            let mut inline_media = None;
            if is_wide {
                let picture = div()
                    .look(media_look())
                    .id(index)
                    .data(ACTIVE, is_active)
                    .child(step.media);
                pictures.push(picture);
            } else {
                inline_media = Some(step.media);
            }
            let words = div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .look(title_look())
                        .id("title")
                        .role(Role::Heading)
                        .aria_level(3)
                        .child(step.title),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme().muted_foreground)
                        .child(step.description),
                );
            let row = div()
                .look(cn([step_look(), self.step_look.clone()]))
                .id(index)
                .role(Role::ListItem)
                .group(STEP_GROUP)
                .data(ACTIVE, is_active)
                .children(inline_media)
                .child(words);
            rows.push(row);
        }
        let list = div()
            .on_children_prepainted(watch_steps)
            .id("steps")
            .role(Role::List)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .children(rows);
        let panel = is_wide.then(|| {
            div()
                .look(cn([panel_look(), self.frame_look]))
                .child(div().grid().w_full().children(pictures))
        });
        let is_panel_first = self.media_side == StickyScrollSide::Start;
        let mut columns = div().flex().gap_x_12();
        if is_panel_first {
            columns = columns.children(panel).child(list);
        } else {
            columns = columns.child(list).children(panel);
        }
        let look = Look::new().relative();
        div()
            .look(cn([look, self.look]))
            .child(columns)
            .child(root.probe())
    }
}

pub struct StickySections {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(StickySections);
ndekoui_gpui::default_new!(StickySections);
attributes!(StickySections);

impl StickySections {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("sticky-sections"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for StickySections {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StickySections {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = Look::new().relative();
        self.attributes
            .draw(cn([look, self.look]))
            .children(self.children)
    }
}

pub struct StickySection {
    key: Key,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(StickySection);
ndekoui_gpui::default_new!(StickySection);
attributes!(StickySection);

impl StickySection {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            attributes: Attributes::new("sticky-section"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for StickySection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StickySection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Region);
        let look = Look::new().sticky().top_0().flex().h(vh(100.0)).flex_col();
        attributes
            .draw(cn([look, self.look]))
            .children(self.children)
    }
}
