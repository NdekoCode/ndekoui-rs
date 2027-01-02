#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Album {
    pub id: &'static str,
    pub title: &'static str,
    pub artist: &'static str,
    pub year: u32,
    pub blurb: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LyricLine {
    pub at: u32,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    pub id: u32,
    pub title: &'static str,
    pub album: &'static str,
    pub seconds: u32,
    pub lyrics: &'static [LyricLine],
}

pub struct FirstPlaylist {
    pub name: &'static str,
    pub tracks: &'static [u32],
}

const fn line(at: u32, text: &'static str) -> LyricLine {
    LyricLine { at, text }
}

const fn track(id: u32, title: &'static str, album: &'static str, seconds: u32) -> Track {
    Track {
        id,
        title,
        album,
        seconds,
        lyrics: &[],
    }
}

pub static ALBUMS: [Album; 4] = [
    Album {
        id: "harbour",
        title: "Harbour Lights Out",
        artist: "Pale Meridian",
        year: 2024,
        blurb: "Five slow songs recorded in a boat shed, with the rain left in.",
    },
    Album {
        id: "orchard",
        title: "Orchard Radio",
        artist: "Wren & Hollis",
        year: 2023,
        blurb: "A kitchen duo with two guitars and one microphone.",
    },
    Album {
        id: "glasshouse",
        title: "Glasshouse Hours",
        artist: "Ivo Tarn Trio",
        year: 2025,
        blurb: "Piano, bass and brushes, played after closing time.",
    },
    Album {
        id: "static",
        title: "Static Bloom",
        artist: "Nine Volt Garden",
        year: 2022,
        blurb: "Tape loops and borrowed drum machines for long drives.",
    },
];

static BREAKWATER: [LyricLine; 11] = [
    line(0, "Instrumental"),
    line(14, "The ferry left its shadow on the water"),
    line(23, "You left your coat across the kitchen chair"),
    line(33, "I count the lamps from here to the breakwater"),
    line(43, "And every other one is you, out there"),
    line(54, "Keep a light on, keep it low"),
    line(64, "Let the tide decide how slow"),
    line(75, "I will know the way by heart"),
    line(86, "Every harbour is a start"),
    line(104, "The radio is talking to the weather"),
    line(118, "It says the morning may be clear"),
];

static WINDFALL: [LyricLine; 8] = [
    line(0, "Instrumental"),
    line(9, "There were pears all over the road"),
    line(17, "And you stopped the van to look"),
    line(26, "Filled your hat and filled your pockets"),
    line(35, "Left a note for what you took"),
    line(47, "Windfall, windfall, nobody's fault"),
    line(58, "Sweet in the middle and bruised in the salt"),
    line(72, "We sang it home with the windows down"),
];

pub static TRACKS: [Track; 20] = [
    track(1, "Low Water", "harbour", 214),
    Track {
        id: 2,
        title: "Breakwater",
        album: "harbour",
        seconds: 187,
        lyrics: &BREAKWATER,
    },
    track(3, "The Boat Shed Tapes", "harbour", 262),
    track(4, "Rope and Varnish", "harbour", 198),
    track(5, "Out Past the Buoy", "harbour", 305),
    Track {
        id: 6,
        title: "Windfall",
        album: "orchard",
        seconds: 143,
        lyrics: &WINDFALL,
    },
    track(7, "Two Chairs", "orchard", 169),
    track(8, "Kettle Song", "orchard", 121),
    track(9, "Letters to Hollis", "orchard", 204),
    track(10, "Last Bus, First Frost", "orchard", 233),
    track(11, "After Closing", "glasshouse", 341),
    track(12, "Condensation", "glasshouse", 276),
    track(13, "Fern Shadow", "glasshouse", 228),
    track(14, "The Night Gardener", "glasshouse", 412),
    track(15, "Panes", "glasshouse", 187),
    track(16, "Warm Tape", "static", 219),
    track(17, "Ring Road at Four", "static", 254),
    track(18, "Borrowed Drums", "static", 176),
    track(19, "Sodium Yellow", "static", 298),
    track(20, "Slow Dial", "static", 240),
];

pub static FIRST_PLAYLISTS: [FirstPlaylist; 4] = [
    FirstPlaylist {
        name: "Rain on the skylight",
        tracks: &[2, 12, 7, 1, 13, 20],
    },
    FirstPlaylist {
        name: "Desk, no talking",
        tracks: &[11, 14, 16, 15, 3],
    },
    FirstPlaylist {
        name: "Long drive north",
        tracks: &[17, 19, 5, 10, 18, 6, 4],
    },
    FirstPlaylist {
        name: "Sunday kitchen",
        tracks: &[6, 8, 9],
    },
];

pub static FIRST_LIKED: [u32; 4] = [2, 6, 14, 17];

pub fn album_of(id: &str) -> &'static Album {
    let found = ALBUMS.iter().find(|album| album.id == id);
    found.unwrap_or(&ALBUMS[0])
}

pub fn track_of(id: u32) -> &'static Track {
    let found = TRACKS.iter().find(|track| track.id == id);
    found.unwrap_or(&TRACKS[0])
}

pub fn album_tracks(id: &str) -> Vec<&'static Track> {
    let tracks = TRACKS.iter().filter(|track| track.album == id);
    tracks.collect()
}
