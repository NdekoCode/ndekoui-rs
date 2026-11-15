//! The stream of a chat reply, as ndekoui's chat-response-stream reveals it:
//! its delays, its chunks, its pieces and its progress.

use ndekoui_core::text_stream::{
    DEFAULT_SPEED, SourcedProgress, StreamMode, StreamProgress, StreamSegment, character_pieces_of,
    chunk_size_of, delay_of, pieces_of, revealed_pieces_of, segments_of, word_pieces_of,
};

fn texts(pieces: &[&str]) -> Vec<String> {
    pieces.iter().map(|piece| piece.to_string()).collect()
}

#[test]
fn the_delay_falls_with_the_square_root_of_the_speed() {
    assert_eq!(delay_of(1, None), 100);
    assert_eq!(delay_of(4, None), 50);
    assert_eq!(delay_of(DEFAULT_SPEED, None), 22);
    assert_eq!(delay_of(50, None), 14);
    assert_eq!(delay_of(100, None), 10);
}

#[test]
fn the_speed_stays_between_1_and_100() {
    assert_eq!(delay_of(0, None), 100);
    assert_eq!(delay_of(500, None), 10);
    assert_eq!(chunk_size_of(0, None), 1);
    assert_eq!(chunk_size_of(500, None), 8);
}

#[test]
fn a_segment_delay_overrides_the_speed() {
    assert_eq!(delay_of(DEFAULT_SPEED, Some(45)), 45);
    assert_eq!(delay_of(100, Some(0)), 0);
}

#[test]
fn the_chunk_grows_by_one_character_every_10_speeds_from_25() {
    assert_eq!(chunk_size_of(DEFAULT_SPEED, None), 1);
    assert_eq!(chunk_size_of(25, None), 1);
    assert_eq!(chunk_size_of(30, None), 1);
    assert_eq!(chunk_size_of(39, None), 1);
    assert_eq!(chunk_size_of(40, None), 2);
    assert_eq!(chunk_size_of(45, None), 2);
    assert_eq!(chunk_size_of(100, None), 8);
}

#[test]
fn a_character_chunk_size_overrides_the_speed_and_keeps_one_character() {
    assert_eq!(chunk_size_of(DEFAULT_SPEED, Some(3)), 3);
    assert_eq!(chunk_size_of(100, Some(0)), 1);
}

#[test]
fn a_word_keeps_the_spaces_that_follow_it() {
    let pieces = word_pieces_of("The 2.4 release  moves");
    assert_eq!(pieces, texts(&["The ", "2.4 ", "release  ", "moves"]));
}

#[test]
fn the_spaces_that_open_a_reply_are_a_piece_of_their_own() {
    let pieces = word_pieces_of("  lead\n\ntrail  ");
    assert_eq!(pieces, texts(&["  ", "lead\n\n", "trail  "]));
    assert_eq!(word_pieces_of("   "), texts(&["   "]));
    assert!(word_pieces_of("").is_empty());
}

#[test]
fn words_split_on_the_spaces_javascript_reads() {
    assert_eq!(word_pieces_of("a\u{00a0}b"), texts(&["a\u{00a0}", "b"]));
    assert_eq!(word_pieces_of("a\u{feff}b"), texts(&["a\u{feff}", "b"]));
    assert_eq!(word_pieces_of("a\u{0085}b"), texts(&["a\u{0085}b"]));
}

#[test]
fn characters_come_a_chunk_at_a_time() {
    let pieces = character_pieces_of("abcde", 2);
    assert_eq!(pieces, texts(&["ab", "cd", "e"]));
    assert!(character_pieces_of("", 3).is_empty());
    assert_eq!(character_pieces_of("abc", 0), texts(&["a", "b", "c"]));
}

#[test]
fn a_chunk_never_splits_a_character() {
    assert_eq!(
        character_pieces_of("h\u{e9}llo", 2),
        texts(&["h\u{e9}", "ll", "o"])
    );
    assert_eq!(
        character_pieces_of("a\u{1f600}b", 2),
        texts(&["a\u{1f600}", "b"])
    );
}

