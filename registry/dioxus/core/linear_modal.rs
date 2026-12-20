use dioxus::prelude::*;
use ndekoui_dioxus::dialog::{
    DialogBackdrop, DialogClose, DialogDescription, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle,
};
use ndekoui_dioxus::icons::{Icon, IconProps, PlusIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, MorphOptions, MorphShadow, MorphSide, MorphSwap, PresenceMotion, Target,
    Transition, use_morph, use_morph_group, use_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

/// One line of a feature's list.
#[derive(Clone)]
pub struct LinearModalPoint {
    pub title: String,
    pub description: String,
    /// Drawn in a tile before the text.
    pub icon: Option<Icon>,
}

/// Two points are the same when they say the same with the same icon.
impl PartialEq for LinearModalPoint {
    fn eq(&self, other: &Self) -> bool {
        let same_title = self.title == other.title;
        let same_description = self.description == other.description;
        let same_text = same_title && same_description;
        same_text && is_same_icon(self.icon, other.icon)
    }
}

fn is_same_icon(first: Option<Icon>, second: Option<Icon>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => std::ptr::fn_addr_eq(first, second),
        (None, None) => true,
        _ => false,
    }
}

/// A feature: what its card says, and what its dialog adds.
#[derive(Clone, PartialEq)]
pub struct LinearModalFeature {
    /// What names the feature among the others: the card and the dialog
    /// share it.
    pub id: String,
    pub title: String,
    /// The line of the card.
    pub summary: String,
    /// The text of the dialog.
    pub description: String,
    pub image: LinearModalImage,
    /// The list under the text of the dialog.
    pub points: Vec<LinearModalPoint>,
}

/// The picture of a feature.
#[derive(Clone, PartialEq)]
pub struct LinearModalImage {
    pub src: String,
    pub alt: String,
}

const OPEN: Transition = Transition::spring(0.36, 0.0);

const CLOSE: Transition = Transition::spring(0.28, 0.0);

const CONTENT_IN: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CONTENT_DELAY: f64 = 0.12;

const CONTENT_IN_STILL: Transition =
    Transition::tween(0.15, CubicBezier::new(0.42, 0.0, 0.58, 1.0));

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CARD: &str = concat!(
    "group/card flex w-full cursor-pointer flex-col overflow-hidden bg-card text-left text-card-foreground ",
    "outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
);

/// The radius and the shadow go through the style, where the morph finds
/// them and keeps their size as the frame stretches.
const CARD_STYLE: &str =
    "border-radius:14px;box-shadow:0 1px 2px rgba(0, 0, 0, 0.06), 0 1px 1px rgba(0, 0, 0, 0.03)";

const MODAL_RADIUS: &str = "18px";

const MODAL_SHADOW: &str = "0 24px 48px -16px rgba(0, 0, 0, 0.28)";

const MOVING_SHADOW: MorphShadow = MorphShadow {
    x: 0.0,
    y: 24.0,
    blur: 48.0,
    spread: -16.0,
    color: "rgba(0, 0, 0, 0.28)",
};

const PLUS_TILE: &str = concat!(
    "keycap-3d grid size-7 shrink-0 place-items-center rounded-full text-muted-foreground ",
    "transition-colors duration-150 group-hover/card:text-foreground",
);

const MODAL: &str = "relative m-auto flex w-full max-w-xl flex-col overflow-hidden bg-card text-card-foreground outline-none";

const BACKDROP: &str = concat!(
    "fixed inset-0 z-50 bg-black/40 backdrop-blur-xs ",
    "transition-opacity duration-200 ease-[cubic-bezier(0.42,0,0.58,1)] data-starting-style:opacity-0 data-ending-style:opacity-0 data-ending-style:duration-150",
);

fn frame_name(id: &str) -> String {
    format!("{id}-frame")
}

fn image_name(id: &str) -> String {
    format!("{id}-image")
}

