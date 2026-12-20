use leptos::context::Provider;
use leptos::html::Img;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::dialog::{
    DialogBackdrop, DialogClose, DialogDescription, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle,
};
use ndekoui_leptos::icons::{Icon, IconProps, PlusIcon, XIcon};
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, MorphOptions, MorphShadow, MorphSide, MorphSwap, PresenceMotion,
    Target, Transition, use_morph, use_morph_group, use_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

/// One line of a feature's list.
#[derive(Clone)]
pub struct LinearModalPoint {
    pub title: String,
    pub description: String,
    /// Drawn in a tile before the text.
    pub icon: Option<Icon>,
}

/// A feature: what its card says, and what its dialog adds.
#[derive(Clone)]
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
#[derive(Clone)]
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

const DIALOG: &str = "[role=\"dialog\"]";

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
    #[prop(into)]
    features: Vec<LinearModalFeature>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The name of the dialog's close button for screen readers.
    #[prop(into, default = "Close".to_string())]
    close_label: String,
) -> impl IntoView {
    let close_label = StoredValue::new(close_label);
    let is_open = RwSignal::new(false);
    // Kept while the dialog closes.
    let active = RwSignal::new(None::<LinearModalFeature>);
    let transition = Signal::derive(move || transition_of(is_open.get()));
    let group = use_morph_group(is_open, transition, MorphSwap::Cut);
    let open_feature = Callback::new(move |feature: LinearModalFeature| {
        active.set(Some(feature));
        is_open.set(true);
    });
    let grid_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["grid gap-3 sm:grid-cols-2", &caller_class])
    };
    let cards = move || {
        let features = features.into_iter();
        let cards = features.map(|feature| {
            view! { <FeatureCard feature=feature on_open=open_feature /> }
        });
        cards.collect_view()
    };

    let story = move || {
        let feature = active.get()?;
        let close_label = close_label.get_value();
        let story =
            view! { <FeatureStory feature=feature is_open=is_open close_label=close_label /> };
        Some(story)
    };

    view! {
        <Provider value=group>
            <div class=grid_class>{cards()}</div>
            <DialogRoot open=is_open on_open_change=move |open| is_open.set(open)>
                <DialogPortal>
                    <DialogBackdrop class=BACKDROP />
                    <div class="fixed inset-0 z-50 flex overflow-y-auto p-4 sm:p-8">
                        <DialogPopup class=MODAL>
                            {story}
                        </DialogPopup>
                    </div>
                </DialogPortal>
            </DialogRoot>
        </Provider>
    }
}

/// The card of a feature, which turns into its dialog.
#[component]
fn FeatureCard(
    feature: LinearModalFeature,
    on_open: Callback<LinearModalFeature>,
) -> impl IntoView {
    let frame = use_morph(MorphOptions::source(frame_name(&feature.id)));
    let image = use_morph(MorphOptions::source(image_name(&feature.id)));
    let title = use_morph(MorphOptions::source(title_name(&feature.id)));
    let summary = use_morph(beside(MorphSide::Source));
    let plus = use_morph(beside(MorphSide::Source));
    let opened = feature.clone();

    view! {
        <button
            type="button"
            aria-haspopup="dialog"
            node_ref=frame
            on:click=move |_| on_open.run(opened.clone())
            class=CARD
            style=CARD_STYLE
        >
            <img
                node_ref=image
                src=feature.image.src
                alt=feature.image.alt
                class="aspect-video w-full object-cover"
            />
            <span class="flex items-end gap-3 p-4">
                <span class="flex min-w-0 flex-1 flex-col gap-1">
                    <span node_ref=title class="text-foreground w-fit text-sm font-medium">
                        {feature.title}
                    </span>
                    <span node_ref=summary class="text-muted-foreground text-[13px]">
                        {feature.summary}
                    </span>
                </span>
                <span node_ref=plus aria-hidden="true" class=PLUS_TILE>
                    <PlusIcon class="size-3.5" />
                </span>
            </span>
        </button>
    }
}

/// What the dialog of the open feature shows.
#[component]
fn FeatureStory(
    feature: LinearModalFeature,
    is_open: RwSignal<bool>,
    close_label: String,
) -> impl IntoView {
    let picture = NodeRef::<Img>::new();
    let frame = use_morph(MorphOptions {
        shadow: Some(MOVING_SHADOW),
        ..MorphOptions::layer(frame_name(&feature.id))
    });
    let image = use_morph(MorphOptions::layer(image_name(&feature.id)));
    let title = use_morph(MorphOptions::layer(title_name(&feature.id)));
    let content = use_morph(beside(MorphSide::Layer));
    // The dialog's part draws the popup and its title: the morph finds them
    // around the picture. Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(picture) = picture.get() else {
            return;
        };
        let Ok(Some(popup)) = picture.closest(DIALOG) else {
            return;
        };
        if let Ok(Some(heading)) = popup.query_selector("h2") {
            title.take(heading);
        }
        let style = HtmlElement::style(popup.unchecked_ref());
        let _ = style.set_property("border-radius", MODAL_RADIUS);
        let _ = style.set_property("box-shadow", MODAL_SHADOW);
        frame.take(popup);
    });
    let is_shown = RwSignal::new(false);
    Effect::new(move |_| is_shown.set(is_open.get()));
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || content_motion(should_reduce_motion.get()));
    let presence = use_presence(is_shown, motion);
    let close_button = button_variants(ButtonVariant::Outline, ButtonSize::IconSm);
    let close_class = cn(&[&close_button, "absolute top-3 right-3"]);
    let description = StoredValue::new(feature.description);
    let points = StoredValue::new(feature.points);
    let has_points = points.with_value(|points| !points.is_empty());
    let point_rows = move || {
        let points = points.get_value().into_iter();
        let rows = points.map(|point| view! { <PointRow point=point /> });
        rows.collect_view()
    };

    view! {
        <img
            node_ref=BothNodes(picture, image)
            src=feature.image.src
            alt=feature.image.alt
            class="aspect-video w-full object-cover"
        />
        <DialogClose class=close_class attr:data-slot="button" attr:aria-label=close_label>
            <XIcon />
        </DialogClose>
        <div class="flex flex-col gap-2 p-6">
            <DialogTitle class="text-foreground w-fit text-lg font-semibold text-balance">
                {feature.title}
            </DialogTitle>
            <Show when=move || presence.is_mounted()>
                <div
                    node_ref=BothNodes(content, presence.node())
                    style=move || presence.style()
                    class="flex flex-col gap-5"
                >
                    <DialogDescription class="text-muted-foreground text-[13px] leading-relaxed">
                        {description.get_value()}
                    </DialogDescription>
                    {has_points
                        .then(|| view! { <ul class="flex flex-col gap-4">{point_rows()}</ul> })}
                </div>
            </Show>
        </div>
    }
}

/// One line of the dialog's list.
#[component]
fn PointRow(point: LinearModalPoint) -> impl IntoView {
    let icon_tile = point.icon.map(|draw_icon| {
        let icon_props = IconProps::builder().class("size-4").build();
        view! {
            <span class="keycap-3d text-muted-foreground grid size-8 shrink-0 place-items-center rounded-lg">
                {draw_icon(icon_props)}
            </span>
        }
    });

    view! {
        <li class="flex gap-3">
            {icon_tile}
            <span class="flex flex-col gap-0.5">
                <span class="text-foreground text-[13px] font-medium">{point.title}</span>
                <span class="text-muted-foreground text-[13px]">{point.description}</span>
            </span>
        </li>
    }
}
