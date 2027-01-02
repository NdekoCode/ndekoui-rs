use ndekoui_gpui::html;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use super::data::{FIELDS, FieldId, LINE_ITEMS, field_of};

fn box_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .mx_neg_1()
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .px_1()
        .text_left()
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::SHADOW, 200, Curve::Default)
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
}

#[derive(Clone, PartialEq)]
pub struct PointHandlers {
    pub active_id: Option<FieldId>,
    pub shown: usize,
    pub on_point: EventHandler<Option<FieldId>>,
    pub on_pick: EventHandler<FieldId>,
}

fn box_tone_of(is_active: bool, is_read: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().primary.opacity(0.15))
            .ring_color(theme().primary.opacity(0.6));
    }
    if is_read {
        return Look::new()
            .bg(theme().primary.opacity(0.06))
            .ring_color(theme().primary.opacity(0.25));
    }
    Look::new().ring_color(transparent_black())
}

fn is_read_of(id: FieldId, shown: usize) -> bool {
    let mut read = FIELDS.iter().take(shown);
    read.any(|field| field.id == id)
}

struct ValueBox {
    key: Key,
    id: FieldId,
    handlers: PointHandlers,
    look: Look,
}

component!(ValueBox);

impl ValueBox {
    #[track_caller]
    pub fn new(id: FieldId, handlers: PointHandlers) -> Self {
        Self {
            key: Key::here(),
            id,
            handlers,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ValueBox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id, handlers, look, ..
        } = self;

        let field = field_of(id);
        let is_active = handlers.active_id == Some(id);
        let is_read = is_read_of(id, handlers.shown);
        let tone = box_tone_of(is_active, is_read);
        let looks = cn([box_look(), tone, look]);
        let on_point = handlers.on_point.clone();
        let on_pick = handlers.on_pick.clone();

        html::button()
            .look(looks)
            .aria_label(format!("{}: {}", field.label, field.printed))
            .on_mouse_enter({
                let id = id.clone();
                let on_point = on_point.clone();
                move |_| on_point.call(Some(id))
            })
            .on_mouse_leave({
                let on_point = on_point.clone();
                move |_| on_point.call(None)
            })
            .on_focus({
                let id = id.clone();
                let on_point = on_point.clone();
                move |_| on_point.call(Some(id))
            })
            .on_blur(move |_| on_point.call(None))
            .on_click(move |_| on_pick.call(id))
            .child(page::name_place(format!("review-box={}", id.key())))
            .child(field.printed)
    }
}

struct Caption {
    key: Key,
    text: &'static str,
}

component!(Caption);

impl Caption {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderOnce for Caption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(Look::new().text_color(theme().muted_foreground))
            .child(text)
    }
}

struct FirstPage {
    key: Key,
    handlers: PointHandlers,
}

component!(FirstPage);

impl FirstPage {
    #[track_caller]
    pub fn new(handlers: PointHandlers) -> Self {
        Self {
            key: Key::here(),
            handlers,
        }
    }
}

impl RenderOnce for FirstPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { handlers, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_5())
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Purchase order"),
                            )
                            .child(Caption::new().text("Tallis Studio")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_end())
                            .child(Caption::new().text("Number"))
                            .child(ValueBox::new(FieldId::PoNumber, handlers.clone())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(Caption::new().text("Order date"))
                    .child(div().child(ValueBox::new(FieldId::OrderDate, handlers.clone()))),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(Caption::new().text("Supplier"))
                            .child(div().child(ValueBox::new(FieldId::Supplier, handlers.clone())))
                            .child(div().child("22 Dock Road, Rotterdam")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(Caption::new().text("Bill to"))
                            .child(div().child(ValueBox::new(FieldId::BillTo, handlers)))
                            .child(div().child("Lisbon")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(Caption::new().text("Ship to"))
                    .child(div().child("Warehouse 3, same address")),
            )
    }
}

struct SecondPage {
    key: Key,
    handlers: PointHandlers,
}

component!(SecondPage);

impl SecondPage {
    #[track_caller]
    pub fn new(handlers: PointHandlers) -> Self {
        Self {
            key: Key::here(),
            handlers,
        }
    }
}

impl RenderOnce for SecondPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { handlers, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_5())
            .child(
                html::table()
                    .look(Look::new().w_full().text_left())
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .pb_1()
                                                .text_left()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Item"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .w_10()
                                                .pb_1()
                                                .text_right()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Qty"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .w_20()
                                                .pb_1()
                                                .text_right()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Amount"),
                                ),
                        ),
                    )
                    .child(html::table_part().children(LINE_ITEMS.iter().map(|item| {
                        html::table_row()
                            .key(item.name)
                            .look(Look::new().hairline_t().border_color(theme().border))
                            .child(
                                html::table_cell()
                                    .look(Look::new().py_1p5().pr_2())
                                    .child(item.name),
                            )
                            .child(
                                html::table_cell()
                                    .look(Look::new().py_1p5().text_right().tabular())
                                    .child(item.quantity.to_string()),
                            )
                            .child(
                                html::table_cell()
                                    .look(Look::new().py_1p5().text_right().tabular())
                                    .child(item.amount),
                            )
                    }))),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_end().gap_3())
                    .child(Caption::new().text("Total"))
                    .child(ValueBox::new(FieldId::Currency, handlers.clone()))
                    .child(
                        ValueBox::new(FieldId::Total, handlers.clone())
                            .look(Look::new().text_sm().line_height(rems(1.25)).tabular()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_4())
                    .child(
                        div()
                            .look(Look::new().relative().flex().flex_col())
                            .child(Caption::new().text("Payment terms"))
                            .child(
                                div().child(ValueBox::new(FieldId::PaymentTerms, handlers.clone())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().info_foreground)
                                            .absolute()
                                            .left(rems(3.5))
                                            .top_7()
                                            .rotate(-6.0)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .aria_label("Handwritten note: Net 45")
                                    .child("Net 45?"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().flex().flex_col())
                            .child(Caption::new().text("Delivery date"))
                            .child(div().child(ValueBox::new(FieldId::DeliveryDate, handlers)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink.opacity(0.7))
                                            .border_color(theme().destructive_ink.opacity(0.5))
                                            .absolute()
                                            .left_12()
                                            .top_3()
                                            .rotate(-8.0)
                                            .rounded(theme().radius_sm)
                                            .border_1()
                                            .px_1p5()
                                            .py_0p5()
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .aria_label("Stamp: Received")
                                    .child("Received"),
                            ),
                    ),
            )
    }
}

pub struct DocumentPage {
    key: Key,
    page: u8,
    handlers: PointHandlers,
}

component!(DocumentPage);

#[allow(dead_code)]
impl DocumentPage {
    #[track_caller]
    pub fn new(handlers: PointHandlers) -> Self {
        Self {
            key: Key::here(),
            page: 0,
            handlers,
        }
    }

    pub fn page(mut self, page: u8) -> Self {
        self.page = page;
        self
    }
}

impl RenderOnce for DocumentPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { page, handlers, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .min_h(rems(19.0))
                    .rounded(theme().radius_lg)
                    .p_5()
                    .text_xs()
                    .line_height(relative(1.625))
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .when(page == 1, |parent| {
                parent.child(FirstPage::new(handlers.clone()))
            })
            .when(page == 2, |parent| parent.child(SecondPage::new(handlers)))
    }
}
