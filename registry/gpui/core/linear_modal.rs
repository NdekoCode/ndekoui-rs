use gpui::Role;
use ndekoui_gpui::control::{Attributes, use_focus_handle};
use ndekoui_gpui::icons::{Icon, PlusIcon, XIcon};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Morph, MorphOptions, MorphSwap, PresenceMotion, Target, Transition,
    use_morph, use_morph_group, use_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    DialogClose, DialogDescription, DialogRoot, DialogTitle, Modal, dialog_root, float_modal,
    use_dialog,
};
use ndekoui_gpui::layer::{
    BareButton, bare_button, floating, mark_trigger, use_popup_focus, use_stage,
};

#[derive(Clone)]
pub struct LinearModalPoint {
    pub title: String,
    pub description: String,
    pub icon: Option<Icon>,
}

#[derive(Clone)]
pub struct LinearModalFeature {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub description: String,
    pub image: LinearModalImage,
    pub points: Vec<LinearModalPoint>,
}

#[derive(Clone, PartialEq)]
pub struct LinearModalImage {
    pub src: String,
    pub alt: String,
}

const OPEN: Transition = Transition::spring(0.36, 0.0);

const CLOSE: Transition = Transition::spring(0.28, 0.0);

const CLOSE_MS: u64 = 280;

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

const CARD: &str = "card";

const CARD_RADIUS: f32 = 14.0;

const MODAL_RADIUS: f32 = 18.0;

const PICTURE_RATIO: f32 = 16.0 / 9.0;

fn frame_name(id: &str) -> String {
    format!("{id}-frame")
}

fn image_name(id: &str) -> String {
    format!("{id}-image")
}

fn title_name(id: &str) -> String {
    format!("{id}-title")
}

fn framed(options: MorphOptions, radius: f32) -> MorphOptions {
    MorphOptions {
        radius: Some(f64::from(radius)),
        ..options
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

fn card_look() -> Look {
    let theme = theme();
    let near = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0));
    let nearest = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.03)).blur_radius(px(1.0));
    Look::new()
        .flex()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(px(CARD_RADIUS))
        .bg(theme.card)
        .text_left()
        .text_color(theme.card_foreground)
        .cursor_pointer()
        .shadow_css(&[near, nearest])
        .focus_visible(move |look| look.outline(px(2.0), theme.ring).outline_offset(px(2.0)))
}

fn modal_look() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(24.0), black().opacity(0.28))
        .blur_radius(px(48.0))
        .spread_radius(px(-16.0));
    Look::new()
        .relative()
        .flex()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(px(MODAL_RADIUS))
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .shadow_css(&[shade])
}

fn picture_look() -> Look {
    Look::new()
        .w_full()
        .aspect_ratio(PICTURE_RATIO)
        .rounded_t_inherit()
        .object_fit(ObjectFit::Cover)
}

fn picture(image: LinearModalImage, morph: Morph) -> impl IntoElement {
    img(SharedString::from(image.src))
        .look(cn([picture_look(), morph.look()]))
        .id("picture")
        .role(Role::Image)
        .aria_label(image.alt)
        .carried(morph)
}

fn plus_tile() -> impl IntoElement {
    let ink = theme().foreground;
    let tile = Look::new()
        .keycap_3d()
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover(CARD, move |look| look.text_color(ink));
    let icon = PlusIcon::new().look(Look::new().size_3p5());
    div().look(tile).child(icon)
}

pub struct LinearModal {
    key: Key,
    features: Vec<LinearModalFeature>,
    look: Look,
    close_label: SharedString,
}

component!(LinearModal);
ndekoui_gpui::default_new!(LinearModal);

impl LinearModal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            features: Vec::new(),
            look: Look::new(),
            close_label: SharedString::from("Close"),
        }
    }

    pub fn features(mut self, features: Vec<LinearModalFeature>) -> Self {
        self.features = features;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn close_label(mut self, close_label: impl Into<SharedString>) -> Self {
        self.close_label = close_label.into();
        self
    }
}

impl RenderOnce for LinearModal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let active = use_signal(window, cx, || None::<LinearModalFeature>);
        let is_shown = is_open.get();
        let transition = transition_of(is_shown);
        let group = use_morph_group(window, cx, is_shown, transition, MorphSwap::Cut);
        let cards = self.features.into_iter().map(|feature| FeatureCard {
            key: Key::here().named(SharedString::from(feature.id.clone())),
            feature,
            is_open,
            active,
        });
        let grid = Look::new().grid().gap_3().sm(|look| look.grid_cols(2));
        let grid = div().look(cn([grid, self.look])).children(cards);
        let layer = active.get().map(|feature| FeatureLayer {
            key: Key::here(),
            feature,
            close_label: self.close_label,
        });
        let layer = layer.map(IntoElement::into_any_element);
        let root = DialogRoot {
            open: Some(is_shown),
            default_open: false,
            on_open_change: Some(Callback::new(move |open| is_open.set(open))),
            is_alert: false,
            children: layer.into_iter().collect(),
        };
        let root = dialog_root(window, cx, root);
        provide(group, div().child(grid).child(root))
    }
}

struct FeatureCard {
    key: Key,
    feature: LinearModalFeature,
    is_open: Signal<bool>,
    active: Signal<Option<LinearModalFeature>>,
}

component!(FeatureCard);

