use ndekoui_dioxus::icons::{
    BookIcon, ClockIcon, CoffeeIcon, FireIcon, Icon, ImageIcon, LeafIcon, LightbulbIcon,
    PackageIcon, ScissorsIcon, ShoppingBagIcon, TagIcon, UmbrellaIcon, UsersIcon,
};

use super::data::ProductKind;
use super::model::Page;

pub fn icon_of_product(kind: ProductKind) -> Icon {
    match kind {
        ProductKind::Mug => CoffeeIcon,
        ProductKind::Notebook => BookIcon,
        ProductKind::Planter => LeafIcon,
        ProductKind::Candle => FireIcon,
        ProductKind::Lamp => LightbulbIcon,
        ProductKind::Tote => ShoppingBagIcon,
        ProductKind::Umbrella => UmbrellaIcon,
        ProductKind::Shears => ScissorsIcon,
        ProductKind::Print => ImageIcon,
        ProductKind::Clock => ClockIcon,
    }
}

pub fn icon_of_page(page: Page) -> Icon {
    match page {
        Page::Orders => PackageIcon,
        Page::Products => TagIcon,
        Page::Customers => UsersIcon,
    }
}
