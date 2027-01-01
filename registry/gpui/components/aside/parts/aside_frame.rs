use gpui::Empty;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{PanelsTopLeftIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::sheet::{
    Sheet, SheetClose, SheetContent, SheetDescription, SheetSide, SheetTitle, SheetTrigger,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AsideHost {
    #[default]
    Preview,
    Sheet,
}

#[track_caller]
pub fn use_aside_host(window: &mut Window, cx: &mut App) -> AsideHost {
    let given = try_use_context::<AsideHost>(window, cx);
    given.unwrap_or_default()
}

fn title_look() -> Look {
    Look::new()
        .text_lg()
        .line_height(relative(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn description_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
}

fn preview_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_full()
        .max_w_96()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .text_left()
        .var("aside-surface", theme().popover)
}

fn sheet_look() -> Look {
    Look::new().gap_0().p_0().var("aside-surface", theme().card)
}

pub fn aside_surface_look() -> Look {
    Look::new().using(|look, vars| look.bg(vars.color("aside-surface")))
}

struct AsideHostScope {
    key: Key,
    host: AsideHost,
    children: Vec<AnyElement>,
}

component!(AsideHostScope);

impl AsideHostScope {
    #[track_caller]
    pub fn new(host: AsideHost) -> Self {
        Self {
            key: Key::here(),
            host,
            children: Vec::new(),
        }
    }
}

impl ParentElement for AsideHostScope {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AsideHostScope {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { host, children, .. } = self;

        let root = Roots::from(children).into_any_element();
        provide(host, root)
    }
}

pub struct AsideTitle {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(AsideTitle);
ndekoui_gpui::default_new!(AsideTitle);

#[allow(dead_code)]
impl AsideTitle {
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

impl ParentElement for AsideTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AsideTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let host = use_aside_host(window, cx);
        let caller_looks = look.unwrap_or_default();
        if host == AsideHost::Sheet {
            return SheetTitle::new()
                .look(caller_looks)
                .children(children)
                .into_any_element();
        }
        let looks = cn([title_look(), caller_looks]);
        div().look(looks).children(children).into_any_element()
    }
}

pub struct AsideDescription {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(AsideDescription);
ndekoui_gpui::default_new!(AsideDescription);

#[allow(dead_code)]
impl AsideDescription {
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

impl ParentElement for AsideDescription {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AsideDescription {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let host = use_aside_host(window, cx);
        let caller_looks = look.unwrap_or_default();
        if host == AsideHost::Sheet {
            return SheetDescription::new()
                .look(caller_looks)
                .children(children)
                .into_any_element();
        }
        let looks = cn([description_look(), caller_looks]);
        div().look(looks).children(children).into_any_element()
    }
}

pub struct AsideCloseButton {
    key: Key,
    label: String,
    look: Option<Look>,
}

component!(AsideCloseButton);
ndekoui_gpui::default_new!(AsideCloseButton);

#[allow(dead_code)]
impl AsideCloseButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "Close panel".to_string(),
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AsideCloseButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { label, look, .. } = self;

        let host = use_aside_host(window, cx);
        if host == AsideHost::Preview {
            return Empty.into_any_element();
        }
        let own_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            own_look,
            Look::new().text_color(theme().muted_foreground),
            caller_looks,
        ]);
        SheetClose::new()
            .look(looks)
            .aria_label(label)
            .child(XIcon::new())
            .into_any_element()
    }
}

pub struct AsidePreview {
    key: Key,
    trigger_label: &'static str,
    side: SheetSide,
    look: Option<Look>,
    content: Callback<(), AnyElement>,
}

component!(AsidePreview);

#[allow(dead_code)]
impl AsidePreview {
    #[track_caller]
    pub fn new(content: impl Fn(()) -> AnyElement + 'static) -> Self {
        Self {
            key: Key::here(),
            trigger_label: "",
            side: Default::default(),
            look: None,
            content: Callback::new(content),
        }
    }

    pub fn trigger_label(mut self, trigger_label: &'static str) -> Self {
        self.trigger_label = trigger_label;
        self
    }

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AsidePreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            trigger_label,
            side,
            look,
            content,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let own_preview_look = cn([preview_look(), caller_looks.clone()]);
        let own_sheet_look = cn([sheet_look(), caller_looks]);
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
                AsideHostScope::new(AsideHost::Preview)
                    .child(div().look(own_preview_look).child(content.call(()))),
            )
            .child(
                Sheet::new()
                    .child(
                        SheetTrigger::new()
                            .look(trigger_look)
                            .child(PanelsTopLeftIcon::new())
                            .child(trigger_label),
                    )
                    .child(
                        SheetContent::new()
                            .look(own_sheet_look)
                            .side(side)
                            .show_close_button(false)
                            .child(AsideHostScope::new(AsideHost::Sheet).child(content.call(()))),
                    ),
            )
    }
}
