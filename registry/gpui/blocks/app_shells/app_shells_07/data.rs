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

/// Where the river enters the map, in map units.
pub const RIVER_START: (f64, f64) = (-10.0, 44.0);

/// The bends of the river: two control points, then the end.
pub const RIVER_BENDS: [[(f64, f64); 3]; 3] = [
    [(24.0, 40.0), (40.0, 46.0), (62.0, 44.0)],
    [(84.0, 42.0), (104.0, 30.0), (122.0, 48.0)],
    [(140.0, 66.0), (156.0, 58.0), (172.0, 52.0)],
];

pub const STREETS: [[(f64, f64); 2]; 7] = [
    [(20.0, -10.0), (52.0, 110.0)],
    [(84.0, -10.0), (78.0, 110.0)],
    [(112.0, -10.0), (108.0, 110.0)],
    [(146.0, -10.0), (138.0, 110.0)],
    [(-10.0, 18.0), (170.0, 14.0)],
    [(-10.0, 62.0), (170.0, 66.0)],
    [(-10.0, 86.0), (170.0, 88.0)],
];

pub const PARKS: [(f64, f64, f64, f64); 3] = [
    (26.0, 14.0, 24.0, 22.0),
    (112.0, 68.0, 22.0, 16.0),
    (36.0, 70.0, 26.0, 14.0),
];
