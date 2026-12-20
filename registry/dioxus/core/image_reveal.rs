use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, SpringOptions, SpringValue, Transition, use_spring_follow,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

/// A row of the list and the image it shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageRevealItem {
    pub id: String,
    pub title: String,
    /// What the end of the row says, such as a year.
    pub meta: Option<String>,
    pub src: String,
    /// Where the row leads: it is then a link.
    pub href: Option<String>,
}

/// What brought the image in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewSource {
    Pointer,
    Focus,
}

/// The image shown, and what it follows.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Preview {
    id: String,
    source: PreviewSource,
}

const FOLLOW_SPRING: SpringOptions = SpringOptions::physical(320.0, 32.0, 0.6);

/// The space between the image and the end of the focused row, in pixels.
const FOCUS_GAP: f64 = 16.0;

/// The space between the image and the pointer, in pixels.
const POINTER_GAP: f64 = 24.0;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FRAME_ENTER: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const FRAME_EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_CLASS: &str = "group/row text-foreground focus-visible:ring-ring/25 relative flex w-full items-baseline justify-between gap-6 rounded-lg px-2 py-3 text-left outline-none focus-visible:ring-[3px]";

const TITLE_CLASS: &str = "text-2xl font-semibold text-balance sm:text-3xl";

const FRAME_CLASS: &str = "bg-foreground/[0.04] pointer-events-none absolute top-0 left-0 z-10 aspect-[3/2] w-60 overflow-hidden rounded-xl shadow-xl shadow-black/8 [@media(hover:none)]:hidden";

/// Where the row that took the keyboard focus is in the list: its left and
/// top, its width and height. It answers nothing for a press.
const FOCUSED_ROW: &str = r#"
const row = document.activeElement;
if (!row || !row.matches(":focus-visible")) {
  return null;
}
return [row.offsetLeft, row.offsetTop, row.offsetWidth, row.offsetHeight];
"#;

/// The left, the top, the width and the height of a row.
type RowBox = (f64, f64, f64, f64);

/// Keeps the image beside the pointer so the hovered title stays readable,
/// and flips it left near the right edge.
fn frame_left_of(pointer_x: f64, frame_width: f64, list_width: f64) -> f64 {
    let right_side = pointer_x + POINTER_GAP;
    let right_edge = right_side + frame_width;
    let fits_on_the_right = right_edge <= list_width;
    if fits_on_the_right {
        return right_side;
    }
    pointer_x - POINTER_GAP - frame_width
}

fn frame_opacity_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "1";
    }
    "0"
}

fn frame_transform_of(is_visible: bool, should_reduce_motion: bool) -> &'static str {
    let is_full_size = is_visible || should_reduce_motion;
    if is_full_size {
        return "none";
    }
    "scale(0.96)"
}

fn frame_transition_of(is_visible: bool) -> String {
    let mut transition = FRAME_EXIT;
    if is_visible {
        transition = FRAME_ENTER;
    }
    let timing = transition.css_timing();
    let opacity = timing.transition("opacity");
    let transform = timing.transition("transform");
    format!("{opacity}, {transform}")
}

/// The image's place and how it moves there.
#[derive(Clone, Copy, PartialEq)]
struct FramePlace {
    x: SpringValue,
    y: SpringValue,
    should_reduce_motion: ReadSignal<bool>,
}

impl FramePlace {
    /// Heads for a place, or takes it at once.
    fn place_at(self, x: f64, y: f64, instantly: bool) {
        let should_jump = instantly || *self.should_reduce_motion.peek();
        if should_jump {
            self.x.jump(x);
            self.y.jump(y);
            return;
        }
        self.x.aim(x);
        self.y.aim(y);
    }

    /// `None` at the corner of the list, where it starts, as on the server.
    fn translate(self) -> Option<String> {
        let x = self.x.get();
        let y = self.y.get();
        let is_at_corner = x == 0.0 && y == 0.0;
        if is_at_corner {
            return None;
        }
        Some(format!("{x}px {y}px"))
    }
}

/// The size of the frame, whatever its scale.
async fn frame_size_of(frame: &MountedData) -> Option<(f64, f64)> {
    let size = frame.get_scroll_size().await.ok()?;
    Some((size.width, size.height))
}