#[test]
fn the_mode_picks_words_or_characters() {
    let fade = pieces_of("one two", StreamMode::Fade, 3);
    assert_eq!(fade, texts(&["one ", "two"]));
    let typewriter = pieces_of("one two", StreamMode::Typewriter, 3);
    assert_eq!(typewriter, texts(&["one", " tw", "o"]));
    assert_eq!(StreamMode::default(), StreamMode::Typewriter);
}

#[test]
fn the_pieces_put_back_together_give_the_reply() {
    let reply = "The 2.4 release moves pagination to cursors, raises the rate limit.";
    let words = word_pieces_of(reply);
    assert_eq!(words.concat(), reply);
    let characters = character_pieces_of(reply, 4);
    assert_eq!(characters.concat(), reply);
}

#[test]
fn only_the_revealed_pieces_show() {
    let pieces = texts(&["a", "b", "c"]);
    assert_eq!(revealed_pieces_of(&pieces, 0), Vec::<String>::new());
    assert_eq!(revealed_pieces_of(&pieces, 2), texts(&["a", "b"]));
    assert_eq!(revealed_pieces_of(&pieces, 5), pieces);
}

#[test]
fn segments_are_numbered_in_reading_order() {
    let pieces = texts(&["one ", "two"]);
    let expected = vec![
        StreamSegment {
            text: "one ".to_string(),
            index: 0,
        },
        StreamSegment {
            text: "two".to_string(),
            index: 1,
        },
    ];
    assert_eq!(segments_of(&pieces), expected);
}

#[test]
fn a_stream_reveals_one_piece_at_a_time_up_to_the_last() {
    let start = StreamProgress::default();
    assert_eq!(start.revealed(), 0);
    assert!(!start.is_done(2));
    let first = start.advanced(2);
    let second = first.advanced(2);
    let past_the_end = second.advanced(2);
    assert_eq!(first.revealed(), 1);
    assert_eq!(second.revealed(), 2);
    assert_eq!(past_the_end.revealed(), 2);
    assert!(second.is_done(2));
    assert!(second.is_idle(2));
}

#[test]
fn an_empty_text_is_done_from_the_start() {
    let start = StreamProgress::default();
    assert!(start.is_done(0));
    assert!(start.is_idle(0));
}

#[test]
fn a_paused_stream_is_idle_until_it_resumes() {
    let running = StreamProgress::default().advanced(4);
    let paused = running.paused();
    assert!(paused.is_paused());
    assert!(paused.is_idle(4));
    assert_eq!(paused.revealed(), 1);
    let resumed = paused.resumed();
    assert!(!resumed.is_idle(4));
    assert_eq!(resumed.revealed(), 1);
}

#[test]
fn a_reset_starts_over_in_the_same_run_and_a_restart_in_a_new_one() {
    let first = StreamProgress::default().advanced(4);
    let second = first.advanced(4);
    let progress = second.paused();
    let reset = progress.reset();
    assert_eq!(reset.revealed(), 0);
    assert!(!reset.is_paused());
    assert_eq!(reset.run(), 0);
    let restarted = progress.restarted();
    assert_eq!(restarted.revealed(), 0);
    assert!(!restarted.is_paused());
    assert_eq!(restarted.run(), 1);
    let restarted_again = restarted.restarted();
    assert_eq!(restarted_again.run(), 2);
}

#[test]
fn a_new_source_starts_over_in_the_same_run() {
    let mut sourced = SourcedProgress::new("first");
    sourced.change(&"first", StreamProgress::restarted);
    sourced.change(&"first", |progress| progress.advanced(3));
    sourced.change(&"first", |progress| progress.advanced(3));
    assert_eq!(sourced.progress_for(&"first").revealed(), 2);
    let fresh = sourced.progress_for(&"second");
    assert_eq!(fresh.revealed(), 0);
    assert_eq!(fresh.run(), 1);
}

#[test]
fn a_change_for_a_new_source_applies_after_starting_over() {
    let mut sourced = SourcedProgress::new("first");
    sourced.change(&"first", |progress| {
        let advanced = progress.advanced(3);
        advanced.paused()
    });
    sourced.change(&"second", |progress| progress.advanced(3));
    let second = sourced.progress_for(&"second");
    assert_eq!(second.revealed(), 1);
    assert!(!second.is_paused());
    assert_eq!(sourced.progress_for(&"first").revealed(), 0);
}
