#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trend {
    Down,
    Up,
}

#[derive(Clone)]
pub struct Result {
    pub percent: i32,
    pub trend: Trend,
    pub label: &'static str,
}

#[derive(Clone)]
pub struct CustomerPersonEntry {
    pub name: &'static str,
    pub role: &'static str,
}

pub struct Customer {
    pub id: &'static str,
    pub person: CustomerPersonEntry,
    pub company: &'static str,
    pub short: &'static str,
    pub long: &'static str,
    pub result: Result,
}

#[derive(Clone)]
pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const SECTION: Section = Section {
    label: "Customer results",
    title: "What changed for the teams that route with Routewise",
    lead: "Dispatchers and owners on the months after they switched, each with the number they watched.",
};

pub const CUSTOMERS: &[Customer] = &[
    Customer {
        id: "kestrel",
        person: CustomerPersonEntry {
            name: "Ruth Okonkwo",
            role: "Dispatch lead",
        },
        company: "Kestrel Couriers",
        short: "Late deliveries stopped being the first thing we talk about on Mondays.",
        long: "We plan eighty routes before six in the morning. Routewise rebuilds them when a driver calls in sick, and late deliveries stopped being the first thing we talk about on Mondays.",
        result: Result {
            percent: 31,
            trend: Trend::Down,
            label: "fewer late deliveries",
        },
    },
    Customer {
        id: "greenlane",
        person: CustomerPersonEntry {
            name: "Henrik Aalto",
            role: "Fleet manager",
        },
        company: "Greenlane Grocers",
        short: "Our vans cross the river once a morning instead of four times.",
        long: "It found that our vans crossed the river four times a morning. The new routes cross it once, and the fuel bill shows it every month.",
        result: Result {
            percent: 18,
            trend: Trend::Down,
            label: "less fuel per route",
        },
    },
    Customer {
        id: "oakmere",
        person: CustomerPersonEntry {
            name: "Lucía Romero",
            role: "Owner",
        },
        company: "Oakmere Florists",
        short: "Customers get a live link instead of calling the shop.",
        long: "Customers used to call to ask where their flowers were. Now they get a link with the van on a map, and the phone rings for orders instead.",
        result: Result {
            percent: 44,
            trend: Trend::Down,
            label: "fewer calls about the van",
        },
    },
    Customer {
        id: "tidal",
        person: CustomerPersonEntry {
            name: "Samir Qureshi",
            role: "Operations director",
        },
        company: "Tidal Parcels",
        short: "Same drivers, same hours, more parcels at the door.",
        long: "We did not hire for peak season this year. The same drivers make more stops in the same hours, because nobody drives back across town for a missed parcel.",
        result: Result {
            percent: 27,
            trend: Trend::Up,
            label: "more stops per driver",
        },
    },
    Customer {
        id: "hillcrest",
        person: CustomerPersonEntry {
            name: "Joanna Wiśniewska",
            role: "Delivery coordinator",
        },
        company: "Hillcrest Pharmacy",
        short: "I check the plan now instead of drawing it on a map.",
        long: "I used to draw the routes on a printed map. Now I check the plan Routewise drafts, move one or two stops and send it to the drivers’ phones.",
        result: Result {
            percent: 63,
            trend: Trend::Down,
            label: "fewer routes planned by hand",
        },
    },
    Customer {
        id: "ferro",
        person: CustomerPersonEntry {
            name: "Marco Bianchi",
            role: "Yard manager",
        },
        company: "Ferro Builders Supply",
        short: "Site managers trust the time window we give them.",
        long: "Building sites give us a two hour window. Routewise plans around the cranes and the school runs, so we keep the window far more often than we miss it.",
        result: Result {
            percent: 12,
            trend: Trend::Down,
            label: "fewer missed time slots",
        },
    },
];
