use ndekoui_gpui::icons::{
    CalendarIcon, ChartBarIcon, FolderIcon, Icon, InboxIcon, ListChecksIcon, PackageIcon,
    ReceiptIcon, UsersIcon,
};

#[derive(PartialEq, Clone)]
pub struct Record {
    pub title: &'static str,
    pub hint: &'static str,
    pub meta: &'static str,
}

pub struct Page {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Icon,
    pub summary: &'static str,
    pub records: &'static [Record],
}

impl PartialEq for Page {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

pub static PAGES: [Page; 8] = [
    Page {
        id: "inbox",
        label: "Inbox",
        icon: InboxIcon,
        summary: "Messages that wait for a reply.",
        records: &[
            Record {
                title: "Contract ready to sign",
                hint: "Harbor Freight Co",
                meta: "9:12",
            },
            Record {
                title: "Question about the July order",
                hint: "Pine and Oak",
                meta: "8:40",
            },
            Record {
                title: "New delivery address",
                hint: "Kestrel Studio",
                meta: "Tue",
            },
        ],
    },
    Page {
        id: "tasks",
        label: "Tasks",
        icon: ListChecksIcon,
        summary: "What the team planned for this week.",
        records: &[
            Record {
                title: "Send the revised quote",
                hint: "Naomi Adler",
                meta: "Today",
            },
            Record {
                title: "Check the stock count",
                hint: "Ilan Brook",
                meta: "Wed",
            },
            Record {
                title: "Book the photo studio",
                hint: "Rosa Lind",
                meta: "Fri",
            },
        ],
    },
    Page {
        id: "calendar",
        label: "Calendar",
        icon: CalendarIcon,
        summary: "Your next three meetings.",
        records: &[
            Record {
                title: "Weekly review",
                hint: "Room Alder",
                meta: "10:00",
            },
            Record {
                title: "Supplier call",
                hint: "Kestrel Studio",
                meta: "13:30",
            },
            Record {
                title: "Interview, warehouse lead",
                hint: "Room Birch",
                meta: "16:00",
            },
        ],
    },
    Page {
        id: "customers",
        label: "Customers",
        icon: UsersIcon,
        summary: "People and companies you sell to.",
        records: &[
            Record {
                title: "Harbor Freight Co",
                hint: "12 orders",
                meta: "Active",
            },
            Record {
                title: "Pine and Oak",
                hint: "4 orders",
                meta: "Active",
            },
            Record {
                title: "Kestrel Studio",
                hint: "No order since March",
                meta: "Quiet",
            },
        ],
    },
    Page {
        id: "invoices",
        label: "Invoices",
        icon: ReceiptIcon,
        summary: "Illustrative amounts for this month.",
        records: &[
            Record {
                title: "INV-0142",
                hint: "Harbor Freight Co",
                meta: "$1,240",
            },
            Record {
                title: "INV-0141",
                hint: "Pine and Oak",
                meta: "$380",
            },
            Record {
                title: "INV-0140",
                hint: "Kestrel Studio",
                meta: "$2,075",
            },
        ],
    },
    Page {
        id: "orders",
        label: "Orders",
        icon: PackageIcon,
        summary: "Orders that left the warehouse today.",
        records: &[
            Record {
                title: "Order 2207",
                hint: "Harbor Freight Co",
                meta: "Packed",
            },
            Record {
                title: "Order 2206",
                hint: "Pine and Oak",
                meta: "Shipped",
            },
            Record {
                title: "Order 2204",
                hint: "Kestrel Studio",
                meta: "Shipped",
            },
        ],
    },
    Page {
        id: "reports",
        label: "Reports",
        icon: ChartBarIcon,
        summary: "Reports that refresh every morning.",
        records: &[
            Record {
                title: "Sales by region",
                hint: "Shared with 6 people",
                meta: "Daily",
            },
            Record {
                title: "Late deliveries",
                hint: "Only you",
                meta: "Daily",
            },
            Record {
                title: "Stock turnover",
                hint: "Shared with 2 people",
                meta: "Weekly",
            },
        ],
    },
    Page {
        id: "files",
        label: "Files",
        icon: FolderIcon,
        summary: "Documents the team opened lately.",
        records: &[
            Record {
                title: "Price list 2027",
                hint: "Spreadsheet",
                meta: "2 MB",
            },
            Record {
                title: "Brand guide",
                hint: "Document",
                meta: "8 MB",
            },
            Record {
                title: "Warehouse plan",
                hint: "Drawing",
                meta: "14 MB",
            },
        ],
    },
];

pub fn find_page(id: &str) -> Option<&'static Page> {
    PAGES.iter().find(|page| page.id == id)
}

pub fn page_of(id: &str) -> &'static Page {
    find_page(id).unwrap_or(&PAGES[0])
}

pub fn pages_of(ids: &[&str]) -> Vec<&'static Page> {
    ids.iter().map(|id| page_of(id)).collect()
}
