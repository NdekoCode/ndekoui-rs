//! The components of the `chart` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/chart/chart_01.rs"]
pub mod chart_01;
#[path = "../../../../../registry/leptos/components/chart/chart_02.rs"]
pub mod chart_02;
#[path = "../../../../../registry/leptos/components/chart/chart_03.rs"]
pub mod chart_03;
#[path = "../../../../../registry/leptos/components/chart/chart_04.rs"]
pub mod chart_04;
#[path = "../../../../../registry/leptos/components/chart/chart_05.rs"]
pub mod chart_05;
#[path = "../../../../../registry/leptos/components/chart/chart_06.rs"]
pub mod chart_06;
#[path = "../../../../../registry/leptos/components/chart/chart_07.rs"]
pub mod chart_07;
#[path = "../../../../../registry/leptos/components/chart/chart_08.rs"]
pub mod chart_08;
#[path = "../../../../../registry/leptos/components/chart/chart_09.rs"]
pub mod chart_09;
#[path = "../../../../../registry/leptos/components/chart/chart_10.rs"]
pub mod chart_10;
#[path = "../../../../../registry/leptos/components/chart/chart_11.rs"]
pub mod chart_11;
#[path = "../../../../../registry/leptos/components/chart/chart_12.rs"]
pub mod chart_12;
#[path = "../../../../../registry/leptos/components/chart/chart_13.rs"]
pub mod chart_13;
#[path = "../../../../../registry/leptos/components/chart/chart_14.rs"]
pub mod chart_14;
#[path = "../../../../../registry/leptos/components/chart/chart_15.rs"]
pub mod chart_15;
#[path = "../../../../../registry/leptos/components/chart/chart_16.rs"]
pub mod chart_16;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/chart/parts"]
pub mod parts {
    #[path = "axis.rs"]
    pub mod axis;
    #[path = "chart_card.rs"]
    pub mod chart_card;
    #[path = "chip_button.rs"]
    pub mod chip_button;
    #[path = "corners.rs"]
    pub mod corners;
    #[path = "data_table.rs"]
    pub mod data_table;
    #[path = "demo.rs"]
    pub mod demo;
    #[path = "format.rs"]
    pub mod format;
    #[path = "legend.rs"]
    pub mod legend;
    #[path = "morph_path.rs"]
    pub mod morph_path;
    #[path = "path.rs"]
    pub mod path;
    #[path = "plot.rs"]
    pub mod plot;
    #[path = "question_form.rs"]
    pub mod question_form;
    #[path = "random.rs"]
    pub mod random;
    #[path = "readout.rs"]
    pub mod readout;
    #[path = "scale.rs"]
    pub mod scale;
    #[path = "series_color.rs"]
    pub mod series_color;
    #[path = "streamed_words.rs"]
    pub mod streamed_words;
    #[path = "today_mark.rs"]
    pub mod today_mark;
    #[path = "use_chart_demo.rs"]
    pub mod use_chart_demo;
    #[path = "use_plot_width.rs"]
    pub mod use_plot_width;
    #[path = "use_reading.rs"]
    pub mod use_reading;
    #[path = "use_step_drag.rs"]
    pub mod use_step_drag;
    #[path = "use_svg_id.rs"]
    pub mod use_svg_id;
    #[path = "use_word_stream.rs"]
    pub mod use_word_stream;
    #[path = "wrapping_roll.rs"]
    pub mod wrapping_roll;
}
