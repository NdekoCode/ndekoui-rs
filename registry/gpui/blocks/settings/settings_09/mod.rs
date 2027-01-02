pub mod danger;
pub mod domains;
pub mod identity;
pub mod model;

use gpui::Role;
use ndekoui_gpui::icons::TriangleAlertIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::danger::DangerZone;
use self::domains::Domains;
use self::identity::IdentityForm;
use self::model::Organization;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

struct DeletionNotice {
    key: Key,
    organization: Signal<Organization>,
}

component!(DeletionNotice);

impl DeletionNotice {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            organization,
        }
    }
}

impl RenderOnce for DeletionNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { organization, .. } = self;

        let organization = organization;
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.1))
                    .text_color(theme().destructive_ink)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0)),
            )
            .role(Role::Status)
            .child(TriangleAlertIcon::new().look(Look::new().size_4().flex_shrink_0()))
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("This organization is deleted in 14 days."),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().foreground))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| organization.write().keep())
                    .child("Keep it"),
            )
    }
}

pub struct Settings09 {
    key: Key,
}

component!(Settings09);
ndekoui_gpui::default_new!(Settings09);

#[allow(dead_code)]
impl Settings09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let organization = use_signal(window, cx, Organization::new);
        let is_deleting = organization.read().is_deleting;
        let message = organization.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_5(),
                    )
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Organization"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Its name, who walks in, and who holds the keys."),
                            ),
                    )
                    .when(is_deleting, |parent| {
                        parent.child(DeletionNotice::new(organization))
                    })
                    .child(IdentityForm::new(organization))
                    .child(Domains::new(organization))
                    .child(DangerZone::new(organization)),
            )
            .child(LiveRegion::new().message(message))
    }
}
