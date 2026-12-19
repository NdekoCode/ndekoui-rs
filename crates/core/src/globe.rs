//! The globe of ndekoui's `components/core/globe.tsx`: how it turns, and
//! what it hands its WebGL programs, so both flavours draw it the same way.
//!
//! The globe is drawn by `cobe` 2.0.1 in React. Its shaders and its dot
//! map are kept here as cobe ships them, since the programs are looked up
//! by cobe's one-letter uniform and attribute names. cobe is MIT licensed,
//! Copyright (c) 2021 Shu Ding, <https://github.com/shuding/cobe>.
//!
//! [`GlobeMotion`] is the controller of the React part without its DOM:
//! the angles, the spin a flick leaves, the turn towards a place, the
//! auto rotation and the frames it still needs.

use std::f64::consts::PI;

use crate::js::js_round;

/// cobe's options that the globe never changes.
pub const MAP_SAMPLES: f64 = 16000.0;

pub const MAP_BRIGHTNESS: f64 = 0.65;

pub const MAP_BASE_BRIGHTNESS: f64 = 0.0;

pub const DIFFUSE: f64 = 1.2;

pub const OPACITY: f64 = 1.0;

pub const SCALE: f64 = 1.0;

const ARC_WIDTH: f64 = 0.6;

const ARC_HEIGHT: f64 = 0.25;

/// cobe hides a marker only when it is behind the sphere and inside its
/// outline: any elevation lets a city just past the edge float outside the
/// disk.
pub const MARKER_ELEVATION: f64 = 0.0;

/// The two triangles that cover the canvas, and the quad of each marker.
pub const QUAD: [f32; 12] = [
    -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
];

/// An arc is a strip of this many segments.
const ARC_SEGMENTS: u32 = 32;

/// The vertices of the strip of one arc: two a step, both ends included.
pub const ARC_VERTICES: i32 = 66;

/// The floats of one marker and of one arc in their instance buffers.
pub const MARKER_FLOATS: usize = 8;

pub const ARC_FLOATS: usize = 12;

/// The bytes between two markers and two arcs in their instance buffers.
pub const MARKER_STRIDE: i32 = 32;

pub const ARC_STRIDE: i32 = 48;

/// A screen denser than this draws no sharper globe, for four times the
/// work.
pub const MAX_PIXEL_RATIO: f64 = 2.0;

const MAX_TILT: f64 = 0.9;

const GLOW_SHARE: f64 = 0.06;

/// The frames drawn before the canvas shows: the dot map loads meanwhile,
/// and cobe draws nothing again once it has.
const WARM_UP_FRAMES: u32 = 8;

const MOMENTUM_DECAY_MS: f64 = 420.0;

const FOCUS_EASE_MS: f64 = 240.0;

const RELEASE_STILL_MS: f64 = 80.0;

const MAX_SPIN: f64 = 0.012;

const MIN_SPIN: f64 = 0.00002;

const ARRIVED: f64 = 0.0005;

/// A frame that comes late, after a hidden tab, turns the globe no further
/// than this long would.
pub const FRAME_CAP_MS: f64 = 64.0;

const NUDGE_TURN: f64 = 0.35;

const NUDGE_TILT: f64 = 0.15;

const FULL_TURN: f64 = PI * 2.0;

const THREE_QUARTER_TURN: f64 = PI * 3.0 / 2.0;

/// A colour as cobe takes it: red, green and blue from 0 to 1.
pub type Rgb = [f64; 3];

/// The colours of the globe, from the theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlobeColors {
    pub dark: f64,
    pub base: Rgb,
    pub marker: Rgb,
    pub arc: Rgb,
    pub glow: Rgb,
}

/// cobe's colours, until the theme is read.
pub const DEFAULT_COLORS: GlobeColors = GlobeColors {
    dark: 0.0,
    base: [1.0, 1.0, 1.0],
    marker: [0.4, 0.4, 0.95],
    arc: [0.3, 0.6, 1.0],
    glow: [1.0, 1.0, 1.0],
};

