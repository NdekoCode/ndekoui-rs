use ndekoui_gpui::icons::{CloudIcon, Icon, LifeBuoyIcon, MapPinIcon, RouteIcon};

#[derive(PartialEq, Clone)]
pub struct SitePage {
    pub id: &'static str,
    pub title: &'static str,
    pub section: &'static str,
    pub href: &'static str,
}

pub struct PopularPage {
    pub title: &'static str,
    pub lead: &'static str,
    pub href: &'static str,
    pub icon: Icon,
}

#[derive(Clone)]
pub struct Site {
    pub name: &'static str,
    pub home_href: &'static str,
    pub missing_address: &'static str,
}

pub const SITE: Site = Site {
    name: "Larchway",
    home_href: "#",
    missing_address: "larchway.example/guides/winter-routes-dolomites",
};

pub const PAGES: &[SitePage] = &[
    SitePage {
        id: "winter-dolomites",
        title: "Winter routes in the Dolomites",
        section: "Guides",
        href: "#guides-winter-routes-in-the-dolomites",
    },
    SitePage {
        id: "planning-winter",
        title: "Planning a winter route",
        section: "Help",
        href: "#help-planning-a-winter-route",
    },
    SitePage {
        id: "huts-dolomites",
        title: "Huts and bivouacs in the Dolomites",
        section: "Guides",
        href: "#guides-huts-and-bivouacs",
    },
    SitePage {
        id: "snow-layers",
        title: "Snow and avalanche layers",
        section: "Maps",
        href: "#maps-snow-and-avalanche-layers",
    },
    SitePage {
        id: "offline-alps",
        title: "Offline maps for the Alps",
        section: "Maps",
        href: "#maps-offline-alps",
    },
    SitePage {
        id: "grades",
        title: "Route difficulty grades explained",
        section: "Guides",
        href: "#guides-difficulty-grades",
    },
    SitePage {
        id: "gpx",
        title: "Import a GPX file",
        section: "Help",
        href: "#help-import-gpx",
    },
    SitePage {
        id: "share-group",
        title: "Share a route with your group",
        section: "Help",
        href: "#help-share-a-route",
    },
    SitePage {
        id: "download-offline",
        title: "Download routes for offline use",
        section: "Help",
        href: "#help-download-routes",
    },
    SitePage {
        id: "conditions",
        title: "Trail conditions this week",
        section: "Community",
        href: "#community-trail-conditions",
    },
    SitePage {
        id: "pricing",
        title: "Plans and pricing",
        section: "Larchway",
        href: "#pricing",
    },
];

pub const POPULAR: &[PopularPage] = &[
    PopularPage {
        title: "Plan a route",
        lead: "Draw it on the map and check the climb",
        href: "#plan-a-route",
        icon: RouteIcon,
    },
    PopularPage {
        title: "Offline maps",
        lead: "Download a region before you lose signal",
        href: "#offline-maps",
        icon: MapPinIcon,
    },
    PopularPage {
        title: "Trail conditions",
        lead: "Snow, closures and reports from this week",
        href: "#trail-conditions",
        icon: CloudIcon,
    },
    PopularPage {
        title: "Help center",
        lead: "GPX import, groups and billing",
        href: "#help-center",
        icon: LifeBuoyIcon,
    },
];
