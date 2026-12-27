pub const ROAD_Y: f64 = 50.0;

const METRES_PER_UNIT: f64 = 6.0;

const CLOSE: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn gap_to(self, other: Self) -> f64 {
        let across = (self.x - other.x).abs();
        let along = (self.y - other.y).abs();
        across + along
    }
}

pub fn path_between(from: Point, to: Point) -> Vec<Point> {
    let is_same_road = (from.x - to.x).abs() < CLOSE;
    if is_same_road {
        return vec![to];
    }
    let corners = [Point::new(from.x, ROAD_Y), Point::new(to.x, ROAD_Y), to];
    let mut path = Vec::new();
    let mut last = from;
    for corner in corners {
        if last.gap_to(corner) > CLOSE {
            path.push(corner);
            last = corner;
        }
    }
    path
}

pub fn length_of(from: Point, path: &[Point]) -> f64 {
    let mut total = 0.0;
    let mut last = from;
    for point in path {
        total += last.gap_to(*point);
        last = *point;
    }
    total
}

pub fn travel(from: Point, path: &mut Vec<Point>, reach: f64) -> Point {
    let mut place = from;
    let mut left = reach;
    while let Some(next) = path.first().copied() {
        let gap = place.gap_to(next);
        if gap > left {
            let share = left / gap;
            let x = place.x + (next.x - place.x) * share;
            let y = place.y + (next.y - place.y) * share;
            return Point::new(x, y);
        }
        left -= gap;
        place = next;
        path.remove(0);
    }
    place
}

pub fn metres_label_of(length: f64) -> String {
    let metres = (length * METRES_PER_UNIT).round();
    format!("{metres} m")
}

pub fn line_of(from: Point, path: &[Point]) -> String {
    let mut line = format!("M{:.1} {:.1}", from.x, from.y);
    for point in path {
        let step = format!("L{:.1} {:.1}", point.x, point.y);
        line.push_str(&step);
    }
    line
}
