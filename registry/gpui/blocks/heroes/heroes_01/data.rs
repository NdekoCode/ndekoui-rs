#[derive(Clone)]
pub struct HeroAnnouncement {
    pub label: &'static str,
    pub text: &'static str,
    pub href: &'static str,
}

pub struct Hero {
    pub announcement: HeroAnnouncement,
    pub title: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
    pub note: &'static str,
}

pub const HERO: Hero = Hero {
    announcement: HeroAnnouncement {
        label: "New",
        text: "Recurring invoices for retainers",
        href: "#",
    },
    title: "Invoices that match the hours your studio worked",
    description: "Tallyfold turns tracked time into a draft invoice, sends it in the currency your client pays in and reminds them until it is settled. You check every line before anything leaves.",
    primary_action: "Start a free month",
    secondary_action: "See a sample invoice",
    note: "No card needed, cancel from the billing page at any time",
};
