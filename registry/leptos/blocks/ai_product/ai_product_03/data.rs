use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadStatus {
    New,
    Contacted,
    Qualified,
}

impl LeadStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Contacted => "Contacted",
            Self::Qualified => "Qualified",
        }
    }

    /// Where the status sorts: new, then contacted, then qualified.
    pub fn order(self) -> u8 {
        match self {
            Self::New => 0,
            Self::Contacted => 1,
            Self::Qualified => 2,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Owner {
    pub id: &'static str,
    pub name: &'static str,
    pub first_name: &'static str,
}

pub static OWNERS: [Owner; 3] = [
    Owner {
        id: "grace",
        name: "Grace Mbuyi",
        first_name: "Grace",
    },
    Owner {
        id: "samuel",
        name: "Samuel Mukendi",
        first_name: "Samuel",
    },
    Owner {
        id: "aline",
        name: "Aline Kasongo",
        first_name: "Aline",
    },
];

#[derive(Debug, PartialEq, Eq)]
pub struct Lead {
    pub id: &'static str,
    pub name: &'static str,
    pub company: &'static str,
    pub city: &'static str,
    pub status: LeadStatus,
    pub owner: &'static str,
    /// What the agent finds out. The table shows it once the agent has
    /// landed it.
    pub email: &'static str,
    pub employees: u32,
}

/// Invented people at invented companies. The addresses use a reserved
/// domain.
pub static LEADS: [Lead; 16] = [
    Lead {
        id: "ilunga",
        name: "Patrick Ilunga",
        company: "Zomba Freight",
        city: "Lubumbashi",
        status: LeadStatus::Qualified,
        owner: "grace",
        email: "p.ilunga@zomba-freight.example",
        employees: 120,
    },
    Lead {
        id: "mukendi",
        name: "Chantal Mukendi",
        company: "Lualaba Mills",
        city: "Kolwezi",
        status: LeadStatus::Contacted,
        owner: "samuel",
        email: "c.mukendi@lualaba-mills.example",
        employees: 340,
    },
    Lead {
        id: "kabasele",
        name: "Joël Kabasele",
        company: "Ituri Tea Works",
        city: "Kisangani",
        status: LeadStatus::New,
        owner: "aline",
        email: "j.kabasele@ituri-tea.example",
        employees: 58,
    },
    Lead {
        id: "tshibangu",
        name: "Marie-Louise Tshibangu",
        company: "Nyiragongo Labs",
        city: "Goma",
        status: LeadStatus::Qualified,
        owner: "grace",
        email: "ml.tshibangu@nyiragongo-labs.example",
        employees: 24,
    },
    Lead {
        id: "mbala",
        name: "Dieudonné Mbala",
        company: "Mbuji Cold Chain",
        city: "Mbuji-Mayi",
        status: LeadStatus::New,
        owner: "samuel",
        email: "d.mbala@mbuji-coldchain.example",
        employees: 76,
    },
    Lead {
        id: "kasongo",
        name: "Sylvie Kasongo",
        company: "Tshopo Logistics",
        city: "Kisangani",
        status: LeadStatus::Contacted,
        owner: "aline",
        email: "s.kasongo@tshopo-logistics.example",
        employees: 210,
    },
    Lead {
        id: "bahati",
        name: "Trésor Bahati",
        company: "Maniema Solar",
        city: "Bukavu",
        status: LeadStatus::New,
        owner: "grace",
        email: "t.bahati@maniema-solar.example",
        employees: 33,
    },
    Lead {
        id: "mwamba",
        name: "Aline Mwamba",
        company: "Kasai Print House",
        city: "Kananga",
        status: LeadStatus::Qualified,
        owner: "samuel",
        email: "a.mwamba@kasai-print.example",
        employees: 18,
    },
    Lead {
        id: "lukusa",
        name: "Fiston Lukusa",
        company: "Katanga Fresh",
        city: "Likasi",
        status: LeadStatus::Contacted,
        owner: "aline",
        email: "f.lukusa@katanga-fresh.example",
        employees: 95,
    },
    Lead {
        id: "kalala",
        name: "Nadine Kalala",
        company: "Equateur Boats",
        city: "Mbandaka",
        status: LeadStatus::New,
        owner: "grace",
        email: "n.kalala@equateur-boats.example",
        employees: 41,
    },
    Lead {
        id: "mutombo",
        name: "Héritier Mutombo",
        company: "Boma Port Services",
        city: "Boma",
        status: LeadStatus::Contacted,
        owner: "samuel",
        email: "h.mutombo@boma-port.example",
        employees: 260,
    },
    Lead {
        id: "nkulu",
        name: "Esther Nkulu",
        company: "Kisangani Bikes",
        city: "Kisangani",
        status: LeadStatus::Qualified,
        owner: "aline",
        email: "e.nkulu@kisangani-bikes.example",
        employees: 12,
    },
    Lead {
        id: "mavungu",
        name: "Gloire Mavungu",
        company: "Likasi Copper Tools",
        city: "Likasi",
        status: LeadStatus::New,
        owner: "grace",
        email: "g.mavungu@likasi-copper.example",
        employees: 88,
    },
    Lead {
        id: "ngoy",
        name: "Rachel Ngoy",
        company: "Goma Coffee Roasters",
        city: "Goma",
        status: LeadStatus::Qualified,
        owner: "samuel",
        email: "r.ngoy@goma-coffee.example",
        employees: 29,
    },
    Lead {
        id: "kitenge",
        name: "Bienvenu Kitenge",
        company: "Uvira Fisheries",
        city: "Uvira",
        status: LeadStatus::Contacted,
        owner: "aline",
        email: "b.kitenge@uvira-fisheries.example",
        employees: 64,
    },
    Lead {
        id: "mulumba",
        name: "Clarisse Mulumba",
        company: "Kananga Radio",
        city: "Kananga",
        status: LeadStatus::New,
        owner: "grace",
        email: "c.mulumba@kananga-radio.example",
        employees: 15,
    },
];

/// The leads the agent works through, in order.
pub const PASS_IDS: [&str; 6] = [
    "ilunga",
    "mukendi",
    "kabasele",
    "tshibangu",
    "mbala",
    "kasongo",
];

pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const AGENT: Agent = Agent {
    name: "Researcher",
    series: SeriesSlot::Three,
};

/// The owner with `id`, or the first owner when none has it.
pub fn owner_of(id: &str) -> &'static Owner {
    let found = OWNERS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&OWNERS[0])
}

pub fn lead_of(id: &str) -> Option<&'static Lead> {
    LEADS.iter().find(|candidate| candidate.id == id)
}
