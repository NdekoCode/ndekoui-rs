use std::sync::Arc;

use gpui::{Image, ImageSource, MouseMoveEvent, Role};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::prelude::*;

const FIRST_POSITION: f64 = 50.0;

const DEFAULT_SPRING_OPTIONS: SpringOptions = SpringOptions::timed(0.0, 0.0);

#[derive(Clone, Copy)]
struct ImageComparisonContext {
    position: SpringValue,
}

pub struct ImageComparison {
    key: Key,
    look: Look,
    enable_hover: bool,
    spring_options: SpringOptions,
    children: Vec<AnyElement>,
}

component!(ImageComparison);
ndekoui_gpui::default_new!(ImageComparison);

impl ImageComparison {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            enable_hover: false,
            spring_options: DEFAULT_SPRING_OPTIONS,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn enable_hover(mut self, enable_hover: bool) -> Self {
        self.enable_hover = enable_hover;
        self
    }

    pub fn spring_options(mut self, spring_options: SpringOptions) -> Self {
        self.spring_options = spring_options;
        self
    }
}

impl ParentElement for ImageComparison {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageComparison {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let enable_hover = self.enable_hover;
        let root = use_box(window, cx);
        let is_dragging = use_hook(window, cx, || CopyValue::new(false));
        let position = use_spring_follow(window, cx, FIRST_POSITION, self.spring_options);
        let follow = move |event: &MouseMoveEvent, _: &mut Window, _: &mut App| {
            let is_following = is_dragging.get() || enable_hover;
            let Some(bounds) = root.get().filter(|_| is_following) else {
                return;
            };
            let x = event.position.x - bounds.left();
            let percentage = f64::from(x / bounds.size.width) * 100.0;
            let contained = percentage.clamp(0.0, 100.0);
            if should_reduce_motion {
                position.jump(contained);
                return;
            }
            position.aim(contained);
        };
        let mut look = Look::new().relative().overflow_hidden().select_none();
        if enable_hover {
            look = look.cursor_ew_resize();
        }
        let comparison = div()
            .id("comparison")
            .on_mouse_move(follow)
            .on_mouse_down(MouseButton::Left, move |_, _, _| {
                is_dragging.set(!enable_hover);
            })
            .on_mouse_up(MouseButton::Left, move |_, _, _| is_dragging.set(false))
            .on_hover(move |is_over, _, _| {
                if !*is_over {
                    is_dragging.set(false);
                }
            })
            .look(cn([look, self.look]))
            .children(self.children)
            .child(root.probe());
        provide(ImageComparisonContext { position }, comparison)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageComparisonPosition {
    Left,
    Right,
}

fn clip_look_of(side: ImageComparisonPosition, position: f64) -> Look {
    let share = (position / 100.0) as f32;
    match side {
        ImageComparisonPosition::Left => Look::new().clip(0.0, 0.0, 0.0, share),
        ImageComparisonPosition::Right => {
            let hidden = 1.0 - share;
            Look::new().clip(0.0, hidden, 0.0, 0.0)
        }
    }
}

pub struct ImageComparisonImage {
    key: Key,
    look: Look,
    alt: SharedString,
    src: SharedString,
    drawn: Option<Arc<Image>>,
    position: ImageComparisonPosition,
}

component!(ImageComparisonImage);
ndekoui_gpui::default_new!(ImageComparisonImage);

impl ImageComparisonImage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            alt: SharedString::default(),
            src: SharedString::default(),
            drawn: None,
            position: ImageComparisonPosition::Left,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = src.into();
        self
    }

    /// A picture the app makes itself, in place of `src`.
    #[allow(dead_code, reason = "an app often has only files")]
    pub fn drawn(mut self, image: Arc<Image>) -> Self {
        self.drawn = Some(image);
        self
    }

    pub fn position(mut self, position: ImageComparisonPosition) -> Self {
        self.position = position;
        self
    }
}

impl RenderOnce for ImageComparisonImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let comparison = use_context::<ImageComparisonContext>(window, cx);
        let clip = clip_look_of(self.position, comparison.position.get());
        let look = Look::new()
            .absolute()
            .inset_0()
            .size_full()
            .object_fit(ObjectFit::Cover);
        let source = match self.drawn {
            Some(image) => ImageSource::Image(image),
            None => ImageSource::from(self.src),
        };
        img(source)
            .look(cn([look, self.look, clip]))
            .id("image")
            .role(Role::Image)
            .aria_label(self.alt)
    }
}

pub struct ImageComparisonSlider {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ImageComparisonSlider);
ndekoui_gpui::default_new!(ImageComparisonSlider);

impl ImageComparisonSlider {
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

impl ParentElement for ImageComparisonSlider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ImageComparisonSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let comparison = use_context::<ImageComparisonContext>(window, cx);
        let share = comparison.position.get() / 100.0;
        let look = Look::new()
            .absolute()
            .top_0()
            .bottom_0()
            .w_1()
            .cursor_ew_resize();
        let place = Look::new().left(relative(share as f32));
        div()
            .look(cn([look, self.look, place]))
            .children(self.children)
    }
}
