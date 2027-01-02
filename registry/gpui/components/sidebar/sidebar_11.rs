use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{paint, toast};

use crate::components::sidebar::parts::demo::{
    BrandRow, DemoFrame, PageButton, PageView, PersonFace,
};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::button::Button;
use crate::components::ui::progress::{Progress, ProgressLabel};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
    SidebarProvider,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "orders", "customers", "reports"];

const TRIAL_DAYS: u32 = 14;

const PARCEL_LIMIT: u32 = 500;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Fresh,
    Ending,
    Over,
    Paid,
}

impl Stage {
    fn parse(value: &str) -> Self {
        match value {
            "ending" => Self::Ending,
            "over" => Self::Over,
            "paid" => Self::Paid,
            _ => Self::Fresh,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Ending => "ending",
            Self::Over => "over",
            Self::Paid => "paid",
        }
    }

    fn days_left(self) -> u32 {
        match self {
            Self::Fresh => 11,
            Self::Ending => 1,
            Self::Over => 0,
            Self::Paid => 0,
        }
    }

    fn parcels(self) -> u32 {
        match self {
            Self::Fresh => 86,
            Self::Ending => 462,
            Self::Over => 500,
            Self::Paid => 500,
        }
    }

    fn title(self) -> String {
        if self == Self::Over {
            return "Your trial is over".to_string();
        }
        let days = self.days_left();
        if days == 1 {
            return "1 day left".to_string();
        }
        format!("{days} days left")
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Over => "Your data is safe for 30 days",
            _ => "Trial of the Team plan",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Fresh => "var(--primary)",
            Self::Ending => "var(--warning)",
            Self::Over => "var(--destructive)",
            Self::Paid => "var(--success)",
        }
    }
}

fn stage_segments() -> Vec<Segment> {
    vec![
        Segment::new("fresh", "Day 3"),
        Segment::new("ending", "Day 13"),
        Segment::new("over", "Ended"),
        Segment::new("paid", "Paid"),
    ]
}

fn dash_of(days: u32) -> String {
    let share = f64::from(days) / f64::from(TRIAL_DAYS);
    let drawn = share * 100.0;
    format!("{drawn} 100")
}

fn card_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn ring_look() -> Look {
    Look::new().size_8().flex_shrink_0().rotate(-90.0)
}

fn ring_arc_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::COLORS, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn stage_bar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .mx_4()
        .mb_4()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
}

struct DayRing {
    key: Key,
    stage: Stage,
}

component!(DayRing);

impl DayRing {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
        }
    }
}

impl RenderOnce for DayRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stage, .. } = self;

        let dash = dash_of(stage.days_left());
        paint::vector(32.0, 32.0)
            .look(ring_look())
            .data("aria-hidden", true)
            .shape(
                paint::circle(16.0, 16.0, 13.0)
                    .look(cn([
                        Look::new().stroke_width(px(4.0)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-opacity", "0.1"),
            )
            .shape(
                paint::circle(16.0, 16.0, 13.0)
                    .look(cn([
                        Look::new().stroke_width(px(4.0)),
                        Look::new().stroke(css_color(stage.color())),
                        ring_arc_look(),
                    ]))
                    .attribute("fill", "none")
                    .attribute("pathLength", "100")
                    .attribute("stroke-dasharray", dash),
            )
    }
}

struct TrialCard {
    key: Key,
    stage: Stage,
    on_upgrade: EventHandler<()>,
}

component!(TrialCard);

impl TrialCard {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
            on_upgrade: Callback::new(|_| {}),
        }
    }

    pub fn on_upgrade(mut self, on_upgrade: impl Fn(()) + 'static) -> Self {
        self.on_upgrade = Callback::new(on_upgrade);
        self
    }
}

impl RenderOnce for TrialCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            stage, on_upgrade, ..
        } = self;

        let parcels = stage.parcels();
        div()
            .look(card_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(DayRing::new(stage))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(stage.title()),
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
                                    .child(stage.hint()),
                            ),
                    ),
            )
            .child(
                Progress::new()
                    .value(f64::from(parcels))
                    .max(f64::from(PARCEL_LIMIT))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                ProgressLabel::new()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child("Parcels"),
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
                                    .child(format!("{parcels} of {PARCEL_LIMIT}")),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .on_click(move |_| on_upgrade.call(()))
                    .child("Upgrade"),
            )
    }
}

pub struct Sidebar11 {
    key: Key,
}

component!(Sidebar11);
ndekoui_gpui::default_new!(Sidebar11);

#[allow(dead_code)]
impl Sidebar11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "orders".to_string());
        let stage = use_signal(window, cx, || Stage::Fresh);
        let is_paid = stage() == Stage::Paid;
        let upgrade = {
            let stage = stage.clone();
            move |()| {
                stage.set(Stage::Paid);
                toast::success("Halden is now on the Team plan", ToastOptions::new());
            }
        };
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .label("Halden navigation")
                        .child(SidebarHeader::new().child(BrandRow::new().name("Halden")))
                        .child(
                            SidebarContent::new().child(
                                SidebarGroup::new().child(
                                    SidebarMenu::new().children(
                                        pages_of(&MAIN)
                                            .into_iter()
                                            .map(|page| PageButton::new(page, active).key(page.id)),
                                    ),
                                ),
                            ),
                        )
                        .child(SidebarFooter::new().map(|parent| {
                            if is_paid {
                                return parent.child(
                                    SidebarMenu::new().child(
                                        SidebarMenuItem::new().child(
                                            SidebarMenuButton::new()
                                                .size(SidebarMenuButtonSize::Lg)
                                                .children(
                                                    PersonFace::new()
                                                        .name("Naomi Adler")
                                                        .hint("Team plan")
                                                        .roots(window, cx),
                                                ),
                                        ),
                                    ),
                                );
                            }
                            parent.child(TrialCard::new(stage()).on_upgrade(upgrade))
                        })),
                )
                .child(
                    SidebarInset::new()
                        .children(PageView::new(page_of(&active())).roots(window, cx))
                        .child(
                            div()
                                .look(stage_bar_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Illustrative trial, choose a moment"),
                                )
                                .child(
                                    Segments::new()
                                        .label("Moment of the trial")
                                        .value(stage().value())
                                        .segments(stage_segments())
                                        .on_value_change(move |value: String| {
                                            stage.set(Stage::parse(&value))
                                        }),
                                ),
                        ),
                ),
        )
    }
}
