use ndekoui_dioxus::icons::{
    BookOpenIcon, FileTextIcon, HomeIcon, Icon, SettingsIcon, ShoppingBagIcon, TruckIcon,
    UsersRoundIcon,
};

pub fn icon_of(id: &str) -> Icon {
    match id {
        "home" => HomeIcon,
        "recipes" => BookOpenIcon,
        "suppliers" => TruckIcon,
        "team" => UsersRoundIcon,
        "orders" => ShoppingBagIcon,
        "settings" => SettingsIcon,
        _ => FileTextIcon,
    }
}
