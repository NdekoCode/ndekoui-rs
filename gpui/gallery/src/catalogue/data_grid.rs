use gpui::IntoElement;

use crate::components::data_grid::data_grid_01::DataGrid01;
use crate::components::data_grid::data_grid_02::DataGrid02;
use crate::components::data_grid::data_grid_03::DataGrid03;
use crate::components::data_grid::data_grid_04::DataGrid04;
use crate::components::data_grid::data_grid_05::DataGrid05;
use crate::components::data_grid::data_grid_06::DataGrid06;
use crate::components::data_grid::data_grid_07::DataGrid07;
use crate::components::data_grid::data_grid_08::DataGrid08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "data-grid-01",
        frame: Frame::Full,
        draw: || DataGrid01::new().into_any_element(),
    },
    Page {
        name: "data-grid-02",
        frame: Frame::Full,
        draw: || DataGrid02::new().into_any_element(),
    },
    Page {
        name: "data-grid-03",
        frame: Frame::Full,
        draw: || DataGrid03::new().into_any_element(),
    },
    Page {
        name: "data-grid-04",
        frame: Frame::Full,
        draw: || DataGrid04::new().into_any_element(),
    },
    Page {
        name: "data-grid-05",
        frame: Frame::Full,
        draw: || DataGrid05::new().into_any_element(),
    },
    Page {
        name: "data-grid-06",
        frame: Frame::Full,
        draw: || DataGrid06::new().into_any_element(),
    },
    Page {
        name: "data-grid-07",
        frame: Frame::Full,
        draw: || DataGrid07::new().into_any_element(),
    },
    Page {
        name: "data-grid-08",
        frame: Frame::Full,
        draw: || DataGrid08::new().into_any_element(),
    },
];
