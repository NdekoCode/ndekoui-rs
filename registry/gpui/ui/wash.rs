use ndekoui_gpui::paint::Side;
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WashShape {
    #[default]
    Top,
    Cover,
    Bar,
}

impl WashShape {
    fn look(self, ink: Hsla) -> Look {
        match self {
            Self::Top => Look::new()
                .grain_wash(ink)
                .left_0()
                .right_0()
                .top_0()
                .h(rems(11.0))
                .max_h_full(),
            Self::Cover => Look::new().grain_wash(ink).inset_0(),
            Self::Bar => Look::new()
                .grain_wash_at(ink, (0.0, 0.5), (0.24, 1.0))
                .no_mask()
                .mask_fade(Side::Right, relative(0.0), relative(1.0))
                .inset_0(),
        }
    }
}

/// Grained light at the back of a surface. It goes first among the children of the surface.
pub struct Wash {
    key: Key,
    color: Option<Hsla>,
    shape: WashShape,
    is_shown: bool,
    look: Look,
}

component!(Wash);

#[allow(dead_code, reason = "a project uses only some of them")]
impl Wash {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            color: None,
            shape: WashShape::default(),
            is_shown: true,
            look: Look::new(),
        }
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn shape(mut self, shape: WashShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Wash {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let ink = self.color.unwrap_or(theme().primary);
        let place = Look::new().absolute().rounded_inherit().z(-10);
        div()
            .look(cn([self.shape.look(ink), place, self.look]))
            .data("hidden", !self.is_shown)
    }
}
