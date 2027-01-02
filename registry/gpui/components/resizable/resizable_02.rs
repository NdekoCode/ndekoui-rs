use gpui::{ClickEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, PlayIcon, TerminalIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::resizable::{
    Orientation, PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .h(rems(28.0))
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn file_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn strip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.02))
        .flex()
        .h_9()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_3()
        .text_xs()
        .line_height(rems(1.0))
}

const LINE_MS: u64 = 420;

const ACROSS: [PanelRule; 2] = [
    PanelRule::new(26.0).min(18.0).max(40.0),
    PanelRule::new(74.0).min(50.0),
];

const DOWN: [PanelRule; 2] = [
    PanelRule::new(64.0).min(30.0),
    PanelRule::new(36.0).min(20.0).max(70.0).collapses_to(9.0),
];

const OUTPUT_PANEL: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Source {
    name: &'static str,
    lines: &'static [&'static str],
}

const SOURCES: [Source; 3] = [
    Source {
        name: "tides.rs",
        lines: &[
            "pub struct Tide {",
            "    pub hour: u8,",
            "    pub height: f32,",
            "}",
            "",
            "pub fn highest(tides: &[Tide]) -> Option<&Tide> {",
            "    let heights = |a: &&Tide, b: &&Tide| {",
            "        a.height.total_cmp(&b.height)",
            "    };",
            "    tides.iter().max_by(heights)",
            "}",
        ],
    },
    Source {
        name: "harbour.rs",
        lines: &[
            "use crate::tides::{highest, Tide};",
            "",
            "pub fn can_leave(tides: &[Tide], draught: f32) -> bool {",
            "    let Some(top) = highest(tides) else {",
            "        return false;",
            "    };",
            "    top.height > draught + 0.5",
            "}",
        ],
    },
    Source {
        name: "harbour_test.rs",
        lines: &[
            "#[test]",
            "fn stays_in_at_low_water() {",
            "    let tides = [Tide { hour: 6, height: 1.1 }];",
            "    assert!(!can_leave(&tides, 1.4));",
            "}",
        ],
    },
];

const OUTPUT: [&str; 5] = [
    "Checking harbour",
    "running 3 tests",
    "test leaves_at_high_water ... ok",
    "test stays_in_at_low_water ... ok",
    "test no_tide_means_no_sailing ... ok",
];

fn tone_of(is_on: bool) -> Look {
    if is_on {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn state_of(shown: usize) -> &'static str {
    match shown {
        0 => "Not run yet",
        count if count < OUTPUT.len() => "Running",
        _ => "3 tests passed",
    }
}

fn toggle_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Open the output";
    }
    "Fold the output"
}

pub struct Resizable02 {
    key: Key,
}

component!(Resizable02);
ndekoui_gpui::default_new!(Resizable02);

