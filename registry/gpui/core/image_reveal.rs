use gpui::{Bounds, BoxShadow, ClickEvent, Pixels, Point, Role};
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::prelude::*;

const FOLLOW_SPRING: SpringOptions = SpringOptions::physical(320.0, 32.0, 0.6);

const FOCUS_GAP: f64 = 16.0;

const POINTER_GAP: f64 = 24.0;

const FRAME_RATIO: f32 = 1.5;

const SHOWN: &str = "shown";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageRevealItem {
    pub id: String,
    pub title: String,
    pub meta: Option<String>,
    pub src: String,
    pub href: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewSource {
    Pointer,
    Focus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Preview {
    id: String,
    source: PreviewSource,
}

fn row_look() -> Look {
    let ring = theme().ring.opacity(0.25);
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_baseline()
        .justify_between()
        .gap_6()
        .rounded(theme().radius_lg)
        .px_2()
        .py_3()
        .text_color(theme().foreground)
        .cursor_pointer()
        .focus_visible(move |look| look.ring(px(3.0), ring))
}

fn title_look() -> Look {
    Look::new()
        .min_w_0()
        .text_size(px(24.0))
        .line_height(px(32.0))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
        .sm(|look| look.text_size(px(30.0)).line_height(px(36.0)))
}

fn frame_look() -> Look {
    let shade = black().opacity(0.08);
    let far = BoxShadow::new(px(0.0), px(20.0), shade)
        .blur_radius(px(25.0))
        .spread_radius(px(-5.0));
    let near = BoxShadow::new(px(0.0), px(8.0), shade)
        .blur_radius(px(10.0))
        .spread_radius(px(-6.0));
    Look::new()
        .absolute()
        .z(10)
        .w(px(240.0))
        .aspect_ratio(FRAME_RATIO)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .bg(theme().foreground.opacity(0.04))
        .shadow_css(&[far, near])
        .pointer_events_none()
        .opacity(0.0)
        .motion_safe(|look| look.scale(0.96))
        .transition(Moves::OPACITY | Moves::MOVE, 120, Curve::OutStrong)
        .when_data(SHOWN, |look| {
            look.opacity(1.0).scale(1.0).transition_duration(180)
        })
}

fn frame_left_of(pointer_x: f64, frame_width: f64, list_width: f64) -> f64 {
    let right_side = pointer_x + POINTER_GAP;
    let right_edge = right_side + frame_width;
    let fits_on_the_right = right_edge <= list_width;
    if fits_on_the_right {
        return right_side;
    }
    pointer_x - POINTER_GAP - frame_width
}

#[derive(Clone, Copy)]
struct RevealState {
    list: BoxProbe,
    frame: BoxProbe,
    preview: Signal<Option<Preview>>,
    x: SpringValue,
    y: SpringValue,
    should_reduce_motion: bool,
}

impl RevealState {
    fn place_at(self, x: f64, y: f64, instantly: bool) {
        let should_jump = instantly || self.should_reduce_motion;
        if should_jump {
            self.x.jump(x);
            self.y.jump(y);
            return;
        }
        self.x.aim(x);
        self.y.aim(y);
    }

    fn follow_pointer(self, pointer: Point<Pixels>) {
        let (Some(list), Some(frame)) = (self.list.get(), self.frame.get()) else {
            return;
        };
        let is_hidden = self.preview.peek().is_none();
        let place = pointer - list.origin;
        let pointer_x = f64::from(place.x);
        let pointer_y = f64::from(place.y);
        let frame_width = f64::from(frame.size.width);
        let frame_height = f64::from(frame.size.height);
        let x = frame_left_of(pointer_x, frame_width, f64::from(list.size.width));
        let y = pointer_y - frame_height / 2.0;
        self.place_at(x, y, is_hidden);
    }

    fn show_for_pointer(self, id: String, pointer: Point<Pixels>) {
        self.follow_pointer(pointer);
        self.preview.set(Some(Preview {
            id,
            source: PreviewSource::Pointer,
        }));
    }

    fn move_with_pointer(self, pointer: Point<Pixels>) {
        let source = self.preview.peek().as_ref().map(|preview| preview.source);
        let is_following = source == Some(PreviewSource::Pointer);
        if is_following {
            self.follow_pointer(pointer);
        }
    }

    fn show_for_focus(self, id: String, row: Bounds<Pixels>) {
        let (Some(list), Some(frame)) = (self.list.get(), self.frame.get()) else {
            return;
        };
        let row_end = f64::from(row.right() - list.left());
        let row_middle = f64::from(row.center().y - list.top());
        let frame_width = f64::from(frame.size.width);
        let frame_height = f64::from(frame.size.height);
        let x = row_end - frame_width - FOCUS_GAP;
        let y = row_middle - frame_height / 2.0;
        self.place_at(x, y, true);
        self.preview.set(Some(Preview {
            id,
            source: PreviewSource::Focus,
        }));
    }

    /// The row left takes its own preview away, not the one of the row reached.
    fn hide_for_blur(self, id: &str) {
        if self.shows(id) {
            self.preview.set(None);
        }
    }

    fn shows(self, id: &str) -> bool {
        let preview = self.preview.read();
        let preview = preview.as_ref();
        preview.is_some_and(|preview| preview.id == id)
    }
}

pub struct ImageReveal {
    key: Key,
    items: Vec<ImageRevealItem>,
    on_select: Option<EventHandler<ImageRevealItem>>,
    look: Look,
    row_look: Look,
    title_look: Look,
    image_look: Look,
}

component!(ImageReveal);
ndekoui_gpui::default_new!(ImageReveal);

impl ImageReveal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            on_select: None,
            look: Look::new(),
            row_look: Look::new(),
            title_look: Look::new(),
            image_look: Look::new(),
        }
    }

    pub fn items(mut self, items: Vec<ImageRevealItem>) -> Self {
        self.items = items;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(ImageRevealItem) + 'static) -> Self {
        self.on_select = Some(Callback::new(handler));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn row_look(mut self, row_look: Look) -> Self {
        self.row_look = row_look;
        self
    }

    pub fn title_look(mut self, title_look: Look) -> Self {
        self.title_look = title_look;
        self
    }

    pub fn image_look(mut self, image_look: Look) -> Self {
        self.image_look = image_look;
        self
    }
}

