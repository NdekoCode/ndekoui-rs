use crate::components::motion_globe::GlobeLocation;

/// A point of the sphere of radius one: towards longitude zero, towards
/// longitude 90 east, towards the north pole.
type Vector = [f64; 3];

/// Two places this close, or exactly opposite, have no single path between
/// them to follow.
const SAME_PLACE: f64 = 0.0001;

/// How far to the south of a route the globe looks from. Seen from a point
/// on the route, an arc runs through the centre as a straight line; seen
/// from here it bows over the surface, and both ends of a route of sixty
/// degrees sit about thirty-five degrees from the centre, well inside the
/// disk.
const ROUTE_VIEW_ASIDE_DEG: f64 = 20.0;

/// A picked region sits this far above the centre, so an arc that leaves
/// it bows instead of running straight.
const REGION_VIEW_SOUTH_DEG: f64 = 15.0;

/// The globe draws its markers a little above the sphere and hides only
/// those behind the disk, so a marker near the rim, or just past it, is
/// drawn outside the disk. One shows only this close to the centre of a
/// view, which keeps the largest dot inside the disk up to about
/// sixty-eight degrees.
const MARKER_REACH_DEG: f64 = 60.0;

const HALF_TURN_DEG: f64 = 180.0;

fn radians_of(degrees: f64) -> f64 {
    let half_turns = degrees / HALF_TURN_DEG;
    half_turns * std::f64::consts::PI
}

fn degrees_of(radians: f64) -> f64 {
    let half_turns = radians / std::f64::consts::PI;
    half_turns * HALF_TURN_DEG
}

fn vector_of(location: GlobeLocation) -> Vector {
    let (latitude, longitude) = location;
    let latitude_angle = radians_of(latitude);
    let longitude_angle = radians_of(longitude);
    let ring = latitude_angle.cos();
    let x = ring * longitude_angle.cos();
    let y = ring * longitude_angle.sin();
    let z = latitude_angle.sin();
    [x, y, z]
}

/// Rounding can push a sine or a cosine a hair past 1, where the inverse
/// functions give no answer.
fn within_unit(value: f64) -> f64 {
    let at_most_one = value.min(1.0);
    at_most_one.max(-1.0)
}

fn location_of(vector: Vector) -> GlobeLocation {
    let [x, y, z] = vector;
    let height = within_unit(z);
    let latitude_angle = height.asin();
    let longitude_angle = y.atan2(x);
    let latitude = degrees_of(latitude_angle);
    let longitude = degrees_of(longitude_angle);
    (latitude, longitude)
}

fn alignment_of(first: Vector, second: Vector) -> f64 {
    let along_x = first[0] * second[0];
    let along_y = first[1] * second[1];
    let along_z = first[2] * second[2];
    let flat = along_x + along_y;
    flat + along_z
}

fn sum_of(first: Vector, second: Vector) -> Vector {
    let x = first[0] + second[0];
    let y = first[1] + second[1];
    let z = first[2] + second[2];
    [x, y, z]
}

fn scaled_of(vector: Vector, factor: f64) -> Vector {
    let [x, y, z] = vector;
    let scaled_x = x * factor;
    let scaled_y = y * factor;
    let scaled_z = z * factor;
    [scaled_x, scaled_y, scaled_z]
}

fn length_of(vector: Vector) -> f64 {
    let [x, y, z] = vector;
    let flat = x.hypot(y);
    flat.hypot(z)
}

/// A route with no length has no direction: it stays at zero instead of
/// dividing by it.
fn unit_of(vector: Vector) -> Vector {
    let length = length_of(vector);
    if length == 0.0 {
        return vector;
    }
    let factor = 1.0 / length;
    scaled_of(vector, factor)
}

fn cross_of(first: Vector, second: Vector) -> Vector {
    let x_up = first[1] * second[2];
    let x_down = first[2] * second[1];
    let y_up = first[2] * second[0];
    let y_down = first[0] * second[2];
    let z_up = first[0] * second[1];
    let z_down = first[1] * second[0];
    let x = x_up - x_down;
    let y = y_up - y_down;
    let z = z_up - z_down;
    [x, y, z]
}

fn blend(start: f64, end: f64, start_weight: f64, end_weight: f64) -> f64 {
    let from_start = start * start_weight;
    let from_end = end * end_weight;
    from_start + from_end
}

/// The point a share of the way from one place to another, along the
/// shortest path over the globe.
pub fn point_along(from: GlobeLocation, to: GlobeLocation, share: f64) -> GlobeLocation {
    let start = vector_of(from);
    let end = vector_of(to);
    let alignment = alignment_of(start, end);
    let bounded = within_unit(alignment);
    let angle = bounded.acos();
    let spread = angle.sin();
    if spread < SAME_PLACE {
        return to;
    }
    let rest = 1.0 - share;
    let start_angle = rest * angle;
    let end_angle = share * angle;
    let start_turn = start_angle.sin();
    let end_turn = end_angle.sin();
    let start_weight = start_turn / spread;
    let end_weight = end_turn / spread;
    let x = blend(start[0], end[0], start_weight, end_weight);
    let y = blend(start[1], end[1], start_weight, end_weight);
    let z = blend(start[2], end[2], start_weight, end_weight);
    location_of([x, y, z])
}

/// Fast at the start and slow at the end, the way a line is drawn by hand.
pub fn drawn_share_of(progress: f64) -> f64 {
    let left = 1.0 - progress;
    let left_cubed = left.powi(3);
    1.0 - left_cubed
}

/// The pole of the circle a route runs along, taken on its southern side.
fn south_side_of(start: Vector, end: Vector) -> Vector {
    let across = cross_of(start, end);
    let pole = unit_of(across);
    let is_northern = pole[2] > 0.0;
    if is_northern {
        return scaled_of(pole, -1.0);
    }
    pole
}

/// Where the globe looks from to show a route: past its middle, a little
/// to its south.
pub fn route_view_of(from: GlobeLocation, to: GlobeLocation) -> GlobeLocation {
    let start = vector_of(from);
    let end = vector_of(to);
    let sum = sum_of(start, end);
    let middle = unit_of(sum);
    let side = south_side_of(start, end);
    let aside = radians_of(ROUTE_VIEW_ASIDE_DEG);
    let middle_share = aside.cos();
    let side_share = aside.sin();
    let from_middle = scaled_of(middle, middle_share);
    let from_side = scaled_of(side, side_share);
    let view = sum_of(from_middle, from_side);
    location_of(view)
}

pub fn region_view_of(location: GlobeLocation) -> GlobeLocation {
    let (latitude, longitude) = location;
    let southern = latitude - REGION_VIEW_SOUTH_DEG;
    (southern, longitude)
}

/// The angle between two places, seen from the centre of the earth, in
/// degrees.
fn degrees_apart_of(first: GlobeLocation, second: GlobeLocation) -> f64 {
    let start = vector_of(first);
    let end = vector_of(second);
    let alignment = alignment_of(start, end);
    let bounded = within_unit(alignment);
    let angle = bounded.acos();
    degrees_of(angle)
}

pub fn is_near_centre_of(location: GlobeLocation, view: GlobeLocation) -> bool {
    let apart = degrees_apart_of(location, view);
    apart <= MARKER_REACH_DEG
}
