use leptos::ev;
use leptos::html::A;
use leptos::prelude::*;
use ndekoui_leptos::motion::{MeasuredSize, SpringOptions, use_measured_size, use_spring_follow};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// What the card does under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverEffect {
    /// The image grows a little.
    Zoom,
    /// A panel with the meta rises over the image.
    Rise,
    /// The card tilts toward the pointer, with a light along its edge.
    Tilt,
    /// A line draws itself around the card.
    Trace,
}

/// The picture at the top of a card.
#[derive(Clone, Debug, PartialEq)]
pub struct HoverEffectCardImage {
    pub src: String,
    pub alt: String,
}

const LINK: &str = concat!(
    "group/card relative block rounded-xl cursor-pointer outline-none ",
    "transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97] ",
    "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
);

const SURFACE: &str = concat!(
    "relative isolate flex flex-col overflow-hidden rounded-xl bg-card text-card-foreground ",
    "hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
);

const ZOOMING_IMAGE: &str = concat!(
    "transition-[scale] duration-300 ease-(--ease-out-strong) ",
    "motion-safe:group-hover/card:scale-[1.04] motion-safe:group-hover/card:duration-500",
);

const RISING_PANEL: &str = concat!(
    "surface-raised absolute inset-x-3 bottom-3 flex items-center gap-2 rounded-lg px-3 py-2 text-xs ",
    "transition-[opacity,translate] duration-150 ease-(--ease-out-strong) ",
    "[@media(hover:hover)]:translate-y-2 [@media(hover:hover)]:opacity-0 ",
    "group-hover/card:translate-y-0 group-hover/card:opacity-100 group-hover/card:duration-250 ",
    "group-focus-visible/card:translate-y-0 group-focus-visible/card:opacity-100",
);

const EDGE_LIGHT: &str = concat!(
    "pointer-events-none absolute inset-0 rounded-[inherit] p-(--hairline) opacity-0 ",
    "transition-opacity duration-150 group-hover/card:opacity-100 group-hover/card:duration-200",
);

const EDGE_MASK: &str = "mask:linear-gradient(black, black) content-box exclude, linear-gradient(black, black);-webkit-mask:linear-gradient(black, black) content-box xor, linear-gradient(black, black)";

const TRACE_PATH: &str = concat!(
    "fill-none stroke-primary [stroke-dasharray:1] [stroke-dashoffset:1] ",
    "transition-[stroke-dashoffset] duration-200 ease-(--ease-out-strong) ",
    "group-hover/card:[stroke-dashoffset:0] group-hover/card:duration-500 group-hover/card:ease-(--ease-in-out-strong) ",
    "group-focus-visible/card:[stroke-dashoffset:0]",
);

const TILT_DEGREES: f64 = 7.0;

const TILT_SPRING: SpringOptions = SpringOptions::physical(260.0, 32.0, 1.0);

const MOUSE: &str = "mouse";

/// The pointer's place when it is away: the middle of the card.
const CENTRE: f64 = 0.5;

const CARD_RADIUS: f64 = 14.0;

const TRACE_STROKE: f64 = 1.5;

/// The card's perspective, with its rotations once it has any, as motion
/// writes them.
fn tilt_style_of(ratio_x: f64, ratio_y: f64) -> String {
    let full_turn = TILT_DEGREES * 2.0;
    let rotate_x = TILT_DEGREES - full_turn * ratio_y;
    let rotate_y = full_turn * ratio_x - TILT_DEGREES;
    let mut transform = String::from("perspective(900px)");
    if rotate_x != 0.0 {
        transform.push_str(&format!(" rotateX({rotate_x}deg)"));
    }
    if rotate_y != 0.0 {
        transform.push_str(&format!(" rotateY({rotate_y}deg)"));
    }
    format!("transform:{transform}")
}

/// The light along the edge, under the pointer.
fn edge_light_style_of(ratio_x: f64, ratio_y: f64) -> String {
    let light_x = ratio_x * 100.0;
    let light_y = ratio_y * 100.0;
    let light = format!(
        "radial-gradient(160px circle at {light_x}% {light_y}%, color-mix(in oklab, var(--foreground) 45%, transparent), transparent 70%)"
    );
    format!("background:{light};{EDGE_MASK}")
}

/// The outline of a card, inside its edge by half the stroke.
fn rounded_outline_of(size: MeasuredSize) -> String {
    let inset = TRACE_STROKE / 2.0;
    let r = CARD_RADIUS - inset;
    let right = size.width - inset;
    let bottom = size.height - inset;
    let left_turn = inset + r;
    let right_turn = right - r;
    let top_turn = inset + r;
    let bottom_turn = bottom - r;
    format!(
        "M {left_turn} {inset} H {right_turn} A {r} {r} 0 0 1 {right} {top_turn} V {bottom_turn} A {r} {r} 0 0 1 {right_turn} {bottom} H {left_turn} A {r} {r} 0 0 1 {inset} {bottom_turn} V {top_turn} A {r} {r} 0 0 1 {left_turn} {inset} Z"
    )
}

