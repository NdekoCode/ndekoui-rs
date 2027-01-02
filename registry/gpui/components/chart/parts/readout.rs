use ndekoui_gpui::prelude::*;

fn glide_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn mark_glide_look() -> Look {
    Look::new().group_data("readout", "gliding", |look| {
        look.transition(Moves::MOVE, 200, Curve::OutStrong)
    })
}

fn bubble_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .using(|look, vars| look.max_w(px(224.0).min(vars.cqw(100.0))))
        .origin(0.5, 1.0)
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn bubble_fade_look() -> Look {
    Look::new().transition(Moves::OPACITY | Moves::MOVE, 125, Curve::OutStrong)
}

fn crosshair_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w_px()
        .translate_x(relative(-0.5))
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn glide_of(is_gliding: bool) -> Look {
    if is_gliding {
        return glide_look();
    }
    Look::new()
}

fn faded_unless(is_visible: bool) -> Look {
    if is_visible {
        return Look::new();
    }
    Look::new().opacity(0.0)
}

fn hidden_bubble_of(is_visible: bool) -> Look {
    if is_visible {
        return Look::new();
    }
    Look::new().scale(0.97).opacity(0.0)
}

fn gliding_attribute_of(is_gliding: bool) -> Option<&'static str> {
    if is_gliding {
        return Some("true");
    }
    None
}

pub struct Readout {
    key: Key,
    ratio: f64,
    top: f64,
    is_visible: bool,
    is_gliding: bool,
    has_crosshair: bool,
    marks: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(Readout);
ndekoui_gpui::default_new!(Readout);

#[allow(dead_code)]
impl Readout {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            ratio: 0.0,
            top: 0.0,
            is_visible: false,
            is_gliding: false,
            has_crosshair: true,
            marks: None,
            children: Vec::new(),
        }
    }

    pub fn ratio(mut self, ratio: f64) -> Self {
        self.ratio = ratio;
        self
    }

    pub fn top(mut self, top: f64) -> Self {
        self.top = top;
        self
    }

    pub fn is_visible(mut self, is_visible: bool) -> Self {
        self.is_visible = is_visible;
        self
    }

    pub fn is_gliding(mut self, is_gliding: bool) -> Self {
        self.is_gliding = is_gliding;
        self
    }

    pub fn has_crosshair(mut self, has_crosshair: bool) -> Self {
        self.has_crosshair = has_crosshair;
        self
    }

    pub fn marks(mut self, marks: impl IntoElement) -> Self {
        self.marks = Some(marks.into_any_element());
        self
    }
}

impl ParentElement for Readout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Readout {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            ratio,
            top,
            is_visible,
            is_gliding,
            has_crosshair,
            marks,
            children,
            ..
        } = self;

        let glide = glide_of(is_gliding);
        let faded = faded_unless(is_visible);
        let share = ratio as f32;
        let percent = share * 100.0;
        let row_top = px(top as f32);
        let column_looks = cn([
            Look::new().absolute().top_0().bottom_0().left_0().w_0(),
            glide.clone(),
        ]);
        let crosshair_looks = cn([crosshair_look(), faded.clone()]);
        let marks_looks = cn([
            Look::new()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w_0()
                .transition(Moves::OPACITY, 150, Curve::Default),
            faded,
        ]);
        let row_looks = cn([
            Look::new().absolute().top_0().left_0().size_0(),
            glide.clone(),
        ]);
        let slide_looks = cn([Look::new().absolute().bottom_2p5().left_0().w_fit(), glide]);
        let bubble_looks = cn([
            bubble_look(),
            bubble_fade_look(),
            hidden_bubble_of(is_visible),
        ]);
        div()
            .look(
                Look::new()
                    .group("readout")
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .z(10),
            )
            .data("aria-hidden", true)
            .data("gliding", gliding_attribute_of(is_gliding).is_some())
            .child(
                div()
                    .look(cn([
                        column_looks,
                        Look::new().using(move |look, vars| look.translate_x(vars.cqw(percent))),
                    ]))
                    .when(has_crosshair, |parent| {
                        parent.child(div().look(crosshair_looks))
                    })
                    .child(div().look(marks_looks).children(marks))
                    .child(
                        div()
                            .look(cn([row_looks, Look::new().translate_y(row_top)]))
                            .child(
                                div()
                                    .look(cn([
                                        slide_looks,
                                        Look::new().translate_x(relative(-share)),
                                    ]))
                                    .child(div().look(bubble_looks).children(children)),
                            ),
                    ),
            )
    }
}

pub struct ReadoutTitle {
    key: Key,
    children: Vec<AnyElement>,
}

component!(ReadoutTitle);
ndekoui_gpui::default_new!(ReadoutTitle);

#[allow(dead_code)]
impl ReadoutTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for ReadoutTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ReadoutTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(Look::new().text_color(theme().muted_foreground))
            .children(children)
    }
}

pub struct ReadoutRow {
    key: Key,
    value: String,
    name: String,
    color: Option<Hsla>,
}

component!(ReadoutRow);
ndekoui_gpui::default_new!(ReadoutRow);

#[allow(dead_code)]
impl ReadoutRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            name: String::new(),
            color: None,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for ReadoutRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, name, color, ..
        } = self;

        div()
            .look(Look::new().flex().items_center().gap_2())
            .when_some(color, |parent, color| {
                parent.child(div().look(cn([
                    Look::new().h_0p5().w_2p5().flex_shrink_0().rounded_full(),
                    Look::new().bg(color),
                ])))
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .truncate(),
                    )
                    .child(name),
            )
    }
}

pub struct ReadoutDot {
    key: Key,
    top: f64,
    color: Hsla,
}

component!(ReadoutDot);
ndekoui_gpui::default_new!(ReadoutDot);
#[allow(dead_code)]
impl ReadoutDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            top: 0.0,
            color: theme().primary,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    pub fn top(mut self, top: f64) -> Self {
        self.top = top;
        self
    }
}

impl RenderOnce for ReadoutDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { top, color, .. } = self;

        let looks = cn([
            Look::new()
                .ring(px(2.0), theme().card)
                .absolute()
                .top_neg_1()
                .left_0()
                .size_2()
                .rounded_full(),
            mark_glide_look(),
        ]);
        let place = Look::new().translate(relative(-0.5), px(top as f32));
        div().look(cn([looks, place, Look::new().bg(color)]))
    }
}
