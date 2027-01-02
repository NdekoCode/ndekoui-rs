use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{ArtOptions, AvatarArt};

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .starting(|look| look.scale(1.0))
        })
        .starting(|look| look.scale(0.95).opacity(0.0))
}

fn option_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .active(|look| look.scale(0.97))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

pub struct ArtOption {
    key: Key,
    options: ArtOptions,
    label: String,
    is_selected: bool,
    on_pick: EventHandler<()>,
    shows_label: bool,
    look: Option<Look>,
}

component!(ArtOption);

#[allow(dead_code)]
impl ArtOption {
    #[track_caller]
    pub fn new(options: ArtOptions) -> Self {
        Self {
            key: Key::here(),
            options,
            label: String::new(),
            is_selected: false,
            on_pick: Callback::new(|_| {}),
            shows_label: true,
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(()) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn shows_label(mut self, shows_label: bool) -> Self {
        self.shows_label = shows_label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ArtOption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            options,
            label,
            is_selected,
            on_pick,
            shows_label,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        html::button()
            .look(option_look())
            .aria_pressed(is_selected)
            .aria_label(label.clone())
            .on_click(move |_| on_pick.call(()))
            .child(
                AvatarArt::new()
                    .look(cn([Look::new().size_12(), caller_looks]))
                    .options(options),
            )
            .when(shows_label, |parent| {
                parent.child(div().look(Look::new().max_w_full().truncate()).child(label))
            })
    }
}