/// A link card that answers the pointer with one of four effects.
#[component]
pub fn HoverEffectCard(
    /// What the card does under the pointer.
    effect: HoverEffect,
    /// Where the card leads.
    #[prop(into, optional)]
    href: MaybeProp<String>,
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] description: MaybeProp<String>,
    /// A line under the text, or the panel that rises over the image.
    #[prop(into, optional)]
    meta: Option<ViewFn>,
    /// The picture at the top of the card.
    #[prop(into, optional)]
    image: Option<HoverEffectCardImage>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let card_class = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[LINK, SURFACE, &caller_class])
    });
    match effect {
        HoverEffect::Zoom => view! {
            <a class=move || card_class.get() href=move || href.get()>
                {image.map(|image| view! { <CardPicture image=image class=ZOOMING_IMAGE /> })}
                <CardText title=title description=description meta=meta />
            </a>
        }
        .into_any(),
        HoverEffect::Rise => view! {
            <a class=move || card_class.get() href=move || href.get()>
                <div class="bg-foreground/[0.03] relative aspect-[4/3] overflow-hidden">
                    {image.map(|image| view! { <CardImage image=image class="" /> })}
                    {meta.map(|meta| view! { <div class=RISING_PANEL>{meta.run()}</div> })}
                </div>
                <CardText title=title description=description meta=None />
            </a>
        }
        .into_any(),
        HoverEffect::Tilt => view! {
            <TiltCard href=href title=title description=description meta=meta image=image class=class />
        }
        .into_any(),
        HoverEffect::Trace => view! {
            <TraceCard href=href title=title description=description meta=meta image=image class=card_class />
        }
        .into_any(),
    }
}

/// The image, over the whole of its frame.
#[component]
fn CardImage(image: HoverEffectCardImage, class: &'static str) -> impl IntoView {
    view! { <img src=image.src alt=image.alt class=cn(&["size-full object-cover", class]) /> }
}

/// The image in its frame.
#[component]
fn CardPicture(image: HoverEffectCardImage, class: &'static str) -> impl IntoView {
    view! {
        <div class="relative aspect-[3/2] overflow-hidden">
            <CardImage image=image class=class />
        </div>
    }
}

/// The title, the text and the meta of a card.
#[component]
fn CardText(
    title: Signal<String>,
    description: MaybeProp<String>,
    meta: Option<ViewFn>,
) -> impl IntoView {
    let description_line = move || {
        let text = description.get()?;
        Some(view! { <p class="text-muted-foreground text-[13px]">{text}</p> })
    };
    let meta_line = meta.map(|meta| {
        view! {
            <div class="text-muted-foreground mt-2 flex items-center gap-2 text-xs">
                {meta.run()}
            </div>
        }
    });

    view! {
        <div class="flex flex-col gap-1 p-4">
            <h3 class="text-foreground text-sm font-medium text-balance">
                {move || title.get()}
            </h3>
            {description_line}
            {meta_line}
        </div>
    }
}

/// The card that tilts toward the mouse.
#[component]
fn TiltCard(
    href: MaybeProp<String>,
    title: Signal<String>,
    description: MaybeProp<String>,
    meta: Option<ViewFn>,
    image: Option<HoverEffectCardImage>,
    class: MaybeProp<String>,
) -> impl IntoView {
    let link = NodeRef::<A>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let pointer_x = RwSignal::new(CENTRE);
    let pointer_y = RwSignal::new(CENTRE);
    let smooth_x = use_spring_follow(CENTRE, TILT_SPRING);
    let smooth_y = use_spring_follow(CENTRE, TILT_SPRING);
    let move_to = move |x: f64, y: f64| {
        pointer_x.set(x);
        pointer_y.set(y);
        smooth_x.aim(x);
        smooth_y.aim(y);
    };
    let follow_pointer = move |event: ev::PointerEvent| {
        let is_mouse = event.pointer_type() == MOUSE;
        if !is_mouse {
            return;
        }
        let Some(link) = link.get_untracked() else {
            return;
        };
        let bounds = link.get_bounding_client_rect();
        let offset_x = f64::from(event.client_x()) - bounds.left();
        let offset_y = f64::from(event.client_y()) - bounds.top();
        let ratio_x = offset_x / bounds.width();
        let ratio_y = offset_y / bounds.height();
        move_to(ratio_x, ratio_y);
    };
    let settle = move |_| move_to(CENTRE, CENTRE);
    let tilt_style = move || {
        if should_reduce_motion.get() {
            return None;
        }
        let style = tilt_style_of(smooth_x.get(), smooth_y.get());
        Some(style)
    };
    let tilt_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[LINK, &caller_class])
    };
    let edge_light = move || edge_light_style_of(pointer_x.get(), pointer_y.get());

    view! {
        <a
            node_ref=link
            class=tilt_class
            on:pointermove=follow_pointer
            on:pointerleave=settle
            href=move || href.get()
        >
            <div class=cn(&[SURFACE, "h-full"]) style=tilt_style>
                {image.map(|image| view! { <CardPicture image=image class="" /> })}
                <CardText title=title description=description meta=meta />
                <span aria-hidden="true" class=EDGE_LIGHT style=edge_light></span>
            </div>
        </a>
    }
}

/// The card a line draws itself around.
#[component]
fn TraceCard(
    href: MaybeProp<String>,
    title: Signal<String>,
    description: MaybeProp<String>,
    meta: Option<ViewFn>,
    image: Option<HoverEffectCardImage>,
    class: Signal<String>,
) -> impl IntoView {
    let card = use_measured_size();
    let outline = move || {
        let size = card.size()?;
        let width = size.width;
        let height = size.height;
        let view_box = format!("0 0 {width} {height}");
        let path = rounded_outline_of(size);
        let outline = view! {
            <svg
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 size-full"
                viewBox=view_box
            >
                <path d=path pathLength="1" stroke-width="1.5" class=TRACE_PATH></path>
            </svg>
        };
        Some(outline)
    };

    view! {
        <a
            node_ref=card.node()
            class=move || class.get()
            href=move || href.get()
        >
            {image.map(|image| view! { <CardPicture image=image class="" /> })}
            <CardText title=title description=description meta=meta />
            {outline}
        </a>
    }
}
