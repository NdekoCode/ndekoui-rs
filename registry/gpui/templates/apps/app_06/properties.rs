use gpui::KeyDownEvent;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CopyPlusIcon, MoveIcon, TrashIcon, UnlockIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::dom::hold_typing;
use super::fields::{NumberInput, PaintField, RangeField};
use super::model::{Edge, Field, Kind, Shape};
use super::store::{Store, act};

const FIELDS: [Field; 4] = [Field::X, Field::Y, Field::Width, Field::Height];

const EDGES: [(Edge, &str); 6] = [
    (Edge::Left, "Left of the page"),
    (Edge::Middle, "Middle, side to side"),
    (Edge::Right, "Right of the page"),
    (Edge::Top, "Top of the page"),
    (Edge::Centre, "Middle, top to bottom"),
    (Edge::Bottom, "Bottom of the page"),
];

struct ArrangeMenu {
    key: Key,
    store: Store,
    can_restack: bool,
}

component!(ArrangeMenu);

impl ArrangeMenu {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            can_restack: false,
        }
    }

    pub fn can_restack(mut self, can_restack: bool) -> Self {
        self.can_restack = can_restack;
        self
    }
}

impl RenderOnce for ArrangeMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, can_restack, ..
        } = self;

        let trigger = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([trigger, Look::new().flex_1()]))
                    .child(MoveIcon::new())
                    .child("Arrange"),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .children(EDGES.into_iter().map(|(edge, name)| {
                        DropdownMenuItem::new()
                            .key(name)
                            .on_click({
                                let store = store.clone();
                                move |_| act(store, |studio| studio.align(edge))
                            })
                            .child(name)
                    }))
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .disabled(!can_restack)
                            .on_click({
                                let store = store.clone();
                                move |_| act(store, |studio| studio.restack(true))
                            })
                            .child("Bring forward"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .disabled(!can_restack)
                            .on_click(move |_| act(store, |studio| studio.restack(false)))
                            .child("Send backward"),
                    ),
            )
    }
}

struct Actions {
    key: Key,
    store: Store,
    can_restack: bool,
}

component!(Actions);

impl Actions {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            can_restack: false,
        }
    }

    pub fn can_restack(mut self, can_restack: bool) -> Self {
        self.can_restack = can_restack;
        self
    }
}

impl RenderOnce for Actions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, can_restack, ..
        } = self;

        div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(ArrangeMenu::new(store).can_restack(can_restack))
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Duplicate")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |studio| studio.duplicate())
                    })
                    .child(CopyPlusIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Delete")
                    .on_click(move |_| act(store, |studio| studio.delete()))
                    .child(TrashIcon::new()),
            )
    }
}

struct OneShape {
    key: Key,
    store: Store,
    shape: Shape,
}

roots!(OneShape);

impl OneShape {
    #[track_caller]
    pub fn new(store: Store, shape: Shape) -> Self {
        Self {
            key: Key::here(),
            store,
            shape,
        }
    }
}

impl RenderRoots for OneShape {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { store, shape, .. } = self;

        let id = shape.id;
        let roundest = shape.width.min(shape.height) / 2.0;
        Roots::new()
            .child(
                Input::new()
                    .look(
                        Look::new()
                            .h_8()
                            .flex_shrink_0()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .aria_label("Layer name")
                    .value(shape.name.clone())
                    .on_value_change({
                        let store = store.clone();
                        move |name: String| act(store, |studio| studio.set_name(&name))
                    })
                    .on_key_down(move |event: KeyDownEvent| hold_typing(&event)),
            )
            .map(|parent| {
                if shape.is_locked {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0))
                                        .balance(),
                                )
                                .child("This layer is locked, so it stays where it is."),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| act(store, |studio| studio.toggle_locked(id)))
                                .child(UnlockIcon::new())
                                .child("Unlock layer"),
                        );
                }
                parent
                    .child(Actions::new(store).can_restack(true))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .children(FIELDS.into_iter().map(|field| {
                                NumberInput::new(store, field)
                                    .key(field.name())
                                    .value(shape.field(field))
                            })),
                    )
                    .when(shape.kind == Kind::Text, |parent| {
                        parent.child(
                            html::label()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Words"),
                                )
                                .child(
                                    Input::new()
                                        .look(Look::new().h_8())
                                        .value(shape.text.clone())
                                        .on_value_change({
                                            let store = store.clone();
                                            move |text: String| {
                                                act(store, |studio| studio.set_text(&text))
                                            }
                                        })
                                        .on_key_down(move |event: KeyDownEvent| {
                                            hold_typing(&event)
                                        }),
                                ),
                        )
                    })
                    .child(PaintField::new(store).chosen(shape.paint))
                    .child(
                        RangeField::new()
                            .label("Opacity")
                            .value(shape.opacity)
                            .max(100.0)
                            .unit("%")
                            .on_change({
                                let store = store.clone();
                                move |opacity| act(store, |studio| studio.set_opacity(opacity))
                            }),
                    )
                    .when(shape.kind == Kind::Rectangle, |parent| {
                        parent.child(
                            RangeField::new()
                                .label("Corner radius")
                                .value(shape.radius.min(roundest))
                                .max(roundest)
                                .unit(" px")
                                .on_change(move |radius| {
                                    act(store, |studio| studio.set_radius(radius))
                                }),
                        )
                    })
            })
    }
}

pub struct Properties {
    key: Key,
    store: Store,
}

component!(Properties);

#[allow(dead_code)]
impl Properties {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Properties {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let studio = store.read();
        let only = studio.only_selected().cloned();
        let count = studio.selected.len();
        let title = count_of(count, "layer selected", Some("layers selected"));
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .overflow_y_scroll()
                    .p_1(),
            )
            .map(|parent| {
                if let Some(shape) = only {
                    return parent
                        .children(OneShape::new(store, shape).roots(window, cx));
                }
                if count > 1 {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(title),
                        )
                        .child(Actions::new(store).can_restack(false))
                        .child(
                            PaintField::new(store)
                                .when_some(None, |parent, chosen| parent.chosen(chosen)),
                        );
                }
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Nothing selected"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .balance(),
                            )
                            .child(
                                "Choose a layer to change its place, colour and opacity. Hold Shift to choose several.",
                            ),
                    )
            })
    }
}