fn title_name(id: &str) -> String {
    format!("{id}-title")
}

/// A part that only keeps its place beside the ones around it.
fn beside(side: MorphSide) -> MorphOptions {
    MorphOptions {
        name: None,
        side,
        keeps_size: true,
        shadow: None,
    }
}

fn transition_of(is_open: bool) -> Transition {
    if is_open {
        return OPEN;
    }
    CLOSE
}

fn content_motion(should_reduce_motion: bool) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: FADED,
        animate: OPAQUE,
        exit: FADED,
        transition: CONTENT_IN,
        delay: CONTENT_DELAY,
        // It stays, out of sight, so the dialog keeps its size as it closes.
        exit_transition: CLOSE,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return PresenceMotion {
            transition: CONTENT_IN_STILL,
            delay: 0.0,
            ..motion
        };
    }
    motion
}

/// Feature cards that each grow into a dialog with the whole story, and
/// shrink back into their place.
#[component]
pub fn LinearModal(
    /// The features, one card each.
    features: Vec<LinearModalFeature>,
    #[props(into)] class: Option<String>,
    /// The name of the dialog's close button for screen readers.
    #[props(into, default = "Close".to_string())]
    close_label: String,
) -> Element {
    let mut is_open = use_signal(|| false);
    // Kept while the dialog closes.
    let mut active = use_signal(|| None::<LinearModalFeature>);
    let group = use_morph_group(is_open(), transition_of(is_open()), MorphSwap::Cut);
    use_context_provider(|| group);
    let open_feature = move |feature: LinearModalFeature| {
        active.set(Some(feature));
        is_open.set(true);
    };
    let caller_class = class.unwrap_or_default();

    rsx! {
        div { class: cn(&["grid gap-3 sm:grid-cols-2", &caller_class]),
            for feature in features {
                FeatureCard {
                    key: "{feature.id}",
                    feature,
                    on_open: open_feature,
                }
            }
        }
        DialogRoot { open: is_open(), on_open_change: move |open| is_open.set(open),
            DialogPortal {
                DialogBackdrop { class: BACKDROP }
                div { class: "fixed inset-0 z-50 flex overflow-y-auto p-4 sm:p-8",
                    if let Some(feature) = active() {
                        FeatureStory { feature, is_open: is_open(), close_label }
                    }
                }
            }
        }
    }
}

/// The card of a feature, which turns into its dialog.
#[component]
fn FeatureCard(feature: LinearModalFeature, on_open: EventHandler<LinearModalFeature>) -> Element {
    let frame = use_morph(MorphOptions::source(frame_name(&feature.id)));
    let image = use_morph(MorphOptions::source(image_name(&feature.id)));
    let title = use_morph(MorphOptions::source(title_name(&feature.id)));
    let summary = use_morph(beside(MorphSide::Source));
    let plus = use_morph(beside(MorphSide::Source));
    let opened = feature.clone();

    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            onclick: move |_| on_open.call(opened.clone()),
            class: CARD,
            style: CARD_STYLE,
            "data-ndekoui-morph": frame.mark(),
            onmounted: move |_| frame.on_mounted(),
            img {
                src: feature.image.src,
                alt: feature.image.alt,
                class: "aspect-video w-full object-cover",
                "data-ndekoui-morph": image.mark(),
                onmounted: move |_| image.on_mounted(),
            }
            span { class: "flex items-end gap-3 p-4",
                span { class: "flex min-w-0 flex-1 flex-col gap-1",
                    span {
                        class: "text-foreground w-fit text-sm font-medium",
                        "data-ndekoui-morph": title.mark(),
                        onmounted: move |_| title.on_mounted(),
                        {feature.title}
                    }
                    span {
                        class: "text-muted-foreground text-[13px]",
                        "data-ndekoui-morph": summary.mark(),
                        onmounted: move |_| summary.on_mounted(),
                        {feature.summary}
                    }
                }
                span {
                    aria_hidden: "true",
                    class: PLUS_TILE,
                    "data-ndekoui-morph": plus.mark(),
                    onmounted: move |_| plus.on_mounted(),
                    PlusIcon { class: "size-3.5" }
                }
            }
        }
    }
}

