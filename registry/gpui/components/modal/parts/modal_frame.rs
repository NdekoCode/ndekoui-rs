use gpui::ClickEvent;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::SquareArrowOutUpRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogTitle, DialogTrigger,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalHost {
    #[default]
    Preview,
    Dialog,
}

#[track_caller]
pub fn use_modal_host(window: &mut Window, cx: &mut App) -> ModalHost {
    let given = try_use_context::<ModalHost>(window, cx);
    given.unwrap_or_default()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

fn size_look_of(size: ModalSize) -> Look {
    match size {
        ModalSize::Sm => Look::new().max_w_96(),
        ModalSize::Md => Look::new().max_w(rems(28.0)),
        ModalSize::Lg => Look::new().max_w(rems(32.0)),
        ModalSize::Xl => Look::new().max_w(rems(44.0)),
    }
}

fn title_look() -> Look {
    Look::new()
        .text_lg()
        .line_height(relative(1.25))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
}

fn description_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
}

fn body_look() -> Look {
    Look::new().flex().flex_col().gap_4()
}

fn header_look() -> Look {
    Look::new().flex().flex_col().gap_1p5().pr_8()
}

fn footer_look() -> Look {
    Look::new()
        .flex()
        .flex_col_reverse()
        .gap_2()
        .sm(|look| look.flex_row().items_center().justify_end())
}

fn preview_look() -> Look {
    Look::new()
        .surface_raised()
        .w_full()
        .rounded(theme().radius_2xl)
        .p_6()
        .text_left()
}

struct ModalHostScope {
    key: Key,
    host: ModalHost,
    children: Vec<AnyElement>,
}

component!(ModalHostScope);

impl ModalHostScope {
    #[track_caller]
    pub fn new(host: ModalHost) -> Self {
        Self {
            key: Key::here(),
            host,
            children: Vec::new(),
        }
    }
}

impl ParentElement for ModalHostScope {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ModalHostScope {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { host, children, .. } = self;

        let root = Roots::from(children).into_any_element();
        provide(host, root)
    }
}

pub struct ModalTitle {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ModalTitle);
ndekoui_gpui::default_new!(ModalTitle);

#[allow(dead_code)]
impl ModalTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ModalTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ModalTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let host = use_modal_host(window, cx);
        let caller_looks = look.unwrap_or_default();
        if host == ModalHost::Dialog {
            return DialogTitle::new()
                .look(caller_looks)
                .children(children)
                .into_any_element();
        }
        let looks = cn([title_look(), caller_looks]);
        div().look(looks).children(children).into_any_element()
    }
}

pub struct ModalDescription {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ModalDescription);
ndekoui_gpui::default_new!(ModalDescription);

#[allow(dead_code)]
impl ModalDescription {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ModalDescription {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ModalDescription {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let host = use_modal_host(window, cx);
        let caller_looks = look.unwrap_or_default();
        if host == ModalHost::Dialog {
            return DialogDescription::new()
                .look(caller_looks)
                .children(children)
                .into_any_element();
        }
        let looks = cn([description_look(), caller_looks]);
        div().look(looks).children(children).into_any_element()
    }
}

pub struct ModalHeader {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ModalHeader);
ndekoui_gpui::default_new!(ModalHeader);

#[allow(dead_code)]
impl ModalHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ModalHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ModalHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([header_look(), caller_looks]);
        div().look(looks).children(children)
    }
}

pub struct ModalFooter {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ModalFooter);
ndekoui_gpui::default_new!(ModalFooter);

#[allow(dead_code)]
impl ModalFooter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ModalFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ModalFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([footer_look(), caller_looks]);
        div().look(looks).children(children)
    }
}

pub struct ModalCloseButton {
    key: Key,
    variant: ButtonVariant,
    size: ButtonSize,
    r#type: Option<String>,
    look: Option<Look>,
    onclick: Option<EventHandler<ClickEvent>>,
    children: Vec<AnyElement>,
}

component!(ModalCloseButton);
ndekoui_gpui::default_new!(ModalCloseButton);

#[allow(dead_code)]
impl ModalCloseButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            variant: Default::default(),
            size: Default::default(),
            r#type: None,
            look: None,
            onclick: None,
            children: Vec::new(),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn r#type(mut self, r#type: impl Into<String>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.onclick = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for ModalCloseButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ModalCloseButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            variant,
            size,
            r#type,
            look,
            onclick,
            children,
            ..
        } = self;

        let host = use_modal_host(window, cx);
        let caller_looks = look.unwrap_or_default();
        let click = move |event: ClickEvent| {
            if let Some(onclick) = onclick.clone() {
                onclick.call(event);
            }
        };
        if host == ModalHost::Dialog {
            let own_look = button_variants(variant, size);
            let looks = cn([own_look, caller_looks]);
            return DialogClose::new()
                .look(looks)
                .on_click(click)
                .children(children)
                .into_any_element();
        }
        Button::new()
            .look(caller_looks)
            .variant(variant)
            .size(size)
            .when_some(r#type, |parent, r#type| parent.r#type(r#type))
            .on_click(click)
            .children(children)
            .into_any_element()
    }
}

pub struct ModalPreview {
    key: Key,
    trigger_label: &'static str,
    size: ModalSize,
    look: Option<Look>,
    content: Callback<(), AnyElement>,
}

component!(ModalPreview);

#[allow(dead_code)]
impl ModalPreview {
    #[track_caller]
    pub fn new(content: impl Fn(()) -> AnyElement + 'static) -> Self {
        Self {
            key: Key::here(),
            trigger_label: "",
            size: Default::default(),
            look: None,
            content: Callback::new(content),
        }
    }

    pub fn trigger_label(mut self, trigger_label: &'static str) -> Self {
        self.trigger_label = trigger_label;
        self
    }

    pub fn size(mut self, size: ModalSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ModalPreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            trigger_label,
            size,
            look,
            content,
            ..
        } = self;

        let size_look = size_look_of(size);
        let caller_looks = look.unwrap_or_default();
        let own_preview_look = cn([preview_look(), size_look.clone(), caller_looks.clone()]);
        let dialog_look = cn([size_look, caller_looks]);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        let trigger_look = trigger_look;
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_4(),
            )
            .child(
                ModalHostScope::new(ModalHost::Preview).child(
                    div().look(own_preview_look).child(
                        AnimatedSize::new()
                            .content_look(body_look())
                            .child(content.call(())),
                    ),
                ),
            )
            .child(
                Dialog::new()
                    .child(
                        DialogTrigger::new()
                            .look(trigger_look)
                            .child(SquareArrowOutUpRightIcon::new())
                            .child(trigger_label),
                    )
                    .child(
                        DialogContent::new()
                            .look(dialog_look)
                            .child(ModalHostScope::new(ModalHost::Dialog).child(content.call(()))),
                    ),
            )
    }
}
