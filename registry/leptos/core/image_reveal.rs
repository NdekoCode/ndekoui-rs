use leptos::ev;
use leptos::html::{Div, Ul};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::motion::{
    CubicBezier, SpringOptions, SpringValue, Transition, use_spring_follow,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// A row of the list and the image it shows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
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

fn is_keyboard_focus(row: &HtmlElement) -> bool {
    let matched = row.matches(":focus-visible");
    matched.unwrap_or(false)
}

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
#[derive(Clone, Copy)]
struct FramePlace {
    x: SpringValue,
    y: SpringValue,
    should_reduce_motion: Signal<bool>,
}

impl FramePlace {
    /// Heads for a place, or takes it at once.
    fn place_at(self, x: f64, y: f64, instantly: bool) {
        let should_jump = instantly || self.should_reduce_motion.get_untracked();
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

/// What the rows share.
#[derive(Clone, Copy)]
struct RevealState {
    list: NodeRef<Ul>,
    frame: NodeRef<Div>,
    preview: RwSignal<Option<Preview>>,
    place: FramePlace,
}

impl RevealState {
    fn follow_pointer(self, event: &ev::PointerEvent) {
        let Some(list) = self.list.get_untracked() else {
            return;
        };
        let Some(frame) = self.frame.get_untracked() else {
            return;
        };
        let bounds = list.get_bounding_client_rect();
        let pointer_x = f64::from(event.client_x()) - bounds.left();
        let pointer_y = f64::from(event.client_y()) - bounds.top();
        let frame_width = f64::from(frame.offset_width());
        let frame_height = f64::from(frame.offset_height());
        let x = frame_left_of(pointer_x, frame_width, bounds.width());
        let y = pointer_y - frame_height / 2.0;
        let is_hidden = self.preview.with_untracked(Option::is_none);
        self.place.place_at(x, y, is_hidden);
    }

    fn show_for_pointer(self, id: String, event: &ev::PointerEvent) {
        let is_mouse = event.pointer_type() == "mouse";
        if !is_mouse {
            return;
        }
        self.follow_pointer(event);
        self.preview.set(Some(Preview {
            id,
            source: PreviewSource::Pointer,
        }));
    }

    fn move_with_pointer(self, event: &ev::PointerEvent) {
        let is_following = self.preview.with_untracked(|preview| {
            let preview = preview.as_ref();
            preview.is_some_and(|preview| preview.source == PreviewSource::Pointer)
        });
        if is_following {
            self.follow_pointer(event);
        }
    }

    fn show_for_focus(self, id: String, event: &ev::FocusEvent) {
        let Some(target) = event.current_target() else {
            return;
        };
        let row: HtmlElement = target.unchecked_into();
        if !is_keyboard_focus(&row) {
            return;
        }
        let Some(frame) = self.frame.get_untracked() else {
            return;
        };
        let row_end = row.offset_left() + row.offset_width();
        let row_height = f64::from(row.offset_height());
        let row_middle = f64::from(row.offset_top()) + row_height / 2.0;
        let frame_width = f64::from(frame.offset_width());
        let frame_height = f64::from(frame.offset_height());
        let x = f64::from(row_end) - frame_width - FOCUS_GAP;
        let y = row_middle - frame_height / 2.0;
        self.place.place_at(x, y, true);
        self.preview.set(Some(Preview {
            id,
            source: PreviewSource::Focus,
        }));
    }

    fn shows(self, id: &str) -> bool {
        self.preview.with(|preview| {
            let preview = preview.as_ref();
            preview.is_some_and(|preview| preview.id == id)
        })
    }
}

/// A list of titles where the row under the pointer, or under the keyboard
/// focus, shows its image. The image follows the pointer on a spring.
#[component]
pub fn ImageReveal(
    /// The rows.
    #[prop(into)]
    items: Signal<Vec<ImageRevealItem>>,
    /// Called with the row pressed, for the rows without `href`.
    #[prop(into, optional)]
    on_select: Option<Callback<ImageRevealItem>>,
    /// Classes of the container.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of each row.
    #[prop(into, optional)]
    row_class: MaybeProp<String>,
    /// Classes of each title.
    #[prop(into, optional)]
    title_class: MaybeProp<String>,
    /// Classes of the image frame, such as its size.
    #[prop(into, optional)]
    image_class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let preview = RwSignal::new(None::<Preview>);
    let place = FramePlace {
        x: use_spring_follow(0.0, FOLLOW_SPRING),
        y: use_spring_follow(0.0, FOLLOW_SPRING),
        should_reduce_motion,
    };
    let state = RevealState {
        list: NodeRef::new(),
        frame: NodeRef::new(),
        preview,
        place,
    };
    let is_visible = Memo::new(move |_| preview.with(Option::is_some));
    // Once the page is live, the frame moves between its looks.
    let is_live = RwSignal::new(false);
    Effect::new(move |_| is_live.set(true));
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };
    let frame_class = move || {
        let caller_class = image_class.get().unwrap_or_default();
        cn(&[FRAME_CLASS, &caller_class])
    };
    let frame_transform = move || frame_transform_of(is_visible.get(), should_reduce_motion.get());
    let frame_transition = move || {
        let is_visible = is_visible.get();
        let is_live = is_live.get();
        is_live.then(|| frame_transition_of(is_visible))
    };

    view! {
        <div class=root_class>
            <ul
                node_ref=state.list
                on:pointerleave=move |_| preview.set(None)
                class="relative flex flex-col"
            >
                <For each=move || items.get() key=|item| item.clone() let:item>
                    <li>
                        <RevealRow
                            item=item
                            state=state
                            on_select=on_select
                            class=row_class
                            title_class=title_class
                        />
                    </li>
                </For>
            </ul>
            <div
                node_ref=state.frame
                aria-hidden="true"
                style:opacity=move || frame_opacity_of(is_visible.get())
                style:transform=frame_transform
                style:translate=move || place.translate()
                style:transition=frame_transition
                class=frame_class
            >
                <For each=move || items.get() key=|item| item.clone() let:item>
                    <RevealImage item=item state=state />
                </For>
            </div>
        </div>
    }
}

#[component]
fn RevealRow(
    item: ImageRevealItem,
    state: RevealState,
    on_select: Option<Callback<ImageRevealItem>>,
    class: MaybeProp<String>,
    title_class: MaybeProp<String>,
) -> impl IntoView {
    let id = StoredValue::new(item.id.clone());
    let is_previewed = move || {
        let shows = id.with_value(|id| state.shows(id));
        shows.to_string()
    };
    let row_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROW_CLASS, &caller_class])
    };
    let title_class = move || {
        let caller_class = title_class.get().unwrap_or_default();
        cn(&[TITLE_CLASS, &caller_class])
    };
    let enter = move |event: ev::PointerEvent| state.show_for_pointer(id.get_value(), &event);
    let follow = move |event: ev::PointerEvent| state.move_with_pointer(&event);
    let focus = move |event: ev::FocusEvent| state.show_for_focus(id.get_value(), &event);
    let hide = move |_: ev::FocusEvent| state.preview.set(None);
    let meta = item.meta.clone().map(|meta| {
        view! {
            <span class="text-muted-foreground shrink-0 text-[13px] tabular-nums">{meta}</span>
        }
    });
    let content = view! {
        <span class=title_class>{item.title.clone()}</span>
        {meta}
    };

    if let Some(href) = item.href.clone() {
        return view! {
            <a
                href=href
                data-previewed=is_previewed
                class=row_class
                on:pointerenter=enter
                on:pointermove=follow
                on:focus=focus
                on:blur=hide
            >
                {content}
            </a>
        }
        .into_any();
    }
    let select = move |_: ev::MouseEvent| {
        if let Some(on_select) = on_select {
            on_select.run(item.clone());
        }
    };
    view! {
        <button
            type="button"
            on:click=select
            data-previewed=is_previewed
            class=row_class
            on:pointerenter=enter
            on:pointermove=follow
            on:focus=focus
            on:blur=hide
        >
            {content}
        </button>
    }
    .into_any()
}

#[component]
fn RevealImage(item: ImageRevealItem, state: RevealState) -> impl IntoView {
    let id = item.id;
    let is_shown = move || state.shows(&id).to_string();

    view! {
        <img
            src=item.src
            alt=""
            draggable="false"
            decoding="async"
            data-shown=is_shown
            class="absolute inset-0 size-full object-cover opacity-0 transition-opacity duration-150 data-[shown=true]:opacity-100"
        />
    }
}