/// The dialog of the open feature.
#[component]
fn FeatureStory(feature: LinearModalFeature, is_open: bool, close_label: String) -> Element {
    let frame = use_morph(MorphOptions {
        shadow: Some(MOVING_SHADOW),
        ..MorphOptions::layer(frame_name(&feature.id))
    });
    let image = use_morph(MorphOptions::layer(image_name(&feature.id)));
    let title = use_morph(MorphOptions::layer(title_name(&feature.id)));
    // The dialog's parts draw the popup and its title: they come into the
    // page with the picture.
    let picture_mounted = move |_| {
        frame.on_mounted();
        image.on_mounted();
        title.on_mounted();
    };
    let close_button = button_variants(ButtonVariant::Outline, ButtonSize::IconSm);

    rsx! {
        DialogPopup {
            class: MODAL,
            border_radius: MODAL_RADIUS,
            box_shadow: MODAL_SHADOW,
            "data-ndekoui-morph": frame.mark(),
            img {
                src: feature.image.src,
                alt: feature.image.alt,
                class: "aspect-video w-full object-cover",
                "data-ndekoui-morph": image.mark(),
                onmounted: picture_mounted,
            }
            DialogClose {
                class: cn(&[&close_button, "absolute top-3 right-3"]),
                "data-slot": "button",
                aria_label: close_label,
                XIcon {}
            }
            div { class: "flex flex-col gap-2 p-6",
                DialogTitle {
                    class: "text-foreground w-fit text-lg font-semibold text-balance",
                    "data-ndekoui-morph": title.mark(),
                    {feature.title}
                }
                FeatureDetails {
                    description: feature.description,
                    points: feature.points,
                    is_open,
                }
            }
        }
    }
}

/// The text and the list, which fade in once the dialog is on its way.
#[component]
fn FeatureDetails(description: String, points: Vec<LinearModalPoint>, is_open: bool) -> Element {
    let content = use_morph(beside(MorphSide::Layer));
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_shown = use_signal(|| false);
    // Shown from an effect, so the entry plays. Effects run once the page
    // has the render, and never on the server.
    use_effect(use_reactive((&is_open,), move |(is_open,)| {
        is_shown.set(is_open);
    }));
    let presence = use_presence(is_shown(), content_motion(should_reduce_motion()));
    let has_points = !points.is_empty();
    let mounted = move |event| {
        presence.on_mounted(event);
        content.on_mounted();
    };

    rsx! {
        if presence.is_mounted() {
            div {
                class: "flex flex-col gap-5",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                "data-ndekoui-morph": content.mark(),
                onmounted: mounted,
                DialogDescription { class: "text-muted-foreground text-[13px] leading-relaxed",
                    {description}
                }
                if has_points {
                    ul { class: "flex flex-col gap-4",
                        for point in points {
                            PointRow { key: "{point.title}", point }
                        }
                    }
                }
            }
        }
    }
}

/// One line of the dialog's list.
#[component]
fn PointRow(point: LinearModalPoint) -> Element {
    let icon = point.icon.map(|draw_icon| {
        draw_icon(IconProps {
            class: Some("size-4".to_string()),
            ..Default::default()
        })
    });

    rsx! {
        li { class: "flex gap-3",
            if let Some(icon) = icon {
                span { class: "keycap-3d text-muted-foreground grid size-8 shrink-0 place-items-center rounded-lg",
                    {icon}
                }
            }
            span { class: "flex flex-col gap-0.5",
                span { class: "text-foreground text-[13px] font-medium", {point.title} }
                span { class: "text-muted-foreground text-[13px]", {point.description} }
            }
        }
    }
}
