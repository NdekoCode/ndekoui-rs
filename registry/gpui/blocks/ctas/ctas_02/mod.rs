pub mod command_row;
pub mod data;

use ndekoui_gpui::icons::{ArrowRightIcon, CodeIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::command_row::CommandRow;
use self::data::{CARD, DEFAULT_MANAGER, INSTALL_COMMANDS, PackageManagerId};

fn is_package_manager_id(value: PackageManagerId) -> bool {
    INSTALL_COMMANDS.iter().any(|entry| entry.id == value)
}

fn command_of(id: PackageManagerId) -> &'static str {
    let found = INSTALL_COMMANDS.iter().find(|entry| entry.id == id);
    let fallback = &INSTALL_COMMANDS[0];
    let entry = found.unwrap_or(fallback);
    entry.command
}

fn package_manager_id_from_text(text: &str) -> Option<PackageManagerId> {
    match text {
        "npm" => Some(PackageManagerId::Npm),
        "pnpm" => Some(PackageManagerId::Pnpm),
        "yarn" => Some(PackageManagerId::Yarn),
        "bun" => Some(PackageManagerId::Bun),
        _ => None,
    }
}

fn package_manager_id_text(package_manager_id: PackageManagerId) -> &'static str {
    match package_manager_id {
        PackageManagerId::Npm => "npm",
        PackageManagerId::Pnpm => "pnpm",
        PackageManagerId::Yarn => "yarn",
        PackageManagerId::Bun => "bun",
    }
}

pub struct Ctas02 {
    key: Key,
}

component!(Ctas02);
ndekoui_gpui::default_new!(Ctas02);

#[allow(dead_code)]
impl Ctas02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Ctas02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let manager: Signal<PackageManagerId> = use_signal(window, cx, || DEFAULT_MANAGER);
        let command = command_of(manager());
        let value = package_manager_id_text(manager());
        let change_manager = move |value: String| {
            let value =
                package_manager_id_from_text(&value).filter(|value| is_package_manager_id(*value));
            if let Some(value) = value {
                manager.set(value);
            }
        };
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_12()
                    .sm(|look| look.px_6().py_16())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .mx_auto()
                            .grid()
                            .max_w(rems(56.0))
                            .gap_8()
                            .rounded(theme().radius_xl)
                            .p_6()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))])
                            .sm(|look| look.p_8())
                            .md(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Fr(1.1)])
                                    .items_center()
                                    .gap_10()
                            })
                            .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_start().gap_4())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_9()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(CodeIcon::new()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(CARD.eyebrow),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(CARD.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(CARD.description),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                Tabs::new()
                                    .value(value)
                                    .on_value_change(change_manager)
                                    .child(
                                        TabsList::new()
                                            .variant(TabsListVariant::Segmented)
                                            .aria_label("Package manager")
                                            .children(INSTALL_COMMANDS.iter().map(|entry| {
                                                TabsTab::new()
                                                    .key(package_manager_id_text(entry.id))
                                                    .value(package_manager_id_text(entry.id))
                                                    .child(entry.label)
                                            })),
                                    ),
                            )
                            .child(CommandRow::new().command(command))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_x_5().gap_y_1())
                                    .children(CARD.links.iter().map(|link| {
                                        Button::new()
                                            .key(link.label)
                                            .look(Look::new().h_auto().px_0())
                                            .variant(ButtonVariant::Link)
                                            .href(link.href)
                                            .child(link.label)
                                            .child(
                                                ArrowRightIcon::new().look(Look::new().size_3p5()),
                                            )
                                    })),
                            ),
                    ),
            )
    }
}