/// What the rows share.
#[derive(Clone, Copy, PartialEq)]
struct RevealState {
    list: CopyValue<Option<Rc<MountedData>>>,
    frame: CopyValue<Option<Rc<MountedData>>>,
    preview: Signal<Option<Preview>>,
    /// The row that has the focus, for an answer that comes late.
    focused_id: CopyValue<Option<String>>,
    place: FramePlace,
}

impl RevealState {
    fn set_preview(self, preview: Option<Preview>) {
        let mut shown = self.preview;
        shown.set(preview);
    }

    async fn place_by_pointer(self, client_x: f64, client_y: f64, instantly: bool) {
        let list = self.list.peek().clone();
        let frame = self.frame.peek().clone();
        let (Some(list), Some(frame)) = (list, frame) else {
            return;
        };
        let Ok(bounds) = list.get_client_rect().await else {
            return;
        };
        let Some((frame_width, frame_height)) = frame_size_of(&frame).await else {
            return;
        };
        let pointer_x = client_x - bounds.origin.x;
        let pointer_y = client_y - bounds.origin.y;
        let x = frame_left_of(pointer_x, frame_width, bounds.size.width);
        let y = pointer_y - frame_height / 2.0;
        self.place.place_at(x, y, instantly);
    }

    fn follow_pointer(self, event: &PointerEvent) {
        let point = event.client_coordinates();
        let is_hidden = self.preview.peek().is_none();
        spawn(self.place_by_pointer(point.x, point.y, is_hidden));
    }

    fn show_for_pointer(self, id: String, event: &PointerEvent) {
        let is_mouse = event.pointer_type() == "mouse";
        if !is_mouse {
            return;
        }
        self.follow_pointer(event);
        self.set_preview(Some(Preview {
            id,
            source: PreviewSource::Pointer,
        }));
    }

    fn move_with_pointer(self, event: &PointerEvent) {
        let source = self.preview.peek().as_ref().map(|preview| preview.source);
        let is_following = source == Some(PreviewSource::Pointer);
        if is_following {
            self.follow_pointer(event);
        }
    }

    async fn show_for_focus(self, id: String) {
        let mut focused_id = self.focused_id;
        focused_id.set(Some(id.clone()));
        let answer = document::eval(FOCUSED_ROW).join::<Option<RowBox>>().await;
        let row = answer.ok().flatten();
        let Some((left, top, width, height)) = row else {
            return;
        };
        let frame = self.frame.peek().clone();
        let Some(frame) = frame else {
            return;
        };
        let Some((frame_width, frame_height)) = frame_size_of(&frame).await else {
            return;
        };
        let has_kept_focus = focused_id.peek().as_ref() == Some(&id);
        if !has_kept_focus {
            return;
        }
        let row_end = left + width;
        let row_middle = top + height / 2.0;
        let x = row_end - frame_width - FOCUS_GAP;
        let y = row_middle - frame_height / 2.0;
        self.place.place_at(x, y, true);
        self.set_preview(Some(Preview {
            id,
            source: PreviewSource::Focus,
        }));
    }

    fn hide_for_blur(self) {
        let mut focused_id = self.focused_id;
        focused_id.set(None);
        self.set_preview(None);
    }

    fn shows(self, id: &str) -> bool {
        let preview = self.preview.read();
        let preview = preview.as_ref();
        preview.is_some_and(|preview| preview.id == id)
    }
}

/// A list of titles where the row under the pointer, or under the keyboard
/// focus, shows its image. The image follows the pointer on a spring.
#[component]
pub fn ImageReveal(
    /// The rows.
    items: Vec<ImageRevealItem>,
    /// Called with the row pressed, for the rows without `href`.
    on_select: Option<EventHandler<ImageRevealItem>>,
    /// Classes of the container.
    #[props(into)]
    class: Option<String>,
    /// Classes of each row.
    #[props(into)]
    row_class: Option<String>,
    /// Classes of each title.
    #[props(into)]
    title_class: Option<String>,
    /// Classes of the image frame, such as its size.
    #[props(into)]
    image_class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let place = FramePlace {
        x: use_spring_follow(0.0, FOLLOW_SPRING),
        y: use_spring_follow(0.0, FOLLOW_SPRING),
        should_reduce_motion,
    };
    let state = RevealState {
        list: use_hook(|| CopyValue::new(None)),
        frame: use_hook(|| CopyValue::new(None)),
        preview: use_signal(|| None),
        focused_id: use_hook(|| CopyValue::new(None)),
        place,
    };
    let mut list = state.list;
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);

    rsx! {
        div { class: root_class,
            ul {
                onmounted: move |event: MountedEvent| list.set(Some(event.data())),
                onpointerleave: move |_| state.set_preview(None),
                class: "relative flex flex-col",
                for item in items.iter() {
                    li { key: "{item.id}",
                        RevealRow {
                            item: item.clone(),
                            state,
                            on_select,
                            class: row_class.clone(),
                            title_class: title_class.clone(),
                        }
                    }
                }
            }
            RevealFrame { state, class: image_class,
                for item in items.iter() {
                    RevealImage { key: "{item.id}", item: item.clone(), state }
                }
            }
        }
    }
}

