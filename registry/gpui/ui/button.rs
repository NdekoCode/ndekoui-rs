use gpui::prelude::*;
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, Pixels,
    RenderOnce, Window, black, px, transparent_black, white,
};
use gpui_base::Button as ButtonPrimitive;

use ndekoui_gpui::theme::{Theme, drop, ring, top_light};

const HAIRLINE: Pixels = px(1.0);
const FOCUS_GAP: Pixels = px(2.0);
const FOCUS_REACH: Pixels = px(4.0);
const PILL: Pixels = px(999.0);
const MEDIUM_RADIUS: Pixels = px(8.0);
const DISABLED_OPACITY: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
    IconSm,
    Icon,
    IconLg,
}

struct Measures {
    height: Pixels,
    padding: Option<Pixels>,
    text: Pixels,
    radius: Pixels,
}

impl ButtonSize {
    fn measures(self) -> Measures {
        let (height, padding, text, radius) = match self {
            Self::Sm => (28.0, Some(10.0), 12.0, PILL),
            Self::Default => (32.0, Some(14.0), 13.0, MEDIUM_RADIUS),
            Self::Lg => (36.0, Some(16.0), 13.0, MEDIUM_RADIUS),
            Self::IconSm => (28.0, None, 13.0, PILL),
            Self::Icon => (32.0, None, 13.0, PILL),
            Self::IconLg => (36.0, None, 13.0, PILL),
        };
        Measures {
            height: px(height),
            padding: padding.map(px),
            text: px(text),
            radius,
        }
    }
}

struct Look {
    fill: Hsla,
    hover: Hsla,
    text: Hsla,
    shadows: Vec<BoxShadow>,
    underlines: bool,
}

fn raised(color: Hsla, theme: &Theme) -> Vec<BoxShadow> {
    let edge = if theme.is_dark {
        color.blend(white().opacity(0.15))
    } else {
        color.blend(black().opacity(0.18))
    };
    vec![
        ring(edge, HAIRLINE),
        drop(black().opacity(0.14), px(1.0), px(2.0)),
        top_light(white().opacity(0.12)),
    ]
}

impl ButtonVariant {
    fn look(self, theme: &Theme) -> Look {
        let ink = theme.foreground;
        let clear = transparent_black();
        match self {
            Self::Default => Look {
                fill: theme.primary,
                hover: theme.primary.opacity(0.9),
                text: theme.primary_foreground,
                shadows: raised(theme.primary, theme),
                underlines: false,
            },
            Self::Destructive => Look {
                fill: theme.destructive,
                hover: theme.destructive.opacity(0.9),
                text: white(),
                shadows: raised(theme.destructive, theme),
                underlines: false,
            },
            Self::Outline => Self::outline(theme),
            Self::Secondary => Look {
                fill: ink.opacity(0.06),
                hover: ink.opacity(0.09),
                text: ink,
                shadows: Vec::new(),
                underlines: false,
            },
            Self::Ghost => Look {
                fill: clear,
                hover: ink.opacity(0.05),
                text: ink,
                shadows: Vec::new(),
                underlines: false,
            },
            Self::Link => Look {
                fill: clear,
                hover: clear,
                text: theme.primary_ink,
                shadows: Vec::new(),
                underlines: true,
            },
        }
    }

    fn outline(theme: &Theme) -> Look {
        let ink = theme.foreground;
        let drop_shadow = drop(black().opacity(0.05), px(1.0), px(2.0));
        if theme.is_dark {
            // A see-through fill would show the shadow under it.
            let fill = theme.background.blend(ink.opacity(0.04));
            let hover = theme.background.blend(ink.opacity(0.07));
            let edge = theme.background.blend(ink.opacity(0.15));
            return Look {
                fill,
                hover,
                text: ink,
                shadows: vec![ring(edge, HAIRLINE), drop_shadow],
                underlines: false,
            };
        }
        Look {
            fill: theme.card,
            hover: theme.card.blend(ink.opacity(0.03)),
            text: ink,
            shadows: vec![ring(ink.opacity(0.12), HAIRLINE), drop_shadow],
            underlines: false,
        }
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<ClickHandler>,
    children: Vec<AnyElement>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            on_click: None,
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let look = self.variant.look(&theme);
        let measures = self.size.measures();
        let hover_fill = look.hover;
        let underlines = look.underlines;
        let focus = vec![
            ring(theme.background, FOCUS_GAP),
            ring(theme.ring, FOCUS_REACH),
        ];

        ButtonPrimitive::new(self.id)
            .disabled(self.disabled)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap_2()
            .h(measures.height)
            .map(|button| match measures.padding {
                Some(padding) => button.px(padding),
                None => button.w(measures.height),
            })
            .rounded(measures.radius)
            .bg(look.fill)
            .shadow(look.shadows)
            .text_color(look.text)
            .text_size(measures.text)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .cursor_pointer()
            .when(self.disabled, |button| button.opacity(DISABLED_OPACITY))
            .when(!self.disabled, |button| {
                button.hover(move |style| {
                    let style = style.bg(hover_fill);
                    if underlines {
                        return style.underline();
                    }
                    style
                })
            })
            .focus_visible(move |style| style.shadow(focus))
            .when_some(self.on_click, |button, handler| button.on_click(handler))
            .children(self.children)
    }
}