#[allow(dead_code)]
impl Resizable02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Resizable02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let across = use_panels(window, cx, &ACROSS);
        let down = use_panels(window, cx, &DOWN);
        let file = use_signal(window, cx, || 0_usize);
        let shown = use_signal(window, cx, || 0_usize);
        let is_running = shown() > 0 && shown() < OUTPUT.len();
        use_cleanup_effect(window, cx, {
            let shown = shown.clone();
            move || {
                let count = shown();
                let is_running = count > 0 && count < OUTPUT.len();
                if !is_running {
                    return;
                }
                let timer = start_timeout(
                    {
                        let shown = shown.clone();
                        move || shown.set(count + 1)
                    },
                    LINE_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let run = {
            let down = down.clone();
            let shown = shown.clone();
            move |_: ClickEvent| {
                if down.is_collapsed(OUTPUT_PANEL) {
                    down.toggle(OUTPUT_PANEL);
                }
                shown.set(1);
            }
        };
        let source = SOURCES[file()];
        let toggle_label = toggle_label_of(down.is_collapsed(OUTPUT_PANEL));
        div()
            .look(frame_look())
            .child(
                ResizableGroup::new()
                    .layout(across)
                    .child(
                        ResizablePanel::new()
                            .look(Look::new().overflow_y_scroll())
                            .index(0)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5().p_2())
                                    .role(Role::Navigation)
                                    .aria_label("Files")
                                    .children(
                                        SOURCES
                                            .into_iter()
                                            .enumerate()
                                            .map(|(index, listed)| {
                                                html::button()
                                                    .key(listed.name)
                                                    .look(cn([file_look(), tone_of(file() == index)]))
                                                    .when(
                                                        file() == index,
                                                        |parent| parent.aria_current("true"),
                                                    )
                                                    .on_click({
                                                        let file = file.clone();
                                                        move |_| file.set(index)
                                                    })
                                                    .child(
                                                        FileTextIcon::new()
                                                            .look(Look::new().size_3p5().flex_shrink_0()),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().min_w_0().truncate())
                                                            .child(listed.name),
                                                    )
                                            }),
                                    ),
                            ),
                    )
                    .child(ResizableHandle::new().index(0).label("Width of the files"))
                    .child(
                        ResizablePanel::new()
                            .index(1)
                            .child(
                                ResizableGroup::new()
                                    .layout(down)
                                    .orientation(Orientation::Vertical)
                                    .child(
                                        ResizablePanel::new()
                                            .look(Look::new().flex().flex_col())
                                            .index(0)
                                            .child(
                                                div()
                                                    .look(strip_look())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate()
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child(source.name),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .size(ButtonSize::Sm)
                                                            .disabled(is_running)
                                                            .on_click(run)
                                                            .child(PlayIcon::new())
                                                            .child("Run the tests"),
                                                    ),
                                            )
                                            .child(
                                                html::tag()
                                                    .look(
                                                        Look::new().min_h_0().flex_1().overflow_scroll().py_2(),
                                                    )
                                                    .tabindex(0)
                                                    .role(Role::Region)
                                                    .aria_label(source.name)
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .w_fit()
                                                                    .min_w_full()
                                                                    .font_family(MONO)
                                                                    .text_xs()
                                                                    .line_height(rems(1.25)),
                                                            )
                                                            .role(Role::List)
                                                            .children(
                                                                source
                                                                    .lines
                                                                    .iter()
                                                                    .enumerate()
                                                                    .map(|(index, line)| {
                                                                        div()
                                                                            .id(format!("{}-{index}", source.name))
                                                                            .look(Look::new().flex().pr_4())
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground.opacity(0.7))
                                                                                            .w_10()
                                                                                            .flex_shrink_0()
                                                                                            .pr_3()
                                                                                            .text_right()
                                                                                            .tabular()
                                                                                            .select_none(),
                                                                                    )
                                                                                    .data("aria-hidden", true)
                                                                                    .child((index + 1).to_string()),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        cn([
                                                                                            Look::new().font_family(MONO),
                                                                                            Look::new().whitespace_nowrap(),
                                                                                        ]),
                                                                                    )
                                                                                    .child(*line),
                                                                            )
                                                                    }),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        ResizableHandle::new()
                                            .index(0)
                                            .label("Height of the output")
                                            .with_grip(true),
                                    )
                                    .child(
                                        ResizablePanel::new()
                                            .look(Look::new().flex().flex_col())
                                            .index(1)
                                            .child(
                                                div()
                                                    .look(strip_look())
                                                    .child(
                                                        TerminalIcon::new()
                                                            .look(
                                                                Look::new().text_color(theme().muted_foreground).size_3p5(),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().min_w_0().flex_1().truncate())
                                                            .child(state_of(shown())),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::Sm)
                                                            .on_click(move |_| down.toggle(OUTPUT_PANEL))
                                                            .child(toggle_label),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .min_h_0()
                                                            .flex_1()
                                                            .overflow_scroll()
                                                            .px_3()
                                                            .py_2()
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .role(Role::List)
                                                    .children(
                                                        OUTPUT
                                                            .into_iter()
                                                            .take(shown())
                                                            .map(|line| {
                                                                div()
                                                                    .id(line)
                                                                    .look(
                                                                        Look::new()
                                                                            .transition(Moves::OPACITY, 150, Curve::Default)
                                                                            .starting(|look| look.opacity(0.0)),
                                                                    )
                                                                    .child(line)
                                                            }),
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
