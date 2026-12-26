const MAP_WIDTH: f64 = 106.0;

const MAP_HEIGHT: f64 = 40.0;

const EDGE: f64 = 0.5;

const LONGITUDE_MIN: f64 = -180.0;

const LONGITUDE_SPAN: f64 = 360.0;

const LATITUDE_MAX: f64 = 80.0;

const LATITUDE_SPAN: f64 = 136.0;

const BOTH_EDGES: f64 = EDGE * 2.0;

pub const VIEW_WIDTH: f64 = MAP_WIDTH + BOTH_EDGES;

const VIEW_HEIGHT: f64 = MAP_HEIGHT + BOTH_EDGES;

const BOW_SHARE: f64 = 0.15;

const BOW_MIN: f64 = 1.0;

const BOW_MAX: f64 = 5.0;

pub fn view_box() -> String {
    let start = -EDGE;
    format!("{start} {start} {VIEW_WIDTH} {VIEW_HEIGHT}")
}

#[derive(Clone, Copy, PartialEq)]
pub struct MapPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Share {
    pub left: f64,
    pub top: f64,
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least = value.max(min);
    at_least.min(max)
}

fn scaled(point: MapPoint, factor: f64) -> MapPoint {
    let x = point.x * factor;
    let y = point.y * factor;
    MapPoint { x, y }
}

fn added(first: MapPoint, second: MapPoint) -> MapPoint {
    let x = first.x + second.x;
    let y = first.y + second.y;
    MapPoint { x, y }
}

pub fn point_of(latitude: f64, longitude: f64) -> MapPoint {
    let from_west = longitude - LONGITUDE_MIN;
    let from_north = LATITUDE_MAX - latitude;
    let west_share = from_west / LONGITUDE_SPAN;
    let north_share = from_north / LATITUDE_SPAN;
    let x = west_share * MAP_WIDTH;
    let y = north_share * MAP_HEIGHT;
    MapPoint { x, y }
}

pub fn share_of(point: MapPoint) -> Share {
    let from_left = point.x + EDGE;
    let from_top = point.y + EDGE;
    let left = from_left / VIEW_WIDTH;
    let top = from_top / VIEW_HEIGHT;
    Share { left, top }
}

fn midpoint_of(from: MapPoint, to: MapPoint) -> MapPoint {
    let sum = added(from, to);
    scaled(sum, 0.5)
}

fn bow_direction_of(from: MapPoint, to: MapPoint) -> MapPoint {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let length = dx.hypot(dy);
    let across = MapPoint { x: dy, y: -dx };
    let first = scaled(across, 1.0 / length);
    let second = scaled(first, -1.0);
    if second.y < first.y {
        return second;
    }
    first
}

pub fn bend_of(from: MapPoint, to: MapPoint) -> MapPoint {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let length = dx.hypot(dy);
    let share = length * BOW_SHARE;
    let bow = clamp(share, BOW_MIN, BOW_MAX);
    let direction = bow_direction_of(from, to);
    scaled(direction, bow)
}

pub fn arc_path_of(from: MapPoint, to: MapPoint) -> String {
    let middle = midpoint_of(from, to);
    let bend = bend_of(from, to);
    let reach = scaled(bend, 2.0);
    let control = added(middle, reach);
    format!(
        "M {} {} Q {} {} {} {}",
        from.x, from.y, control.x, control.y, to.x, to.y
    )
}
