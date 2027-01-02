use gpui::FocusHandle;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{EyeIcon, EyeOffIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

#[derive(Clone, Copy, PartialEq)]
struct Morph {
    id: u32,
    duration_ms: u64,
}

const SWAP_MS: u64 = 150;

const STAGGER_MS: u64 = 14;

const MAX_STAGGER_MS: u64 = 210;

fn field_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn overlay_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_px()
        .right_8()
        .flex()
        .items_center()
        .overflow_hidden()
        .pl_2p5()
        .font_family(MONO)
        .text_base()
        .line_height(rems(1.5))
        .md(|look| look.text_size(px(13.0)))
}

fn field_look() -> Look {
    Look::new().pr_8().font_family(MONO)
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn field_ink_of(is_morphing: bool) -> Look {
    if is_morphing {
        return Look::new().text_color(transparent_black());
    }
    Look::new()
}

fn overlay_visibility_of(is_morphing: bool) -> Look {
    if is_morphing {
        return Look::new();
    }
    Look::new().invisible()
}

fn stagger_of(index: usize) -> u64 {
    let stagger = index as u64 * STAGGER_MS;
    stagger.min(MAX_STAGGER_MS)
}

fn cell_variants_of(index: usize) -> PresenceMotion {
    let delay = stagger_of(index) as f64 / 1000.0;
    PresenceMotion {
        delay,
        exit_delay: delay,
        ..SWAP_VARIANTS
    }
}

fn next_morph_of(current: Option<Morph>, length: usize) -> Morph {
    let previous_id = current.map_or(0, |morph| morph.id);
    let last_stagger = stagger_of(length);
    Morph {
        id: previous_id + 1,
        duration_ms: last_stagger + SWAP_MS,
    }
}

fn row_style_of(scroll_offset: i32) -> Look {
    let row_offset = -scroll_offset;
    Look::new().translate(px(row_offset as f32), px(0.0))
}

fn visibility_glyph_of(is_visible: bool) -> AnyElement {
    if is_visible {
        return EyeOffIcon::new()
            .look(Look::new().size_4())
            .into_any_element();
    }
    EyeIcon::new().look(Look::new().size_4()).into_any_element()
}

fn cell_content_of(shows_character: bool, character: String) -> AnyElement {
    if shows_character {
        return character.into_any_element();
    }
    div()
        .look(
            Look::new()
                .using(|look, vars| look.size(vars.em(0.35)))
                .rounded_full()
                .using(|look, vars| look.bg(vars.current())),
        )
        .into_any_element()
}

pub struct Input60 {
    key: Key,
}

component!(Input60);
ndekoui_gpui::default_new!(Input60);

#[allow(dead_code)]
impl Input60 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input60 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_id = use_id(window, cx);
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let password = use_signal(window, cx, String::new);
        let is_visible = use_signal(window, cx, || false);
        let morph = use_signal(window, cx, || None::<Morph>);
        let scroll_offset = use_signal(window, cx, || 0);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let swap_motion = swap_variants_of(reduce);
        let visible = is_visible();
        let glyphs = use_swap(window, cx, &visible, |is_visible: &bool| *is_visible);
        let glyph_rows = glyphs.rows();
        let is_morphing = morph().is_some();
        let own_field_look = cn([field_look(), field_ink_of(is_morphing)]);
        let own_overlay_look = cn([overlay_look(), overlay_visibility_of(is_morphing)]);
        let row_style = row_style_of(scroll_offset());
        let typed = password();
        let characters: Vec<char> = typed.chars().collect();
        let renders_overlay = !reduce;
        use_cleanup_effect(window, cx, {
            let morph = morph.clone();
            move || {
                let Some(current) = morph() else {
                    return;
                };
                let timeout = start_timeout(
                    {
                        let morph = morph.clone();
                        move || morph.set(None)
                    },
                    current.duration_ms,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let change_password = {
            let password = password.clone();
            move |text: String| password.set(text)
        };
        let toggle_visibility = {
            let input_ref = input_ref.clone();
            move |_| {
                is_visible.toggle();
                if should_reduce_motion() {
                    return;
                }
                let length = password.peek().chars().count();
                let current = *morph.peek();
                morph.set(Some(next_morph_of(current, length)));
                let Some(input) = input_ref() else {
                    return;
                };
                spawn({
                    let scroll_offset = scroll_offset.clone();
                    async move {
                        let Ok(offset) = page::scroll_offset_of(&input) else {
                            return;
                        };
                        scroll_offset.set(offset.x as i32);
                    }
                });
            }
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Password"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(own_field_look)
                            .id(input_id)
                            .r#type(input_type_of(visible))
                            .placeholder("At least 12 characters")
                            .value(typed)
                            .on_value_change(change_password)
                            .on_mounted(move |event: FocusHandle| input_ref.set(Some(event))),
                    )
                    .when(renders_overlay, |parent| {
                        parent.child(
                            div()
                                .look(own_overlay_look)
                                .data("aria-hidden", true)
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().flex().whitespace_nowrap(),
                                            row_style,
                                        ]))
                                        .children(characters.into_iter().enumerate().map(
                                            |(index, character)| {
                                                MaskCell::new()
                                                    .key(index)
                                                    .index(index)
                                                    .character(character.to_string())
                                                    .is_visible(visible)
                                            },
                                        )),
                                ),
                        )
                    })
                    .child(
                        html::button()
                            .look(field_button_look())
                            .on_click(toggle_visibility)
                            .aria_label("Show password")
                            .aria_pressed(visible)
                            .children(glyph_rows.into_iter().map(|row| {
                                GlyphRow::new(row.presence, swap_motion)
                                    .key(row.key.to_string())
                                    .is_visible(row.item)
                            })),
                    ),
            )
    }
}

struct GlyphRow {
    key: Key,
    is_visible: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_visible: false,
            presence,
            motion,
        }
    }

    pub fn is_visible(mut self, is_visible: bool) -> Self {
        self.is_visible = is_visible;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_visible,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(visibility_glyph_of(is_visible))
            .carried(presence)
    }
}

struct MaskCell {
    key: Key,
    index: usize,
    character: String,
    is_visible: bool,
}

component!(MaskCell);

impl MaskCell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            character: String::new(),
            is_visible: false,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn character(mut self, character: impl Into<String>) -> Self {
        self.character = character.into();
        self
    }

    pub fn is_visible(mut self, is_visible: bool) -> Self {
        self.is_visible = is_visible;
        self
    }
}

impl RenderOnce for MaskCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            character,
            is_visible,
            ..
        } = self;

        let motion = cell_variants_of(index);
        let swap = use_swap(window, cx, &is_visible, |is_visible: &bool| *is_visible);
        let rows = swap.rows();
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .using(|look, vars| look.w(vars.em(0.6)))
                    .items_center()
                    .justify_center(),
            )
            .children(rows.into_iter().map(|row| {
                CellRow::new(row.presence, motion)
                    .key(row.key.to_string())
                    .shows_character(row.item)
                    .character(character.clone())
            }))
    }
}

struct CellRow {
    key: Key,
    shows_character: bool,
    character: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CellRow);

impl CellRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            shows_character: false,
            character: String::new(),
            presence,
            motion,
        }
    }

    pub fn shows_character(mut self, shows_character: bool) -> Self {
        self.shows_character = shows_character;
        self
    }

    pub fn character(mut self, character: impl Into<String>) -> Self {
        self.character = character.into();
        self
    }
}

impl RenderOnce for CellRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shows_character,
            character,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().flex().items_center().justify_center(),
                presence.look(),
            ]))
            .child(cell_content_of(shows_character, character))
            .carried(presence)
    }
}