pub fn radians_of(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

fn clamp_tilt(theta: f64) -> f64 {
    theta.clamp(-MAX_TILT, MAX_TILT)
}

/// The phi and theta that put a location at the centre of the globe,
/// worked out from cobe's projection.
fn angles_of(location: (f64, f64)) -> (f64, f64) {
    let (latitude, longitude) = location;
    let longitude_angle = radians_of(longitude);
    let latitude_angle = radians_of(latitude);
    let phi = THREE_QUARTER_TURN - longitude_angle;
    let theta = clamp_tilt(latitude_angle);
    (phi, theta)
}

/// The angle equal to `target` that is closest to `current`, so a turn
/// goes the short way round.
fn nearest_turn_of(target: f64, current: f64) -> f64 {
    let difference = target - current;
    let turns = js_round(difference / FULL_TURN);
    let wrapped = difference - FULL_TURN * turns;
    current + wrapped
}

fn follow_factor_of(elapsed: f64, time_constant: f64) -> f64 {
    let remaining = (-elapsed / time_constant).exp();
    1.0 - remaining
}

fn mix_rgb(from: Rgb, to: Rgb, share: f64) -> Rgb {
    let red = from[0] + (to[0] - from[0]) * share;
    let green = from[1] + (to[1] - from[1]) * share;
    let blue = from[2] + (to[2] - from[2]) * share;
    [red, green, blue]
}

fn luminance_of(color: Rgb) -> f64 {
    let red = 0.2126 * color[0];
    let green = 0.7152 * color[1];
    let blue = 0.0722 * color[2];
    red + green + blue
}

/// The colours of the globe from the theme's tokens: on a dark theme the
/// land takes the text colour, on a light one the card's.
pub fn colors_of(background: Rgb, foreground: Rgb, card: Rgb, primary: Rgb) -> GlobeColors {
    let glow = mix_rgb(background, foreground, GLOW_SHARE);
    let background_luminance = luminance_of(background);
    let is_dark_theme = background_luminance < 0.5;
    if is_dark_theme {
        return GlobeColors {
            dark: 1.0,
            base: foreground,
            marker: primary,
            arc: primary,
            glow,
        };
    }
    GlobeColors {
        dark: 0.0,
        base: card,
        marker: primary,
        arc: primary,
        glow,
    }
}

/// A location on cobe's sphere of radius one.
fn direction_of(location: (f64, f64)) -> [f64; 3] {
    let (latitude, longitude) = location;
    let latitude_angle = latitude * PI / 180.0;
    let longitude_angle = longitude * PI / 180.0 - PI;
    let ring = latitude_angle.cos();
    let x = -ring * longitude_angle.cos();
    let y = latitude_angle.sin();
    let z = ring * longitude_angle.sin();
    [x, y, z]
}

fn push_direction(floats: &mut Vec<f32>, location: (f64, f64)) {
    let direction = direction_of(location);
    for value in direction {
        floats.push(value as f32);
    }
}

/// No colour of its own: the marker and the arc take the globe's.
fn push_no_color(floats: &mut Vec<f32>) {
    floats.extend([0.0, 0.0, 0.0, 0.0]);
}

/// The instance buffer of the markers, each a location and a size.
pub fn marker_floats(markers: &[((f64, f64), f64)]) -> Vec<f32> {
    let length = markers.len() * MARKER_FLOATS;
    let mut floats = Vec::with_capacity(length);
    for (location, size) in markers {
        push_direction(&mut floats, *location);
        floats.push(*size as f32);
        push_no_color(&mut floats);
    }
    floats
}

/// The two ends of an arc, each a latitude and a longitude.
pub type ArcEnds = ((f64, f64), (f64, f64));

/// The instance buffer of the arcs, each from one location to another.
pub fn arc_floats(arcs: &[ArcEnds]) -> Vec<f32> {
    let length = arcs.len() * ARC_FLOATS;
    let mut floats = Vec::with_capacity(length);
    let height = ARC_HEIGHT + MARKER_ELEVATION;
    let width = 0.005 * ARC_WIDTH;
    for (from, to) in arcs {
        push_direction(&mut floats, *from);
        push_direction(&mut floats, *to);
        floats.push(height as f32);
        floats.push(width as f32);
        push_no_color(&mut floats);
    }
    floats
}

/// The strip every arc is drawn along: its share of the way, and its side.
pub fn arc_strip() -> Vec<f32> {
    const SEGMENTS: f32 = ARC_SEGMENTS as f32;
    let mut floats = Vec::new();
    for step in 0..=ARC_SEGMENTS {
        let done = step as f32;
        let share = done / SEGMENTS;
        floats.extend([share, -1.0, share, 1.0]);
    }
    floats
}

/// How far an arrow key turns or tilts the globe: phi, then theta.
pub fn nudge_of(key: &str) -> Option<(f64, f64)> {
    match key {
        "ArrowLeft" => Some((-NUDGE_TURN, 0.0)),
        "ArrowRight" => Some((NUDGE_TURN, 0.0)),
        "ArrowUp" => Some((0.0, -NUDGE_TILT)),
        "ArrowDown" => Some((0.0, NUDGE_TILT)),
        _ => None,
    }
}

/// Where a turn heads.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FocusTarget {
    phi: f64,
    theta: f64,
    /// A focused place holds the globe once it is there; a nudge lets go.
    holds: bool,
    has_arrived: bool,
}

