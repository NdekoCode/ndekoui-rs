use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrandTileSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Xxl,
}

impl BrandTileSize {
    pub fn look(self) -> Look {
        let theme = theme();
        match self {
            Self::Sm => Look::new().size_4().rounded(px(4.0)),
            Self::Md => Look::new().size_5().rounded(px(5.0)),
            Self::Lg => Look::new().size_7().rounded(theme.radius_md),
            Self::Xl => Look::new().size_8().rounded(theme.radius_lg),
            Self::Xxl => Look::new().size_10().rounded(px(10.0)),
        }
    }

    pub fn mark_look(self) -> Look {
        match self {
            Self::Sm => Look::new().size_2p5(),
            Self::Md => Look::new().size_3(),
            Self::Lg | Self::Xl => Look::new().size_4(),
            Self::Xxl => Look::new().size_5(),
        }
    }
}

fn brand_tile() -> Look {
    Look::new()
        .keycap_3d()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
}

fn logo_of(brand: BrandSlug, size: BrandTileSize, title: Option<SharedString>) -> BrandLogo {
    let logo = BrandLogo::new().brand(brand).look(size.mark_look());
    match title {
        Some(title) => logo.title(title),
        None => logo,
    }
}

pub struct BrandTile {
    key: Key,
    brand: Option<BrandSlug>,
    size: BrandTileSize,
    title: Option<SharedString>,
    look: Look,
}

component!(BrandTile);
ndekoui_gpui::default_new!(BrandTile);

impl BrandTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            brand: None,
            size: BrandTileSize::default(),
            title: None,
            look: Look::new(),
        }
    }

    pub fn brand(mut self, brand: BrandSlug) -> Self {
        self.brand = Some(brand);
        self
    }

    pub fn size(mut self, size: BrandTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for BrandTile {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([brand_tile(), self.size.look(), self.look]);
        let logo = self
            .brand
            .map(|brand| logo_of(brand, self.size, self.title));
        div().look(look).children(logo)
    }
}
