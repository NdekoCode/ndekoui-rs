//! A globe of dots that a person turns, drawn with WebGL as the `cobe`
//! library draws ndekoui's: the same shaders, dot map and buffers, reached
//! by name since the crates bind no WebGL. cobe is MIT licensed, Copyright
//! (c) 2021 Shu Ding.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{
    Array, Float32Array, Function, Object, Reflect, Uint8Array, Uint8ClampedArray,
};
use leptos::web_sys::{
    CssStyleDeclaration, FocusEvent, HtmlCanvasElement, HtmlElement, HtmlImageElement,
    IntersectionObserver, IntersectionObserverEntry, KeyboardEvent, MutationObserver,
    MutationObserverInit, PointerEvent, ResizeObserver,
};
use ndekoui_leptos::globe::{
    ARC_FRAGMENT, ARC_STRIDE, ARC_VERTEX, ARC_VERTICES, DEFAULT_COLORS, DIFFUSE, DOT_MAP,
    FRAME_CAP_MS, GlobeColors, GlobeMotion, MAP_BASE_BRIGHTNESS, MAP_BRIGHTNESS, MAP_SAMPLES,
    MARKER_ELEVATION, MARKER_FRAGMENT, MARKER_STRIDE, MARKER_VERTEX, MAX_PIXEL_RATIO, OPACITY,
    QUAD, Rgb, SCALE, SPHERE_FRAGMENT, SPHERE_VERTEX, arc_floats, arc_strip, colors_of,
    marker_floats, nudge_of, radians_of,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

/// Latitude, then longitude, in degrees.
pub type GlobeLocation = (f64, f64);

#[derive(Clone, Debug, PartialEq)]
pub struct GlobeMarker {
    pub location: GlobeLocation,
    /// `None` takes the globe's `marker_size`.
    pub size: Option<f64>,
    /// Read to screen readers in the globe's hint.
    pub label: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlobeArc {
    pub from: GlobeLocation,
    pub to: GlobeLocation,
}

const DEFAULT_MARKER_SIZE: f64 = 0.05;

/// Seconds of one turn by itself.
const DEFAULT_TURN_DURATION: f64 = 40.0;

/// Degrees the globe leans towards the viewer when it mounts.
const DEFAULT_TILT: f64 = 15.0;

const ROOT_CLASS: &str = "relative aspect-square w-full max-w-[600px]";

const HOST_CLASS: &str = "focus-visible:outline-ring size-full cursor-grab touch-pan-y rounded-full [contain:layout_paint_size] outline-none focus-visible:outline-2 focus-visible:outline-offset-2 active:cursor-grabbing";

const REVEAL_TRANSITION: &str = "opacity 600ms cubic-bezier(0.23, 1, 0.32, 1)";

/// The attributes of the root element a change of theme rewrites.
const THEME_ATTRIBUTES: [&str; 3] = ["class", "style", "data-theme"];

/// cobe's names for the uniforms and attributes of its three programs.
const SPHERE_UNIFORMS: [&str; 10] = ["t", "s", "k", "x", "v", "F", "w", "n", "y", "z"];

const SPHERE_ATTRIBUTES: [&str; 1] = ["a"];

const MARKER_UNIFORMS: [&str; 7] = ["i", "j", "b", "k", "r", "v", "s"];

const MARKER_ATTRIBUTES: [&str; 5] = ["n", "p", "q", "w", "x"];

const ARC_UNIFORMS: [&str; 7] = ["y", "z", "g", "h", "x", "M", "A"];

const ARC_ATTRIBUTES: [&str; 7] = ["k", "l", "m", "v", "w", "N", "O"];

/// An attribute fed once a vertex, and one fed once an instance.
const PER_VERTEX: f64 = 0.0;

const PER_INSTANCE: f64 = 1.0;

fn number(value: f64) -> JsValue {
    JsValue::from_f64(value)
}

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Calls the method `name` of `object`: `undefined` when it has none, or
/// when it throws.
fn call(object: &JsValue, name: &str, arguments: &[JsValue]) -> JsValue {
    let Some(method) = method_of(object, name) else {
        return JsValue::UNDEFINED;
    };
    let list = Array::new();
    for argument in arguments {
        list.push(argument);
    }
    let answer = method.apply(object, &list);
    answer.unwrap_or(JsValue::UNDEFINED)
}

fn property_of(object: &JsValue, name: &str) -> JsValue {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key);
    found.unwrap_or(JsValue::UNDEFINED)
}

fn set_property(object: &JsValue, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

fn rgb_value(color: Rgb) -> JsValue {
    let red = color[0] as f32;
    let green = color[1] as f32;
    let blue = color[2] as f32;
    let channels = Float32Array::from(&[red, green, blue][..]);
    channels.into()
}

/// What cobe asks of the context: see-through, without depth or stencil.
fn context_options() -> JsValue {
    let options = Object::new();
    set_property(&options, "alpha", &JsValue::TRUE);
    set_property(&options, "stencil", &JsValue::FALSE);
    set_property(&options, "antialias", &JsValue::TRUE);
    set_property(&options, "depth", &JsValue::FALSE);
    set_property(&options, "preserveDrawingBuffer", &JsValue::FALSE);
    options.into()
}

/// A WebGL 2 context, or a WebGL 1 one, and which.
fn context_of(canvas: &HtmlCanvasElement) -> Option<(JsValue, bool)> {
    let options = context_options();
    let webgl2 = canvas.get_context_with_context_options("webgl2", &options);
    if let Ok(Some(context)) = webgl2 {
        return Some((context.into(), true));
    }
    let webgl = canvas.get_context_with_context_options("webgl", &options);
    let context = webgl.ok().flatten()?;
    Some((context.into(), false))
}

fn angle_of(context: &JsValue, is_webgl2: bool) -> JsValue {
    if is_webgl2 {
        return JsValue::NULL;
    }
    let name = JsValue::from_str("ANGLE_instanced_arrays");
    call(context, "getExtension", &[name])
}

/// A WebGL context, reached through its methods and constants by name, as
/// the crates bind no WebGL.
#[derive(Clone)]
struct Gl {
    context: JsValue,
    is_webgl2: bool,
    /// `ANGLE_instanced_arrays`, which draws instances on WebGL 1.
    angle: JsValue,
}

impl Gl {
    fn of(canvas: &HtmlCanvasElement) -> Option<Self> {
        let (context, is_webgl2) = context_of(canvas)?;
        let angle = angle_of(&context, is_webgl2);
        Some(Self {
            context,
            is_webgl2,
            angle,
        })
    }

    fn call(&self, name: &str, arguments: &[JsValue]) -> JsValue {
        call(&self.context, name, arguments)
    }

    fn constant(&self, name: &str) -> JsValue {
        property_of(&self.context, name)
    }

    fn set_divisor(&self, location: f64, divisor: f64) {
        let arguments = [number(location), number(divisor)];
        if self.is_webgl2 {
            self.call("vertexAttribDivisor", &arguments);
            return;
        }
        call(&self.angle, "vertexAttribDivisorANGLE", &arguments);
    }

    /// Feeds the attribute at `location` from the bound buffer: `size`
    /// floats, `offset` bytes into each `stride`. One the program lacks is
    /// left alone.
    fn feed(&self, location: f64, size: f64, stride: f64, offset: f64, divisor: f64) {
        if location < 0.0 {
            return;
        }
        let float = self.constant("FLOAT");
        let index = number(location);
        self.call("enableVertexAttribArray", std::slice::from_ref(&index));
        let arguments = [
            index,
            number(size),
            float,
            JsValue::FALSE,
            number(stride),
            number(offset),
        ];
        self.call("vertexAttribPointer", &arguments);
        self.set_divisor(location, divisor);
    }

    /// Draws `count` instances of `vertices` vertices, one by one where
    /// nothing draws instances.
    fn draw_instances(&self, mode: &str, vertices: i32, count: usize) {
        let mode = self.constant(mode);
        let first = number(0.0);
        let vertices = number(f64::from(vertices));
        let instances = number(count as f64);
        let arguments = [mode.clone(), first.clone(), vertices.clone(), instances];
        if self.is_webgl2 {
            self.call("drawArraysInstanced", &arguments);
            return;
        }
        let has_angle = self.angle.is_truthy();
        if has_angle {
            call(&self.angle, "drawArraysInstancedANGLE", &arguments);
            return;
        }
        for _ in 0..count {
            self.call(
                "drawArrays",
                &[mode.clone(), first.clone(), vertices.clone()],
            );
        }
    }

    fn uniform1f(&self, location: &JsValue, value: f64) {
        self.call("uniform1f", &[location.clone(), number(value)]);
    }

    fn uniform2f(&self, location: &JsValue, first: f64, second: f64) {
        let arguments = [location.clone(), number(first), number(second)];
        self.call("uniform2f", &arguments);
    }

    fn uniform3fv(&self, location: &JsValue, color: Rgb) {
        let value = rgb_value(color);
        self.call("uniform3fv", &[location.clone(), value]);
    }

    fn bind_array_buffer(&self, buffer: &JsValue) {
        let target = self.constant("ARRAY_BUFFER");
        self.call("bindBuffer", &[target, buffer.clone()]);
    }

    fn bind_texture(&self, texture: &JsValue) {
        let target = self.constant("TEXTURE_2D");
        self.call("bindTexture", &[target, texture.clone()]);
    }
}

/// Compiles one shader: `None`, deleted, when it does not compile.
fn shader_of(gl: &Gl, kind: &str, source: &str) -> Option<JsValue> {
    let kind = gl.constant(kind);
    let shader = gl.call("createShader", &[kind]);
    if shader.is_null() {
        return None;
    }
    let source = JsValue::from_str(source);
    gl.call("shaderSource", &[shader.clone(), source]);
    gl.call("compileShader", std::slice::from_ref(&shader));
    let status_name = gl.constant("COMPILE_STATUS");
    let status = gl.call("getShaderParameter", &[shader.clone(), status_name]);
    let is_compiled = status.is_truthy();
    if is_compiled {
        return Some(shader);
    }
    gl.call("deleteShader", &[shader]);
    None
}

/// Links a program: `None`, deleted, when it does not link.
fn program_of(gl: &Gl, vertex: &str, fragment: &str) -> Option<JsValue> {
    let vertex_shader = shader_of(gl, "VERTEX_SHADER", vertex)?;
    let fragment_shader = shader_of(gl, "FRAGMENT_SHADER", fragment)?;
    let program = gl.call("createProgram", &[]);
    gl.call("attachShader", &[program.clone(), vertex_shader.clone()]);
    gl.call("attachShader", &[program.clone(), fragment_shader.clone()]);
    gl.call("linkProgram", std::slice::from_ref(&program));
    let status_name = gl.constant("LINK_STATUS");
    let status = gl.call("getProgramParameter", &[program.clone(), status_name]);
    let is_linked = status.is_truthy();
    if !is_linked {
        gl.call("deleteProgram", &[program]);
        return None;
    }
    gl.call("deleteShader", &[vertex_shader]);
    gl.call("deleteShader", &[fragment_shader]);
    Some(program)
}

/// A program, and where its uniforms and attributes are. An attribute the
/// program lacks sits at -1.
struct Pass<const UNIFORMS: usize, const ATTRIBUTES: usize> {
    program: JsValue,
    uniforms: [JsValue; UNIFORMS],
    attributes: [f64; ATTRIBUTES],
}

fn pass_of<const UNIFORMS: usize, const ATTRIBUTES: usize>(
    gl: &Gl,
    shaders: (&str, &str),
    uniform_names: [&str; UNIFORMS],
    attribute_names: [&str; ATTRIBUTES],
) -> Option<Pass<UNIFORMS, ATTRIBUTES>> {
    let (vertex, fragment) = shaders;
    let program = program_of(gl, vertex, fragment)?;
    let uniforms = uniform_names.map(|name| {
        let name = JsValue::from_str(name);
        gl.call("getUniformLocation", &[program.clone(), name])
    });
    let attributes = attribute_names.map(|name| {
        let name = JsValue::from_str(name);
        let location = gl.call("getAttribLocation", &[program.clone(), name]);
        location.as_f64().unwrap_or(-1.0)
    });
    Some(Pass {
        program,
        uniforms,
        attributes,
    })
}

type SpherePass = Pass<10, 1>;

type MarkerPass = Pass<7, 5>;

type ArcPass = Pass<7, 7>;

fn upload(gl: &Gl, buffer: &JsValue, floats: &[f32], usage: &str) {
    let target = gl.constant("ARRAY_BUFFER");
    let usage = gl.constant(usage);
    let data = Float32Array::from(floats);
    gl.bind_array_buffer(buffer);
    gl.call("bufferData", &[target, data.into(), usage]);
}

fn buffer_of(gl: &Gl, floats: &[f32]) -> JsValue {
    let buffer = gl.call("createBuffer", &[]);
    upload(gl, &buffer, floats, "STATIC_DRAW");
    buffer
}

/// The dot map is read texel by texel, never blended between them.
fn set_nearest(gl: &Gl) {
    let target = gl.constant("TEXTURE_2D");
    let nearest = gl.constant("NEAREST");
    let min_filter = gl.constant("TEXTURE_MIN_FILTER");
    let mag_filter = gl.constant("TEXTURE_MAG_FILTER");
    gl.call(
        "texParameteri",
        &[target.clone(), min_filter, nearest.clone()],
    );
    gl.call("texParameteri", &[target, mag_filter, nearest]);
}

/// A texture of one black texel, until the dot map loads: a sea with no
/// land.
fn texture_of(gl: &Gl) -> JsValue {
    let texture = gl.call("createTexture", &[]);
    let target = gl.constant("TEXTURE_2D");
    let rgb = gl.constant("RGB");
    let unsigned_byte = gl.constant("UNSIGNED_BYTE");
    let black = Uint8Array::from(&[0_u8, 0, 0][..]);
    gl.bind_texture(&texture);
    let arguments = [
        target,
        number(0.0),
        rgb.clone(),
        number(1.0),
        number(1.0),
        number(0.0),
        rgb,
        unsigned_byte,
        black.into(),
    ];
    gl.call("texImage2D", &arguments);
    set_nearest(gl);
    texture
}

fn put_dot_map(gl: &Gl, texture: &JsValue, image: &JsValue) {
    let target = gl.constant("TEXTURE_2D");
    let rgb = gl.constant("RGB");
    let unsigned_byte = gl.constant("UNSIGNED_BYTE");
    let unit = gl.constant("TEXTURE0");
    gl.bind_texture(texture);
    let arguments = [
        target.clone(),
        number(0.0),
        rgb.clone(),
        rgb,
        unsigned_byte,
        image.clone(),
    ];
    gl.call("texImage2D", &arguments);
    gl.call("generateMipmap", &[target]);
    set_nearest(gl);
    gl.call("activeTexture", &[unit]);
    gl.bind_texture(texture);
}

/// The dot map, put on the texture once it has loaded.
struct DotMap {
    image: HtmlImageElement,
    _on_load: Closure<dyn FnMut()>,
}

impl DotMap {
    fn load(gl: &Gl, texture: &JsValue) -> Option<Self> {
        let image = HtmlImageElement::new().ok()?;
        let loading = gl.clone();
        let texture = texture.clone();
        let loaded = JsValue::from(image.clone());
        let on_load = Closure::<dyn FnMut()>::new(move || put_dot_map(&loading, &texture, &loaded));
        image.set_onload(Some(on_load.as_ref().unchecked_ref()));
        image.set_src(DOT_MAP);
        Some(Self {
            image,
            _on_load: on_load,
        })
    }
}

impl Drop for DotMap {
    fn drop(&mut self) {
        self.image.set_onload(None);
    }
}

fn size_canvas(canvas: &HtmlCanvasElement, side: f64, pixel_ratio: f64) {
    let pixels = side * pixel_ratio;
    let whole_pixels = pixels as u32;
    canvas.set_width(whole_pixels);
    canvas.set_height(whole_pixels);
}

/// cobe's renderer, cut to what the globe asks of it: its markers and arcs
/// take the globe's colours, and it has no offset or scale of its own.
struct Renderer {
    gl: Gl,
    canvas: HtmlCanvasElement,
    pixel_ratio: f64,
    sphere: SpherePass,
    marker_pass: Option<MarkerPass>,
    arc_pass: Option<ArcPass>,
    quad: JsValue,
    strip: JsValue,
    marker_buffer: JsValue,
    arc_buffer: JsValue,
    texture: JsValue,
    marker_count: usize,
    arc_count: usize,
    colors: GlobeColors,
    _dot_map: Option<DotMap>,
}

impl Renderer {
    /// `None` when the canvas has no WebGL, or the sphere does not compile:
    /// the globe then turns and draws nothing, as cobe does.
    fn new(
        canvas: HtmlCanvasElement,
        side: f64,
        pixel_ratio: f64,
        colors: GlobeColors,
    ) -> Option<Self> {
        let gl = Gl::of(&canvas)?;
        size_canvas(&canvas, side, pixel_ratio);
        let sphere_shaders = (SPHERE_VERTEX, SPHERE_FRAGMENT);
        let marker_shaders = (MARKER_VERTEX, MARKER_FRAGMENT);
        let arc_shaders = (ARC_VERTEX, ARC_FRAGMENT);
        let sphere = pass_of(&gl, sphere_shaders, SPHERE_UNIFORMS, SPHERE_ATTRIBUTES)?;
        let marker_pass = pass_of(&gl, marker_shaders, MARKER_UNIFORMS, MARKER_ATTRIBUTES);
        let arc_pass = pass_of(&gl, arc_shaders, ARC_UNIFORMS, ARC_ATTRIBUTES);
        let quad = buffer_of(&gl, &QUAD);
        let strip_floats = arc_strip();
        let strip = buffer_of(&gl, &strip_floats);
        let marker_buffer = gl.call("createBuffer", &[]);
        let arc_buffer = gl.call("createBuffer", &[]);
        let texture = texture_of(&gl);
        let dot_map = DotMap::load(&gl, &texture);
        Some(Self {
            gl,
            canvas,
            pixel_ratio,
            sphere,
            marker_pass,
            arc_pass,
            quad,
            strip,
            marker_buffer,
            arc_buffer,
            texture,
            marker_count: 0,
            arc_count: 0,
            colors,
            _dot_map: dot_map,
        })
    }

    fn set_markers(&mut self, markers: &[(GlobeLocation, f64)]) {
        let floats = marker_floats(markers);
        upload(&self.gl, &self.marker_buffer, &floats, "DYNAMIC_DRAW");
        self.marker_count = markers.len();
    }

    fn set_arcs(&mut self, arcs: &[(GlobeLocation, GlobeLocation)]) {
        let floats = arc_floats(arcs);
        upload(&self.gl, &self.arc_buffer, &floats, "DYNAMIC_DRAW");
        self.arc_count = arcs.len();
    }

    fn resize(&self, side: f64) {
        size_canvas(&self.canvas, side, self.pixel_ratio);
    }

    fn draw(&self, phi: f64, theta: f64) {
        let gl = &self.gl;
        let width = f64::from(self.canvas.width());
        let height = f64::from(self.canvas.height());
        let zero = number(0.0);
        let viewport = [zero.clone(), zero.clone(), number(width), number(height)];
        gl.call("viewport", &viewport);
        let clear_color = [zero.clone(), zero.clone(), zero.clone(), zero];
        gl.call("clearColor", &clear_color);
        let color_bit = gl.constant("COLOR_BUFFER_BIT");
        gl.call("clear", &[color_bit]);
        let blend = gl.constant("BLEND");
        gl.call("enable", &[blend]);
        let source_alpha = gl.constant("SRC_ALPHA");
        let rest_alpha = gl.constant("ONE_MINUS_SRC_ALPHA");
        gl.call("blendFunc", &[source_alpha, rest_alpha]);
        self.draw_sphere(phi, theta, width, height);
        self.draw_arcs(phi, theta, width, height);
        self.draw_markers(phi, theta, width, height);
    }

    fn draw_sphere(&self, phi: f64, theta: f64, width: f64, height: f64) {
        let gl = &self.gl;
        let [
            size,
            angles,
            samples,
            scale,
            offset,
            base,
            glow,
            lighting,
            base_brightness,
            map,
        ] = &self.sphere.uniforms;
        let [position] = self.sphere.attributes;
        gl.call("useProgram", std::slice::from_ref(&self.sphere.program));
        gl.bind_array_buffer(&self.quad);
        gl.feed(position, 2.0, 0.0, 0.0, PER_VERTEX);
        gl.uniform2f(size, width, height);
        gl.uniform2f(angles, phi, theta);
        gl.uniform1f(samples, MAP_SAMPLES);
        gl.uniform1f(scale, SCALE);
        gl.uniform2f(offset, 0.0, 0.0);
        gl.uniform3fv(base, self.colors.base);
        gl.uniform3fv(glow, self.colors.glow);
        let light = [
            lighting.clone(),
            number(MAP_BRIGHTNESS),
            number(DIFFUSE),
            number(self.colors.dark),
            number(OPACITY),
        ];
        gl.call("uniform4f", &light);
        gl.uniform1f(base_brightness, MAP_BASE_BRIGHTNESS);
        gl.call("uniform1i", &[map.clone(), number(0.0)]);
        let unit = gl.constant("TEXTURE0");
        gl.call("activeTexture", &[unit]);
        gl.bind_texture(&self.texture);
        let triangles = gl.constant("TRIANGLES");
        gl.call("drawArrays", &[triangles, number(0.0), number(6.0)]);
    }

    fn draw_arcs(&self, phi: f64, theta: f64, width: f64, height: f64) {
        let Some(pass) = &self.arc_pass else {
            return;
        };
        if self.arc_count == 0 {
            return;
        }
        let gl = &self.gl;
        let [phi_at, theta_at, size, scale, offset, color, elevation] = &pass.uniforms;
        let [strip, from, to, arc_height, arc_width, own_color, has_color] = pass.attributes;
        let stride = f64::from(ARC_STRIDE);
        gl.call("useProgram", std::slice::from_ref(&pass.program));
        gl.bind_array_buffer(&self.strip);
        gl.feed(strip, 2.0, 0.0, 0.0, PER_VERTEX);
        gl.bind_array_buffer(&self.arc_buffer);
        gl.feed(from, 3.0, stride, 0.0, PER_INSTANCE);
        gl.feed(to, 3.0, stride, 12.0, PER_INSTANCE);
        gl.feed(arc_height, 1.0, stride, 24.0, PER_INSTANCE);
        gl.feed(arc_width, 1.0, stride, 28.0, PER_INSTANCE);
        gl.feed(own_color, 3.0, stride, 32.0, PER_INSTANCE);
        gl.feed(has_color, 1.0, stride, 44.0, PER_INSTANCE);
        gl.uniform1f(phi_at, phi);
        gl.uniform1f(theta_at, theta);
        gl.uniform2f(size, width, height);
        gl.uniform1f(scale, SCALE);
        gl.uniform2f(offset, 0.0, 0.0);
        gl.uniform3fv(color, self.colors.arc);
        gl.uniform1f(elevation, MARKER_ELEVATION);
        gl.draw_instances("TRIANGLE_STRIP", ARC_VERTICES, self.arc_count);
    }

    fn draw_markers(&self, phi: f64, theta: f64, width: f64, height: f64) {
        let Some(pass) = &self.marker_pass else {
            return;
        };
        if self.marker_count == 0 {
            return;
        }
        let gl = &self.gl;
        let [phi_at, theta_at, size, scale, offset, color, elevation] = &pass.uniforms;
        let [corner, place, radius, own_color, has_color] = pass.attributes;
        let stride = f64::from(MARKER_STRIDE);
        gl.call("useProgram", std::slice::from_ref(&pass.program));
        gl.bind_array_buffer(&self.quad);
        gl.feed(corner, 2.0, 0.0, 0.0, PER_VERTEX);
        gl.bind_array_buffer(&self.marker_buffer);
        gl.feed(place, 3.0, stride, 0.0, PER_INSTANCE);
        gl.feed(radius, 1.0, stride, 12.0, PER_INSTANCE);
        gl.feed(own_color, 3.0, stride, 16.0, PER_INSTANCE);
        gl.feed(has_color, 1.0, stride, 28.0, PER_INSTANCE);
        gl.uniform1f(phi_at, phi);
        gl.uniform1f(theta_at, theta);
        gl.uniform2f(size, width, height);
        gl.uniform1f(scale, SCALE);
        gl.uniform2f(offset, 0.0, 0.0);
        gl.uniform3fv(color, self.colors.marker);
        gl.uniform1f(elevation, MARKER_ELEVATION);
        gl.draw_instances("TRIANGLES", 6, self.marker_count);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let gl = &self.gl;
        gl.call("deleteBuffer", std::slice::from_ref(&self.quad));
        gl.call("deleteBuffer", std::slice::from_ref(&self.strip));
        gl.call("deleteBuffer", std::slice::from_ref(&self.marker_buffer));
        gl.call("deleteBuffer", std::slice::from_ref(&self.arc_buffer));
        gl.call("deleteProgram", std::slice::from_ref(&self.sphere.program));
        if let Some(pass) = &self.marker_pass {
            gl.call("deleteProgram", std::slice::from_ref(&pass.program));
        }
        if let Some(pass) = &self.arc_pass {
            gl.call("deleteProgram", std::slice::from_ref(&pass.program));
        }
    }
}

/// The page's clock in milliseconds, as `performance.now()` reads it: the
/// clock of animation frames.
fn clock_now() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn pixel_ratio_of() -> f64 {
    let screen_ratio = window().device_pixel_ratio();
    let is_known = screen_ratio > 0.0;
    if !is_known {
        return 1.0;
    }
    screen_ratio.min(MAX_PIXEL_RATIO)
}

fn side_of(host: &HtmlElement) -> f64 {
    let width = f64::from(host.client_width());
    width.max(1.0)
}

/// A 1 by 1 canvas that turns any CSS colour into its RGB bytes.
fn color_probe() -> Option<JsValue> {
    let element = document().create_element("canvas").ok()?;
    let canvas: HtmlCanvasElement = element.unchecked_into();
    canvas.set_width(1);
    canvas.set_height(1);
    let options = Object::new();
    set_property(&options, "willReadFrequently", &JsValue::TRUE);
    let context = canvas.get_context_with_context_options("2d", &options);
    let context = context.ok().flatten()?;
    Some(context.into())
}

fn channel_of(bytes: &[u8], index: usize) -> f64 {
    let byte = bytes.get(index).copied().unwrap_or(0);
    f64::from(byte) / 255.0
}

/// A colour the probe cannot read stays black.
fn rgb_of_color(color: &str, probe: &JsValue) -> Rgb {
    let corner = [number(0.0), number(0.0), number(1.0), number(1.0)];
    call(probe, "clearRect", &corner);
    set_property(probe, "fillStyle", &JsValue::from_str("#000"));
    set_property(probe, "fillStyle", &JsValue::from_str(color));
    call(probe, "fillRect", &corner);
    let image = call(probe, "getImageData", &corner);
    let data = property_of(&image, "data");
    let Ok(data) = data.dyn_into::<Uint8ClampedArray>() else {
        return [0.0; 3];
    };
    let bytes = data.to_vec();
    let red = channel_of(&bytes, 0);
    let green = channel_of(&bytes, 1);
    let blue = channel_of(&bytes, 2);
    [red, green, blue]
}

fn token_rgb_of(styles: &CssStyleDeclaration, token: &str, probe: &JsValue) -> Rgb {
    let value = styles.get_property_value(token).unwrap_or_default();
    let color = value.trim();
    rgb_of_color(color, probe)
}

/// cobe takes colours as RGB from 0 to 1, so the theme's tokens are read
/// and turned on every change of theme.
fn theme_colors_of(host: &HtmlElement) -> Option<GlobeColors> {
    let probe = color_probe()?;
    let styles = window().get_computed_style(host).ok().flatten()?;
    let background = token_rgb_of(&styles, "--background", &probe);
    let foreground = token_rgb_of(&styles, "--foreground", &probe);
    let card = token_rgb_of(&styles, "--card", &probe);
    let primary = token_rgb_of(&styles, "--primary", &probe);
    let colors = colors_of(background, foreground, card, primary);
    Some(colors)
}

/// What the props hand the globe.
struct Settings {
    markers: Vec<GlobeMarker>,
    arcs: Vec<GlobeArc>,
    marker_size: f64,
    auto_rotate: bool,
    turn_duration: f64,
    reduced_motion: bool,
}

/// A marker as the renderer takes it: where, and how big.
fn marker_entry_of(marker: &GlobeMarker, marker_size: f64) -> (GlobeLocation, f64) {
    let size = marker.size.unwrap_or(marker_size);
    (marker.location, size)
}

fn arc_entry_of(arc: &GlobeArc) -> (GlobeLocation, GlobeLocation) {
    (arc.from, arc.to)
}

/// How the globe turns between frames.
struct Turning {
    motion: GlobeMotion,
    frame: Option<AnimationFrameRequestHandle>,
    last_frame_at: f64,
    is_revealed: bool,
    is_visible: bool,
}

/// React's controller: it turns the globe and draws it, and asks for frames
/// only while it moves and shows.
struct Controller {
    host: HtmlElement,
    canvas: HtmlCanvasElement,
    renderer: RefCell<Option<Renderer>>,
    turning: RefCell<Turning>,
}

fn draw(controller: &Controller) {
    let turning = controller.turning.borrow();
    let phi = turning.motion.phi();
    let theta = turning.motion.theta();
    drop(turning);
    let renderer = controller.renderer.borrow();
    if let Some(renderer) = renderer.as_ref() {
        renderer.draw(phi, theta);
    }
}

fn reveal(controller: &Controller) {
    let canvas: &HtmlElement = controller.canvas.unchecked_ref();
    let style = canvas.style();
    let _ = style.set_property("opacity", "1");
}

fn request_frame(controller: &Rc<Controller>) {
    let ticking: Weak<Controller> = Rc::downgrade(controller);
    let requested = request_animation_frame_with_handle(move || {
        let Some(controller) = ticking.upgrade() else {
            return;
        };
        render(&controller);
    });
    controller.turning.borrow_mut().frame = requested.ok();
}

fn render(controller: &Rc<Controller>) {
    let now = clock_now();
    let mut turning = controller.turning.borrow_mut();
    turning.frame = None;
    let since_last_frame = now - turning.last_frame_at;
    let positive_gap = since_last_frame.max(0.0);
    let elapsed = positive_gap.min(FRAME_CAP_MS);
    turning.last_frame_at = now;
    let is_warm = turning.motion.advance(elapsed);
    let should_reveal = is_warm && !turning.is_revealed;
    if should_reveal {
        turning.is_revealed = true;
    }
    let is_moving = turning.motion.should_keep_rendering();
    let should_keep_rendering = turning.is_visible && is_moving;
    drop(turning);
    draw(controller);
    if should_reveal {
        reveal(controller);
    }
    if should_keep_rendering {
        request_frame(controller);
    }
}

fn schedule(controller: &Rc<Controller>) {
    let turning = controller.turning.borrow();
    let is_frame_coming = turning.frame.is_some();
    let is_hidden = !turning.is_visible;
    drop(turning);
    if is_frame_coming || is_hidden {
        return;
    }
    controller.turning.borrow_mut().last_frame_at = clock_now();
    request_frame(controller);
}

fn cancel_frame(controller: &Controller) {
    let frame = controller.turning.borrow_mut().frame.take();
    if let Some(frame) = frame {
        frame.cancel();
    }
}

fn apply_theme(controller: &Rc<Controller>) {
    let Some(colors) = theme_colors_of(&controller.host) else {
        return;
    };
    let mut renderer = controller.renderer.borrow_mut();
    if let Some(renderer) = renderer.as_mut() {
        renderer.colors = colors;
    }
    drop(renderer);
    draw(controller);
    schedule(controller);
}

fn resize(controller: &Rc<Controller>) {
    let side = side_of(&controller.host);
    let renderer = controller.renderer.borrow();
    if let Some(renderer) = renderer.as_ref() {
        renderer.resize(side);
    }
    drop(renderer);
    draw(controller);
    schedule(controller);
}

fn first_is_intersecting(entries: &Array) -> bool {
    let first = entries.get(0);
    let Ok(entry) = first.dyn_into::<IntersectionObserverEntry>() else {
        return false;
    };
    entry.is_intersecting()
}

fn follow_visibility(controller: &Rc<Controller>, entries: &Array) {
    let is_visible = first_is_intersecting(entries);
    controller.turning.borrow_mut().is_visible = is_visible;
    if is_visible {
        schedule(controller);
        return;
    }
    cancel_frame(controller);
}

fn configure(controller: &Rc<Controller>, settings: &Settings) {
    let marker_size = settings.marker_size;
    let markers: Vec<(GlobeLocation, f64)> = settings
        .markers
        .iter()
        .map(|marker| marker_entry_of(marker, marker_size))
        .collect();
    let arcs: Vec<(GlobeLocation, GlobeLocation)> =
        settings.arcs.iter().map(arc_entry_of).collect();
    let mut renderer = controller.renderer.borrow_mut();
    if let Some(renderer) = renderer.as_mut() {
        renderer.set_markers(&markers);
        renderer.set_arcs(&arcs);
    }
    drop(renderer);
    draw(controller);
    let mut turning = controller.turning.borrow_mut();
    turning.motion.configure(
        settings.auto_rotate,
        settings.turn_duration,
        settings.reduced_motion,
    );
    drop(turning);
    schedule(controller);
}

fn focus(controller: &Rc<Controller>, location: Option<GlobeLocation>) {
    controller.turning.borrow_mut().motion.focus(location);
    schedule(controller);
}

fn nudge(controller: &Rc<Controller>, turn: (f64, f64)) {
    let (delta_phi, delta_theta) = turn;
    controller
        .turning
        .borrow_mut()
        .motion
        .nudge(delta_phi, delta_theta);
    schedule(controller);
}

fn grab(controller: &Controller, event: &PointerEvent) {
    let pointer_id = event.pointer_id();
    let x = f64::from(event.client_x());
    let y = f64::from(event.client_y());
    let time = event.time_stamp();
    let mut turning = controller.turning.borrow_mut();
    let has_grabbed = turning.motion.grab(pointer_id, x, y, time);
    drop(turning);
    if has_grabbed {
        let _ = controller.host.set_pointer_capture(pointer_id);
    }
}

fn drag(controller: &Controller, event: &PointerEvent) {
    let pointer_id = event.pointer_id();
    let x = f64::from(event.client_x());
    let y = f64::from(event.client_y());
    let time = event.time_stamp();
    let width = side_of(&controller.host);
    let mut turning = controller.turning.borrow_mut();
    let has_turned = turning.motion.drag(pointer_id, x, y, time, width);
    drop(turning);
    if has_turned {
        draw(controller);
    }
}

fn release(controller: &Rc<Controller>, event: &PointerEvent) {
    let pointer_id = event.pointer_id();
    let time = event.time_stamp();
    let mut turning = controller.turning.borrow_mut();
    let has_released = turning.motion.release(pointer_id, time);
    drop(turning);
    if has_released {
        schedule(controller);
    }
}

fn hold(controller: &Rc<Controller>, is_held: bool) {
    controller.turning.borrow_mut().motion.hold(is_held);
    schedule(controller);
}

type EntriesCallback = Closure<dyn FnMut(Array)>;

/// One globe on its host, and the observers that follow its host. Dropping
/// it ends everything it runs and takes its canvas away.
struct GlobeWatch {
    controller: Rc<Controller>,
    visibility: IntersectionObserver,
    size: ResizeObserver,
    theme: MutationObserver,
    _on_visibility: EntriesCallback,
    _on_resize: EntriesCallback,
    _on_theme: Closure<dyn FnMut()>,
}

impl Drop for GlobeWatch {
    fn drop(&mut self) {
        cancel_frame(&self.controller);
        self.visibility.disconnect();
        self.size.disconnect();
        self.theme.disconnect();
        let renderer = self.controller.renderer.borrow_mut().take();
        drop(renderer);
        self.controller.canvas.remove();
    }
}

fn canvas_of(host: &HtmlElement) -> Option<HtmlCanvasElement> {
    let element = document().create_element("canvas").ok()?;
    let canvas: HtmlCanvasElement = element.unchecked_into();
    let styled: &HtmlElement = canvas.unchecked_ref();
    let style = styled.style();
    let _ = style.set_property("width", "100%");
    let _ = style.set_property("height", "100%");
    let _ = style.set_property("opacity", "0");
    let _ = style.set_property("transition", REVEAL_TRANSITION);
    host.append_child(&canvas).ok()?;
    Some(canvas)
}

fn theme_watch_options() -> MutationObserverInit {
    let filter = Array::new();
    for name in THEME_ATTRIBUTES {
        let attribute = JsValue::from_str(name);
        filter.push(&attribute);
    }
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    options.set_attribute_filter(&filter);
    options
}

/// Puts a globe in `host`, tilted by `tilt` radians, and follows the host's
/// visibility, size and theme.
fn mount_globe(host: HtmlElement, tilt: f64) -> Option<GlobeWatch> {
    let canvas = canvas_of(&host)?;
    let side = side_of(&host);
    let pixel_ratio = pixel_ratio_of();
    let theme_colors = theme_colors_of(&host);
    let colors = theme_colors.unwrap_or(DEFAULT_COLORS);
    let renderer = Renderer::new(canvas.clone(), side, pixel_ratio, colors);
    let turning = Turning {
        motion: GlobeMotion::new(tilt),
        frame: None,
        last_frame_at: 0.0,
        is_revealed: false,
        is_visible: true,
    };
    let controller = Controller {
        host,
        canvas,
        renderer: RefCell::new(renderer),
        turning: RefCell::new(turning),
    };
    let controller = Rc::new(controller);
    draw(&controller);
    let watched: Weak<Controller> = Rc::downgrade(&controller);
    let on_visibility = EntriesCallback::new(move |entries: Array| {
        let Some(controller) = watched.upgrade() else {
            return;
        };
        follow_visibility(&controller, &entries);
    });
    let visibility = IntersectionObserver::new(on_visibility.as_ref().unchecked_ref()).ok()?;
    visibility.observe(&controller.host);
    let measured: Weak<Controller> = Rc::downgrade(&controller);
    let on_resize = EntriesCallback::new(move |_entries: Array| {
        let Some(controller) = measured.upgrade() else {
            return;
        };
        resize(&controller);
    });
    let size = ResizeObserver::new(on_resize.as_ref().unchecked_ref()).ok()?;
    size.observe(&controller.host);
    let themed: Weak<Controller> = Rc::downgrade(&controller);
    let on_theme = Closure::<dyn FnMut()>::new(move || {
        let Some(controller) = themed.upgrade() else {
            return;
        };
        apply_theme(&controller);
    });
    let theme = MutationObserver::new(on_theme.as_ref().unchecked_ref()).ok()?;
    let root = document().document_element()?;
    let options = theme_watch_options();
    let _ = theme.observe_with_options(&root, &options);
    schedule(&controller);
    Some(GlobeWatch {
        controller,
        visibility,
        size,
        theme,
        _on_visibility: on_visibility,
        _on_resize: on_resize,
        _on_theme: on_theme,
    })
}

type StoredWatch = StoredValue<Option<GlobeWatch>, LocalStorage>;

/// Runs `act` on the globe, once it is mounted.
fn with_controller(watch: StoredWatch, act: impl FnOnce(&Rc<Controller>)) {
    let _ = watch.try_with_value(|mounted| {
        if let Some(mounted) = mounted {
            act(&mounted.controller);
        }
    });
}

fn labels_of(markers: &[GlobeMarker]) -> Vec<String> {
    markers
        .iter()
        .filter_map(|marker| marker.label.clone())
        .filter(|label| !label.is_empty())
        .collect()
}

/// A globe of dots a person turns with the pointer or the arrow keys. It
/// turns to `focus` and holds it there, draws `markers` and `arcs` in the
/// theme's primary colour, and turns by itself when nothing holds it and
/// `auto_rotate` lets it. Under reduced motion it jumps where it turns. The
/// canvas is put in on the page, so the server draws its frame and its
/// hint: what to do with it, and the labels of its markers.
#[component]
pub fn Globe(
    #[prop(into, optional)] markers: Signal<Vec<GlobeMarker>>,
    #[prop(into, optional)] arcs: Signal<Vec<GlobeArc>>,
    #[prop(into, optional)] focus: Signal<Option<GlobeLocation>>,
    #[prop(into, default = Signal::stored(true))] auto_rotate: Signal<bool>,
    /// Seconds of one turn by itself.
    #[prop(into, default = Signal::stored(DEFAULT_TURN_DURATION))]
    turn_duration: Signal<f64>,
    /// Degrees the globe leans towards the viewer, read once, when it mounts.
    #[prop(default = DEFAULT_TILT)]
    tilt: f64,
    #[prop(into, default = Signal::stored(DEFAULT_MARKER_SIZE))] marker_size: Signal<f64>,
    #[prop(into, default = "Globe".into())] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let host = NodeRef::<Div>::new();
    let watch: StoredWatch = StoredValue::new_local(None);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let hint_id = use_id();
    let starting_tilt = radians_of(tilt);
    let settings_untracked = move || Settings {
        markers: markers.get_untracked(),
        arcs: arcs.get_untracked(),
        marker_size: marker_size.get_untracked(),
        auto_rotate: auto_rotate.get_untracked(),
        turn_duration: turn_duration.get_untracked(),
        reduced_motion: prefers_reduced_motion.get_untracked(),
    };
    // Effects run after mount, and never on the server. The globe takes
    // its settings and its focus as it mounts, whatever order the effects
    // below run in.
    Effect::new(move |_| {
        let Some(loaded) = host.get() else {
            return;
        };
        let element: &HtmlElement = loaded.unchecked_ref();
        let mounted = mount_globe(element.clone(), starting_tilt);
        watch.set_value(mounted);
        let settings = settings_untracked();
        let location = focus.get_untracked();
        with_controller(watch, |controller| configure(controller, &settings));
        with_controller(watch, |controller| self::focus(controller, location));
    });
    Effect::new(move |_| {
        let settings = Settings {
            markers: markers.get(),
            arcs: arcs.get(),
            marker_size: marker_size.get(),
            auto_rotate: auto_rotate.get(),
            turn_duration: turn_duration.get(),
            reduced_motion: prefers_reduced_motion.get(),
        };
        with_controller(watch, |controller| configure(controller, &settings));
    });
    // As React's effect, the globe turns only when the place changes.
    Effect::new(move |previous: Option<Option<GlobeLocation>>| {
        let location = focus.get();
        let is_same = previous == Some(location);
        if !is_same {
            with_controller(watch, |controller| self::focus(controller, location));
        }
        location
    });
    on_cleanup(move || {
        let ended = watch.try_update_value(Option::take);
        drop(ended);
    });
    let grab_globe = move |event: PointerEvent| {
        let is_main_button = event.button() == 0;
        if !is_main_button {
            return;
        }
        with_controller(watch, |controller| grab(controller, &event));
    };
    let drag_globe = move |event: PointerEvent| {
        with_controller(watch, |controller| drag(controller, &event));
    };
    let release_globe = move |event: PointerEvent| {
        with_controller(watch, |controller| release(controller, &event));
    };
    let hold_for_keyboard = move |_: FocusEvent| {
        let Some(loaded) = host.get_untracked() else {
            return;
        };
        let matched = loaded.matches(":focus-visible");
        let is_keyboard_focus = matched.unwrap_or(false);
        with_controller(watch, |controller| hold(controller, is_keyboard_focus));
    };
    let let_go = move |_: FocusEvent| {
        with_controller(watch, |controller| hold(controller, false));
    };
    let turn_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let Some(turn) = nudge_of(&key) else {
            return;
        };
        event.prevent_default();
        with_controller(watch, |controller| nudge(controller, turn));
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let described_by = hint_id.clone();
    let marker_labels = move || {
        let labels = markers.with(|current| labels_of(current));
        let has_labels = !labels.is_empty();
        has_labels.then(|| {
            let items = labels
                .into_iter()
                .map(|marker_label| view! { <li>{marker_label}</li> })
                .collect_view();
            view! { <ul>{items}</ul> }
        })
    };

    view! {
        <div class=root_class>
            <div
                node_ref=host
                role="group"
                aria-roledescription="globe"
                aria-label=move || label.get()
                aria-describedby=described_by
                tabindex="0"
                on:pointerdown=grab_globe
                on:pointermove=drag_globe
                on:pointerup=release_globe
                on:pointercancel=release_globe
                on:keydown=turn_with_keys
                on:focusin=hold_for_keyboard
                on:focusout=let_go
                class=HOST_CLASS
            ></div>
            <div id=hint_id class="sr-only">
                <p>"Drag the globe or use the arrow keys to turn it."</p>
                {marker_labels}
            </div>
        </div>
    }
}
