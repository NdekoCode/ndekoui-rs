pub mod holdings;
pub mod impact;
pub mod live;
pub mod margin;
pub mod market;
pub mod panel;
pub mod performance;
pub mod plot;

use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{TrendText, money_of, percent_change_of, signed_money_of};

use self::holdings::{HoldingTable, Line, SectorStrip, lines_of, total_of};
use self::impact::DayImpact;
use self::live::use_live_board;
use self::margin::MarginCard;
use self::panel::{Panel, SIMULATED};
use self::performance::Performance;

fn page_look() -> Look {
    Look::new()
        .container()
        .mx_auto()
        .w_full()
        .max_w(rems(72.0))
        .p_4()
        .sm(|look| look.p_6())
}

fn grid_look() -> Look {
    Look::new().grid().gap_4().at_container(px(896.0), |look| {
        look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
    })
}

fn day_percent_of(worth: f64, moved: f64) -> f64 {
    percent_change_of(worth - moved, worth)
}

fn pause_words_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause prices";
    }
    "Resume prices"
}

pub struct TradingBlock02 {
    key: Key,
}

component!(TradingBlock02);
ndekoui_gpui::default_new!(TradingBlock02);

#[allow(dead_code)]
impl TradingBlock02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TradingBlock02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let sector = use_signal(window, cx, || None::<&'static str>);
        let lines = lines_of(&board.read());
        let worth = total_of(&lines, Line::value);
        let moved = total_of(&lines, Line::moved_today);
        div()
            .look(page_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_4()
                            .pb_5(),
                    )
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Portfolio"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_3xl()
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(money_of(worth)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        TrendText::new().value(moved).text(signed_money_of(moved)),
                                    )
                                    .child(
                                        TrendText::new()
                                            .value(day_percent_of(worth, moved))
                                            .is_chip(true),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("today"),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let is_running = is_running.clone();
                                move |_| is_running.toggle()
                            })
                            .map(|parent| {
                                if is_running() {
                                    return parent
                                        .child(PauseIcon::new().look(Look::new().size_3p5()));
                                }
                                parent.child(PlayIcon::new().look(Look::new().size_3p5()))
                            })
                            .child(pause_words_of(is_running())),
                    ),
            )
            .child(
                div()
                    .look(grid_look())
                    .child(Performance::new())
                    .child(DayImpact::new(lines.clone()))
                    .child(
                        Panel::new()
                            .title("Holdings")
                            .note(SIMULATED)
                            .child(
                                SectorStrip::new(lines.clone())
                                    .when_some(sector(), |parent, sector| parent.sector(sector))
                                    .on_sector({
                                        let sector = sector.clone();
                                        move |next: Option<&'static str>| sector.set(next)
                                    }),
                            )
                            .child(
                                HoldingTable::new(lines)
                                    .when_some(sector(), |parent, sector| parent.sector(sector)),
                            ),
                    )
                    .child(MarginCard::new()),
            )
    }
}
