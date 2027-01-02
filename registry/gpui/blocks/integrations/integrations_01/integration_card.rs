use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon, RefreshCwIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::BrandLogo;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{APPROVER, Integration, category_label_of, name_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConnectState {
    Idle,
    Connecting,
    Connected,
    Failed,
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FOLDED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const UNFOLDED: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: UNFOLDED,
    exit: FOLDED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn connected_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
        .ring_color(theme().success.opacity(0.25))
        .shadow_none()
        .dark(|look| look.bg(theme().success.opacity(0.15)))
        .disabled(undimmed_success)
        .when_data("disabled", undimmed_success)
}

/// The disabled button is faded colour by colour: all of them come back.
fn undimmed_success(look: Look) -> Look {
    let share = if theme().is_dark { 0.15 } else { 0.1 };
    look.opacity(1.0)
        .bg(theme().success.opacity(share))
        .text_color(theme().success_foreground)
        .ring_color(theme().success.opacity(0.25))
}

fn undimmed_primary(look: Look) -> Look {
    look.opacity(1.0)
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
}

fn busy_look() -> Look {
    Look::new()
        .disabled(undimmed_primary)
        .when_data("disabled", undimmed_primary)
}

fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

fn label_of(state: ConnectState) -> &'static str {
    match state {
        ConnectState::Connecting => "Connecting",
        ConnectState::Connected => "Connected",
        ConnectState::Failed => "Try again",
        ConnectState::Idle => "Connect",
    }
}

fn glyphs_of(state: ConnectState) -> Vec<&'static str> {
    match state {
        ConnectState::Connecting => vec!["connecting"],
        ConnectState::Connected => vec!["connected"],
        ConnectState::Failed => vec!["failed"],
        ConnectState::Idle => Vec::new(),
    }
}

fn glyph_icon(key: &str) -> AnyElement {
    match key {
        "connecting" => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        "connected" => CheckIcon::new().into_any_element(),
        _ => RefreshCwIcon::new().into_any_element(),
    }
}

fn look_of(state: ConnectState) -> Look {
    match state {
        ConnectState::Connected => connected_look(),
        ConnectState::Connecting => busy_look(),
        _ => Look::new(),
    }
}

fn is_locked_of(state: ConnectState) -> bool {
    matches!(state, ConnectState::Connecting | ConnectState::Connected)
}

struct GlyphRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(glyph_icon(glyph))
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(label).carried(presence)
    }
}

#[allow(dead_code)]
struct ConnectButton {
    key: Key,
    name: &'static str,
    state: ConnectState,
    error_id: String,
    on_connect: EventHandler<()>,
}

component!(ConnectButton);

#[allow(dead_code)]
impl ConnectButton {
    #[track_caller]
    pub fn new(state: ConnectState) -> Self {
        Self {
            key: Key::here(),
            name: "",
            state,
            error_id: String::new(),
            on_connect: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn error_id(mut self, error_id: impl Into<String>) -> Self {
        self.error_id = error_id.into();
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(()) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }
}

impl RenderOnce for ConnectButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            state,
            on_connect,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let label = label_of(state);
        let glyphs = glyphs_of(state);
        let is_locked = is_locked_of(state);
        let look = look_of(state);
        let aria_label = format!("{label}: {name}");
        let glyph_list = use_presence_list(
            window,
            cx,
            &glyphs,
            |glyph: &&'static str| *glyph,
            PresenceMode::PopLayout,
        );
        let glyph_rows = glyph_list.rows();
        let label_list = use_swap(window, cx, &label, |label: &&'static str| *label);
        let label_rows = label_list.rows();
        Button::new()
            .look(look)
            .size(ButtonSize::Sm)
            .disabled(is_locked)
            .focusable_when_disabled(true)
            .aria_label(aria_label)
            .on_click(move |_| on_connect.call(()))
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().relative().flex().items_center().gap_1p5())
                    .children(glyph_rows.into_iter().map(|row| {
                        GlyphRow::new(row.presence, variants)
                            .key(row.key)
                            .glyph(row.item)
                    }))
                    .children(label_rows.into_iter().map(|row| {
                        LabelRow::new(row.presence, variants)
                            .key(row.key)
                            .label(row.item)
                    })),
            )
    }
}

pub struct IntegrationCard {
    key: Key,
    integration: &'static Integration,
    state: ConnectState,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
}

component!(IntegrationCard);

#[allow(dead_code)]
impl IntegrationCard {
    #[track_caller]
    pub fn new(integration: &'static Integration, state: ConnectState) -> Self {
        Self {
            key: Key::here(),
            integration,
            state,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
        }
    }

    pub fn on_connect(mut self, on_connect: impl Fn(()) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(()) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }
}

impl RenderOnce for IntegrationCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            integration,
            state,
            on_connect,
            on_disconnect,
            ..
        } = self;

        let error_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let swap_variants = swap_variants_of(reduce);
        let height_presence = height_presence_of(reduce);
        let category_label = category_label_of(integration.category);
        let name = name_of(integration);
        let is_connected = state == ConnectState::Connected;
        let is_failed = state == ConnectState::Failed;
        let approval = use_presence(window, cx, is_failed, height_presence);
        let disconnect_presence = use_presence(window, cx, is_connected, swap_variants);
        let look = cn([
            card_surface_look(),
            Look::new().flex().h_full().flex_col().p_4(),
        ]);
        let approval_text = format!(
            "{name} needs a workspace owner to approve it. A request went to {APPROVER}. Try again once they approve."
        );
        let disconnect_label = format!("Disconnect {name}");
        let described_id = error_id.clone();
        div()
            .look(look)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(
                                BrandLogo::new()
                                    .look(Look::new().size(rems(1.125)))
                                    .brand(integration.brand),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(category_label),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_3()
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .child(integration.description),
            )
            .when(approval.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(relative(1.625)),
                            approval.look(),
                        ]))
                        .child(div().look(Look::new().block().pt_2()).child(approval_text))
                        .carried(approval),
                )
            })
            .child(
                div()
                    .look(Look::new().mt_auto().flex().items_center().gap_1p5().pt_4())
                    .child(
                        ConnectButton::new(state)
                            .name(name)
                            .error_id(described_id)
                            .on_connect(move |event| on_connect.call(event)),
                    )
                    .when(disconnect_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex(), disconnect_presence.look()]))
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .aria_label(disconnect_label)
                                        .on_click(move |_| on_disconnect.call(()))
                                        .child("Disconnect"),
                                )
                                .carried(disconnect_presence),
                        )
                    }),
            )
    }
}
