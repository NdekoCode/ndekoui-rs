use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    MeasuredSize, SpringOptions, use_measured_size, use_page_script, use_spring_follow,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

/// Sends the mouse's place on the card, from 0 to 1 on each side.
const FOLLOW_MOUSE: &str = r#"
listen(element, "pointermove", (event) => {
  if (event.pointerType !== "mouse") {
    return;
  }
  const bounds = element.getBoundingClientRect();
  const across = (event.clientX - bounds.left) / bounds.width;
  const down = (event.clientY - bounds.top) / bounds.height;
  dioxus.send([across, down]);
});
"#;

/// A link card that answers the pointer with one of four effects.
#[component]
pub fn HoverEffectCard(
    /// What the card does under the pointer.
    effect: HoverEffect,
    /// Where the card leads.
    #[props(into)]
    href: Option<String>,
    #[props(into)] title: String,
    #[props(into)] description: Option<String>,
    /// A line under the text, or the panel that rises over the image.
    meta: Option<Element>,
    /// The picture at the top of the card.
    image: Option<HoverEffectCardImage>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_class = class.clone().unwrap_or_default();
    let card_class = cn(&[LINK, SURFACE, &caller_class]);
    match effect {
        HoverEffect::Zoom => rsx! {
            a { class: card_class, href,
                CardPicture { image, class: ZOOMING_IMAGE }
                CardText { title, description, meta }
            }
        },
        HoverEffect::Rise => rsx! {
            a { class: card_class, href,
                div { class: "bg-foreground/[0.03] relative aspect-[4/3] overflow-hidden",
                    if let Some(image) = image {
                        CardImage { image }
                    }
                    if let Some(meta) = meta {
                        div { class: RISING_PANEL, {meta} }
                    }
                }
                CardText { title, description }
            }
        },
        HoverEffect::Tilt => rsx! {
            TiltCard { href, title, description, meta, image, class }
        },
        HoverEffect::Trace => rsx! {
            TraceCard { href, title, description, meta, image, class: card_class }
        },
    }
}

/// The image, over the whole of its frame.
#[component]
fn CardImage(image: HoverEffectCardImage, #[props(default)] class: &'static str) -> Element {
    rsx! {
        img { src: image.src, alt: image.alt, class: cn(&["size-full object-cover", class]) }
    }
}

/// The image in its frame, if the card has one.
#[component]
fn CardPicture(
    image: Option<HoverEffectCardImage>,
    #[props(default)] class: &'static str,
) -> Element {
    rsx! {
        if let Some(image) = image {
            div { class: "relative aspect-[3/2] overflow-hidden",
                CardImage { image, class }
            }
        }
    }
}

/// The title, the text and the meta of a card.
#[component]
fn CardText(title: String, description: Option<String>, meta: Option<Element>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1 p-4",
            h3 { class: "text-foreground text-sm font-medium text-balance", {title} }
            if let Some(description) = description {
                p { class: "text-muted-foreground text-[13px]", {description} }
            }
            if let Some(meta) = meta {
                div { class: "text-muted-foreground mt-2 flex items-center gap-2 text-xs", {meta} }
            }
        }
    }
}

/// The card that tilts toward the mouse.
#[component]
fn TiltCard(
    href: Option<String>,
    title: String,
    description: Option<String>,
    meta: Option<Element>,
    image: Option<HoverEffectCardImage>,
    class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut pointer_x = use_signal(|| CENTRE);
    let mut pointer_y = use_signal(|| CENTRE);
    let reduces_motion = should_reduce_motion();
    let smooth_x = use_spring_follow(CENTRE, TILT_SPRING);
    let smooth_y = use_spring_follow(CENTRE, TILT_SPRING);
    let mut move_to = move |x: f64, y: f64| {
        pointer_x.set(x);
        pointer_y.set(y);
        smooth_x.aim(x);
        smooth_y.aim(y);
    };
    let page = use_page_script(FOLLOW_MOUSE, move |(across, down): (f64, f64)| {
        move_to(across, down);
    });
    let settle = move |_| move_to(CENTRE, CENTRE);
    let tilt_style = (!reduces_motion).then(|| tilt_style_of(smooth_x.get(), smooth_y.get()));
    let edge_light = edge_light_style_of(pointer_x(), pointer_y());
    let caller_class = class.unwrap_or_default();

    rsx! {
        a {
            class: cn(&[LINK, &caller_class]),
            href,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            onpointerleave: settle,
            div { class: cn(&[SURFACE, "h-full"]), style: tilt_style,
                CardPicture { image }
                CardText { title, description, meta }
                span { aria_hidden: "true", class: EDGE_LIGHT, style: edge_light }
            }
        }
    }
}

/// The card a line draws itself around.
#[component]
fn TraceCard(
    href: Option<String>,
    title: String,
    description: Option<String>,
    meta: Option<Element>,
    image: Option<HoverEffectCardImage>,
    class: String,
) -> Element {
    let card = use_measured_size();

    rsx! {
        a { class, href, onresize: move |event| card.measure(event),
            CardPicture { image }
            CardText { title, description, meta }
            if let Some(size) = card.size() {
                svg {
                    "aria-hidden": "true",
                    class: "pointer-events-none absolute inset-0 size-full",
                    view_box: "0 0 {size.width} {size.height}",
                    path {
                        d: rounded_outline_of(size),
                        path_length: "1",
                        stroke_width: "1.5",
                        class: TRACE_PATH,
                    }
                }
            }
        }
    }
}
