use ndekoui_gpui::icons::{CircleAlertIcon, InfoIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn root_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .py_2()
        .pl_3()
        .pr_2()
        .text_size(px(13.0))
        .line_height(relative(1.5))
}

fn icon_frame_look() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .self_start()
        .svg_look(|look| look.size_4())
        .using(|look, vars| look.h(vars.lh(1.0)))
}

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemMessageVariant {
    #[default]
    Action,
    Error,
    Warning,
}

impl SystemMessageVariant {
    #[allow(dead_code, reason = "an app may name the variant")]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Action => "action",
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }

    fn ink(self) -> Hsla {
        match self {
            Self::Action => theme().foreground,
            Self::Error => theme().destructive_ink,
            Self::Warning => theme().warning_foreground,
        }
    }

    fn filled(self) -> Look {
        let look = Look::new().text_color(self.ink());
        match self {
            Self::Action => {
                let light_wash = theme().foreground.opacity(0.04);
                let dark_wash = theme().foreground.opacity(0.06);
                look.bg(light_wash).dark(move |look| look.bg(dark_wash))
            }
            Self::Error => look.bg(theme().destructive.opacity(0.1)),
            Self::Warning => look.bg(theme().warning.opacity(0.1)),
        }
    }

    fn outlined(self) -> Look {
        let line = match self {
            Self::Action => theme().border,
            Self::Error => theme().destructive.opacity(0.35),
            Self::Warning => theme().warning.opacity(0.4),
        };
        Look::new()
            .text_color(self.ink())
            .ring(theme().hairline, line)
    }

    fn icon_look(self) -> Look {
        let look = icon_frame_look();
        if self == Self::Action {
            return look.text_color(theme().muted_foreground);
        }
        look
    }

    fn surface(self, fill: bool) -> Look {
        if fill {
            return self.filled();
        }
        self.outlined()
    }

    fn icon(self) -> AnyElement {
        match self {
            Self::Action => InfoIcon::new().into_any_element(),
            Self::Error => CircleAlertIcon::new().into_any_element(),
            Self::Warning => TriangleAlertIcon::new().into_any_element(),
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SystemMessageCtaVariant {
    #[default]
    Solid,
    Outline,
    Ghost,
}

impl SystemMessageCtaVariant {
    fn button_variant(self) -> ButtonVariant {
        match self {
            Self::Solid => ButtonVariant::Default,
            Self::Outline => ButtonVariant::Outline,
            Self::Ghost => ButtonVariant::Ghost,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct SystemMessageCta {
    pub label: String,
    pub on_click: Option<EventHandler<()>>,
    pub variant: SystemMessageCtaVariant,
}

fn cta_button_of(cta: SystemMessageCta) -> impl IntoElement {
    let on_click = cta.on_click;
    let run_click = move |_| {
        if let Some(on_click) = &on_click {
            on_click.call(());
        }
    };
    Button::new()
        .r#type("button")
        .size(ButtonSize::Sm)
        .variant(cta.variant.button_variant())
        .on_click(run_click)
        .child(cta.label)
}

pub struct SystemMessage {
    key: Key,
    variant: SystemMessageVariant,
    fill: bool,
    icon: Option<AnyElement>,
    is_icon_hidden: bool,
    cta: Option<SystemMessageCta>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SystemMessage);
ndekoui_gpui::default_new!(SystemMessage);

impl SystemMessage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            variant: SystemMessageVariant::default(),
            fill: false,
            icon: None,
            is_icon_hidden: false,
            cta: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn variant(mut self, variant: SystemMessageVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn is_icon_hidden(mut self, is_icon_hidden: bool) -> Self {
        self.is_icon_hidden = is_icon_hidden;
        self
    }

    pub fn cta(mut self, cta: impl Into<Option<SystemMessageCta>>) -> Self {
        self.cta = cta.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SystemMessage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SystemMessage {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let variant = self.variant;
        let given_icon = self.icon;
        let icon = (!self.is_icon_hidden).then(|| {
            let shown = given_icon.unwrap_or_else(|| variant.icon());
            div().look(variant.icon_look()).child(shown)
        });
        let body = div().min_w_0().flex_1().children(self.children);
        div()
            .look(cn([root_look(), variant.surface(self.fill), self.look]))
            .children(icon)
            .child(body)
            .children(self.cta.map(cta_button_of))
    }
}
