use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::HistoryIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{ALL_AREAS, AREA_FILTERS, log_count_of, shown_log};
use super::panel::{PanelRow, RowPanel, SearchBox};
use super::parts::focus_title;

pub struct AuditPage {
    key: Key,
    console: Console,
}

roots!(AuditPage);

#[allow(dead_code)]
impl AuditPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for AuditPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { console, .. } = self;

        let text = use_signal(window, cx, String::new);
        let area = use_signal(window, cx, || ALL_AREAS.to_string());
        let shown = shown_log(&console.log.read(), &text.read(), &area.read());
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .child(SearchBox::new(text).label("Search events"))
                    .child(
                        div().look(Look::new().w_40().flex_shrink_0()).child(
                            ChoiceSelect::new(&AREA_FILTERS)
                                .label("Filter by area")
                                .value(area())
                                .on_change({
                                    let area = area.clone();
                                    move |next: String| area.set(next)
                                }),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(log_count_of(shown.len())),
            )
            .map(|parent| {
                if shown.is_empty() {
                    return parent.child(
                        EmptyState::new()
                            .title("No event matches")
                            .description("Try another word or area.")
                            .icon(HistoryIcon::new().into_any_element())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| {
                                        text.set(String::new());
                                        area.set(ALL_AREAS.to_string());
                                        focus_title();
                                    })
                                    .child("Clear the filters"),
                            ),
                    );
                }
                parent.child(
                    RowPanel::new()
                        .label("Events")
                        .children(shown.into_iter().map(|line| {
                            PanelRow::new()
                                .key(line.id)
                                .lead(
                                    Avatar::new()
                                        .look(Look::new().size_9())
                                        .seed(line.who.clone())
                                        .into_any_element(),
                                )
                                .title(line.text.clone())
                                .line(format!("{}, {}", line.who, line.when))
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child(line.area.clone()),
                                )
                        })),
                )
            })
    }
}