/// A pointer that holds the globe, and where it last was.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Grip {
    pointer_id: i32,
    x: f64,
    y: f64,
    moved_at: f64,
}

/// How the globe turns, as React's controller keeps it, without the canvas
/// or the page. Each flavour feeds it the pointer, the keys and the frames,
/// and draws `phi` and `theta`.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobeMotion {
    auto_rotate: bool,
    turn_duration: f64,
    reduced_motion: bool,
    phi: f64,
    theta: f64,
    spin: f64,
    focus_target: Option<FocusTarget>,
    warm_up_left: u32,
    is_held: bool,
    grip: Option<Grip>,
}

impl GlobeMotion {
    /// A globe facing longitude 90 west, tilted by `tilt` radians. It turns
    /// by itself until it is configured.
    pub fn new(tilt: f64) -> Self {
        Self {
            auto_rotate: true,
            turn_duration: 40.0,
            reduced_motion: false,
            phi: 0.0,
            theta: tilt,
            spin: 0.0,
            focus_target: None,
            warm_up_left: WARM_UP_FRAMES,
            is_held: false,
            grip: None,
        }
    }

    pub fn phi(&self) -> f64 {
        self.phi
    }

    pub fn theta(&self) -> f64 {
        self.theta
    }

    /// `turn_duration` is the seconds of one turn by itself.
    pub fn configure(&mut self, auto_rotate: bool, turn_duration: f64, reduced_motion: bool) {
        self.auto_rotate = auto_rotate;
        self.turn_duration = turn_duration;
        self.reduced_motion = reduced_motion;
        if reduced_motion {
            self.spin = 0.0;
        }
    }

    fn is_auto_rotating(&self) -> bool {
        let is_allowed = self.auto_rotate && !self.reduced_motion;
        let is_untouched = self.grip.is_none() && !self.is_held;
        let is_free = is_untouched && self.focus_target.is_none();
        is_allowed && is_free
    }

    fn is_focusing(&self) -> bool {
        let Some(target) = self.focus_target else {
            return false;
        };
        !target.has_arrived
    }

    fn is_settling(&self) -> bool {
        let is_spinning = self.spin.abs() > MIN_SPIN;
        let is_warming_up = self.warm_up_left > 0;
        let is_focusing = self.is_focusing();
        is_spinning || is_focusing || is_warming_up
    }

    /// Whether another frame is needed, while the globe shows.
    pub fn should_keep_rendering(&self) -> bool {
        let is_auto_rotating = self.is_auto_rotating();
        let is_settling = self.is_settling();
        is_auto_rotating || is_settling
    }

