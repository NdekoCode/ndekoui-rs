use ndekoui_leptos::icons::{
    ArchiveIcon, CalendarIcon, ChartBarIcon, ChartLineIcon, CircleCheckIcon, HourglassIcon, Icon,
    InboxIcon, TimerIcon, UserRoundIcon, UsersRoundIcon,
};

use super::model::{Area, View};

pub fn icon_of_area(area: Area) -> Icon {
    match area {
        Area::Inbox => InboxIcon,
        Area::Customers => UsersRoundIcon,
        Area::Reports => ChartBarIcon,
    }
}

pub fn icon_of_view(view: View) -> Icon {
    match view {
        View::Unassigned => ArchiveIcon,
        View::Mine => UserRoundIcon,
        View::Waiting => HourglassIcon,
        View::Solved => CircleCheckIcon,
        View::Active => UsersRoundIcon,
        View::Trials => TimerIcon,
        View::Renewals => CalendarIcon,
        View::Weekly => ChartBarIcon,
        View::Monthly => ChartLineIcon,
    }
}
