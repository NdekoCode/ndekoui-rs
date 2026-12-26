use super::model::Dock;

const fn dock(
    id: u32,
    name: &'static str,
    street: &'static str,
    x: f64,
    y: f64,
    bikes: u32,
    slots: u32,
) -> Dock {
    Dock {
        id,
        name,
        street,
        x,
        y,
        bikes,
        slots,
    }
}

pub const DOCKS: [Dock; 9] = [
    dock(1, "Mill Bridge", "2 Weir Street", 72.0, 34.0, 7, 5),
    dock(2, "Old Market", "Market Square", 96.0, 48.0, 0, 14),
    dock(3, "Library", "18 Alder Road", 58.0, 58.0, 4, 6),
    dock(4, "North Station", "Platform side", 104.0, 18.0, 11, 1),
    dock(5, "Swimming Hall", "7 Basin Lane", 124.0, 62.0, 2, 10),
    dock(6, "Botanic Gate", "Garden Walk", 40.0, 26.0, 9, 0),
    dock(7, "Harbor Steps", "Quay 4", 132.0, 36.0, 6, 6),
    dock(8, "Tannery Yard", "31 Curtis Row", 86.0, 76.0, 0, 9),
    dock(9, "College Lawn", "Founders Way", 46.0, 80.0, 5, 7),
];

pub const RIVER: &str = "M-10 44 C 24 40 40 46 62 44 S 104 30 122 48 S 156 58 172 52";

pub const STREETS: &str = "M20 -10 L52 110 M84 -10 L78 110 M112 -10 L108 110 M146 -10 L138 110 M-10 18 L170 14 M-10 62 L170 66 M-10 86 L170 88";

pub const PARKS: [(f64, f64, f64, f64); 3] = [
    (26.0, 14.0, 24.0, 22.0),
    (112.0, 68.0, 22.0, 16.0),
    (36.0, 70.0, 26.0, 14.0),
];
