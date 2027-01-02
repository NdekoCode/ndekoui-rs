"""Writes runtime/src/theme/presets.rs from registry/theme/*.css.

Run it from anywhere after a change to those files: python3 gpui/tools/theme.py
"""

import colorsys
import pathlib
import re
import subprocess

REPOSITORY = pathlib.Path(__file__).resolve().parents[2]
STYLES = REPOSITORY / "registry" / "theme"
OUTPUT = REPOSITORY / "gpui" / "runtime" / "src" / "theme" / "presets.rs"
BASE = "ndeko.css"
DEFAULT = "rust"
NOT_COLOURS = {"radius", "hairline"}

BLOCK = re.compile(r"^(:root|\.dark) \{\n(.*?)^\}", re.S | re.M)
VARIABLE = re.compile(r"^  --([a-z0-9-]+): ([^;]+);", re.M)
HSL = re.compile(r"hsl\(([\d.]+) ([\d.]+)% ([\d.]+)%\)")
HEX = re.compile(r"#([0-9a-f]{6})")


def blocks_of(name):
    """The variables of a file: those of `:root`, then those of `.dark`."""
    text = (STYLES / name).read_text()
    found = {":root": {}, ".dark": {}}
    for selector, body in BLOCK.findall(text):
        found[selector].update(VARIABLE.findall(body))
    return found[":root"], found[".dark"]


def hsl_of(value):
    match = HSL.fullmatch(value)
    if match:
        hue, saturation, lightness = map(float, match.groups())
        return hue, saturation, lightness
    match = HEX.fullmatch(value)
    if not match:
        raise SystemExit(f"unknown colour: {value}")
    red, green, blue = bytes.fromhex(match.group(1))
    hue, lightness, saturation = colorsys.rgb_to_hls(red / 255, green / 255, blue / 255)
    return round(hue * 360, 3), round(saturation * 100, 3), round(lightness * 100, 3)


def rust_number(value):
    return repr(float(value))


def rust_theme(name, is_dark, colours):
    lines = [
        "    Theme {",
        f'        name: "{name}",',
        f"        is_dark: {str(is_dark).lower()},",
        "        ..SHAPE",
        "    }",
    ]
    fields = []
    for variable, value in colours.items():
        field = variable.replace("-", "_")
        numbers = ", ".join(rust_number(part) for part in hsl_of(value))
        fields.append(f"        {field}: hsl({numbers}),")
    return "\n".join(lines[:3] + fields + lines[3:])


def main():
    base_light, base_dark = blocks_of(BASE)
    presets = sorted(path.stem.removeprefix("theme-") for path in STYLES.glob("theme-*.css"))
    presets.remove(DEFAULT)
    presets.insert(0, DEFAULT)
    pairs = []
    for name in presets:
        light, dark = blocks_of(f"theme-{name}.css")
        # Both selectors have the same weight: on a dark page the later file wins, `:root` included.
        in_light = {**base_light, **light}
        in_dark = {**base_light, **base_dark, **light, **dark}
        colours = [key for key in base_light if key not in NOT_COLOURS]
        unknown = (light.keys() | dark.keys()) - set(colours)
        if unknown:
            raise SystemExit(f"{name} sets variables ndeko.css has not: {unknown}")
        pairs.append((name, {key: in_light[key] for key in colours}, {key: in_dark[key] for key in colours}))

    fields = [key.replace("-", "_") for key in pairs[0][1]]
    output = ["//! Written by gpui/tools/theme.py from registry/theme. Do not edit.", ""]
    output += ["use gpui::{Hsla, Pixels, px};", "", "use super::hsl;", ""]
    output += ["/// Every variable of ndeko.css, by its name in snake case."]
    output += ["#[derive(Clone, Copy, Debug, PartialEq)]", "pub struct Theme {"]
    output += ["    pub name: &'static str,", "    pub is_dark: bool,", "    pub hairline: Pixels,"]
    output += [f"    pub {name}: Pixels," for name in ("radius", "radius_sm", "radius_md", "radius_lg", "radius_xl", "radius_2xl")]
    output += [f"    pub {field}: Hsla," for field in fields]
    output += ["}", "", "const SHAPE: Theme = Theme {", '    name: "",', "    is_dark: false,"]
    radius = float(base_light["radius"].removesuffix("rem")) * 16
    output += ["    hairline: px(0.5),", f"    radius: px({radius}),"]
    steps = {"sm": -4, "md": -2, "lg": 0, "xl": 4, "2xl": 8}
    output += [f"    radius_{step}: px({radius + change})," for step, change in steps.items()]
    output += [f"    {field}: hsl(0.0, 0.0, 0.0)," for field in fields]
    output += ["};", "", "/// The light and the dark side of each preset, the default one first."]
    output += [f"pub(super) const PRESETS: [(Theme, Theme); {len(pairs)}] = ["]
    for name, light, dark in pairs:
        output += ["    ("]
        output += [rust_theme(name, False, light) + ","]
        output += [rust_theme(name, True, dark) + ","]
        output += ["    ),"]
    output += ["];", ""]
    OUTPUT.parent.mkdir(exist_ok=True)
    OUTPUT.write_text("\n".join(output))
    subprocess.run(["rustfmt", "--edition", "2024", str(OUTPUT)], check=True)


main()
