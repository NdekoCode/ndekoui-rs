use gpui::Role;
use ndekoui_gpui::icons::{BankIcon, CreditCardIcon, LoaderCircleIcon, Trash2Icon};
use ndekoui_gpui::payment_card::CardType;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::payment::parts::card::CardMark;
use crate::components::payment::parts::confirm::Confirm;
use crate::components::payment::parts::panel::{EmptyNote, Panel, use_work};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const REMOVE_MS: u64 = 700;

const EXPIRES_SOON: &str = "Expires next month";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Method {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    card: Option<CardType>,
    warning: Option<&'static str>,
}

const METHODS: [Method; 4] = [
    Method {
        id: "visa",
        name: "Visa ending in 4242",
        detail: "Expires 11 / 31",
        card: Some(CardType::Visa),
        warning: None,
    },
    Method {
        id: "mastercard",
        name: "Mastercard ending in 4444",
        detail: "Expires 01 / 27",
        card: Some(CardType::Mastercard),
        warning: Some(EXPIRES_SOON),
    },
    Method {
        id: "bank",
        name: "Alderbank account",
        detail: "Ends in 0871, takes 2 days",
        card: None,
        warning: None,
    },
    Method {
        id: "amex",
        name: "American Express ending in 0005",
        detail: "Expired 08 / 26",
        card: Some(CardType::AmericanExpress),
        warning: Some("Expired"),
    },
];

const EXPIRED: &str = "amex";

fn row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_data("checked", |look| look.bg(theme().foreground.opacity(0.07)))
}

fn kept_methods(removed: &[&'static str]) -> Vec<Method> {
    METHODS
        .into_iter()
        .filter(|method| !removed.contains(&method.id))
        .collect()
}

fn name_of(id: &str) -> &'static str {
    let method = METHODS.iter().find(|method| method.id == id);
    method.map_or("This method", |method| method.name)
}

fn next_default(kept: &[Method], current: &str) -> &'static str {
    let still_there = kept.iter().find(|method| method.id == current);
    if let Some(method) = still_there {
        return method.id;
    }
    let usable = kept.iter().find(|method| method.id != EXPIRED);
    usable.map_or("", |method| method.id)
}

fn remove_words_of(id: &str, is_default: bool) -> String {
    let name = name_of(id);
    if is_default {
        return format!("{name} pays your next bill. The next method in the list takes over.");
    }
    format!("{name} will no longer be offered at checkout.")
}

fn with(removed: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = removed.to_vec();
    next.push(id);
    next
}

struct MethodRow {
    key: Key,
    method: Method,
    is_default: bool,
    is_removing: bool,
    disabled: bool,
    on_remove: EventHandler<&'static str>,
}

component!(MethodRow);

impl MethodRow {
    #[track_caller]
    pub fn new(method: Method) -> Self {
        Self {
            key: Key::here(),
            method,
            is_default: false,
            is_removing: false,
            disabled: false,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = is_default;
        self
    }

    pub fn is_removing(mut self, is_removing: bool) -> Self {
        self.is_removing = is_removing;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for MethodRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            method,
            is_default,
            is_removing,
            disabled,
            on_remove,
            ..
        } = self;

        let item_id = use_id(window, cx);
        let is_expired = method.id == EXPIRED;
        div()
            .look(row_look())
            .child(
                RadioGroupItem::new()
                    .id(item_id.clone())
                    .value(method.id)
                    .disabled(is_expired),
            )
            .map(|parent| {
                if let Some(card) = method.card {
                    return parent.child(CardMark::new(card));
                }
                parent.child(
                    BankIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .w_6()
                            .flex_shrink_0(),
                    ),
                )
            })
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .cursor_pointer()
                            .flex_col(),
                    )
                    .r#for(item_id)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(method.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(method.detail),
                    ),
            )
            .when(is_default, |parent| {
                parent.child(
                    Badge::new()
                        .look(Look::new().max_sm(|look| look.hidden()))
                        .variant(BadgeVariant::Secondary)
                        .child("Default"),
                )
            })
            .when_some(method.warning, |parent, warning| {
                parent.child(
                    Badge::new()
                        .look(Look::new().max_sm(|look| look.hidden()))
                        .variant(BadgeVariant::Warning)
                        .child(warning),
                )
            })
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {}", method.name))
                    .disabled(disabled)
                    .on_click(move |_| on_remove.call(method.id))
                    .map(|parent| {
                        if is_removing {
                            return parent.child(
                                LoaderCircleIcon::new()
                                    .look(Look::new().size_3p5().animate(Animation::Spin)),
                            );
                        }
                        parent.child(Trash2Icon::new().look(Look::new().size_3p5()))
                    }),
            )
    }
}

pub struct Payment03 {
    key: Key,
}

component!(Payment03);
ndekoui_gpui::default_new!(Payment03);

#[allow(dead_code)]
impl Payment03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let removed = use_signal(window, cx, Vec::<&'static str>::new);
        let picked = use_signal(window, cx, || "visa".to_string());
        let target = use_signal(window, cx, || "visa");
        let is_asking = use_signal(window, cx, || false);
        let is_removing = use_signal(window, cx, || false);
        let kept = kept_methods(&removed());
        let is_empty = kept.is_empty();
        let target_id = target();
        let is_target_default = target_id == picked();

        use_work(window, cx, is_removing, REMOVE_MS, {
            let picked = picked.clone();
            let removed = removed.clone();
            let target = target.clone();
            move || {
                let next = with(&removed(), target());
                let kept = kept_methods(&next);
                let default = next_default(&kept, &picked());
                picked.set(default.to_string());
                removed.set(next);
                toast::success("Payment method removed", ToastOptions::new());
            }
        });

        Panel::new()
            .look(Look::new().max_w(rems(32.0)))
            .title("Payment methods")
            .hint("The selected one pays your next bill.")
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        EmptyNote::new()
                            .icon(CreditCardIcon::new().into_any_element())
                            .title("No payment method")
                            .hint("Add one so that your next bill can be paid.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| {
                                        removed.set(Vec::new());
                                        picked.set("visa".to_string());
                                    })
                                    .child("Restore the example"),
                            ),
                    );
                }
                parent.child(
                    RadioGroup::new()
                        .look(Look::new().grid_cols(1))
                        .aria_label("Default payment method")
                        .value(picked())
                        .on_value_change({
                            let picked = picked.clone();
                            move |next: String| picked.set(next)
                        })
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .role(Role::List)
                                .children(kept.into_iter().map(|method| {
                                    MethodRow::new(method)
                                        .key(method.id)
                                        .is_default(method.id == picked())
                                        .is_removing(is_removing() && method.id == target_id)
                                        .disabled(is_removing())
                                        .on_remove({
                                            let is_asking = is_asking.clone();
                                            let target = target.clone();
                                            move |id: &'static str| {
                                                target.set(id);
                                                is_asking.set(true);
                                            }
                                        })
                                })),
                        ),
                )
            })
            .child(
                Confirm::new()
                    .is_open(is_asking())
                    .title("Remove this method?")
                    .text(remove_words_of(target_id, is_target_default))
                    .action("Remove")
                    .on_close(move |_| is_asking.set(false))
                    .on_confirm(move |_| is_removing.set(true)),
            )
    }
}