impl RenderOnce for ImageReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = RevealState {
            list: use_box(window, cx),
            frame: use_box(window, cx),
            preview: use_signal(window, cx, || None),
            x: use_spring_follow(window, cx, 0.0, FOLLOW_SPRING),
            y: use_spring_follow(window, cx, 0.0, FOLLOW_SPRING),
            should_reduce_motion: use_prefers_reduced_motion(cx),
        };
        let mut rows = Vec::new();
        let mut images = Vec::new();
        for item in self.items {
            images.push(reveal_image(&item, state));
            let row = RevealRow {
                key: Key::here().named(SharedString::from(item.id.clone())),
                item,
                state,
                on_select: self.on_select.clone(),
                look: self.row_look.clone(),
                title_look: self.title_look.clone(),
            };
            rows.push(row);
        }
        let list = div()
            .id("rows")
            .role(Role::List)
            .relative()
            .flex()
            .flex_col()
            .on_hover(move |is_over, _, _| {
                if !*is_over {
                    state.preview.set(None);
                }
            })
            .children(rows)
            .child(state.list.probe());
        let is_visible = state.preview.read().is_some();
        let place = Look::new()
            .left(px(state.x.get() as f32))
            .top(px(state.y.get() as f32));
        let frame = div()
            .look(cn([frame_look(), self.image_look, place]))
            .data(SHOWN, is_visible)
            .children(images)
            .child(state.frame.probe());
        let look = Look::new().relative();
        div().look(cn([look, self.look])).child(list).child(frame)
    }
}

struct RevealRow {
    key: Key,
    item: ImageRevealItem,
    state: RevealState,
    on_select: Option<EventHandler<ImageRevealItem>>,
    look: Look,
    title_look: Look,
}

component!(RevealRow);

impl RenderOnce for RevealRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let item = self.item;
        let row_box = use_box(window, cx);
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let had_focus = use_hook(window, cx, || CopyValue::new(false));
        let has_focus = focus.is_focused(window);
        let has_changed = had_focus.get() != has_focus;
        had_focus.set(has_focus);
        let is_focus_seen = has_focus && window.last_input_was_keyboard();
        if has_changed {
            let id = item.id.clone();
            window.defer(cx, move |_, _| {
                if !has_focus {
                    state.hide_for_blur(&id);
                    return;
                }
                if let Some(row) = row_box.get().filter(|_| is_focus_seen) {
                    state.show_for_focus(id, row);
                }
            });
        }
        let is_previewed = state.shows(&item.id);
        let entered_id = item.id.clone();
        let enter = move |is_over: &bool, window: &mut Window, _: &mut App| {
            if *is_over {
                state.show_for_pointer(entered_id.clone(), window.mouse_position());
            }
        };
        let is_link = item.href.is_some();
        let mut role = Role::Button;
        if is_link {
            role = Role::Link;
        }
        let title = item.title.clone();
        let meta = item.meta.clone();
        let on_select = self.on_select.filter(|_| !is_link);
        let press = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let address = item.href.as_ref().filter(|href| href.contains(':'));
            if let Some(address) = address {
                cx.open_url(address);
            }
            if let Some(on_select) = &on_select {
                on_select.call(item.clone());
            }
        };
        let meta_look = Look::new()
            .flex_shrink_0()
            .text_size(px(13.0))
            .text_color(theme().muted_foreground)
            .tabular();
        let meta = meta.map(|meta| div().look(meta_look).child(meta));
        let row = div()
            .id("row")
            .role(role)
            .aria_label(title.clone())
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .on_click(press)
            .on_hover(enter)
            .on_mouse_move(move |event, _, _| state.move_with_pointer(event.position))
            .look(cn([row_look(), self.look]))
            .group("row")
            .data("previewed=true", is_previewed)
            .child(div().look(cn([title_look(), self.title_look])).child(title))
            .children(meta)
            .child(row_box.probe());
        div().id("item").role(Role::ListItem).child(row)
    }
}

fn reveal_image(item: &ImageRevealItem, state: RevealState) -> impl IntoElement + use<> {
    let look = Look::new()
        .absolute()
        .inset_0()
        .size_full()
        .object_fit(ObjectFit::Cover)
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .when_data(SHOWN, |look| look.opacity(1.0));
    img(SharedString::from(item.src.clone()))
        .look(look)
        .id(SharedString::from(item.id.clone()))
        .data(SHOWN, state.shows(&item.id))
}
