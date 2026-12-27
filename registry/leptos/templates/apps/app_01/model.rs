use super::data::{
    ALBUMS, Album, FIRST_LIKED, FIRST_PLAYLISTS, TRACKS, Track, album_of, album_tracks, track_of,
};

const RESTART_AFTER: f64 = 3.0;

const LONGEST_NAME: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Library,
    Album(&'static str),
    Playlist(u32),
    Liked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Queue,
    Lyrics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Off,
    All,
    One,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueEntry {
    pub key: u32,
    pub track: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playlist {
    pub id: u32,
    pub name: String,
    pub tracks: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub page: Page,
    pub query: String,
    pub playlists: Vec<Playlist>,
    pub liked: Vec<u32>,
    pub queue: Vec<QueueEntry>,
    pub current: u32,
    pub elapsed: f64,
    /// Changes each time the song jumps to another place.
    pub jumps: u32,
    pub is_playing: bool,
    pub volume: f64,
    pub is_muted: bool,
    pub is_shuffled: bool,
    pub repeat: Repeat,
    pub panel: Option<Panel>,
    pub is_nav_open: bool,
    pub message: String,
    next_key: u32,
    next_playlist: u32,
}

pub fn clock_of(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u32;
    let minutes = whole / 60;
    let rest = whole % 60;
    format!("{minutes}:{rest:02}")
}

pub fn length_of(tracks: &[&'static Track]) -> String {
    let seconds: u32 = tracks.iter().map(|track| track.seconds).sum();
    let minutes = seconds / 60;
    let hours = minutes / 60;
    if hours == 0 {
        return format!("{minutes} min");
    }
    let rest = minutes % 60;
    format!("{hours} h {rest} min")
}

fn shuffle_rank(entry: &QueueEntry) -> u32 {
    let mixed = entry.key.wrapping_mul(2_654_435_761);
    mixed >> 9
}

fn contains(text: &str, query: &str) -> bool {
    let lowered = text.to_lowercase();
    lowered.contains(query)
}

fn track_matches(track: &Track, query: &str) -> bool {
    let album = album_of(track.album);
    let in_title = contains(track.title, query);
    let in_artist = contains(album.artist, query);
    let in_album = contains(album.title, query);
    in_title || in_artist || in_album
}

fn album_matches(album: &Album, query: &str) -> bool {
    let in_title = contains(album.title, query);
    let in_artist = contains(album.artist, query);
    in_title || in_artist
}

pub fn first_player() -> Player {
    let playlists = FIRST_PLAYLISTS.iter().zip(1..);
    let playlists = playlists.map(|(playlist, id)| Playlist {
        id,
        name: playlist.name.to_string(),
        tracks: playlist.tracks.to_vec(),
    });
    let queue = album_tracks("harbour").into_iter().zip(1..);
    let queue = queue.map(|(track, key)| QueueEntry {
        key,
        track: track.id,
    });
    Player {
        page: Page::Album("harbour"),
        query: String::new(),
        playlists: playlists.collect(),
        liked: FIRST_LIKED.to_vec(),
        queue: queue.collect(),
        current: 2,
        elapsed: 57.0,
        jumps: 0,
        is_playing: false,
        volume: 70.0,
        is_muted: false,
        is_shuffled: false,
        repeat: Repeat::Off,
        panel: Some(Panel::Queue),
        is_nav_open: false,
        message: String::new(),
        next_key: 100,
        next_playlist: 100,
    }
}

impl Player {
    fn index(&self) -> usize {
        let found = self
            .queue
            .iter()
            .position(|entry| entry.key == self.current);
        found.unwrap_or(0)
    }

    pub fn playing(&self) -> Option<&'static Track> {
        let entry = self.queue.get(self.index())?;
        Some(track_of(entry.track))
    }

    pub fn is_current_track(&self, id: u32) -> bool {
        let playing = self.playing();
        playing.is_some_and(|track| track.id == id)
    }

    pub fn upcoming(&self) -> Vec<QueueEntry> {
        let after = self.index() + 1;
        let entries = self.queue.iter().skip(after);
        entries.copied().collect()
    }

    pub fn is_liked(&self, id: u32) -> bool {
        self.liked.contains(&id)
    }

    pub fn is_searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub fn found_tracks(&self) -> Vec<&'static Track> {
        let query = self.query.trim().to_lowercase();
        let found = TRACKS.iter().filter(|track| track_matches(track, &query));
        found.collect()
    }

    pub fn found_albums(&self) -> Vec<&'static Album> {
        let query = self.query.trim().to_lowercase();
        let found = ALBUMS.iter().filter(|album| album_matches(album, &query));
        found.collect()
    }

    pub fn playlist(&self, id: u32) -> Option<&Playlist> {
        self.playlists.iter().find(|playlist| playlist.id == id)
    }

    pub fn playlist_tracks(&self, id: u32) -> Vec<&'static Track> {
        let Some(playlist) = self.playlist(id) else {
            return Vec::new();
        };
        let tracks = playlist.tracks.iter().map(|track| track_of(*track));
        tracks.collect()
    }

    pub fn liked_tracks(&self) -> Vec<&'static Track> {
        let tracks = self.liked.iter().map(|track| track_of(*track));
        tracks.collect()
    }

    pub fn lyric_index(&self) -> Option<usize> {
        let track = self.playing()?;
        let now = self.elapsed as u32;
        track.lyrics.iter().rposition(|line| line.at <= now)
    }

    fn new_entry(&mut self, track: u32) -> QueueEntry {
        let key = self.next_key;
        self.next_key += 1;
        QueueEntry { key, track }
    }

    fn announce(&mut self) {
        let Some(track) = self.playing() else {
            return;
        };
        let artist = album_of(track.album).artist;
        self.message = format!("Playing {} by {artist}", track.title);
    }

    fn jump_to(&mut self, seconds: f64) {
        self.elapsed = seconds;
        self.jumps = self.jumps.wrapping_add(1);
    }

    fn start(&mut self, key: u32) {
        self.current = key;
        self.jump_to(0.0);
        self.announce();
    }

    pub fn go(&mut self, page: Page) {
        self.page = page;
        self.query = String::new();
        self.is_nav_open = false;
    }

    pub fn play_from(&mut self, tracks: &[u32], start: usize) {
        let mut entries = Vec::new();
        for track in tracks {
            let entry = self.new_entry(*track);
            entries.push(entry);
        }
        let Some(first) = entries.get(start).copied() else {
            return;
        };
        self.queue = entries;
        self.is_playing = true;
        self.start(first.key);
        if self.is_shuffled {
            self.order_upcoming();
        }
    }

    pub fn toggle(&mut self) {
        let has_track = self.playing().is_some();
        self.is_playing = has_track && !self.is_playing;
    }

    fn order_upcoming(&mut self) {
        let after = self.index() + 1;
        let is_shuffled = self.is_shuffled;
        let Some(upcoming) = self.queue.get_mut(after..) else {
            return;
        };
        if is_shuffled {
            upcoming.sort_by_key(shuffle_rank);
            return;
        }
        upcoming.sort_by_key(|entry| entry.key);
    }

    pub fn toggle_shuffle(&mut self) {
        self.is_shuffled = !self.is_shuffled;
        self.order_upcoming();
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
    }

    pub fn next(&mut self) {
        let after = self.index() + 1;
        if let Some(entry) = self.queue.get(after).copied() {
            self.start(entry.key);
            return;
        }
        let first = self.queue.first().copied();
        let is_looping = self.repeat != Repeat::Off;
        if !is_looping {
            self.is_playing = false;
        }
        if let Some(entry) = first {
            self.start(entry.key);
        }
    }

    pub fn previous(&mut self) {
        let index = self.index();
        let is_under_way = self.elapsed > RESTART_AFTER;
        let restarts = is_under_way || index == 0;
        if restarts {
            self.jump_to(0.0);
            return;
        }
        let entry = self.queue[index - 1];
        self.start(entry.key);
    }

    pub fn seek(&mut self, seconds: f64) {
        let Some(track) = self.playing() else {
            return;
        };
        self.jump_to(seconds.clamp(0.0, f64::from(track.seconds)));
    }

    pub fn tick(&mut self, seconds: f64) {
        let Some(track) = self.playing() else {
            return;
        };
        self.elapsed += seconds;
        let has_ended = self.elapsed >= f64::from(track.seconds);
        if !has_ended {
            return;
        }
        if self.repeat == Repeat::One {
            self.jump_to(0.0);
            return;
        }
        self.next();
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 100.0);
        self.is_muted = false;
    }

    pub fn heard_volume(&self) -> f64 {
        if self.is_muted {
            return 0.0;
        }
        self.volume
    }

    pub fn toggle_like(&mut self, id: u32) {
        if self.is_liked(id) {
            self.liked.retain(|liked| *liked != id);
            return;
        }
        self.liked.insert(0, id);
    }

    pub fn queue_next(&mut self, track: u32) {
        let after = self.index() + 1;
        let entry = self.new_entry(track);
        let place = after.min(self.queue.len());
        self.queue.insert(place, entry);
    }

    pub fn queue_last(&mut self, track: u32) {
        let entry = self.new_entry(track);
        self.queue.push(entry);
    }

    pub fn play_entry(&mut self, key: u32) {
        self.is_playing = true;
        self.start(key);
    }

    pub fn remove_entry(&mut self, key: u32) {
        self.queue.retain(|entry| entry.key != key);
    }

    pub fn move_entry(&mut self, key: u32, is_up: bool) {
        let first = self.index() + 1;
        let found = self.queue.iter().position(|entry| entry.key == key);
        let Some(from) = found else {
            return;
        };
        let mut to = from + 1;
        if is_up {
            to = from.saturating_sub(1);
        }
        let is_inside = to >= first && to < self.queue.len();
        if is_inside {
            self.queue.swap(from, to);
        }
    }

    pub fn clear_upcoming(&mut self) {
        let after = self.index() + 1;
        self.queue.truncate(after);
    }

    pub fn name_problem(&self, name: &str) -> Option<&'static str> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Some("Give the playlist a name");
        }
        if trimmed.chars().count() > LONGEST_NAME {
            return Some("Keep the name under 40 characters");
        }
        let lowered = trimmed.to_lowercase();
        let mut names = self.playlists.iter().map(|playlist| &playlist.name);
        let is_taken = names.any(|taken| taken.to_lowercase() == lowered);
        if is_taken {
            return Some("You already have a playlist with this name");
        }
        None
    }

    pub fn create_playlist(&mut self, name: &str) {
        let id = self.next_playlist;
        self.next_playlist += 1;
        let playlist = Playlist {
            id,
            name: name.trim().to_string(),
            tracks: Vec::new(),
        };
        self.playlists.push(playlist);
        self.go(Page::Playlist(id));
    }

    pub fn delete_playlist(&mut self, id: u32) {
        self.playlists.retain(|playlist| playlist.id != id);
        self.go(Page::Library);
    }

    pub fn restore_playlist(&mut self, playlist: Playlist) {
        let id = playlist.id;
        self.playlists.push(playlist);
        self.playlists.sort_by_key(|playlist| playlist.id);
        self.go(Page::Playlist(id));
    }

    pub fn add_to_playlist(&mut self, id: u32, track: u32) -> bool {
        let mut playlists = self.playlists.iter_mut();
        let Some(playlist) = playlists.find(|playlist| playlist.id == id) else {
            return false;
        };
        let is_there = playlist.tracks.contains(&track);
        if !is_there {
            playlist.tracks.push(track);
        }
        !is_there
    }

    pub fn remove_from_playlist(&mut self, id: u32, track: u32) {
        let mut playlists = self.playlists.iter_mut();
        let Some(playlist) = playlists.find(|playlist| playlist.id == id) else {
            return;
        };
        playlist.tracks.retain(|kept| *kept != track);
    }

    pub fn toggle_panel(&mut self, panel: Panel) {
        let is_open = self.panel == Some(panel);
        if is_open {
            self.panel = None;
            return;
        }
        self.panel = Some(panel);
    }
}
