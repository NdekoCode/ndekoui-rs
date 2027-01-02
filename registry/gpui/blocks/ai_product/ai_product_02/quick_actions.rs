use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BotIcon, PlugIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_gpui::prelude::*;

use super::data::{ACTIONS, ActionId, QuickAction};

fn glyph_of(id: ActionId) -> AnyElement {
    match id {
        ActionId::Task => PlusIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        ActionId::Agent => BotIcon::new().look(Look::new().size_4()).into_any_element(),
        ActionId::App => PlugIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        ActionId::Invite => UserRoundPlusIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn action_tile(action: &QuickAction) -> AnyElement {
    html::anchor()
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.03))
                .flex()
                .items_center()
                .gap_3()
                .rounded(theme().radius_xl)
                .p_3()
                .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
                .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
                .active(|look| look.scale(0.97)),
        )
        .href("#")
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .size_8()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .data("aria-hidden", true)
                .child(glyph_of(action.id)),
        )
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(action.label),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .truncate()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(action.hint),
                ),
        )
        .into_any_element()
}

pub struct QuickActions {
    key: Key,
}

component!(QuickActions);
ndekoui_gpui::default_new!(QuickActions);

#[allow(dead_code)]
impl QuickActions {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for QuickActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_3()
                    .at_container(px(512.0), |look| look.grid_cols(2))
                    .at_container(px(896.0), |look| look.grid_cols(4)),
            )
            .role(Role::List)
            .aria_label("Quick actions")
            .children(
                ACTIONS
                    .iter()
                    .map(|action| div().id(action.label).child(action_tile(action))),
            )
    }
}