#[component]
fn RevealRow(
    item: ImageRevealItem,
    state: RevealState,
    on_select: Option<EventHandler<ImageRevealItem>>,
    class: Option<String>,
    title_class: Option<String>,
) -> Element {
    let is_previewed = state.shows(&item.id);
    let caller_class = class.unwrap_or_default();
    let row_class = cn(&[ROW_CLASS, &caller_class]);
    let caller_title_class = title_class.unwrap_or_default();
    let title_class = cn(&[TITLE_CLASS, &caller_title_class]);
    let entered_id = item.id.clone();
    let enter = move |event: PointerEvent| state.show_for_pointer(entered_id.clone(), &event);
    let follow = move |event: PointerEvent| state.move_with_pointer(&event);
    let focused_id = item.id.clone();
    let focus = move |_: FocusEvent| {
        spawn(state.show_for_focus(focused_id.clone()));
    };
    let hide = move |_: FocusEvent| state.hide_for_blur();
    let content = rsx! {
        span { class: title_class, "{item.title}" }
        if let Some(meta) = &item.meta {
            span { class: "text-muted-foreground shrink-0 text-[13px] tabular-nums", "{meta}" }
        }
    };

    if let Some(href) = &item.href {
        return rsx! {
            a {
                href: "{href}",
                "data-previewed": "{is_previewed}",
                class: row_class,
                onpointerenter: enter,
                onpointermove: follow,
                onfocus: focus,
                onblur: hide,
                {content}
            }
        };
    }
    let select = move |_: MouseEvent| {
        if let Some(on_select) = on_select {
            on_select.call(item.clone());
        }
    };
    rsx! {
        button {
            r#type: "button",
            onclick: select,
            "data-previewed": "{is_previewed}",
            class: row_class,
            onpointerenter: enter,
            onpointermove: follow,
            onfocus: focus,
            onblur: hide,
            {content}
        }
    }
}

/// The frame of the images, alone to be drawn again as it moves.
#[component]
fn RevealFrame(state: RevealState, class: Option<String>, children: Element) -> Element {
    // Once the page is live, the frame moves between its looks.
    let mut is_live = use_signal(|| false);
    use_effect(move || is_live.set(true));
    let should_reduce_motion = state.place.should_reduce_motion;
    let is_visible = state.preview.read().is_some();
    let mut styles = Vec::new();
    if let Some(translate) = state.place.translate() {
        styles.push(Attribute::new("translate", translate, Some("style"), false));
    }
    let mut transitions = Vec::new();
    if is_live() {
        let transition = frame_transition_of(is_visible);
        transitions.push(Attribute::new(
            "transition",
            transition,
            Some("style"),
            false,
        ));
    }
    let mut frame = state.frame;
    let caller_class = class.unwrap_or_default();
    let frame_class = cn(&[FRAME_CLASS, &caller_class]);

    rsx! {
        div {
            aria_hidden: "true",
            opacity: frame_opacity_of(is_visible),
            transform: frame_transform_of(is_visible, should_reduce_motion()),
            class: frame_class,
            onmounted: move |event: MountedEvent| frame.set(Some(event.data())),
            ..styles,
            ..transitions,
            {children}
        }
    }
}

#[component]
fn RevealImage(item: ImageRevealItem, state: RevealState) -> Element {
    let is_shown = state.shows(&item.id);

    rsx! {
        img {
            src: item.src,
            alt: "",
            draggable: "false",
            decoding: "async",
            "data-shown": "{is_shown}",
            class: "absolute inset-0 size-full object-cover opacity-0 transition-opacity duration-150 data-[shown=true]:opacity-100",
        }
    }
}
