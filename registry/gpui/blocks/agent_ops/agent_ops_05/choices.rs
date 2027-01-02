use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::letter_tile::{LetterTile, LetterTileSize};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{EDITORS, Editor, EditorId};

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

pub type Choice = (&'static str, &'static str);

fn picked_editor_of(next_values: &[String]) -> Option<EditorId> {
    let next_value = next_values.first()?;
    let editor = EDITORS
        .iter()
        .find(|candidate| candidate.id.value() == next_value.as_str())?;
    Some(editor.id)
}

fn picked_choice_of(choices: &[Choice], next_values: &[String]) -> Option<&'static str> {
    let next_value = next_values.first()?;
    let choice = choices
        .iter()
        .find(|candidate| candidate.0 == next_value.as_str())?;
    Some(choice.0)
}

struct EditorMark {
    key: Key,
    editor: Editor,
}

component!(EditorMark);

impl EditorMark {
    #[track_caller]
    pub fn new(editor: Editor) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for EditorMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        if let Some(brand) = editor.brand {
            return BrandTile::new()
                .brand(brand)
                .size(BrandTileSize::Lg)
                .into_any_element();
        }
        LetterTile::new()
            .initial(editor.initial)
            .size(LetterTileSize::Lg)
            .into_any_element()
    }
}

pub struct EditorTiles {
    key: Key,
    value: EditorId,
    on_value_change: EventHandler<EditorId>,
}

component!(EditorTiles);

#[allow(dead_code)]
impl EditorTiles {
    #[track_caller]
    pub fn new(value: EditorId) -> Self {
        Self {
            key: Key::here(),
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(EditorId) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for EditorTiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let pressed_values = vec![value.value().to_string()];
        let change_value = move |next_values: Vec<String>| {
            let Some(picked) = picked_editor_of(&next_values) else {
                return;
            };
            on_value_change.call(picked);
        };

        ToggleGroup::new()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .grid()
                    .w_full()
                    .grid_cols(3)
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .p_1()
                    .at_container(px(576.0), |look| look.grid_cols(6)),
            )
            .aria_label("Editor")
            .value(pressed_values)
            .on_value_change(change_value)
            .travel(true)
            .indicator_look(thumb_look())
            .children(EDITORS.iter().copied().map(|editor| {
                ToggleGroupItem::new()
                    .key(editor.name)
                    .look(
                        Look::new()
                            .h_auto()
                            .min_w_0()
                            .flex_col()
                            .gap_1p5()
                            .rounded(theme().radius_lg)
                            .px_1()
                            .py_2p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(editor.id.value())
                    .child(EditorMark::new(editor))
                    .child(
                        div()
                            .look(Look::new().max_w_full().truncate())
                            .child(editor.name),
                    )
            }))
    }
}

pub struct OptionSwitch {
    key: Key,
    label: &'static str,
    value: &'static str,
    options: &'static [Choice],
    is_disabled: bool,
    on_value_change: EventHandler<&'static str>,
    look: Look,
}

component!(OptionSwitch);

#[allow(dead_code)]
impl OptionSwitch {
    #[track_caller]
    pub fn new(options: &'static [Choice]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: "",
            options,
            is_disabled: false,
            on_value_change: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for OptionSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            options,
            is_disabled,
            on_value_change,
            look,
            ..
        } = self;

        let pressed_values = vec![value.to_string()];
        let change_value = {
            let options = options;
            move |next_values: Vec<String>| {
                let Some(picked) = picked_choice_of(options, &next_values) else {
                    return;
                };
                on_value_change.call(picked);
            }
        };
        let looks = cn([
            Look::new()
                .bg(theme().foreground.opacity(0.05))
                .rounded(theme().radius_lg)
                .p_0p5(),
            look,
        ]);

        ToggleGroup::new()
            .look(looks)
            .aria_label(label)
            .value(pressed_values)
            .on_value_change(change_value)
            .disabled(is_disabled)
            .travel(true)
            .size(ToggleSize::Sm)
            .indicator_look(thumb_look())
            .children(options.iter().copied().map(|(option_value, option_label)| {
                ToggleGroupItem::new()
                    .key(option_value)
                    .look(
                        Look::new()
                            .h_6()
                            .flex_1()
                            .rounded(theme().radius_md)
                            .px_2p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(option_value)
                    .child(option_label)
            }))
    }
}
