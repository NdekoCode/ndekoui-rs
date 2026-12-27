use ndekoui_leptos::icons::{
    ArrowLeftRightIcon, BanknoteIcon, CoffeeIcon, HeartIcon, HouseIcon, Icon, RepeatIcon,
    RouteIcon, ShoppingCartIcon, TicketIcon,
};

use super::model::Category;

pub fn icon_of(category: Category) -> Icon {
    match category {
        Category::Groceries => ShoppingCartIcon,
        Category::Home => HouseIcon,
        Category::Eating => CoffeeIcon,
        Category::Transport => RouteIcon,
        Category::Health => HeartIcon,
        Category::Fun => TicketIcon,
        Category::Subscriptions => RepeatIcon,
        Category::Income => BanknoteIcon,
        Category::Transfer => ArrowLeftRightIcon,
    }
}