    fn arrive(&mut self, target: FocusTarget) {
        self.phi = target.phi;
        self.theta = target.theta;
        let arrived = FocusTarget {
            has_arrived: true,
            ..target
        };
        self.focus_target = Some(arrived);
        if !target.holds {
            self.focus_target = None;
        }
    }

    fn step_focus(&mut self, target: FocusTarget, elapsed: f64) {
        if target.has_arrived {
            return;
        }
        let follow = follow_factor_of(elapsed, FOCUS_EASE_MS);
        let phi_gap = target.phi - self.phi;
        let theta_gap = target.theta - self.theta;
        self.phi += phi_gap * follow;
        self.theta += theta_gap * follow;
        let phi_distance = phi_gap.abs();
        let theta_distance = theta_gap.abs();
        let has_arrived = phi_distance + theta_distance < ARRIVED;
        if has_arrived {
            self.arrive(target);
        }
    }

    fn aim(&mut self, target: FocusTarget) {
        self.focus_target = Some(target);
        self.spin = 0.0;
        if self.reduced_motion {
            self.arrive(target);
        }
    }

    fn step(&mut self, elapsed: f64) {
        if self.grip.is_some() {
            return;
        }
        if let Some(target) = self.focus_target {
            self.step_focus(target, elapsed);
            return;
        }
        let decay = (-elapsed / MOMENTUM_DECAY_MS).exp();
        self.phi += self.spin * elapsed;
        self.spin *= decay;
        let is_auto_rotating = self.is_auto_rotating();
        if is_auto_rotating {
            let turn_ms = self.turn_duration * 1000.0;
            let auto_speed = FULL_TURN / turn_ms;
            self.phi += auto_speed * elapsed;
        }
    }

    /// One frame, `elapsed` milliseconds after the last. Answers true once
    /// the warm-up is over and the canvas may show.
    pub fn advance(&mut self, elapsed: f64) -> bool {
        self.step(elapsed);
        if self.warm_up_left > 0 {
            self.warm_up_left -= 1;
        }
        self.warm_up_left == 0
    }

    /// Turns to `location` and holds it there. `None` lets go of a held
    /// place; a nudge on its way keeps going, so a release and an arrow
    /// key in the same press do not depend on their order.
    pub fn focus(&mut self, location: Option<(f64, f64)>) {
        let Some(location) = location else {
            self.let_go_of_place();
            return;
        };
        let (phi, theta) = angles_of(location);
        let target_phi = nearest_turn_of(phi, self.phi);
        let target = FocusTarget {
            phi: target_phi,
            theta,
            holds: true,
            has_arrived: false,
        };
        self.aim(target);
    }

    fn let_go_of_place(&mut self) {
        let holds = self.focus_target.is_some_and(|target| target.holds);
        if holds {
            self.focus_target = None;
        }
    }

    /// Turns the globe by `delta_phi` and tilts it by `delta_theta` from
    /// where it heads.
    pub fn nudge(&mut self, delta_phi: f64, delta_theta: f64) {
        let start_phi = self.focus_target.map_or(self.phi, |target| target.phi);
        let start_theta = self.focus_target.map_or(self.theta, |target| target.theta);
        let tilted_theta = start_theta + delta_theta;
        let target = FocusTarget {
            phi: start_phi + delta_phi,
            theta: clamp_tilt(tilted_theta),
            holds: false,
            has_arrived: false,
        };
        self.aim(target);
    }

    /// A pointer presses the globe at `x`, `y`, at `time` milliseconds.
    /// True when it takes the globe: the caller captures the pointer.
    pub fn grab(&mut self, pointer_id: i32, x: f64, y: f64, time: f64) -> bool {
        if self.grip.is_some() {
            return false;
        }
        let grip = Grip {
            pointer_id,
            x,
            y,
            moved_at: time,
        };
        self.grip = Some(grip);
        self.focus_target = None;
        self.spin = 0.0;
        true
    }

    fn grip_of(&self, pointer_id: i32) -> Option<Grip> {
        let grip = self.grip?;
        let is_same = grip.pointer_id == pointer_id;
        if !is_same {
            return None;
        }
        Some(grip)
    }

