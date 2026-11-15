//! The picture drawn from a name. The expected styles are the ones
//! ndekoui's `lib/mesh.ts` gives in Node, for the same names.

use ndekoui_core::mesh::{MeshStyle, mesh_in, mesh_of};

fn style(mesh: &str, key: &'static str, shade: &'static str, rim: &'static str) -> MeshStyle {
    MeshStyle {
        mesh: mesh.to_string(),
        key,
        shade,
        rim,
    }
}

#[test]
fn a_name_gets_the_hue_and_lights_of_ndekoui() {
    let cases = [
        ("", "oklch(0.77 0.125 213)", "60% 13%", "38% 94%", "97% 67%"),
        ("a", "oklch(0.77 0.125 184)", "40% 87%", "62% 6%", "3% 33%"),
        (
            "A",
            "oklch(0.77 0.125 316)",
            "77% 23%",
            "17% 83%",
            "82% 88%",
        ),
        (
            "Lena Fischer",
            "oklch(0.77 0.125 225)",
            "40% 87%",
            "62% 6%",
            "3% 33%",
        ),
        (
            "Maya Chen",
            "oklch(0.77 0.125 195)",
            "60% 13%",
            "38% 94%",
            "97% 67%",
        ),
        (
            "Jonas Weber",
            "oklch(0.77 0.125 285)",
            "23% 23%",
            "83% 83%",
            "88% 18%",
        ),
        (
            "Omar Haddad",
            "oklch(0.77 0.125 39)",
            "77% 23%",
            "17% 83%",
            "82% 88%",
        ),
        (
            "Priya Nair",
            "oklch(0.77 0.125 243)",
            "40% 87%",
            "62% 6%",
            "3% 33%",
        ),
        (
            "Growth",
            "oklch(0.77 0.125 161)",
            "77% 77%",
            "17% 17%",
            "12% 82%",
        ),
        (
            "Platform",
            "oklch(0.77 0.125 305)",
            "77% 23%",
            "17% 83%",
            "82% 88%",
        ),
        (
            "Support",
            "oklch(0.77 0.125 246)",
            "13% 60%",
            "94% 38%",
            "41% 1%",
        ),
        (
            "Billing",
            "oklch(0.77 0.125 339)",
            "23% 23%",
            "83% 83%",
            "88% 18%",
        ),
        (
            "Planner",
            "oklch(0.77 0.125 67)",
            "77% 77%",
            "17% 17%",
            "12% 82%",
        ),
        (
            "Researcher",
            "oklch(0.77 0.125 344)",
            "40% 13%",
            "62% 94%",
            "99% 41%",
        ),
        (
            "Writer",
            "oklch(0.77 0.125 167)",
            "23% 77%",
            "83% 17%",
            "18% 12%",
        ),
        (
            "Tidewell",
            "oklch(0.77 0.125 317)",
            "23% 23%",
            "83% 83%",
            "88% 18%",
        ),
        (
            "Brightmoor Supply",
            "oklch(0.77 0.125 243)",
            "60% 87%",
            "38% 6%",
            "1% 59%",
        ),
        (
            "Mossline",
            "oklch(0.77 0.125 317)",
            "13% 60%",
            "94% 38%",
            "41% 1%",
        ),
        (
            "Harbor",
            "oklch(0.77 0.125 44)",
            "60% 87%",
            "38% 6%",
            "1% 59%",
        ),
        (
            "Calder Freight",
            "oklch(0.77 0.125 214)",
            "23% 23%",
            "83% 83%",
            "88% 18%",
        ),
        (
            "Pinecrest",
            "oklch(0.77 0.125 225)",
            "13% 40%",
            "94% 62%",
            "67% 3%",
        ),
        (
            "Solway Books",
            "oklch(0.77 0.125 187)",
            "40% 87%",
            "62% 6%",
            "3% 33%",
        ),
        (
            "Oatfield",
            "oklch(0.77 0.125 273)",
            "77% 23%",
            "17% 83%",
            "82% 88%",
        ),
        (
            "ndekoui",
            "oklch(0.77 0.125 284)",
            "40% 87%",
            "62% 6%",
            "3% 33%",
        ),
    ];
    for (seed, mesh, key, shade, rim) in cases {
        let expected = style(mesh, key, shade, rim);
        assert_eq!(mesh_of(seed), expected, "{seed}");
    }
}

#[test]
fn a_name_outside_ascii_gets_the_hue_and_lights_of_ndekoui() {
    let cases = [
        (
            "Tomás Ortega",
            "oklch(0.77 0.125 313)",
            "13% 60%",
            "94% 38%",
            "41% 1%",
        ),
        (
            "東京",
            "oklch(0.77 0.125 63)",
            "77% 23%",
            "17% 83%",
            "82% 88%",
        ),
        (
            "🦀 crab",
            "oklch(0.77 0.125 341)",
            "13% 60%",
            "94% 38%",
            "41% 1%",
        ),
        (
            "e\u{301}",
            "oklch(0.77 0.125 189)",
            "13% 60%",
            "94% 38%",
            "41% 1%",
        ),
    ];
    for (seed, mesh, key, shade, rim) in cases {
        let expected = style(mesh, key, shade, rim);
        assert_eq!(mesh_of(seed), expected, "{seed}");
    }
}

#[test]
fn a_colour_keeps_the_lights_of_its_seed() {
    let cases = [
        (
            "var(--series-1)",
            "Planner",
            "77% 77%",
            "17% 17%",
            "12% 82%",
        ),
        (
            "var(--series-2)",
            "Researcher",
            "40% 13%",
            "62% 94%",
            "99% 41%",
        ),
        ("var(--series-3)", "Writer", "23% 77%", "83% 17%", "18% 12%"),
        (
            "var(--primary)",
            "var(--primary)",
            "77% 23%",
            "17% 83%",
            "82% 88%",
        ),
        ("#e5484d", "#e5484d", "23% 23%", "83% 83%", "88% 18%"),
    ];
    for (color, seed, key, shade, rim) in cases {
        let expected = style(color, key, shade, rim);
        assert_eq!(mesh_in(color, seed), expected, "{color} {seed}");
    }
}

#[test]
fn a_style_writes_its_properties_in_the_order_of_ndekoui() {
    let mesh = mesh_in("var(--series-1)", "Planner");
    let expected =
        "--mesh:var(--series-1);--mesh-key:77% 77%;--mesh-shade:17% 17%;--mesh-rim:12% 82%";
    assert_eq!(mesh.css(), expected);
}
