use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::selected_mark::SelectedMark;

fn appearance_row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Appearance {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy)]
struct AppearanceOption {
    value: Appearance,
    label: &'static str,
}

const APPEARANCES: [AppearanceOption; 3] = [
    AppearanceOption {
        value: Appearance::Light,
        label: "Light",
    },
    AppearanceOption {
        value: Appearance::Dark,
        label: "Dark",
    },
    AppearanceOption {
        value: Appearance::System,
        label: "Match the system",
    },
];

fn pressed_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "true";
    }
    "false"
}

struct AppearanceRow {
    key: Key,
    label: &'static str,
    is_selected: bool,
    onchoose: EventHandler,
}

component!(AppearanceRow);

impl AppearanceRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            is_selected: false,
            onchoose: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn onchoose(mut self, onchoose: impl Fn(()) + 'static) -> Self {
        self.onchoose = Callback::new(onchoose);
        self
    }
}

impl RenderOnce for AppearanceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            is_selected,
            onchoose,
            ..
        } = self;

        let pressed = pressed_of(is_selected);

        html::button()
            .look(appearance_row_look())
            .aria_pressed(pressed == "true")
            .on_click(move |_| onchoose.call(()))
            .child(label)
            .when(is_selected, |parent| {
                parent.child(SelectedMark::new().look(Look::new().ml_auto()))
            })
    }
}

pub struct SelectedMarkDemo {
    key: Key,
}

component!(SelectedMarkDemo);
ndekoui_gpui::default_new!(SelectedMarkDemo);

#[allow(dead_code)]
impl SelectedMarkDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SelectedMarkDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = use_signal(window, cx, || Appearance::System);
        let chosen = *appearance.read();

        div()
            .look(
                Look::new()
                    .surface_raised()
                    .flex()
                    .w_56()
                    .flex_col()
                    .rounded(theme().radius_xl)
                    .p_1(),
            )
            .role(Role::Group)
            .aria_label("Appearance")
            .children(APPEARANCES.into_iter().map(|option| {
                AppearanceRow::new()
                    .key(option.label)
                    .label(option.label)
                    .is_selected(option.value == chosen)
                    .onchoose(move |_| appearance.set(option.value))
            }))
    }
}