    /// The pointer moved, over a globe `width` pixels wide. True when it
    /// turned the globe: the caller draws it.
    pub fn drag(&mut self, pointer_id: i32, x: f64, y: f64, time: f64, width: f64) -> bool {
        let Some(grip) = self.grip_of(pointer_id) else {
            return false;
        };
        let delta_x = x - grip.x;
        let delta_y = y - grip.y;
        let since_last_move = time - grip.moved_at;
        let elapsed = since_last_move.max(1.0);
        let delta_phi = delta_x / width * PI;
        let delta_theta = delta_y / width * PI;
        let tilted_theta = self.theta + delta_theta;
        self.phi += delta_phi;
        self.theta = clamp_tilt(tilted_theta);
        let raw_velocity = delta_phi / elapsed;
        let velocity = raw_velocity.clamp(-MAX_SPIN, MAX_SPIN);
        let kept_spin = self.spin * 0.5;
        let added_spin = velocity * 0.5;
        self.spin = kept_spin + added_spin;
        let moved = Grip {
            pointer_id,
            x,
            y,
            moved_at: time,
        };
        self.grip = Some(moved);
        true
    }

    /// The pointer let go. A globe held still before, or under reduced
    /// motion, keeps no spin. True when it was the pointer that held it.
    pub fn release(&mut self, pointer_id: i32, time: f64) -> bool {
        let Some(grip) = self.grip_of(pointer_id) else {
            return false;
        };
        self.grip = None;
        let still_for = time - grip.moved_at;
        let was_held_still = still_for > RELEASE_STILL_MS;
        if was_held_still || self.reduced_motion {
            self.spin = 0.0;
        }
        true
    }

    /// The keyboard holds the globe still while it has the focus.
    pub fn hold(&mut self, is_held: bool) {
        self.is_held = is_held;
    }
}

/// The sphere program covers the canvas; its fragments draw the dots.
pub const SPHERE_VERTEX: &str = "attribute vec2 a;void main(){gl_Position=vec4(a,0,1);}";

/// The dots of the land, lit, and the glow around the sphere.
pub const SPHERE_FRAGMENT: &str = "precision highp float;uniform vec2 t,v,s;uniform vec3 F,w;uniform vec4 n;uniform float k,x,y;uniform sampler2D z;float u;mat3 A(float a,float b){float c=cos(a),d=cos(b),e=sin(a),f=sin(b);return mat3(d,f*e,-f*c,0,c,e,f,d*-e,d*c);}vec3 B(vec3 c,out float G){c=c.xzy;float q=max(2.,floor(log2(2.236068*k*3.141593*(1.-c.z*c.z))*.72021));vec2 g=floor(pow(1.618034,q)/2.236068*vec2(1,1.618034)+.5),d=fract((g+1.)*.618034)*6.283185-3.883222,e=-2.*g,f=vec2(atan(c.y,c.x),c.z-1.),r=floor(vec2(e.y*f.x-d.y*(f.y*k+1.),-e.x*f.x+d.x*(f.y*k+1.))/(d.x*e.y-e.x*d.y));float o=3.141593;vec3 C;for(float h=0.;h<4.;h+=1.){vec2 D=vec2(mod(h,2.),floor(h*.5));float j=dot(g,r+D);if(j>k)continue;float a=j,b=0.;a>=16384.?(a-=16384.,b+=.868872):0.,a>=8192.?(a-=8192.,b+=.934436):0.,a>=4096.?(a-=4096.,b+=.467218):0.,a>=2048.?(a-=2048.,b+=.733609):0.,a>=1024.?(a-=1024.,b+=.866804):0.,a>=512.?(a-=512.,b+=.433402):0.,a>=256.?(a-=256.,b+=.216701):0.,a>=128.?(a-=128.,b+=.108351):0.,a>=64.?(a-=64.,b+=.554175):0.,a>=32.?(a-=32.,b+=.777088):0.,a>=16.?(a-=16.,b+=.888544):0.,a>=8.?(a-=8.,b+=.944272):0.,a>=4.?(a-=4.,b+=.472136):0.,a>=2.?(a-=2.,b+=.236068):0.,a>=1.?(a-=1.,b+=.618034):0.;float l=fract(b)*6.283185,i=1.-2.*j*u,m=sqrt(1.-i*i);vec3 p=vec3(cos(l)*m,sin(l)*m,i);float E=length(c-p);if(E<o)o=E,C=p;}G=o;return C.xzy;}void main(){u=1./k;vec2 c=1./t,b=(gl_FragCoord.xy*c*2.-1.)/x-v*vec2(1,-1)*c;b.x*=t.x*c.y;float a=dot(b,b),f=0.;vec4 l=vec4(0);if(a<=.64){float g;vec4 m=vec4(0);vec3 h=normalize(vec3(b,sqrt(.64-a)));mat3 o=A(s.y,s.x);float i=h.z;vec3 d=B(h*o,g);float j=asin(d.y),e=acos(-d.x/cos(j));e=d.z<0.?-e:e;float p=max(texture2D(z,vec2(e*.5/3.141593,-(j/3.141593+.5))).x,y),q=p*smoothstep(8e-3,0.,g)*pow(i,n.y)*n.x;m+=vec4(F*(mix((1.-q)*pow(i,.4),q,n.z)+.1)+pow(1.-i,4.)*w,1),l+=m*(1.+n.w)*.5,f=(1.-a)*(1.-a)*smoothstep(0.,1.,.2/(a-.64));}else{float r=sqrt(.2/(a-.64));f=smoothstep(.5,1.,r/(r+1.));}gl_FragColor=l+vec4(f*w,f);}";

