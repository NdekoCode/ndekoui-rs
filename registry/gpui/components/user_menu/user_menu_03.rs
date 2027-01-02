use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ChevronsUpDownIcon, Icon, LogOutIcon, MonitorIcon, MoonIcon, SettingsIcon, SunIcon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look, notice,
};

struct Theme {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    hint: &'static str,
}

const THEME_COUNT: usize = 3;

static THEMES: [Theme; THEME_COUNT] = [
    Theme {
        id: "system",
        label: "System",
        icon: MonitorIcon,
        hint: "Follows your device",
    },
    Theme {
        id: "light",
        label: "Light",
        icon: SunIcon,
        hint: "Light, day and night",
    },
    Theme {
        id: "dark",
        label: "Dark",
        icon: MoonIcon,
        hint: "Dark, day and night",
    },
];

fn tiles_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(3)
        .gap_1()
        .px_1()
        .pt_0p5()
        .pb_1p5()
}

fn tile_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h(rems(3.75))
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .when_data("aria-checked", |look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
        .svg_look(|look| look.size_4())
}

fn theme_of(id: &str) -> &'static Theme {
    let found = THEMES.iter().find(|theme| theme.id == id);
    found.unwrap_or(&THEMES[0])
}

fn tab_index_of(is_chosen: bool) -> i32 {
    if is_chosen {
        return 0;
    }
    -1
}

fn neighbour_of(id: &str, step: usize) -> &'static str {
    let found = THEMES.iter().position(|theme| theme.id == id);
    let index = found.unwrap_or_default();
    let next = (index + step) % THEME_COUNT;
    THEMES[next].id
}

const FORWARD: usize = 1;

const BACKWARD: usize = THEME_COUNT - 1;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.text_color(theme().muted_foreground).size_4())
}

struct ThemeTile {
    key: Key,
    theme: &'static str,
    chosen: Signal<&'static str>,
    wants_focus: Signal<bool>,
}

component!(ThemeTile);

impl ThemeTile {
    #[track_caller]
    pub fn new(chosen: Signal<&'static str>, wants_focus: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            theme: "",
            chosen,
            wants_focus,
        }
    }

    pub fn theme(mut self, theme: &'static str) -> Self {
        self.theme = theme;
        self
    }
}

impl RenderOnce for ThemeTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            theme,
            chosen,
            wants_focus,
            ..
        } = self;

        let chosen = chosen;
        let wants_focus = wants_focus;
        let tile = use_signal(window, cx, || None::<FocusHandle>);
        let option = theme_of(theme);
        let is_chosen = chosen() == option.id;
        use_effect(window, cx, {
            let chosen = chosen.clone();
            let tile = tile.clone();
            let wants_focus = wants_focus.clone();
            move || {
                let is_target = chosen() == theme && wants_focus();
                if !is_target {
                    return;
                }
                wants_focus.set(false);
                if let Some(tile) = tile.peek().clone() {
                    spawn(async move {
                        control::focus(&tile);
                    });
                }
            }
        });
        let follow_keys = {
            let chosen = chosen.clone();
            let option = option;
            move |event: KeyDownEvent| {
                let step = match html::key_of(&event) {
                    WebKey::ArrowRight | WebKey::ArrowDown => FORWARD,
                    WebKey::ArrowLeft | WebKey::ArrowUp => BACKWARD,
                    _ => return,
                };
                prevent_default();
                chosen.set(neighbour_of(option.id, step));
                wants_focus.set(true);
            }
        };
        html::button()
            .look(tile_look())
            .role(Role::RadioButton)
            .aria_checked(is_chosen)
            .tabindex(tab_index_of(is_chosen))
            .on_mounted(move |event: FocusHandle| tile.set(Some(event)))
            .on_click({
                let option = option;
                move |_| chosen.set(option.id)
            })
            .on_key_down(follow_keys)
            .child((option.icon).draw().into_any_element())
            .child(option.label)
    }
}

pub struct UserMenu03 {
    key: Key,
}

component!(UserMenu03);
ndekoui_gpui::default_new!(UserMenu03);

#[allow(dead_code)]
impl UserMenu03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || THEMES[0].id);
        let wants_focus = use_signal(window, cx, || false);
        let hint = theme_of(chosen()).hint;
        FaceStage::new().child(
            Popover::new()
                .child(
                    PopoverTrigger::new()
                        .look(face_trigger_look())
                        .child(Face::new().name("Mika Sorel").hint(hint))
                        .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                )
                .child(
                    PopoverContent::new()
                        .look(Look::new().w(rems(15.25)).p_1())
                        .align(Align::Start)
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .py_1p5()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Theme"),
                        )
                        .child(div().look(tiles_look()).role(Role::RadioGroup).children(
                            THEMES.iter().map(|theme| {
                                ThemeTile::new(chosen, wants_focus)
                                    .key(theme.id)
                                    .theme(theme.id)
                            }),
                        ))
                        .child(
                            html::button()
                                .look(row_look())
                                .on_click(notice("The preferences would open here"))
                                .child(SettingsIcon::new())
                                .child("Preferences"),
                        )
                        .child(
                            html::button()
                                .look(row_look())
                                .on_click(notice("You would be signed out here"))
                                .child(LogOutIcon::new())
                                .child("Sign out"),
                        ),
                ),
        )
    }
}
