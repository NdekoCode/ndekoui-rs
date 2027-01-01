use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronRightIcon, ChevronsUpDownIcon, MapPinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::page_moves::reveal_in;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use super::parts::looks::{column_look, option_look, popup_look, present_if, trigger_look};
use super::parts::places::{
    Path, child_of, columns_of, is_leaf, key_of, moved_path, place_at, places_at, text_of,
};

fn starts_with(path: &[usize], parent: &[usize]) -> bool {
    path.starts_with(parent)
}

fn trigger_text_of(chosen: Option<&Path>) -> String {
    match chosen {
        Some(path) => text_of(path),
        None => "Choose a place".to_string(),
    }
}

fn option_id_of(base: &str, path: &[usize]) -> String {
    format!("{base}-{}", key_of(path))
}

fn children_of(parent: &[usize]) -> Vec<Path> {
    let indexes = 0..places_at(parent).len();
    indexes.map(|index| child_of(parent, index)).collect()
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path).map(|place| place.name).unwrap_or_default()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Choice {
    chosen: Option<Path>,
    lit: Path,
    is_open: bool,
}

impl Choice {
    fn change_open(&mut self, is_open: bool) {
        self.is_open = is_open;
        if is_open {
            self.lit = self.chosen.clone().unwrap_or_else(|| vec![0]);
        }
    }

    fn step(&mut self, path: Path) {
        if !is_leaf(&path) {
            self.lit = path;
            return;
        }
        self.lit = path.clone();
        self.chosen = Some(path);
        self.is_open = false;
    }

    fn press(&mut self, key: &str) -> bool {
        if matches!(key, "Enter" | " ") {
            let lit = self.lit.clone();
            if is_leaf(&lit) {
                self.step(lit);
            } else {
                self.lit = child_of(&lit, 0);
            }
            return true;
        }
        let Some(next) = moved_path(&self.lit, key) else {
            return false;
        };
        self.lit = next;
        true
    }

    fn is_on(&self, path: &[usize]) -> bool {
        starts_with(&self.lit, path)
    }

    fn is_chosen(&self, path: &[usize]) -> bool {
        self.chosen.as_deref() == Some(path)
    }
}

struct PlaceOption {
    key: Key,
    path: Path,
    base: Signal<String>,
    choice: Signal<Choice>,
}

component!(PlaceOption);

impl PlaceOption {
    #[track_caller]
    pub fn new(path: Path, base: Signal<String>, choice: Signal<Choice>) -> Self {
        Self {
            key: Key::here(),
            path,
            base,
            choice,
        }
    }
}

impl RenderOnce for PlaceOption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            path, base, choice, ..
        } = self;

        let is_final = is_leaf(&path);
        let name = name_at(&path);
        let id = option_id_of(&base.peek(), &path);
        let path = use_signal(window, cx, || path);
        let step = {
            let choice = choice.clone();
            let path = path.clone();
            move |_: ClickEvent| {
                let path = path.peek().clone();
                choice.write().step(path);
            }
        };
        html::tag()
            .look(option_look())
            .id(id)
            .role(Role::TreeItem)
            .aria_selected(choice.read().is_chosen(&path.read()))
            .data(
                "on",
                present_if(choice.read().is_on(&path.read())).is_some(),
            )
            .data(
                "lit",
                present_if(choice.read().lit == *path.read()).is_some(),
            )
            .on_click(step)
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(name),
            )
            .when(!is_final, |parent| {
                parent.child(
                    ChevronRightIcon::new().look(Look::new().text_color(theme().muted_foreground)),
                )
            })
            .when(choice.read().is_chosen(&path.read()), |parent| {
                parent.child(CheckIcon::new().look(Look::new().text_color(theme().primary_ink)))
            })
    }
}

pub struct Cascader01 {
    key: Key,
}

component!(Cascader01);
ndekoui_gpui::default_new!(Cascader01);

#[allow(dead_code)]
impl Cascader01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cascader01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = use_signal(window, cx, Choice::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let press_key = {
            let base = base.clone();
            let choice = choice.clone();
            move |event: KeyDownEvent| {
                let is_handled = choice.write().press(&html::key_of(&event).to_string());
                if !is_handled {
                    return;
                }
                prevent_default();
                let id = option_id_of(&base.peek(), &choice.peek().lit);
                reveal_in(&base.peek(), &id, 8.0);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_96().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Pickup place"),
            )
            .child(
                Popover::new()
                    .open(choice.read().is_open)
                    .on_open_change({
                        let choice = choice.clone();
                        move |change: (bool, OpenChangeReason)| choice.write().change_open(change.0)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(trigger_look())
                            .aria_label(format!(
                                "Pickup place, {}",
                                trigger_text_of(choice.read().chosen.as_ref())
                            ))
                            .child(MapPinIcon::new())
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(trigger_text_of(choice.read().chosen.as_ref())),
                            )
                            .child(ChevronsUpDownIcon::new()),
                    )
                    .child(
                        PopoverContent::new()
                            .look(popup_look())
                            .align(Align::Start)
                            .child(
                                html::tag()
                                    .look(Look::new().flex().h_56().overflow_x_scroll())
                                    .id(base.peek().clone())
                                    .role(Role::Tree)
                                    .tabindex(0)
                                    .aria_label("Places")
                                    .on_key_down(press_key)
                                    .children(columns_of(&choice.read().lit).into_iter().map(
                                        |parent| {
                                            div()
                                                .id(key_of(&parent))
                                                .look(column_look())
                                                .role(Role::Group)
                                                .children(children_of(&parent).into_iter().map(
                                                    |path| {
                                                        PlaceOption::new(path.clone(), base, choice)
                                                            .key(key_of(&path))
                                                    },
                                                ))
                                        },
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("The van stops there between eight and nine."),
            )
    }
}