/// One quad a marker, on its place, hidden behind the sphere.
pub const MARKER_VERTEX: &str = "varying vec2 m;varying vec3 g;varying float h;attribute vec2 n;attribute vec3 p,w;attribute float q,x;uniform vec2 b,r;uniform float i,j,k,s;void main(){float c=cos(j),d=sin(j),e=cos(i),f=sin(i);vec3 a=p*(.8+s),l=vec3(e*a.x+f*a.z,f*d*a.x+c*a.y-e*d*a.z,-f*c*a.x+d*a.y+e*c*a.z);if(l.z<0.&&length(l.xy)<.8){gl_Position=vec4(2,2,0,1);return;}float t=b.y/b.x;vec2 y=(l.xy+n*q*2.)*vec2(t,1)*k+r*vec2(1,-1)*k/b;gl_Position=vec4(y,0,1),m=n,g=w,h=x;}";

/// The round dot of a marker.
pub const MARKER_FRAGMENT: &str = "precision highp float;varying vec2 m;varying vec3 g;varying float h;uniform vec3 v;void main(){if(length(m)>.25)discard;vec3 a=h>.5?g:v;gl_FragColor=vec4(a,1);}";

/// One strip an arc, bowed above the sphere between its two places.
pub const ARC_VERTEX: &str = "varying vec3 i;varying float j,s,t;attribute vec2 k;attribute vec3 l,m,N;attribute float v,w,O;uniform vec2 g,x;uniform float y,z,h,A;mat3 B(float a,float b){float c=cos(a),d=cos(b),e=sin(a),f=sin(b);return mat3(d,f*e,-f*c,0,c,e,f,d*-e,d*c);}vec3 C(vec3 c,vec3 d,vec3 e,float a){float b=1.-a;return b*b*c+2.*b*a*d+a*a*e;}vec3 D(vec3 c,vec3 b,vec3 d,float a){float e=1.-a;return 2.*e*(b-c)+2.*a*(d-b);}void main(){mat3 b=B(z,y);float c=.8+A;vec3 d=l*c,e=m*c,f=l+m;float n=length(f);vec3 E=n>1e-3?f/n:vec3(0,1,0),o=E*(.8+v);float p=k.x;vec3 F=C(d,o,e,p),q=b*F,G=D(d,o,e,p),H=b*G;vec2 a=H.xy;float r=length(a);vec2 I=r>1e-3?vec2(-a.y,a.x)/r:vec2(1,0);float J=g.x/g.y;vec2 K=q.xy*vec2(1./J,1)*h+x*vec2(1,-1)*h/g,P=K+I*w*k.y*h;gl_Position=vec4(P,0,1),i=N,j=O,s=q.z,t=length(q.xy);}";