impl RenderOnce for FeatureCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme();
        let feature = self.feature;
        let is_open = self.is_open;
        let active = self.active;
        let frame = MorphOptions::source(frame_name(&feature.id));
        let frame = use_morph(window, cx, framed(frame, CARD_RADIUS));
        let image = use_morph(window, cx, MorphOptions::source(image_name(&feature.id)));
        let title = use_morph(window, cx, MorphOptions::source(title_name(&feature.id)));
        let mut attributes = Attributes::new("linear-modal-card");
        attributes.set_label(SharedString::from(feature.title.clone()));
        let button = BareButton {
            attributes,
            look: cn([card_look(), frame.look()]),
            disabled: false,
            focusable_when_disabled: false,
        };
        let opened = feature.clone();
        let button = bare_button(window, cx, button, move |_, _, _| {
            active.set(Some(opened.clone()));
            is_open.set(true);
        });
        let picture = picture(feature.image, image);
        let name = Look::new()
            .w_fit()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground);
        let name = div()
            .look(cn([name, title.look()]))
            .child(feature.title)
            .carried(title);
        let summary = div()
            .text_size(px(13.0))
            .text_color(theme.muted_foreground)
            .child(feature.summary);
        let texts = div()
            .flex()
            .min_w_0()
            .flex_1()
            .flex_col()
            .gap_1()
            .child(name)
            .child(summary);
        let foot = div()
            .flex()
            .items_end()
            .gap_3()
            .p_4()
            .child(texts)
            .child(plus_tile());
        mark_trigger(button, false)
            .group(CARD)
            .child(picture)
            .child(foot)
            .carried(frame)
    }
}

struct FeatureLayer {
    key: Key,
    feature: LinearModalFeature,
    close_label: SharedString,
}

component!(FeatureLayer);

impl RenderOnce for FeatureLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let stage = use_stage(window, cx, layer.is_open(), CLOSE_MS);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        if !stage.is_mounted {
            return floating(None);
        }
        let place = Look::new()
            .w_calc(1.0, px(-32.0))
            .max_w(rems(36.0))
            .max_h(vh(100.0) - px(32.0))
            .overflow_y_scroll();
        let story = FeatureStory {
            key: Key::here(),
            feature: self.feature,
            is_open: layer.is_open(),
            close_label: self.close_label,
        };
        let popup = context
            .popup(Attributes::new("linear-modal"), place)
            .child(story);
        let modal = Modal {
            context,
            stage,
            inside,
            veil: Look::new(),
            popup,
        };
        float_modal(modal, window)
    }
}

struct FeatureStory {
    key: Key,
    feature: LinearModalFeature,
    is_open: bool,
    close_label: SharedString,
}

component!(FeatureStory);

impl RenderOnce for FeatureStory {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let feature = self.feature;
        let frame = MorphOptions::layer(frame_name(&feature.id));
        let frame = use_morph(window, cx, framed(frame, MODAL_RADIUS));
        let image = use_morph(window, cx, MorphOptions::layer(image_name(&feature.id)));
        let title = use_morph(window, cx, MorphOptions::layer(title_name(&feature.id)));
        let picture = picture(feature.image, image);
        let card = theme().card;
        let muted = theme().muted;
        // A full surface: the button sits on a picture of any colour.
        let corner = Look::new()
            .absolute()
            .top_3()
            .right_3()
            .hover(move |look| look.bg(muted))
            .dark(move |look| look.bg(card).hover(move |look| look.bg(muted)));
        let close_look = button_variants(ButtonVariant::Outline, ButtonSize::IconSm);
        let close = DialogClose::new()
            .look(cn([close_look, corner]))
            .aria_label(self.close_label)
            .child(XIcon::new());
        let name_look = Look::new()
            .text_color(theme().foreground)
            .line_height(rems(1.75));
        let name = DialogTitle::new().look(name_look).child(feature.title);
        let name = div()
            .look(cn([Look::new().w_fit(), title.look()]))
            .child(name)
            .carried(title);
        let details = FeatureDetails {
            key: Key::here(),
            description: feature.description,
            points: feature.points,
            is_open: self.is_open,
        };
        let texts = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_6()
            .child(name)
            .child(details);
        div()
            .look(cn([modal_look(), frame.look()]))
            .child(picture)
            .child(texts)
            .child(close)
            .carried(frame)
    }
}

struct FeatureDetails {
    key: Key,
    description: String,
    points: Vec<LinearModalPoint>,
    is_open: bool,
}

component!(FeatureDetails);

impl RenderOnce for FeatureDetails {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = prefers_reduced_motion(cx);
        let is_shown = use_signal(window, cx, || false);
        use_reactive_effect(window, cx, self.is_open, move |is_open| {
            is_shown.set(is_open);
        });
        let presence = use_presence(window, cx, is_shown.get(), content_motion(is_still));
        let has_points = !self.points.is_empty();
        div().when(presence.is_mounted(), |details| {
            let description = DialogDescription::new()
                .look(Look::new().line_height(relative(1.625)))
                .child(self.description);
            let content = div()
                .look(cn([Look::new().flex().flex_col().gap_5(), presence.look()]))
                .child(description)
                .when(has_points, |content| {
                    let points = self.points.into_iter().map(point_row);
                    content.child(div().flex().flex_col().gap_4().children(points))
                });
            details.child(content.carried(presence))
        })
    }
}

fn point_row(point: LinearModalPoint) -> impl IntoElement {
    let theme = theme();
    let icon = point.icon.map(|icon| {
        let tile = Look::new()
            .keycap_3d()
            .flex()
            .size_8()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded(theme.radius_lg)
            .text_color(theme.muted_foreground);
        let icon = icon.draw().look(Look::new().size_4());
        div().look(tile).child(icon)
    });
    let title = div()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.foreground)
        .child(point.title);
    let description = div()
        .text_color(theme.muted_foreground)
        .child(point.description);
    let texts = div()
        .flex()
        .min_w_0()
        .flex_col()
        .gap_0p5()
        .text_size(px(13.0))
        .child(title)
        .child(description);
    div().flex().gap_3().children(icon).child(texts)
}
