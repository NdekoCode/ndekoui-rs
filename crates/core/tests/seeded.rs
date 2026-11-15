//! The values drawn from a text. The expected numbers are the ones
//! ndekoui's `lib/seeded.ts` gives in Node, for the same texts.

use ndekoui_core::seeded::{hash_of, picked_from};

const ITEMS: [char; 7] = ['a', 'b', 'c', 'd', 'e', 'f', 'g'];

#[test]
fn a_text_hashes_as_in_ndekoui() {
    let cases = [
        ("", 2_166_136_261),
        ("a", 3_826_002_220),
        ("A", 3_289_118_412),
        ("Lena Fischer", 186_634_389),
        ("Maya Chen", 3_122_486_775),
        ("Jonas Weber", 394_543_433),
        ("Omar Haddad", 1_199_691_608),
        ("Priya Nair", 2_716_143_766),
        ("Growth", 2_948_085_190),
        ("Platform", 2_079_518_418),
        ("Support", 1_810_297_992),
        ("Billing", 1_868_077_180),
        ("Planner", 3_649_078_531),
        ("Researcher", 1_059_564_443),
        ("Writer", 2_979_224_202),
        ("Tidewell", 3_074_943_317),
        ("Brightmoor Supply", 2_174_242_367),
        ("Mossline", 1_833_731_385),
        ("Harbor", 2_520_567_787),
        ("Calder Freight", 3_272_798_513),
        ("Pinecrest", 3_904_862_094),
        ("Solway Books", 3_181_520_930),
        ("Oatfield", 3_349_587_685),
        ("ndekoui", 2_628_254_066),
    ];
    for (text, expected) in cases {
        assert_eq!(hash_of(text), expected, "{text}");
    }
}

#[test]
fn a_letter_outside_ascii_hashes_by_its_code_point() {
    assert_eq!(hash_of("Tomás Ortega"), 756_534_699);
    assert_eq!(hash_of("東京"), 103_227_088);
    // A combining accent is a code point of its own.
    assert_eq!(hash_of("e\u{301}"), 2_484_688_179);
}

#[test]
fn a_letter_beyond_the_basic_plane_hashes_as_one_code_point() {
    assert_eq!(hash_of("🦀 crab"), 1_794_360_747);
}

#[test]
fn a_pick_reads_the_bits_from_its_shift() {
    let cases = [
        (186_634_389, 0, 'e'),
        (186_634_389, 1, 'f'),
        (186_634_389, 9, 'c'),
        (186_634_389, 13, 'e'),
        (186_634_389, 14, 'c'),
        (186_634_389, 20, 'c'),
        (186_634_389, 31, 'a'),
        (756_534_699, 0, 'e'),
        (756_534_699, 9, 'e'),
        (756_534_699, 13, 'g'),
        (756_534_699, 14, 'd'),
        (756_534_699, 20, 'a'),
        (1_794_360_747, 13, 'b'),
        (1_794_360_747, 14, 'e'),
        (1_794_360_747, 20, 'd'),
    ];
    for (hash, shift, expected) in cases {
        let picked = picked_from(&ITEMS, hash, shift);
        assert_eq!(picked, Some(&expected), "{hash} >>> {shift}");
    }
}

#[test]
fn a_shift_counts_modulo_32_as_in_javascript() {
    let cases = [
        (186_634_389, 32, 'e'),
        (186_634_389, 33, 'f'),
        (186_634_389, 45, 'e'),
        (756_534_699, 45, 'g'),
        (1_794_360_747, 45, 'b'),
    ];
    for (hash, shift, expected) in cases {
        let picked = picked_from(&ITEMS, hash, shift);
        assert_eq!(picked, Some(&expected), "{hash} >>> {shift}");
    }
}

#[test]
fn an_empty_list_has_nothing_to_pick() {
    let empty: [char; 0] = [];
    assert_eq!(picked_from(&empty, 186_634_389, 0), None);
}