/// The colour of an arc, cut where it passes behind the sphere.
pub const ARC_FRAGMENT: &str = "precision highp float;varying vec3 i;varying float j,s,t;uniform vec3 M;void main(){if(s<0.&&t<.8)discard;vec3 a=j>.5?i:M;gl_FragColor=vec4(a,1);}";

/// Land and sea, as the dots read them: one bit a texel, 256 by 128.
pub const DOT_MAP: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAQAAAACAAQAAAADMzoqnAAAECklEQVR42u3VsW4jRRzH8d94gzfF4Q0VQaC4vBLTRTp0mze4ggfAPAE5XQEFsGNAVIjwBrmW7h7gJE+giKjyABTZE4g06LKJETdRJvtD65kdz6yduKABiW+TVfzRf2bXYxtcE/59YJCz6YdbgQF6ACSRrwYKYImmh5PbwOewlV3wlQNbAN6SEExjUOO+BU0aCSnxReHABUlK4YFQeJeUT3da8IIkZ6NGoSnFY5KsMoVzMKfECUnqxgPYRArarmUCndHwzIEaQEpg5xVdBXROl8mpAQx5dUgPiHoYAAkg5w3JABR06byGAVgcRGAz5bznj6phBQNRFwyqgdxebH6gshJAesWoFhgYpApAFoG8BIZ/fEhSox5jDjQXmV0Ar5XJfAIrALi3URVs09gHIL4XJCkLC5LH9JWiArABFCSrQjdgkBzRJ0WJeUOSNyQAfJJwUSWUBRlJQ8oGHATACGlBynnzy2kEYLNjrxouigD8BZcgOeVPqh12RtufaCN5wCPVDpvQ9lsIrqndsJtDcWqBCpf4hWN7OdWHBw58FwIaNOU/n1TpMW2DFaD48cmr4185T8NHkpUFX749pQPVdgRKC/DGoQPVeAEKv+WHvY8OOWNTPRp5kHuwSf8wzXtVBKR7YwEH9H3lQUaypUfSATOALyVNu5vZJW31Bnx98nkLfDUWJaz6ixvm+RIQRdl3kmRxxiaDoGnZW4CpPfkaQadlcPim1xOSvETQo7Lv75enVAXJ3xGUlony4KQBBWUM1NiDc6qhyS8RgQs18OCMMtPDaAUIyg0PZkRWDqs+wnKJBTDI1Js6BolegOsKmUxNDBAAKqQyMQmidhegBlLZ+wwKYdv5M/8x1khkb1cgKqP2H+MKyV5vS+whrE8DQDgAlUAoRBX056EElJCjJVACeJBZgNfVp+iCCm4RBWCgKsRxASSA9KgDhDtCiTuMyfHsKXzhC6wNAIjjWb8LKAOA2ctk3FmCOlgKFy8f1N0JJtgsxinYnVAHt4t3gPzZXSCTyCWCQmBT91QE3B5yarSN40dNHYPka4TlDhTUI8zLvl0JSL3vZn6DsCFZOeB2yROEpR68sECQQA++xIGCR2X7DwlEoLRgUrZrqlUg50S1uy43YqDcN6UFBVkhAjWiCV2Q0jgQPdplMKxvBXodcOfAwJYvgdL+1etA1YJJfBcZlQV7sO1i2gHoNiyxtQ5sBsCgWyoxCHiFFd2L5nUTCqMAqGUgsQ9f5kCcCiZgRYkMgMTd5WsB1rTzj0Em14BE4r+QxN1lCEsVur2PoF5Wbg8RJXR4djgvBgauhLywoEZQrt1KKRdVS4CdlJ8qafyP+9KIj/nE/d7kKwH9jgS72e9DV+kvfTWgct4ZyP8Byb8BPG7MaaIIkAQAAAAASUVORK5CYII=";
