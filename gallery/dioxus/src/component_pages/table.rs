//! The page of each component the translator ported, in the order of
//! ndekoui's catalogue, with the title and the category name that
//! `app/components/_generated/catalog.ts` gives it, and the room that
//! `app/components/_catalog/preview-widths.ts` gives its preview. The
//! translator's `pages.mjs` writes this file: never edit it by hand.

use dioxus::prelude::*;

use super::ComponentPage;
use crate::components::accordion::accordion_01::Accordion01;
use crate::components::accordion::accordion_02::Accordion02;
use crate::components::accordion::accordion_03::Accordion03;
use crate::components::accordion::accordion_04::Accordion04;
use crate::components::accordion::accordion_05::Accordion05;
use crate::components::accordion::accordion_06::Accordion06;
use crate::components::accordion::accordion_07::Accordion07;
use crate::components::accordion::accordion_08::Accordion08;
use crate::components::accordion::accordion_09::Accordion09;
use crate::components::accordion::accordion_10::Accordion10;
use crate::components::accordion::accordion_11::Accordion11;
use crate::components::accordion::accordion_12::Accordion12;
use crate::components::accordion::accordion_13::Accordion13;
use crate::components::accordion::accordion_14::Accordion14;
use crate::components::accordion::accordion_15::Accordion15;
use crate::components::accordion::accordion_16::Accordion16;
use crate::components::accordion::accordion_17::Accordion17;
use crate::components::accordion::accordion_18::Accordion18;
use crate::components::accordion::accordion_19::Accordion19;
use crate::components::accordion::accordion_20::Accordion20;
use crate::components::activity::activity_01::Activity01;
use crate::components::activity::activity_02::Activity02;
use crate::components::activity::activity_03::Activity03;
use crate::components::activity::activity_04::Activity04;
use crate::components::activity::activity_05::Activity05;
use crate::components::activity::activity_06::Activity06;
use crate::components::activity::activity_07::Activity07;
use crate::components::agent::agent_01::Agent01;
use crate::components::agent::agent_02::Agent02;
use crate::components::agent::agent_03::Agent03;
use crate::components::agent::agent_04::Agent04;
use crate::components::agent::agent_05::Agent05;
use crate::components::agent::agent_06::Agent06;
use crate::components::agent::agent_07::Agent07;
use crate::components::agent::agent_08::Agent08;
use crate::components::agent::agent_09::Agent09;
use crate::components::agent::agent_10::Agent10;
use crate::components::agent::agent_11::Agent11;
use crate::components::agent::agent_12::Agent12;
use crate::components::agent::agent_13::Agent13;
use crate::components::alert::alert_01::Alert01;
use crate::components::alert::alert_02::Alert02;
use crate::components::alert::alert_03::Alert03;
use crate::components::alert::alert_04::Alert04;
use crate::components::alert::alert_05::Alert05;
use crate::components::alert::alert_06::Alert06;
use crate::components::alert::alert_07::Alert07;
use crate::components::alert::alert_08::Alert08;
use crate::components::alert::alert_09::Alert09;
use crate::components::alert::alert_10::Alert10;
use crate::components::alert::alert_11::Alert11;
use crate::components::alert::alert_12::Alert12;
use crate::components::answer::answer_01::Answer01;
use crate::components::answer::answer_02::Answer02;
use crate::components::answer::answer_03::Answer03;
use crate::components::answer::answer_04::Answer04;
use crate::components::answer::answer_05::Answer05;
use crate::components::answer::answer_06::Answer06;
use crate::components::answer::answer_07::Answer07;
use crate::components::answer::answer_08::Answer08;
use crate::components::aside::aside_01::Aside01;
use crate::components::aside::aside_02::Aside02;
use crate::components::aside::aside_03::Aside03;
use crate::components::aside::aside_04::Aside04;
use crate::components::aside::aside_05::Aside05;
use crate::components::aside::aside_06::Aside06;
use crate::components::aside::aside_07::Aside07;
use crate::components::avatar::avatar_01::Avatar01;
use crate::components::avatar::avatar_02::Avatar02;
use crate::components::avatar::avatar_03::Avatar03;
use crate::components::avatar::avatar_04::Avatar04;
use crate::components::avatar::avatar_05::Avatar05;
use crate::components::avatar::avatar_06::Avatar06;
use crate::components::avatar::avatar_07::Avatar07;
use crate::components::avatar::avatar_08::Avatar08;
use crate::components::avatar::avatar_09::Avatar09;
use crate::components::avatar::avatar_10::Avatar10;
use crate::components::avatar::avatar_11::Avatar11;
use crate::components::avatar::avatar_12::Avatar12;
use crate::components::avatar::avatar_13::Avatar13;
use crate::components::avatar::avatar_14::Avatar14;
use crate::components::avatar::avatar_15::Avatar15;
use crate::components::avatar::avatar_16::Avatar16;
use crate::components::avatar::avatar_17::Avatar17;
use crate::components::avatar::avatar_18::Avatar18;
use crate::components::avatar::avatar_19::Avatar19;
use crate::components::avatar::avatar_20::Avatar20;
use crate::components::avatar::avatar_21::Avatar21;
use crate::components::avatar::avatar_22::Avatar22;
use crate::components::avatar::avatar_23::Avatar23;
use crate::components::background::background_01::Background01;
use crate::components::background::background_02::Background02;
use crate::components::background::background_03::Background03;
use crate::components::background::background_04::Background04;
use crate::components::background::background_05::Background05;
use crate::components::background::background_06::Background06;
use crate::components::background::background_07::Background07;
use crate::components::background::background_08::Background08;
use crate::components::background::background_09::Background09;
use crate::components::background::background_10::Background10;
use crate::components::background::background_11::Background11;
use crate::components::background::background_12::Background12;
use crate::components::badge::badge_01::Badge01;
use crate::components::badge::badge_02::Badge02;
use crate::components::badge::badge_03::Badge03;
use crate::components::badge::badge_04::Badge04;
use crate::components::badge::badge_05::Badge05;
use crate::components::badge::badge_06::Badge06;
use crate::components::badge::badge_07::Badge07;
use crate::components::badge::badge_08::Badge08;
use crate::components::badge::badge_09::Badge09;
use crate::components::badge::badge_10::Badge10;
use crate::components::badge::badge_11::Badge11;
use crate::components::badge::badge_12::Badge12;
use crate::components::badge::badge_13::Badge13;
use crate::components::badge::badge_14::Badge14;
use crate::components::badge::badge_15::Badge15;
use crate::components::badge::badge_16::Badge16;
use crate::components::banner::banner_01::Banner01;
use crate::components::banner::banner_02::Banner02;
use crate::components::banner::banner_03::Banner03;
use crate::components::banner::banner_04::Banner04;
use crate::components::banner::banner_05::Banner05;
use crate::components::banner::banner_06::Banner06;
use crate::components::banner::banner_07::Banner07;
use crate::components::banner::banner_08::Banner08;
use crate::components::banner::banner_09::Banner09;
use crate::components::banner::banner_10::Banner10;
use crate::components::banner::banner_11::Banner11;
use crate::components::banner::banner_12::Banner12;
use crate::components::breadcrumb::breadcrumb_01::Breadcrumb01;
use crate::components::breadcrumb::breadcrumb_02::Breadcrumb02;
use crate::components::breadcrumb::breadcrumb_03::Breadcrumb03;
use crate::components::breadcrumb::breadcrumb_04::Breadcrumb04;
use crate::components::breadcrumb::breadcrumb_05::Breadcrumb05;
use crate::components::breadcrumb::breadcrumb_06::Breadcrumb06;
use crate::components::breadcrumb::breadcrumb_07::Breadcrumb07;
use crate::components::breadcrumb::breadcrumb_08::Breadcrumb08;
use crate::components::button::button_01::Button01;
use crate::components::button::button_02::Button02;
use crate::components::button::button_03::Button03;
use crate::components::button::button_04::Button04;
use crate::components::button::button_05::Button05;
use crate::components::button::button_06::Button06;
use crate::components::button::button_07::Button07;
use crate::components::button::button_08::Button08;
use crate::components::button::button_09::Button09;
use crate::components::button::button_10::Button10;
use crate::components::button::button_11::Button11;
use crate::components::button::button_12::Button12;
use crate::components::button::button_13::Button13;
use crate::components::button::button_14::Button14;
use crate::components::button::button_15::Button15;
use crate::components::button::button_16::Button16;
use crate::components::button::button_17::Button17;
use crate::components::button::button_18::Button18;
use crate::components::button::button_19::Button19;
use crate::components::button::button_20::Button20;
use crate::components::button::button_21::Button21;
use crate::components::button::button_22::Button22;
use crate::components::button::button_23::Button23;
use crate::components::button::button_24::Button24;
use crate::components::button::button_25::Button25;
use crate::components::button::button_26::Button26;
use crate::components::button::button_27::Button27;
use crate::components::button::button_28::Button28;
use crate::components::button::button_29::Button29;
use crate::components::button::button_30::Button30;
use crate::components::button::button_31::Button31;
use crate::components::button::button_32::Button32;
use crate::components::button::button_33::Button33;
use crate::components::button::button_34::Button34;
use crate::components::button::button_35::Button35;
use crate::components::button::button_36::Button36;
use crate::components::button::button_37::Button37;
use crate::components::button::button_38::Button38;
use crate::components::button::button_39::Button39;
use crate::components::button::button_40::Button40;
use crate::components::button::button_41::Button41;
use crate::components::button::button_42::Button42;
use crate::components::button::button_43::Button43;
use crate::components::button::button_44::Button44;
use crate::components::button::button_45::Button45;
use crate::components::button::button_46::Button46;
use crate::components::button::button_47::Button47;
use crate::components::button::button_48::Button48;
use crate::components::button::button_49::Button49;
use crate::components::button::button_50::Button50;
use crate::components::button::button_51::Button51;
use crate::components::button::button_52::Button52;
use crate::components::button::button_53::Button53;
use crate::components::button::button_54::Button54;
use crate::components::button::button_55::Button55;
use crate::components::button::button_56::Button56;
use crate::components::button::button_57::Button57;
use crate::components::button::button_58::Button58;
use crate::components::button::button_59::Button59;
use crate::components::button::button_60::Button60;
use crate::components::button::button_61::Button61;
use crate::components::button::button_62::Button62;
use crate::components::button::button_63::Button63;
use crate::components::button::button_64::Button64;
use crate::components::button::button_65::Button65;
use crate::components::button::button_66::Button66;
use crate::components::calendar_date_picker::calendar_date_picker_01::CalendarDatePicker01;
use crate::components::calendar_date_picker::calendar_date_picker_02::CalendarDatePicker02;
use crate::components::calendar_date_picker::calendar_date_picker_03::CalendarDatePicker03;
use crate::components::calendar_date_picker::calendar_date_picker_04::CalendarDatePicker04;
use crate::components::calendar_date_picker::calendar_date_picker_05::CalendarDatePicker05;
use crate::components::calendar_date_picker::calendar_date_picker_06::CalendarDatePicker06;
use crate::components::calendar_date_picker::calendar_date_picker_07::CalendarDatePicker07;
use crate::components::calendar_date_picker::calendar_date_picker_08::CalendarDatePicker08;
use crate::components::calendar_date_picker::calendar_date_picker_09::CalendarDatePicker09;
use crate::components::calendar_date_picker::calendar_date_picker_10::CalendarDatePicker10;
use crate::components::calendar_date_picker::calendar_date_picker_11::CalendarDatePicker11;
use crate::components::calendar_date_picker::calendar_date_picker_12::CalendarDatePicker12;
use crate::components::calendar_date_picker::calendar_date_picker_13::CalendarDatePicker13;
use crate::components::calendar_date_picker::calendar_date_picker_14::CalendarDatePicker14;
use crate::components::calendar_date_picker::calendar_date_picker_15::CalendarDatePicker15;
use crate::components::calendar_date_picker::calendar_date_picker_16::CalendarDatePicker16;
use crate::components::calendar_date_picker::calendar_date_picker_17::CalendarDatePicker17;
use crate::components::calendar_date_picker::calendar_date_picker_18::CalendarDatePicker18;
use crate::components::calendar_date_picker::calendar_date_picker_19::CalendarDatePicker19;
use crate::components::calendar_date_picker::calendar_date_picker_20::CalendarDatePicker20;
use crate::components::calendar_date_picker::calendar_date_picker_21::CalendarDatePicker21;
use crate::components::calendar_date_picker::calendar_date_picker_22::CalendarDatePicker22;
use crate::components::calendar_date_picker::calendar_date_picker_23::CalendarDatePicker23;
use crate::components::calendar_date_picker::calendar_date_picker_24::CalendarDatePicker24;
use crate::components::calendar_date_picker::calendar_date_picker_25::CalendarDatePicker25;
use crate::components::calendar_date_picker::calendar_date_picker_26::CalendarDatePicker26;
use crate::components::calendar_date_picker::calendar_date_picker_27::CalendarDatePicker27;
use crate::components::calendar_date_picker::calendar_date_picker_28::CalendarDatePicker28;
use crate::components::calendar_date_picker::calendar_date_picker_29::CalendarDatePicker29;
use crate::components::calendar_date_picker::calendar_date_picker_30::CalendarDatePicker30;
use crate::components::card::card_01::Card01;
use crate::components::card::card_02::Card02;
use crate::components::card::card_03::Card03;
use crate::components::card::card_04::Card04;
use crate::components::card::card_05::Card05;
use crate::components::card::card_06::Card06;
use crate::components::card::card_07::Card07;
use crate::components::card::card_08::Card08;
use crate::components::card::card_09::Card09;
use crate::components::card::card_10::Card10;
use crate::components::card::card_11::Card11;
use crate::components::card::card_12::Card12;
use crate::components::card::card_13::Card13;
use crate::components::card::card_14::Card14;
use crate::components::chart::chart_01::Chart01;
use crate::components::chart::chart_02::Chart02;
use crate::components::chart::chart_03::Chart03;
use crate::components::chart::chart_04::Chart04;
use crate::components::chart::chart_05::Chart05;
use crate::components::chart::chart_06::Chart06;
use crate::components::chart::chart_07::Chart07;
use crate::components::chart::chart_08::Chart08;
use crate::components::chart::chart_09::Chart09;
use crate::components::chart::chart_10::Chart10;
use crate::components::chart::chart_11::Chart11;
use crate::components::chart::chart_12::Chart12;
use crate::components::chart::chart_13::Chart13;
use crate::components::chart::chart_14::Chart14;
use crate::components::chart::chart_15::Chart15;
use crate::components::chart::chart_16::Chart16;
use crate::components::checkbox::checkbox_01::Checkbox01;
use crate::components::checkbox::checkbox_02::Checkbox02;
use crate::components::checkbox::checkbox_03::Checkbox03;
use crate::components::checkbox::checkbox_04::Checkbox04;
use crate::components::checkbox::checkbox_05::Checkbox05;
use crate::components::checkbox::checkbox_06::Checkbox06;
use crate::components::checkbox::checkbox_07::Checkbox07;
use crate::components::checkbox::checkbox_08::Checkbox08;
use crate::components::checkbox::checkbox_09::Checkbox09;
use crate::components::checkbox::checkbox_10::Checkbox10;
use crate::components::checkbox::checkbox_11::Checkbox11;
use crate::components::checkbox::checkbox_12::Checkbox12;
use crate::components::checkbox::checkbox_13::Checkbox13;
use crate::components::checkbox::checkbox_14::Checkbox14;
use crate::components::checkbox::checkbox_15::Checkbox15;
use crate::components::checkbox::checkbox_16::Checkbox16;
use crate::components::checkbox::checkbox_17::Checkbox17;
use crate::components::checkbox::checkbox_18::Checkbox18;
use crate::components::checkbox::checkbox_19::Checkbox19;
use crate::components::checkbox::checkbox_20::Checkbox20;
use crate::components::comment::comment_01::Comment01;
use crate::components::comment::comment_02::Comment02;
use crate::components::comment::comment_03::Comment03;
use crate::components::comment::comment_04::Comment04;
use crate::components::comment::comment_05::Comment05;
use crate::components::comment::comment_06::Comment06;
use crate::components::comment::comment_07::Comment07;
use crate::components::comment::comment_08::Comment08;
use crate::components::dialog::dialog_01::Dialog01;
use crate::components::dialog::dialog_02::Dialog02;
use crate::components::dialog::dialog_03::Dialog03;
use crate::components::dialog::dialog_04::Dialog04;
use crate::components::dialog::dialog_05::Dialog05;
use crate::components::dialog::dialog_06::Dialog06;
use crate::components::dialog::dialog_07::Dialog07;
use crate::components::dialog::dialog_08::Dialog08;
use crate::components::dialog::dialog_09::Dialog09;
use crate::components::dialog::dialog_10::Dialog10;
use crate::components::dialog::dialog_11::Dialog11;
use crate::components::dialog::dialog_12::Dialog12;
use crate::components::dialog::dialog_13::Dialog13;
use crate::components::dialog::dialog_14::Dialog14;
use crate::components::dialog::dialog_15::Dialog15;
use crate::components::dialog::dialog_16::Dialog16;
use crate::components::dialog::dialog_17::Dialog17;
use crate::components::dialog::dialog_18::Dialog18;
use crate::components::dialog::dialog_19::Dialog19;
use crate::components::dialog::dialog_20::Dialog20;
use crate::components::dialog::dialog_21::Dialog21;
use crate::components::dropdown::dropdown_01::Dropdown01;
use crate::components::dropdown::dropdown_02::Dropdown02;
use crate::components::dropdown::dropdown_03::Dropdown03;
use crate::components::dropdown::dropdown_04::Dropdown04;
use crate::components::dropdown::dropdown_05::Dropdown05;
use crate::components::dropdown::dropdown_06::Dropdown06;
use crate::components::dropdown::dropdown_07::Dropdown07;
use crate::components::dropdown::dropdown_08::Dropdown08;
use crate::components::dropdown::dropdown_09::Dropdown09;
use crate::components::dropdown::dropdown_10::Dropdown10;
use crate::components::dropdown::dropdown_11::Dropdown11;
use crate::components::dropdown::dropdown_12::Dropdown12;
use crate::components::dropdown::dropdown_13::Dropdown13;
use crate::components::dropdown::dropdown_14::Dropdown14;
use crate::components::dropdown::dropdown_15::Dropdown15;
use crate::components::effect::effect_01::Effect01;
use crate::components::effect::effect_02::Effect02;
use crate::components::effect::effect_03::Effect03;
use crate::components::effect::effect_04::Effect04;
use crate::components::effect::effect_05::Effect05;
use crate::components::event_calendar::event_calendar_01::EventCalendar01;
use crate::components::event_calendar::event_calendar_02::EventCalendar02;
use crate::components::event_calendar::event_calendar_03::EventCalendar03;
use crate::components::event_calendar::event_calendar_04::EventCalendar04;
use crate::components::event_calendar::event_calendar_05::EventCalendar05;
use crate::components::event_calendar::event_calendar_06::EventCalendar06;
use crate::components::event_calendar::event_calendar_07::EventCalendar07;
use crate::components::file_upload::file_upload_01::FileUpload01;
use crate::components::file_upload::file_upload_02::FileUpload02;
use crate::components::file_upload::file_upload_03::FileUpload03;
use crate::components::file_upload::file_upload_04::FileUpload04;
use crate::components::file_upload::file_upload_05::FileUpload05;
use crate::components::file_upload::file_upload_06::FileUpload06;
use crate::components::file_upload::file_upload_07::FileUpload07;
use crate::components::file_upload::file_upload_08::FileUpload08;
use crate::components::file_upload::file_upload_09::FileUpload09;
use crate::components::file_upload::file_upload_10::FileUpload10;
use crate::components::file_upload::file_upload_11::FileUpload11;
use crate::components::file_upload::file_upload_12::FileUpload12;
use crate::components::file_upload::file_upload_13::FileUpload13;
use crate::components::file_upload::file_upload_14::FileUpload14;
use crate::components::file_upload::file_upload_15::FileUpload15;
use crate::components::illustration::illustration_01::Illustration01;
use crate::components::illustration::illustration_02::Illustration02;
use crate::components::illustration::illustration_03::Illustration03;
use crate::components::illustration::illustration_04::Illustration04;
use crate::components::illustration::illustration_05::Illustration05;
use crate::components::illustration::illustration_06::Illustration06;
use crate::components::illustration::illustration_07::Illustration07;
use crate::components::illustration::illustration_08::Illustration08;
use crate::components::illustration::illustration_09::Illustration09;
use crate::components::illustration::illustration_10::Illustration10;
use crate::components::illustration::illustration_11::Illustration11;
use crate::components::illustration::illustration_12::Illustration12;
use crate::components::image_cropper::image_cropper_01::ImageCropper01;
use crate::components::image_cropper::image_cropper_02::ImageCropper02;
use crate::components::image_cropper::image_cropper_03::ImageCropper03;
use crate::components::image_cropper::image_cropper_04::ImageCropper04;
use crate::components::image_cropper::image_cropper_05::ImageCropper05;
use crate::components::image_cropper::image_cropper_06::ImageCropper06;
use crate::components::image_cropper::image_cropper_07::ImageCropper07;
use crate::components::image_cropper::image_cropper_08::ImageCropper08;
use crate::components::image_cropper::image_cropper_09::ImageCropper09;
use crate::components::image_cropper::image_cropper_10::ImageCropper10;
use crate::components::image_cropper::image_cropper_11::ImageCropper11;
use crate::components::input::input_01::Input01;
use crate::components::input::input_02::Input02;
use crate::components::input::input_03::Input03;
use crate::components::input::input_04::Input04;
use crate::components::input::input_05::Input05;
use crate::components::input::input_06::Input06;
use crate::components::input::input_07::Input07;
use crate::components::input::input_08::Input08;
use crate::components::input::input_09::Input09;
use crate::components::input::input_10::Input10;
use crate::components::input::input_11::Input11;
use crate::components::input::input_12::Input12;
use crate::components::input::input_13::Input13;
use crate::components::input::input_14::Input14;
use crate::components::input::input_15::Input15;
use crate::components::input::input_16::Input16;
use crate::components::input::input_17::Input17;
use crate::components::input::input_18::Input18;
use crate::components::input::input_19::Input19;
use crate::components::input::input_20::Input20;
use crate::components::input::input_21::Input21;
use crate::components::input::input_22::Input22;
use crate::components::input::input_23::Input23;
use crate::components::input::input_24::Input24;
use crate::components::input::input_25::Input25;
use crate::components::input::input_26::Input26;
use crate::components::input::input_27::Input27;
use crate::components::input::input_28::Input28;
use crate::components::input::input_29::Input29;
use crate::components::input::input_30::Input30;
use crate::components::input::input_31::Input31;
use crate::components::input::input_32::Input32;
use crate::components::input::input_33::Input33;
use crate::components::input::input_34::Input34;
use crate::components::input::input_35::Input35;
use crate::components::input::input_36::Input36;
use crate::components::input::input_37::Input37;
use crate::components::input::input_38::Input38;
use crate::components::input::input_39::Input39;
use crate::components::input::input_40::Input40;
use crate::components::input::input_41::Input41;
use crate::components::input::input_42::Input42;
use crate::components::input::input_43::Input43;
use crate::components::input::input_44::Input44;
use crate::components::input::input_45::Input45;
use crate::components::input::input_46::Input46;
use crate::components::input::input_47::Input47;
use crate::components::input::input_48::Input48;
use crate::components::input::input_49::Input49;
use crate::components::input::input_50::Input50;
use crate::components::input::input_51::Input51;
use crate::components::input::input_52::Input52;
use crate::components::input::input_53::Input53;
use crate::components::input::input_54::Input54;
use crate::components::input::input_55::Input55;
use crate::components::input::input_56::Input56;
use crate::components::input::input_57::Input57;
use crate::components::input::input_58::Input58;
use crate::components::input::input_59::Input59;
use crate::components::input::input_60::Input60;
use crate::components::input::input_61::Input61;
use crate::components::input::input_62::Input62;
use crate::components::input::input_63::Input63;
use crate::components::input::input_64::Input64;
use crate::components::input::input_65::Input65;
use crate::components::input::input_66::Input66;
use crate::components::loading::loading_01::Loading01;
use crate::components::loading::loading_02::Loading02;
use crate::components::loading::loading_03::Loading03;
use crate::components::loading::loading_04::Loading04;
use crate::components::loading::loading_05::Loading05;
use crate::components::loading::loading_06::Loading06;
use crate::components::loading::loading_07::Loading07;
use crate::components::modal::modal_01::Modal01;
use crate::components::modal::modal_02::Modal02;
use crate::components::modal::modal_03::Modal03;
use crate::components::modal::modal_04::Modal04;
use crate::components::modal::modal_05::Modal05;
use crate::components::modal::modal_06::Modal06;
use crate::components::modal::modal_07::Modal07;
use crate::components::modal::modal_08::Modal08;
use crate::components::modal::modal_09::Modal09;
use crate::components::modal::modal_10::Modal10;
use crate::components::modal::modal_11::Modal11;
use crate::components::modal::modal_12::Modal12;
use crate::components::modal::modal_13::Modal13;
use crate::components::modal::modal_14::Modal14;
use crate::components::navbar::navbar_01::Navbar01;
use crate::components::navbar::navbar_02::Navbar02;
use crate::components::navbar::navbar_03::Navbar03;
use crate::components::navbar::navbar_04::Navbar04;
use crate::components::navbar::navbar_05::Navbar05;
use crate::components::navbar::navbar_06::Navbar06;
use crate::components::navbar::navbar_07::Navbar07;
use crate::components::navbar::navbar_08::Navbar08;
use crate::components::navbar::navbar_09::Navbar09;
use crate::components::navbar::navbar_10::Navbar10;
use crate::components::navbar::navbar_11::Navbar11;
use crate::components::navbar::navbar_12::Navbar12;
use crate::components::navbar::navbar_13::Navbar13;
use crate::components::navbar::navbar_14::Navbar14;
use crate::components::navbar::navbar_15::Navbar15;
use crate::components::navbar::navbar_16::Navbar16;
use crate::components::navbar::navbar_17::Navbar17;
use crate::components::navbar::navbar_18::Navbar18;
use crate::components::navbar::navbar_19::Navbar19;
use crate::components::navbar::navbar_20::Navbar20;
use crate::components::notification::notification_01::Notification01;
use crate::components::notification::notification_02::Notification02;
use crate::components::notification::notification_03::Notification03;
use crate::components::notification::notification_04::Notification04;
use crate::components::notification::notification_05::Notification05;
use crate::components::notification::notification_06::Notification06;
use crate::components::notification::notification_07::Notification07;
use crate::components::notification::notification_08::Notification08;
use crate::components::notification::notification_09::Notification09;
use crate::components::notification::notification_10::Notification10;
use crate::components::notification::notification_11::Notification11;
use crate::components::notification::notification_12::Notification12;
use crate::components::notification::notification_13::Notification13;
use crate::components::notification::notification_14::Notification14;
use crate::components::notification::notification_15::Notification15;
use crate::components::notification::notification_16::Notification16;
use crate::components::notification::notification_17::Notification17;
use crate::components::notification::notification_18::Notification18;
use crate::components::notification::notification_19::Notification19;
use crate::components::notification::notification_20::Notification20;
use crate::components::notification::notification_21::Notification21;
use crate::components::notification::notification_22::Notification22;
use crate::components::notification::notification_23::Notification23;
use crate::components::notification::notification_24::Notification24;
use crate::components::notification::notification_25::Notification25;
use crate::components::notification::notification_26::Notification26;
use crate::components::notification::notification_27::Notification27;
use crate::components::notification::notification_28::Notification28;
use crate::components::notification::notification_29::Notification29;
use crate::components::notification::notification_30::Notification30;
use crate::components::pagination::pagination_01::Pagination01;
use crate::components::pagination::pagination_02::Pagination02;
use crate::components::pagination::pagination_03::Pagination03;
use crate::components::pagination::pagination_04::Pagination04;
use crate::components::pagination::pagination_05::Pagination05;
use crate::components::pagination::pagination_06::Pagination06;
use crate::components::pagination::pagination_07::Pagination07;
use crate::components::pagination::pagination_08::Pagination08;
use crate::components::pagination::pagination_09::Pagination09;
use crate::components::pagination::pagination_10::Pagination10;
use crate::components::pagination::pagination_11::Pagination11;
use crate::components::pagination::pagination_12::Pagination12;
use crate::components::popover::popover_01::Popover01;
use crate::components::popover::popover_02::Popover02;
use crate::components::popover::popover_03::Popover03;
use crate::components::popover::popover_04::Popover04;
use crate::components::popover::popover_05::Popover05;
use crate::components::popover::popover_06::Popover06;
use crate::components::popover::popover_07::Popover07;
use crate::components::popover::popover_08::Popover08;
use crate::components::popover::popover_09::Popover09;
use crate::components::popover::popover_10::Popover10;
use crate::components::prompt::prompt_01::Prompt01;
use crate::components::prompt::prompt_02::Prompt02;
use crate::components::prompt::prompt_03::Prompt03;
use crate::components::prompt::prompt_04::Prompt04;
use crate::components::prompt::prompt_05::Prompt05;
use crate::components::prompt::prompt_06::Prompt06;
use crate::components::prompt::prompt_07::Prompt07;
use crate::components::prompt::prompt_08::Prompt08;
use crate::components::prompt::prompt_09::Prompt09;
use crate::components::prompt::prompt_10::Prompt10;
use crate::components::prompt::prompt_11::Prompt11;
use crate::components::prompt::prompt_12::Prompt12;
use crate::components::prompt::prompt_13::Prompt13;
use crate::components::radio::radio_01::Radio01;
use crate::components::radio::radio_02::Radio02;
use crate::components::radio::radio_03::Radio03;
use crate::components::radio::radio_04::Radio04;
use crate::components::radio::radio_05::Radio05;
use crate::components::radio::radio_06::Radio06;
use crate::components::radio::radio_07::Radio07;
use crate::components::radio::radio_08::Radio08;
use crate::components::radio::radio_09::Radio09;
use crate::components::radio::radio_10::Radio10;
use crate::components::radio::radio_11::Radio11;
use crate::components::radio::radio_12::Radio12;
use crate::components::radio::radio_13::Radio13;
use crate::components::radio::radio_14::Radio14;
use crate::components::radio::radio_15::Radio15;
use crate::components::radio::radio_16::Radio16;
use crate::components::radio::radio_17::Radio17;
use crate::components::radio::radio_18::Radio18;
use crate::components::radio::radio_19::Radio19;
use crate::components::radio::radio_20::Radio20;
use crate::components::review::review_01::Review01;
use crate::components::review::review_02::Review02;
use crate::components::review::review_03::Review03;
use crate::components::review::review_04::Review04;
use crate::components::review::review_05::Review05;
use crate::components::review::review_06::Review06;
use crate::components::review::review_07::Review07;
use crate::components::review::review_08::Review08;
use crate::components::review::review_09::Review09;
use crate::components::review::review_10::Review10;
use crate::components::review::review_11::Review11;
use crate::components::review::review_12::Review12;
use crate::components::review::review_13::Review13;
use crate::components::review::review_14::Review14;
use crate::components::review::review_15::Review15;
use crate::components::review::review_16::Review16;
use crate::components::review::review_17::Review17;
use crate::components::run::run_01::Run01;
use crate::components::run::run_02::Run02;
use crate::components::run::run_03::Run03;
use crate::components::run::run_04::Run04;
use crate::components::run::run_05::Run05;
use crate::components::run::run_06::Run06;
use crate::components::run::run_07::Run07;
use crate::components::run::run_08::Run08;
use crate::components::run::run_09::Run09;
use crate::components::run::run_10::Run10;
use crate::components::run::run_11::Run11;
use crate::components::run::run_12::Run12;
use crate::components::run::run_13::Run13;
use crate::components::run::run_14::Run14;
use crate::components::select::select_01::Select01;
use crate::components::select::select_02::Select02;
use crate::components::select::select_03::Select03;
use crate::components::select::select_04::Select04;
use crate::components::select::select_05::Select05;
use crate::components::select::select_06::Select06;
use crate::components::select::select_07::Select07;
use crate::components::select::select_08::Select08;
use crate::components::select::select_09::Select09;
use crate::components::select::select_10::Select10;
use crate::components::select::select_11::Select11;
use crate::components::select::select_12::Select12;
use crate::components::select::select_13::Select13;
use crate::components::select::select_14::Select14;
use crate::components::select::select_15::Select15;
use crate::components::select::select_16::Select16;
use crate::components::select::select_17::Select17;
use crate::components::select::select_18::Select18;
use crate::components::select::select_19::Select19;
use crate::components::select::select_20::Select20;
use crate::components::select::select_21::Select21;
use crate::components::select::select_22::Select22;
use crate::components::select::select_23::Select23;
use crate::components::select::select_24::Select24;
use crate::components::select::select_25::Select25;
use crate::components::select::select_26::Select26;
use crate::components::select::select_27::Select27;
use crate::components::select::select_28::Select28;
use crate::components::select::select_29::Select29;
use crate::components::select::select_30::Select30;
use crate::components::select::select_31::Select31;
use crate::components::select::select_32::Select32;
use crate::components::select::select_33::Select33;
use crate::components::select::select_34::Select34;
use crate::components::select::select_35::Select35;
use crate::components::select::select_36::Select36;
use crate::components::select::select_37::Select37;
use crate::components::select::select_38::Select38;
use crate::components::select::select_39::Select39;
use crate::components::select::select_40::Select40;
use crate::components::select::select_41::Select41;
use crate::components::select::select_42::Select42;
use crate::components::select::select_43::Select43;
use crate::components::select::select_44::Select44;
use crate::components::select::select_45::Select45;
use crate::components::select::select_46::Select46;
use crate::components::select::select_47::Select47;
use crate::components::select::select_48::Select48;
use crate::components::select::select_49::Select49;
use crate::components::select::select_50::Select50;
use crate::components::select::select_51::Select51;
use crate::components::select::select_52::Select52;
use crate::components::select::select_53::Select53;
use crate::components::slider::slider_01::Slider01;
use crate::components::slider::slider_02::Slider02;
use crate::components::slider::slider_03::Slider03;
use crate::components::slider::slider_04::Slider04;
use crate::components::slider::slider_05::Slider05;
use crate::components::slider::slider_06::Slider06;
use crate::components::slider::slider_07::Slider07;
use crate::components::slider::slider_08::Slider08;
use crate::components::slider::slider_09::Slider09;
use crate::components::slider::slider_10::Slider10;
use crate::components::slider::slider_11::Slider11;
use crate::components::slider::slider_12::Slider12;
use crate::components::slider::slider_13::Slider13;
use crate::components::slider::slider_14::Slider14;
use crate::components::slider::slider_15::Slider15;
use crate::components::slider::slider_16::Slider16;
use crate::components::slider::slider_17::Slider17;
use crate::components::slider::slider_18::Slider18;
use crate::components::slider::slider_19::Slider19;
use crate::components::slider::slider_20::Slider20;
use crate::components::slider::slider_21::Slider21;
use crate::components::slider::slider_22::Slider22;
use crate::components::slider::slider_23::Slider23;
use crate::components::slider::slider_24::Slider24;
use crate::components::slider::slider_25::Slider25;
use crate::components::slider::slider_26::Slider26;
use crate::components::slider::slider_27::Slider27;
use crate::components::stepper::stepper_01::Stepper01;
use crate::components::stepper::stepper_02::Stepper02;
use crate::components::stepper::stepper_03::Stepper03;
use crate::components::stepper::stepper_04::Stepper04;
use crate::components::stepper::stepper_05::Stepper05;
use crate::components::stepper::stepper_06::Stepper06;
use crate::components::stepper::stepper_07::Stepper07;
use crate::components::stepper::stepper_08::Stepper08;
use crate::components::stepper::stepper_09::Stepper09;
use crate::components::stepper::stepper_10::Stepper10;
use crate::components::stepper::stepper_11::Stepper11;
use crate::components::stepper::stepper_12::Stepper12;
use crate::components::stepper::stepper_13::Stepper13;
use crate::components::stepper::stepper_14::Stepper14;
use crate::components::stepper::stepper_15::Stepper15;
use crate::components::stepper::stepper_16::Stepper16;
use crate::components::stepper::stepper_17::Stepper17;
use crate::components::subtask::subtask_01::Subtask01;
use crate::components::subtask::subtask_02::Subtask02;
use crate::components::subtask::subtask_03::Subtask03;
use crate::components::subtask::subtask_04::Subtask04;
use crate::components::subtask::subtask_05::Subtask05;
use crate::components::subtask::subtask_06::Subtask06;
use crate::components::subtask::subtask_07::Subtask07;
use crate::components::subtask::subtask_08::Subtask08;
use crate::components::switch::switch_01::Switch01;
use crate::components::switch::switch_02::Switch02;
use crate::components::switch::switch_03::Switch03;
use crate::components::switch::switch_04::Switch04;
use crate::components::switch::switch_05::Switch05;
use crate::components::switch::switch_06::Switch06;
use crate::components::switch::switch_07::Switch07;
use crate::components::switch::switch_08::Switch08;
use crate::components::switch::switch_09::Switch09;
use crate::components::switch::switch_10::Switch10;
use crate::components::switch::switch_11::Switch11;
use crate::components::switch::switch_12::Switch12;
use crate::components::switch::switch_13::Switch13;
use crate::components::switch::switch_14::Switch14;
use crate::components::switch::switch_15::Switch15;
use crate::components::switch::switch_16::Switch16;
use crate::components::switch::switch_17::Switch17;
use crate::components::table::table_01::Table01;
use crate::components::table::table_02::Table02;
use crate::components::table::table_03::Table03;
use crate::components::table::table_04::Table04;
use crate::components::table::table_05::Table05;
use crate::components::table::table_06::Table06;
use crate::components::table::table_07::Table07;
use crate::components::table::table_08::Table08;
use crate::components::table::table_09::Table09;
use crate::components::table::table_10::Table10;
use crate::components::table::table_11::Table11;
use crate::components::table::table_12::Table12;
use crate::components::table::table_13::Table13;
use crate::components::table::table_14::Table14;
use crate::components::table::table_15::Table15;
use crate::components::table::table_16::Table16;
use crate::components::table::table_17::Table17;
use crate::components::table::table_18::Table18;
use crate::components::table::table_19::Table19;
use crate::components::table::table_20::Table20;
use crate::components::tabs::tabs_01::Tabs01;
use crate::components::tabs::tabs_02::Tabs02;
use crate::components::tabs::tabs_03::Tabs03;
use crate::components::tabs::tabs_04::Tabs04;
use crate::components::tabs::tabs_05::Tabs05;
use crate::components::tabs::tabs_06::Tabs06;
use crate::components::tabs::tabs_07::Tabs07;
use crate::components::tabs::tabs_08::Tabs08;
use crate::components::tabs::tabs_09::Tabs09;
use crate::components::tabs::tabs_10::Tabs10;
use crate::components::tabs::tabs_11::Tabs11;
use crate::components::tabs::tabs_12::Tabs12;
use crate::components::tabs::tabs_13::Tabs13;
use crate::components::tabs::tabs_14::Tabs14;
use crate::components::tabs::tabs_15::Tabs15;
use crate::components::tabs::tabs_16::Tabs16;
use crate::components::tabs::tabs_17::Tabs17;
use crate::components::tabs::tabs_18::Tabs18;
use crate::components::tabs::tabs_19::Tabs19;
use crate::components::tabs::tabs_20::Tabs20;
use crate::components::teams::teams_01::Teams01;
use crate::components::teams::teams_02::Teams02;
use crate::components::teams::teams_03::Teams03;
use crate::components::teams::teams_04::Teams04;
use crate::components::teams::teams_05::Teams05;
use crate::components::teams::teams_06::Teams06;
use crate::components::teams::teams_07::Teams07;
use crate::components::teams::teams_08::Teams08;
use crate::components::teams::teams_09::Teams09;
use crate::components::text_effect::text_effect_01::TextEffect01;
use crate::components::text_effect::text_effect_02::TextEffect02;
use crate::components::text_effect::text_effect_03::TextEffect03;
use crate::components::text_effect::text_effect_04::TextEffect04;
use crate::components::text_effect::text_effect_05::TextEffect05;
use crate::components::text_effect::text_effect_06::TextEffect06;
use crate::components::textarea::textarea_01::Textarea01;
use crate::components::textarea::textarea_02::Textarea02;
use crate::components::textarea::textarea_03::Textarea03;
use crate::components::textarea::textarea_04::Textarea04;
use crate::components::textarea::textarea_05::Textarea05;
use crate::components::textarea::textarea_06::Textarea06;
use crate::components::textarea::textarea_07::Textarea07;
use crate::components::textarea::textarea_08::Textarea08;
use crate::components::textarea::textarea_09::Textarea09;
use crate::components::textarea::textarea_10::Textarea10;
use crate::components::textarea::textarea_11::Textarea11;
use crate::components::textarea::textarea_12::Textarea12;
use crate::components::textarea::textarea_13::Textarea13;
use crate::components::textarea::textarea_14::Textarea14;
use crate::components::textarea::textarea_15::Textarea15;
use crate::components::textarea::textarea_16::Textarea16;
use crate::components::textarea::textarea_17::Textarea17;
use crate::components::textarea::textarea_18::Textarea18;
use crate::components::textarea::textarea_19::Textarea19;
use crate::components::textarea::textarea_20::Textarea20;
use crate::components::timeline::timeline_01::Timeline01;
use crate::components::timeline::timeline_02::Timeline02;
use crate::components::timeline::timeline_03::Timeline03;
use crate::components::timeline::timeline_04::Timeline04;
use crate::components::timeline::timeline_05::Timeline05;
use crate::components::timeline::timeline_06::Timeline06;
use crate::components::timeline::timeline_07::Timeline07;
use crate::components::timeline::timeline_08::Timeline08;
use crate::components::timeline::timeline_09::Timeline09;
use crate::components::timeline::timeline_10::Timeline10;
use crate::components::timeline::timeline_11::Timeline11;
use crate::components::timeline::timeline_12::Timeline12;
use crate::components::tooltip::tooltip_01::Tooltip01;
use crate::components::tooltip::tooltip_02::Tooltip02;
use crate::components::tooltip::tooltip_03::Tooltip03;
use crate::components::tooltip::tooltip_04::Tooltip04;
use crate::components::tooltip::tooltip_05::Tooltip05;
use crate::components::tooltip::tooltip_06::Tooltip06;
use crate::components::tooltip::tooltip_07::Tooltip07;
use crate::components::tooltip::tooltip_08::Tooltip08;
use crate::components::tooltip::tooltip_09::Tooltip09;
use crate::components::tooltip::tooltip_10::Tooltip10;
use crate::components::tooltip::tooltip_11::Tooltip11;
use crate::components::tooltip::tooltip_12::Tooltip12;
use crate::components::tree::tree_01::Tree01;
use crate::components::tree::tree_02::Tree02;
use crate::components::tree::tree_03::Tree03;
use crate::components::tree::tree_04::Tree04;
use crate::components::tree::tree_05::Tree05;
use crate::components::tree::tree_06::Tree06;
use crate::components::tree::tree_07::Tree07;
use crate::components::tree::tree_08::Tree08;
use crate::components::tree::tree_09::Tree09;
use crate::components::tree::tree_10::Tree10;
use crate::components::tree::tree_11::Tree11;
use crate::components::tree::tree_12::Tree12;
use crate::components::tree::tree_13::Tree13;
use crate::components::tree::tree_14::Tree14;
use crate::components::tree::tree_15::Tree15;
use crate::components::voice::voice_01::Voice01;
use crate::components::voice::voice_02::Voice02;
use crate::components::voice::voice_03::Voice03;
use crate::components::voice::voice_04::Voice04;
use crate::components::voice::voice_05::Voice05;
use crate::kit::PreviewWidth;

/// Every ported component's page, in catalogue order. Each field keeps a
/// line of its own.
#[rustfmt::skip]
pub const COMPONENT_PAGES: &[ComponentPage] = &[
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-01",
        title: "Accordion with chevron",
        width: PreviewWidth::Wide,
        demo: accordion_01,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-02",
        title: "Accordion with plus and minus",
        width: PreviewWidth::Wide,
        demo: accordion_02,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-03",
        title: "Accordion with leading chevron",
        width: PreviewWidth::Wide,
        demo: accordion_03,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-04",
        title: "Accordion with leading plus",
        width: PreviewWidth::Wide,
        demo: accordion_04,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-05",
        title: "Accordion with icons",
        width: PreviewWidth::Wide,
        demo: accordion_05,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-06",
        title: "Accordion with icons and plus",
        width: PreviewWidth::Wide,
        demo: accordion_06,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-07",
        title: "Accordion with descriptions",
        width: PreviewWidth::Wide,
        demo: accordion_07,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-08",
        title: "Accordion with descriptions and plus",
        width: PreviewWidth::Wide,
        demo: accordion_08,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-09",
        title: "Accordion with icon tiles",
        width: PreviewWidth::Wide,
        demo: accordion_09,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-10",
        title: "Accordion with icon tiles and plus",
        width: PreviewWidth::Wide,
        demo: accordion_10,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-11",
        title: "Accordion of cards",
        width: PreviewWidth::Wide,
        demo: accordion_11,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-12",
        title: "Accordion of cards with plus",
        width: PreviewWidth::Wide,
        demo: accordion_12,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-13",
        title: "Accordion of cards with leading chevron",
        width: PreviewWidth::Wide,
        demo: accordion_13,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-14",
        title: "Accordion of cards with leading plus",
        width: PreviewWidth::Wide,
        demo: accordion_14,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-15",
        title: "Accordion in one card",
        width: PreviewWidth::Wide,
        demo: accordion_15,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-16",
        title: "Accordion in one card with plus",
        width: PreviewWidth::Wide,
        demo: accordion_16,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-17",
        title: "Accordion in one card with leading chevron",
        width: PreviewWidth::Wide,
        demo: accordion_17,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-18",
        title: "Accordion in one card with leading plus",
        width: PreviewWidth::Wide,
        demo: accordion_18,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-19",
        title: "Nested accordion",
        width: PreviewWidth::Wide,
        demo: accordion_19,
    },
    ComponentPage {
        category: "accordion",
        category_name: "Accordion",
        name: "accordion-20",
        title: "Nested accordion with icons",
        width: PreviewWidth::Wide,
        demo: accordion_20,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-01",
        title: "Task history",
        width: PreviewWidth::Wide,
        demo: activity_01,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-02",
        title: "Feed by day with filters",
        width: PreviewWidth::Wide,
        demo: activity_02,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-03",
        title: "Compact side feed",
        width: PreviewWidth::Compact,
        demo: activity_03,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-04",
        title: "Team activity stream",
        width: PreviewWidth::Wide,
        demo: activity_04,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-05",
        title: "Live feed",
        width: PreviewWidth::Wide,
        demo: activity_05,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-06",
        title: "Folded runs of changes",
        width: PreviewWidth::Wide,
        demo: activity_06,
    },
    ComponentPage {
        category: "activity",
        category_name: "Activity",
        name: "activity-07",
        title: "Mentions with quotes",
        width: PreviewWidth::Wide,
        demo: activity_07,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-01",
        title: "Agent plan",
        width: PreviewWidth::Wide,
        demo: agent_01,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-02",
        title: "Agent lanes",
        width: PreviewWidth::Full,
        demo: agent_02,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-03",
        title: "Agent graph",
        width: PreviewWidth::Full,
        demo: agent_03,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-04",
        title: "Agent handoff",
        width: PreviewWidth::Wide,
        demo: agent_04,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-05",
        title: "Agent tree",
        width: PreviewWidth::Wide,
        demo: agent_05,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-06",
        title: "Agent fleet",
        width: PreviewWidth::Full,
        demo: agent_06,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-07",
        title: "Agent monitor",
        width: PreviewWidth::Wide,
        demo: agent_07,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-08",
        title: "Agent memory",
        width: PreviewWidth::Wide,
        demo: agent_08,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-09",
        title: "Knowledge sources",
        width: PreviewWidth::Wide,
        demo: agent_09,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-10",
        title: "Agent status",
        width: PreviewWidth::Wide,
        demo: agent_10,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-11",
        title: "Task checklist",
        width: PreviewWidth::Wide,
        demo: agent_11,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-12",
        title: "Scheduled agent",
        width: PreviewWidth::Wide,
        demo: agent_12,
    },
    ComponentPage {
        category: "agent",
        category_name: "Agent",
        name: "agent-13",
        title: "Tool servers",
        width: PreviewWidth::Wide,
        demo: agent_13,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-01",
        title: "Warning alert",
        width: PreviewWidth::Wide,
        demo: alert_01,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-02",
        title: "Tinted warning alert",
        width: PreviewWidth::Wide,
        demo: alert_02,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-03",
        title: "Error alert",
        width: PreviewWidth::Wide,
        demo: alert_03,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-04",
        title: "Tinted error alert",
        width: PreviewWidth::Wide,
        demo: alert_04,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-05",
        title: "Success alert",
        width: PreviewWidth::Wide,
        demo: alert_05,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-06",
        title: "Tinted success alert",
        width: PreviewWidth::Wide,
        demo: alert_06,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-07",
        title: "Info alert",
        width: PreviewWidth::Wide,
        demo: alert_07,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-08",
        title: "Tinted info alert",
        width: PreviewWidth::Wide,
        demo: alert_08,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-09",
        title: "Warning alert with link",
        width: PreviewWidth::Wide,
        demo: alert_09,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-10",
        title: "Tinted warning alert with link",
        width: PreviewWidth::Wide,
        demo: alert_10,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-11",
        title: "Error alert with list",
        width: PreviewWidth::Wide,
        demo: alert_11,
    },
    ComponentPage {
        category: "alert",
        category_name: "Alert",
        name: "alert-12",
        title: "Tinted error alert with list",
        width: PreviewWidth::Wide,
        demo: alert_12,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-01",
        title: "Answer with citations",
        width: PreviewWidth::Wide,
        demo: answer_01,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-02",
        title: "Grounded answer",
        width: PreviewWidth::Wide,
        demo: answer_02,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-03",
        title: "Message actions",
        width: PreviewWidth::Wide,
        demo: answer_03,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-04",
        title: "Thinking state",
        width: PreviewWidth::Wide,
        demo: answer_04,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-05",
        title: "Model arena",
        width: PreviewWidth::Full,
        demo: answer_05,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-06",
        title: "Artifact canvas",
        width: PreviewWidth::Full,
        demo: answer_06,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-07",
        title: "Retrieved passages",
        width: PreviewWidth::Wide,
        demo: answer_07,
    },
    ComponentPage {
        category: "answer",
        category_name: "Answer",
        name: "answer-08",
        title: "Query result",
        width: PreviewWidth::Wide,
        demo: answer_08,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-01",
        title: "Task details",
        width: PreviewWidth::Wide,
        demo: aside_01,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-02",
        title: "Member profile",
        width: PreviewWidth::Wide,
        demo: aside_02,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-03",
        title: "Filters",
        width: PreviewWidth::Wide,
        demo: aside_03,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-04",
        title: "Notification settings",
        width: PreviewWidth::Wide,
        demo: aside_04,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-05",
        title: "Project details",
        width: PreviewWidth::Wide,
        demo: aside_05,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-06",
        title: "Workspace sidebar",
        width: PreviewWidth::Wide,
        demo: aside_06,
    },
    ComponentPage {
        category: "aside",
        category_name: "Side panel",
        name: "aside-07",
        title: "Keyboard shortcuts",
        width: PreviewWidth::Wide,
        demo: aside_07,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-01",
        title: "Avatar",
        width: PreviewWidth::Compact,
        demo: avatar_01,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-02",
        title: "Initials avatar",
        width: PreviewWidth::Compact,
        demo: avatar_02,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-03",
        title: "Placeholder avatar",
        width: PreviewWidth::Compact,
        demo: avatar_03,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-04",
        title: "Square avatar",
        width: PreviewWidth::Compact,
        demo: avatar_04,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-05",
        title: "Online avatar",
        width: PreviewWidth::Compact,
        demo: avatar_05,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-06",
        title: "Offline avatar",
        width: PreviewWidth::Compact,
        demo: avatar_06,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-07",
        title: "Square avatar with status",
        width: PreviewWidth::Compact,
        demo: avatar_07,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-08",
        title: "Verified avatar",
        width: PreviewWidth::Compact,
        demo: avatar_08,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-09",
        title: "Avatar with count",
        width: PreviewWidth::Compact,
        demo: avatar_09,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-10",
        title: "Square avatar with count",
        width: PreviewWidth::Compact,
        demo: avatar_10,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-11",
        title: "20px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_11,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-12",
        title: "24px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_12,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-13",
        title: "28px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_13,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-14",
        title: "32px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_14,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-15",
        title: "36px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_15,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-16",
        title: "40px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_16,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-17",
        title: "48px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_17,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-18",
        title: "64px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_18,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-19",
        title: "80px avatar stack",
        width: PreviewWidth::Compact,
        demo: avatar_19,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-20",
        title: "Avatar stack with more",
        width: PreviewWidth::Compact,
        demo: avatar_20,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-21",
        title: "Avatar group on a muted pill",
        width: PreviewWidth::Compact,
        demo: avatar_21,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-22",
        title: "Avatar group on a card pill",
        width: PreviewWidth::Compact,
        demo: avatar_22,
    },
    ComponentPage {
        category: "avatar",
        category_name: "Avatar",
        name: "avatar-23",
        title: "Avatar group with caption",
        width: PreviewWidth::Compact,
        demo: avatar_23,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-01",
        title: "Drifting fields",
        width: PreviewWidth::Full,
        demo: background_01,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-02",
        title: "Cube field",
        width: PreviewWidth::Full,
        demo: background_02,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-03",
        title: "Dither light",
        width: PreviewWidth::Full,
        demo: background_03,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-04",
        title: "Dot spotlight",
        width: PreviewWidth::Full,
        demo: background_04,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-05",
        title: "Flickering grid",
        width: PreviewWidth::Full,
        demo: background_05,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-06",
        title: "Light floor",
        width: PreviewWidth::Full,
        demo: background_06,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-07",
        title: "Grid pattern",
        width: PreviewWidth::Full,
        demo: background_07,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-08",
        title: "Node field",
        width: PreviewWidth::Full,
        demo: background_08,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-09",
        title: "Perspective grid",
        width: PreviewWidth::Full,
        demo: background_09,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-10",
        title: "Signal lines",
        width: PreviewWidth::Full,
        demo: background_10,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-11",
        title: "Glass bands",
        width: PreviewWidth::Full,
        demo: background_11,
    },
    ComponentPage {
        category: "background",
        category_name: "Background",
        name: "background-12",
        title: "Threads",
        width: PreviewWidth::Full,
        demo: background_12,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-01",
        title: "Badge",
        width: PreviewWidth::Compact,
        demo: badge_01,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-02",
        title: "Pill badge",
        width: PreviewWidth::Compact,
        demo: badge_02,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-03",
        title: "Badge with icon",
        width: PreviewWidth::Compact,
        demo: badge_03,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-04",
        title: "Count badge",
        width: PreviewWidth::Compact,
        demo: badge_04,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-05",
        title: "Link badge",
        width: PreviewWidth::Compact,
        demo: badge_05,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-06",
        title: "Badge with count",
        width: PreviewWidth::Compact,
        demo: badge_06,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-07",
        title: "Verified badge",
        width: PreviewWidth::Compact,
        demo: badge_07,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-08",
        title: "Active status badge",
        width: PreviewWidth::Compact,
        demo: badge_08,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-09",
        title: "Pending status badge",
        width: PreviewWidth::Compact,
        demo: badge_09,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-10",
        title: "Failed status badge",
        width: PreviewWidth::Compact,
        demo: badge_10,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-11",
        title: "Selectable badge",
        width: PreviewWidth::Compact,
        demo: badge_11,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-12",
        title: "Removable badge",
        width: PreviewWidth::Compact,
        demo: badge_12,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-13",
        title: "Removable tag",
        width: PreviewWidth::Compact,
        demo: badge_13,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-14",
        title: "Scan badge",
        width: PreviewWidth::Compact,
        demo: badge_14,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-15",
        title: "Price pill",
        width: PreviewWidth::Compact,
        demo: badge_15,
    },
    ComponentPage {
        category: "badge",
        category_name: "Badge",
        name: "badge-16",
        title: "Seal",
        width: PreviewWidth::Compact,
        demo: badge_16,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-01",
        title: "Cookie consent",
        width: PreviewWidth::Full,
        demo: banner_01,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-02",
        title: "Announcement link",
        width: PreviewWidth::Full,
        demo: banner_02,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-03",
        title: "Upgrade banner",
        width: PreviewWidth::Full,
        demo: banner_03,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-04",
        title: "Feature banner",
        width: PreviewWidth::Full,
        demo: banner_04,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-05",
        title: "Dismissible feature banner",
        width: PreviewWidth::Full,
        demo: banner_05,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-06",
        title: "Banner with actions",
        width: PreviewWidth::Full,
        demo: banner_06,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-07",
        title: "Banner with action and link",
        width: PreviewWidth::Full,
        demo: banner_07,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-08",
        title: "Centred banner with action",
        width: PreviewWidth::Full,
        demo: banner_08,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-09",
        title: "Feature launch banner",
        width: PreviewWidth::Full,
        demo: banner_09,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-10",
        title: "Sale countdown banner",
        width: PreviewWidth::Full,
        demo: banner_10,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-11",
        title: "Newsletter banner",
        width: PreviewWidth::Full,
        demo: banner_11,
    },
    ComponentPage {
        category: "banner",
        category_name: "Banner",
        name: "banner-12",
        title: "Update banner",
        width: PreviewWidth::Full,
        demo: banner_12,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-01",
        title: "Collapsed breadcrumb",
        width: PreviewWidth::Wide,
        demo: breadcrumb_01,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-02",
        title: "Breadcrumb with folder menu",
        width: PreviewWidth::Wide,
        demo: breadcrumb_02,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-03",
        title: "Breadcrumb with home icon",
        width: PreviewWidth::Wide,
        demo: breadcrumb_03,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-04",
        title: "Breadcrumb with icons",
        width: PreviewWidth::Wide,
        demo: breadcrumb_04,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-05",
        title: "Slash separators",
        width: PreviewWidth::Wide,
        demo: breadcrumb_05,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-06",
        title: "Dot separators",
        width: PreviewWidth::Wide,
        demo: breadcrumb_06,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-07",
        title: "Breadcrumb bar",
        width: PreviewWidth::Wide,
        demo: breadcrumb_07,
    },
    ComponentPage {
        category: "breadcrumb",
        category_name: "Breadcrumb",
        name: "breadcrumb-08",
        title: "Breadcrumb with select",
        width: PreviewWidth::Wide,
        demo: breadcrumb_08,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-01",
        title: "Primary button",
        width: PreviewWidth::Compact,
        demo: button_01,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-02",
        title: "Disabled button",
        width: PreviewWidth::Compact,
        demo: button_02,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-03",
        title: "Large button",
        width: PreviewWidth::Compact,
        demo: button_03,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-04",
        title: "Button with icon",
        width: PreviewWidth::Compact,
        demo: button_04,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-05",
        title: "Destructive button",
        width: PreviewWidth::Compact,
        demo: button_05,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-06",
        title: "Secondary button",
        width: PreviewWidth::Compact,
        demo: button_06,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-07",
        title: "Outline button with trailing icon",
        width: PreviewWidth::Compact,
        demo: button_07,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-08",
        title: "Back button",
        width: PreviewWidth::Compact,
        demo: button_08,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-09",
        title: "Continue button",
        width: PreviewWidth::Compact,
        demo: button_09,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-10",
        title: "Email button",
        width: PreviewWidth::Compact,
        demo: button_10,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-11",
        title: "Button with chevron",
        width: PreviewWidth::Compact,
        demo: button_11,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-12",
        title: "Cancel and save",
        width: PreviewWidth::Compact,
        demo: button_12,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-13",
        title: "Saving button",
        width: PreviewWidth::Compact,
        demo: button_13,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-14",
        title: "Loading button",
        width: PreviewWidth::Compact,
        demo: button_14,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-15",
        title: "Button with count",
        width: PreviewWidth::Compact,
        demo: button_15,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-16",
        title: "Button with shortcut",
        width: PreviewWidth::Compact,
        demo: button_16,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-17",
        title: "Profile button",
        width: PreviewWidth::Compact,
        demo: button_17,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-18",
        title: "Avatar button",
        width: PreviewWidth::Compact,
        demo: button_18,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-19",
        title: "Responsive add button",
        width: PreviewWidth::Compact,
        demo: button_19,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-20",
        title: "Icon button",
        width: PreviewWidth::Compact,
        demo: button_20,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-21",
        title: "Expand button",
        width: PreviewWidth::Compact,
        demo: button_21,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-22",
        title: "Icon button with tooltip",
        width: PreviewWidth::Compact,
        demo: button_22,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-23",
        title: "Menu button",
        width: PreviewWidth::Compact,
        demo: button_23,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-24",
        title: "Bookmark toggle",
        width: PreviewWidth::Compact,
        demo: button_24,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-25",
        title: "Notifications button",
        width: PreviewWidth::Compact,
        demo: button_25,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-26",
        title: "Theme toggle",
        width: PreviewWidth::Compact,
        demo: button_26,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-27",
        title: "Vote buttons",
        width: PreviewWidth::Compact,
        demo: button_27,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-28",
        title: "Primary vote buttons",
        width: PreviewWidth::Compact,
        demo: button_28,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-29",
        title: "Volume stepper",
        width: PreviewWidth::Compact,
        demo: button_29,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-30",
        title: "Copy button",
        width: PreviewWidth::Compact,
        demo: button_30,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-31",
        title: "Flip buttons",
        width: PreviewWidth::Compact,
        demo: button_31,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-32",
        title: "Alignment toggle group",
        width: PreviewWidth::Compact,
        demo: button_32,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-33",
        title: "Button group",
        width: PreviewWidth::Compact,
        demo: button_33,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-34",
        title: "Toggle group",
        width: PreviewWidth::Compact,
        demo: button_34,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-35",
        title: "Segmented control",
        width: PreviewWidth::Compact,
        demo: button_35,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-36",
        title: "Sign in with QR code",
        width: PreviewWidth::Compact,
        demo: button_36,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-37",
        title: "Preview with link",
        width: PreviewWidth::Compact,
        demo: button_37,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-38",
        title: "Pinned with options",
        width: PreviewWidth::Compact,
        demo: button_38,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-39",
        title: "Fork button",
        width: PreviewWidth::Compact,
        demo: button_39,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-40",
        title: "Split merge button",
        width: PreviewWidth::Compact,
        demo: button_40,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-41",
        title: "Previous button",
        width: PreviewWidth::Compact,
        demo: button_41,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-42",
        title: "Next button",
        width: PreviewWidth::Compact,
        demo: button_42,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-43",
        title: "Like button",
        width: PreviewWidth::Compact,
        demo: button_43,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-44",
        title: "Star button",
        width: PreviewWidth::Compact,
        demo: button_44,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-45",
        title: "Social sign in icons",
        width: PreviewWidth::Compact,
        demo: button_45,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-46",
        title: "Full-width social icons",
        width: PreviewWidth::Compact,
        demo: button_46,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-47",
        title: "Social sign in buttons",
        width: PreviewWidth::Compact,
        demo: button_47,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-48",
        title: "Social sign in with aligned icons",
        width: PreviewWidth::Compact,
        demo: button_48,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-49",
        title: "Show more button",
        width: PreviewWidth::Compact,
        demo: button_49,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-50",
        title: "Back link",
        width: PreviewWidth::Compact,
        demo: button_50,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-51",
        title: "Image upload button",
        width: PreviewWidth::Compact,
        demo: button_51,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-52",
        title: "Avatar upload button",
        width: PreviewWidth::Compact,
        demo: button_52,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-53",
        title: "Directional pad",
        width: PreviewWidth::Compact,
        demo: button_53,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-54",
        title: "Card button",
        width: PreviewWidth::Compact,
        demo: button_54,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-55",
        title: "Label to icon on hover",
        width: PreviewWidth::Compact,
        demo: button_55,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-56",
        title: "Travelling arrow",
        width: PreviewWidth::Compact,
        demo: button_56,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-57",
        title: "Rolling label",
        width: PreviewWidth::Compact,
        demo: button_57,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-58",
        title: "Hold to delete",
        width: PreviewWidth::Compact,
        demo: button_58,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-59",
        title: "Follow toggle with fill",
        width: PreviewWidth::Compact,
        demo: button_59,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-60",
        title: "Publish with states",
        width: PreviewWidth::Compact,
        demo: button_60,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-61",
        title: "Download with progress",
        width: PreviewWidth::Compact,
        demo: button_61,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-62",
        title: "Watch with rolling digits",
        width: PreviewWidth::Compact,
        demo: button_62,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-63",
        title: "Copy install command",
        width: PreviewWidth::Compact,
        demo: button_63,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-64",
        title: "Confirm on second press",
        width: PreviewWidth::Compact,
        demo: button_64,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-65",
        title: "Theme switch with a reveal",
        width: PreviewWidth::Compact,
        demo: button_65,
    },
    ComponentPage {
        category: "button",
        category_name: "Button",
        name: "button-66",
        title: "Buttons with living icons",
        width: PreviewWidth::Compact,
        demo: button_66,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-01",
        title: "Calendar",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_01,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-02",
        title: "Range calendar",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_02,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-03",
        title: "Calendar with unavailable dates",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_03,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-04",
        title: "Day picker calendar",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_04,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-05",
        title: "Day picker range",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_05,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-06",
        title: "Range with closed days",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_06,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-07",
        title: "Multiple days",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_07,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-08",
        title: "Round picked day",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_08,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-09",
        title: "Round range ends",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_09,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-10",
        title: "Navigation on the right",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_10,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-11",
        title: "Month and year selects",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_11,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-12",
        title: "Year select with arrows",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_12,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-13",
        title: "Week numbers",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_13,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-14",
        title: "Back to the current month",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_14,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-15",
        title: "Jump to today",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_15,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-16",
        title: "Calendar with date field",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_16,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-17",
        title: "Calendar with time field",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_17,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-18",
        title: "Month and year view",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_18,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-19",
        title: "Appointment picker",
        width: PreviewWidth::Full,
        demo: calendar_date_picker_19,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-20",
        title: "Calendar with presets",
        width: PreviewWidth::Full,
        demo: calendar_date_picker_20,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-21",
        title: "Range with presets",
        width: PreviewWidth::Full,
        demo: calendar_date_picker_21,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-22",
        title: "Two months",
        width: PreviewWidth::Full,
        demo: calendar_date_picker_22,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-23",
        title: "Three months",
        width: PreviewWidth::Full,
        demo: calendar_date_picker_23,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-24",
        title: "Pricing calendar",
        width: PreviewWidth::Full,
        demo: calendar_date_picker_24,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-25",
        title: "Date picker",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_25,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-26",
        title: "Date range picker",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_26,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-27",
        title: "Popover date picker",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_27,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-28",
        title: "Popover range picker",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_28,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-29",
        title: "Typed date",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_29,
    },
    ComponentPage {
        category: "calendar-date-picker",
        category_name: "Date picker",
        name: "calendar-date-picker-30",
        title: "Period picker",
        width: PreviewWidth::Wide,
        demo: calendar_date_picker_30,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-01",
        title: "Contact stack",
        width: PreviewWidth::Compact,
        demo: card_01,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-02",
        title: "Service receipt",
        width: PreviewWidth::Compact,
        demo: card_02,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-03",
        title: "Revenue card",
        width: PreviewWidth::Compact,
        demo: card_03,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-04",
        title: "Post deck",
        width: PreviewWidth::Compact,
        demo: card_04,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-05",
        title: "Story quote",
        width: PreviewWidth::Compact,
        demo: card_05,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-06",
        title: "Tag rows",
        width: PreviewWidth::Compact,
        demo: card_06,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-07",
        title: "Week in figures",
        width: PreviewWidth::Compact,
        demo: card_07,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-08",
        title: "Folder",
        width: PreviewWidth::Compact,
        demo: card_08,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-09",
        title: "Done pile",
        width: PreviewWidth::Compact,
        demo: card_09,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-10",
        title: "Paper stack",
        width: PreviewWidth::Compact,
        demo: card_10,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-11",
        title: "Pass",
        width: PreviewWidth::Wide,
        demo: card_11,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-12",
        title: "Globe with routes",
        width: PreviewWidth::Wide,
        demo: card_12,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-13",
        title: "Nights",
        width: PreviewWidth::Compact,
        demo: card_13,
    },
    ComponentPage {
        category: "card",
        category_name: "Card",
        name: "card-14",
        title: "Range summary",
        width: PreviewWidth::Compact,
        demo: card_14,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-01",
        title: "Line chart",
        width: PreviewWidth::Wide,
        demo: chart_01,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-02",
        title: "Bar chart",
        width: PreviewWidth::Wide,
        demo: chart_02,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-03",
        title: "Area chart and sparklines",
        width: PreviewWidth::Wide,
        demo: chart_03,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-04",
        title: "Baseline chart",
        width: PreviewWidth::Wide,
        demo: chart_04,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-05",
        title: "Outlook chart",
        width: PreviewWidth::Wide,
        demo: chart_05,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-06",
        title: "Goal numerals",
        width: PreviewWidth::Compact,
        demo: chart_06,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-07",
        title: "Metric explainer",
        width: PreviewWidth::Wide,
        demo: chart_07,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-08",
        title: "Shift",
        width: PreviewWidth::Compact,
        demo: chart_08,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-09",
        title: "Uptime bar",
        width: PreviewWidth::Wide,
        demo: chart_09,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-10",
        title: "Dot histogram",
        width: PreviewWidth::Wide,
        demo: chart_10,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-11",
        title: "Lasso scatter",
        width: PreviewWidth::Wide,
        demo: chart_11,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-12",
        title: "Matchup",
        width: PreviewWidth::Compact,
        demo: chart_12,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-13",
        title: "Flow funnel",
        width: PreviewWidth::Wide,
        demo: chart_13,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-14",
        title: "Bridge",
        width: PreviewWidth::Wide,
        demo: chart_14,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-15",
        title: "Ask your data",
        width: PreviewWidth::Wide,
        demo: chart_15,
    },
    ComponentPage {
        category: "chart",
        category_name: "Chart",
        name: "chart-16",
        title: "Forecast what-if",
        width: PreviewWidth::Wide,
        demo: chart_16,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-01",
        title: "Basic checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_01,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-02",
        title: "Indeterminate checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_02,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-03",
        title: "Coloured checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_03,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-04",
        title: "Disabled checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_04,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-05",
        title: "Todo item",
        width: PreviewWidth::Compact,
        demo: checkbox_05,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-06",
        title: "Animated todo item",
        width: PreviewWidth::Compact,
        demo: checkbox_06,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-07",
        title: "Terms checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_07,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-08",
        title: "Inline checkbox group",
        width: PreviewWidth::Compact,
        demo: checkbox_08,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-09",
        title: "Stacked checkbox group",
        width: PreviewWidth::Compact,
        demo: checkbox_09,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-10",
        title: "Trailing checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_10,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-11",
        title: "Checkbox with description",
        width: PreviewWidth::Compact,
        demo: checkbox_11,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-12",
        title: "Checkbox with field",
        width: PreviewWidth::Compact,
        demo: checkbox_12,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-13",
        title: "Trailing checkbox with description",
        width: PreviewWidth::Compact,
        demo: checkbox_13,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-14",
        title: "Checkbox card",
        width: PreviewWidth::Compact,
        demo: checkbox_14,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-15",
        title: "Payment card checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_15,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-16",
        title: "Integration checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_16,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-17",
        title: "Checkbox tiles",
        width: PreviewWidth::Compact,
        demo: checkbox_17,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-18",
        title: "Checkbox tree",
        width: PreviewWidth::Compact,
        demo: checkbox_18,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-19",
        title: "Weekday picker",
        width: PreviewWidth::Wide,
        demo: checkbox_19,
    },
    ComponentPage {
        category: "checkbox",
        category_name: "Checkbox",
        name: "checkbox-20",
        title: "Theme checkbox",
        width: PreviewWidth::Compact,
        demo: checkbox_20,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-01",
        title: "Thread with replies",
        width: PreviewWidth::Wide,
        demo: comment_01,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-02",
        title: "Mention suggestions",
        width: PreviewWidth::Wide,
        demo: comment_02,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-03",
        title: "Reactions",
        width: PreviewWidth::Wide,
        demo: comment_03,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-04",
        title: "Edit in place",
        width: PreviewWidth::Wide,
        demo: comment_04,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-05",
        title: "Resolved thread",
        width: PreviewWidth::Wide,
        demo: comment_05,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-06",
        title: "Comment with attachments",
        width: PreviewWidth::Wide,
        demo: comment_06,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-07",
        title: "Unread marker",
        width: PreviewWidth::Wide,
        demo: comment_07,
    },
    ComponentPage {
        category: "comment",
        category_name: "Comment",
        name: "comment-08",
        title: "Someone is typing",
        width: PreviewWidth::Wide,
        demo: comment_08,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-01",
        title: "Confirmation dialog",
        width: PreviewWidth::Compact,
        demo: dialog_01,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-02",
        title: "Destructive confirmation",
        width: PreviewWidth::Compact,
        demo: dialog_02,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-03",
        title: "Scrollable dialog",
        width: PreviewWidth::Compact,
        demo: dialog_03,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-04",
        title: "Scrollable dialog with custom scrollbar",
        width: PreviewWidth::Compact,
        demo: dialog_04,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-05",
        title: "Dialog with fixed header",
        width: PreviewWidth::Compact,
        demo: dialog_05,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-06",
        title: "Dialog with fixed footer",
        width: PreviewWidth::Compact,
        demo: dialog_06,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-07",
        title: "Terms dialog",
        width: PreviewWidth::Compact,
        demo: dialog_07,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-08",
        title: "Typed confirmation",
        width: PreviewWidth::Compact,
        demo: dialog_08,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-09",
        title: "Newsletter dialog",
        width: PreviewWidth::Compact,
        demo: dialog_09,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-10",
        title: "Feedback dialog",
        width: PreviewWidth::Compact,
        demo: dialog_10,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-11",
        title: "Rating dialog",
        width: PreviewWidth::Compact,
        demo: dialog_11,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-12",
        title: "Confirmation code dialog",
        width: PreviewWidth::Compact,
        demo: dialog_12,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-13",
        title: "Sign-up dialog",
        width: PreviewWidth::Compact,
        demo: dialog_13,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-14",
        title: "Sign-in dialog",
        width: PreviewWidth::Compact,
        demo: dialog_14,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-15",
        title: "Invite dialog",
        width: PreviewWidth::Compact,
        demo: dialog_15,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-16",
        title: "Card details dialog",
        width: PreviewWidth::Compact,
        demo: dialog_16,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-17",
        title: "Checkout dialog",
        width: PreviewWidth::Compact,
        demo: dialog_17,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-18",
        title: "Plan dialog",
        width: PreviewWidth::Compact,
        demo: dialog_18,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-19",
        title: "Profile dialog",
        width: PreviewWidth::Compact,
        demo: dialog_19,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-20",
        title: "Onboarding dialog",
        width: PreviewWidth::Compact,
        demo: dialog_20,
    },
    ComponentPage {
        category: "dialog",
        category_name: "Dialog",
        name: "dialog-21",
        title: "Command palette",
        width: PreviewWidth::Compact,
        demo: dialog_21,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-01",
        title: "Basic menu",
        width: PreviewWidth::Compact,
        demo: dropdown_01,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-02",
        title: "Menu as wide as its trigger",
        width: PreviewWidth::Compact,
        demo: dropdown_02,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-03",
        title: "Menu with icons",
        width: PreviewWidth::Compact,
        demo: dropdown_03,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-04",
        title: "Grouped menu",
        width: PreviewWidth::Compact,
        demo: dropdown_04,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-05",
        title: "Menu with group labels",
        width: PreviewWidth::Compact,
        demo: dropdown_05,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-06",
        title: "Checkbox menu",
        width: PreviewWidth::Compact,
        demo: dropdown_06,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-07",
        title: "Radio menu",
        width: PreviewWidth::Compact,
        demo: dropdown_07,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-08",
        title: "Menu with shortcuts",
        width: PreviewWidth::Compact,
        demo: dropdown_08,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-09",
        title: "Menu with submenus",
        width: PreviewWidth::Compact,
        demo: dropdown_09,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-10",
        title: "Account menu",
        width: PreviewWidth::Compact,
        demo: dropdown_10,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-11",
        title: "Account menu with avatar",
        width: PreviewWidth::Compact,
        demo: dropdown_11,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-12",
        title: "Avatar menu",
        width: PreviewWidth::Compact,
        demo: dropdown_12,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-13",
        title: "Help menu",
        width: PreviewWidth::Compact,
        demo: dropdown_13,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-14",
        title: "Add block menu",
        width: PreviewWidth::Compact,
        demo: dropdown_14,
    },
    ComponentPage {
        category: "dropdown",
        category_name: "Dropdown menu",
        name: "dropdown-15",
        title: "Theme menu",
        width: PreviewWidth::Compact,
        demo: dropdown_15,
    },
    ComponentPage {
        category: "effect",
        category_name: "Effect",
        name: "effect-01",
        title: "Fan stack",
        width: PreviewWidth::Compact,
        demo: effect_01,
    },
    ComponentPage {
        category: "effect",
        category_name: "Effect",
        name: "effect-02",
        title: "Parallax card",
        width: PreviewWidth::Compact,
        demo: effect_02,
    },
    ComponentPage {
        category: "effect",
        category_name: "Effect",
        name: "effect-03",
        title: "Named cursor",
        width: PreviewWidth::Compact,
        demo: effect_03,
    },
    ComponentPage {
        category: "effect",
        category_name: "Effect",
        name: "effect-04",
        title: "Announcement pill",
        width: PreviewWidth::Compact,
        demo: effect_04,
    },
    ComponentPage {
        category: "effect",
        category_name: "Effect",
        name: "effect-05",
        title: "Flap clock",
        width: PreviewWidth::Compact,
        demo: effect_05,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-01",
        title: "Event calendar",
        width: PreviewWidth::Full,
        demo: event_calendar_01,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-02",
        title: "Month view",
        width: PreviewWidth::Full,
        demo: event_calendar_02,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-03",
        title: "Week view",
        width: PreviewWidth::Full,
        demo: event_calendar_03,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-04",
        title: "Day view",
        width: PreviewWidth::Full,
        demo: event_calendar_04,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-05",
        title: "Year view",
        width: PreviewWidth::Full,
        demo: event_calendar_05,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-06",
        title: "Agenda",
        width: PreviewWidth::Full,
        demo: event_calendar_06,
    },
    ComponentPage {
        category: "event-calendar",
        category_name: "Event calendar",
        name: "event-calendar-07",
        title: "Month with the day’s events",
        width: PreviewWidth::Full,
        demo: event_calendar_07,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-01",
        title: "Image upload button",
        width: PreviewWidth::Wide,
        demo: file_upload_01,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-02",
        title: "Avatar upload button",
        width: PreviewWidth::Wide,
        demo: file_upload_02,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-03",
        title: "Avatar drop area",
        width: PreviewWidth::Wide,
        demo: file_upload_03,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-04",
        title: "Image drop zone",
        width: PreviewWidth::Wide,
        demo: file_upload_04,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-05",
        title: "Image drop zone with button",
        width: PreviewWidth::Wide,
        demo: file_upload_05,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-06",
        title: "Image grid uploader",
        width: PreviewWidth::Wide,
        demo: file_upload_06,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-07",
        title: "Image list uploader",
        width: PreviewWidth::Wide,
        demo: file_upload_07,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-08",
        title: "Single file uploader",
        width: PreviewWidth::Wide,
        demo: file_upload_08,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-09",
        title: "File list uploader",
        width: PreviewWidth::Wide,
        demo: file_upload_09,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-10",
        title: "File list in the zone",
        width: PreviewWidth::Wide,
        demo: file_upload_10,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-11",
        title: "File table uploader",
        width: PreviewWidth::Full,
        demo: file_upload_11,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-12",
        title: "File card grid",
        width: PreviewWidth::Wide,
        demo: file_upload_12,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-13",
        title: "Upload with progress",
        width: PreviewWidth::Wide,
        demo: file_upload_13,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-14",
        title: "Avatar uploader with cropper",
        width: PreviewWidth::Wide,
        demo: file_upload_14,
    },
    ComponentPage {
        category: "file-upload",
        category_name: "File upload",
        name: "file-upload-15",
        title: "Folder that takes files",
        width: PreviewWidth::Wide,
        demo: file_upload_15,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-01",
        title: "Model orbit",
        width: PreviewWidth::Wide,
        demo: illustration_01,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-02",
        title: "Model reel",
        width: PreviewWidth::Wide,
        demo: illustration_02,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-03",
        title: "Run pulse",
        width: PreviewWidth::Wide,
        demo: illustration_03,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-04",
        title: "Prompt to team",
        width: PreviewWidth::Wide,
        demo: illustration_04,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-05",
        title: "Tab overload",
        width: PreviewWidth::Wide,
        demo: illustration_05,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-06",
        title: "Task flow",
        width: PreviewWidth::Wide,
        demo: illustration_06,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-07",
        title: "Tool beam",
        width: PreviewWidth::Wide,
        demo: illustration_07,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-08",
        title: "Vector search",
        width: PreviewWidth::Wide,
        demo: illustration_08,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-09",
        title: "Prompt keyboard",
        width: PreviewWidth::Wide,
        demo: illustration_09,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-10",
        title: "Agent face",
        width: PreviewWidth::Wide,
        demo: illustration_10,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-11",
        title: "Region wheel",
        width: PreviewWidth::Wide,
        demo: illustration_11,
    },
    ComponentPage {
        category: "illustration",
        category_name: "Illustration",
        name: "illustration-12",
        title: "Hello in every script",
        width: PreviewWidth::Wide,
        demo: illustration_12,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-01",
        title: "Avatar uploader with cropper",
        width: PreviewWidth::Wide,
        demo: image_cropper_01,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-02",
        title: "Image cropper",
        width: PreviewWidth::Wide,
        demo: image_cropper_02,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-03",
        title: "Wide cropper",
        width: PreviewWidth::Wide,
        demo: image_cropper_03,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-04",
        title: "Brand crop area",
        width: PreviewWidth::Wide,
        demo: image_cropper_04,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-05",
        title: "Light mask cropper",
        width: PreviewWidth::Wide,
        demo: image_cropper_05,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-06",
        title: "Full size crop area",
        width: PreviewWidth::Wide,
        demo: image_cropper_06,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-07",
        title: "Round crop area",
        width: PreviewWidth::Wide,
        demo: image_cropper_07,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-08",
        title: "Cropper with zoom slider",
        width: PreviewWidth::Wide,
        demo: image_cropper_08,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-09",
        title: "Zoom limits",
        width: PreviewWidth::Wide,
        demo: image_cropper_09,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-10",
        title: "Crop data output",
        width: PreviewWidth::Wide,
        demo: image_cropper_10,
    },
    ComponentPage {
        category: "image-cropper",
        category_name: "Image cropper",
        name: "image-cropper-11",
        title: "Crop preview",
        width: PreviewWidth::Wide,
        demo: image_cropper_11,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-01",
        title: "Simple input",
        width: PreviewWidth::Compact,
        demo: input_01,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-02",
        title: "Required input",
        width: PreviewWidth::Compact,
        demo: input_02,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-03",
        title: "Input with helper text",
        width: PreviewWidth::Compact,
        demo: input_03,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-04",
        title: "Input with hint",
        width: PreviewWidth::Compact,
        demo: input_04,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-05",
        title: "Input with brand focus",
        width: PreviewWidth::Compact,
        demo: input_05,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-06",
        title: "Input with error",
        width: PreviewWidth::Compact,
        demo: input_06,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-07",
        title: "Filled input",
        width: PreviewWidth::Compact,
        demo: input_07,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-08",
        title: "Disabled input",
        width: PreviewWidth::Compact,
        demo: input_08,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-09",
        title: "Input with start icon",
        width: PreviewWidth::Compact,
        demo: input_09,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-10",
        title: "Input with end icon",
        width: PreviewWidth::Compact,
        demo: input_10,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-11",
        title: "Input with start inline add-on",
        width: PreviewWidth::Compact,
        demo: input_11,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-12",
        title: "Input with end inline add-on",
        width: PreviewWidth::Compact,
        demo: input_12,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-13",
        title: "Input with inline add-ons",
        width: PreviewWidth::Compact,
        demo: input_13,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-14",
        title: "Input with start add-on",
        width: PreviewWidth::Compact,
        demo: input_14,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-15",
        title: "Input with end add-on",
        width: PreviewWidth::Compact,
        demo: input_15,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-16",
        title: "Input with inline and end add-ons",
        width: PreviewWidth::Compact,
        demo: input_16,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-17",
        title: "Input with start select",
        width: PreviewWidth::Compact,
        demo: input_17,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-18",
        title: "Input with end select",
        width: PreviewWidth::Compact,
        demo: input_18,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-19",
        title: "Input with inline button",
        width: PreviewWidth::Compact,
        demo: input_19,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-20",
        title: "Input with end icon button",
        width: PreviewWidth::Compact,
        demo: input_20,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-21",
        title: "Input with end button",
        width: PreviewWidth::Compact,
        demo: input_21,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-22",
        title: "Input with button",
        width: PreviewWidth::Compact,
        demo: input_22,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-23",
        title: "Password with show toggle",
        width: PreviewWidth::Compact,
        demo: input_23,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-24",
        title: "Input with clear button",
        width: PreviewWidth::Compact,
        demo: input_24,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-25",
        title: "Search with shortcut",
        width: PreviewWidth::Compact,
        demo: input_25,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-26",
        title: "Search with icon and button",
        width: PreviewWidth::Compact,
        demo: input_26,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-27",
        title: "Search with loader",
        width: PreviewWidth::Compact,
        demo: input_27,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-28",
        title: "Number input with steppers",
        width: PreviewWidth::Compact,
        demo: input_28,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-29",
        title: "Number input with chevrons",
        width: PreviewWidth::Compact,
        demo: input_29,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-30",
        title: "File input",
        width: PreviewWidth::Compact,
        demo: input_30,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-31",
        title: "Input with overlapping label",
        width: PreviewWidth::Compact,
        demo: input_31,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-32",
        title: "Floating label",
        width: PreviewWidth::Compact,
        demo: input_32,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-33",
        title: "Input with inset label",
        width: PreviewWidth::Compact,
        demo: input_33,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-34",
        title: "Input with character limit",
        width: PreviewWidth::Compact,
        demo: input_34,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-35",
        title: "Input with characters left",
        width: PreviewWidth::Compact,
        demo: input_35,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-36",
        title: "Date input",
        width: PreviewWidth::Compact,
        demo: input_36,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-37",
        title: "Time input",
        width: PreviewWidth::Compact,
        demo: input_37,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-38",
        title: "Time input with start icon",
        width: PreviewWidth::Compact,
        demo: input_38,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-39",
        title: "Time input with end icon",
        width: PreviewWidth::Compact,
        demo: input_39,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-40",
        title: "Date and time input",
        width: PreviewWidth::Compact,
        demo: input_40,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-41",
        title: "Date picker",
        width: PreviewWidth::Compact,
        demo: input_41,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-42",
        title: "Date range picker",
        width: PreviewWidth::Compact,
        demo: input_42,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-43",
        title: "Date range with unavailable days",
        width: PreviewWidth::Compact,
        demo: input_43,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-44",
        title: "Joined code input",
        width: PreviewWidth::Compact,
        demo: input_44,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-45",
        title: "Split code input",
        width: PreviewWidth::Wide,
        demo: input_45,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-46",
        title: "Spaced code input",
        width: PreviewWidth::Compact,
        demo: input_46,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-47",
        title: "Phone number input",
        width: PreviewWidth::Compact,
        demo: input_47,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-48",
        title: "Card number input",
        width: PreviewWidth::Compact,
        demo: input_48,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-49",
        title: "Expiry date input",
        width: PreviewWidth::Compact,
        demo: input_49,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-50",
        title: "Security code input",
        width: PreviewWidth::Compact,
        demo: input_50,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-51",
        title: "Card details",
        width: PreviewWidth::Compact,
        demo: input_51,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-52",
        title: "Password strength",
        width: PreviewWidth::Compact,
        demo: input_52,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-53",
        title: "Read-only input",
        width: PreviewWidth::Compact,
        demo: input_53,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-54",
        title: "Copy to clipboard",
        width: PreviewWidth::Compact,
        demo: input_54,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-55",
        title: "Masked input",
        width: PreviewWidth::Compact,
        demo: input_55,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-56",
        title: "Timestamp input",
        width: PreviewWidth::Compact,
        demo: input_56,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-57",
        title: "Range input",
        width: PreviewWidth::Compact,
        demo: input_57,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-58",
        title: "Input with tags",
        width: PreviewWidth::Compact,
        demo: input_58,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-59",
        title: "Input with inner tags",
        width: PreviewWidth::Compact,
        demo: input_59,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-60",
        title: "Password with morphing reveal",
        width: PreviewWidth::Compact,
        demo: input_60,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-61",
        title: "Password with Caps Lock warning",
        width: PreviewWidth::Compact,
        demo: input_61,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-62",
        title: "Confirm password with match state",
        width: PreviewWidth::Compact,
        demo: input_62,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-63",
        title: "Segmented strength meter",
        width: PreviewWidth::Compact,
        demo: input_63,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-64",
        title: "Password rule chips",
        width: PreviewWidth::Compact,
        demo: input_64,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-65",
        title: "Password with a generator",
        width: PreviewWidth::Compact,
        demo: input_65,
    },
    ComponentPage {
        category: "input",
        category_name: "Input",
        name: "input-66",
        title: "Waitlist field",
        width: PreviewWidth::Compact,
        demo: input_66,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-01",
        title: "Thinking ring",
        width: PreviewWidth::Wide,
        demo: loading_01,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-02",
        title: "Thinking wave",
        width: PreviewWidth::Wide,
        demo: loading_02,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-03",
        title: "Thinking spark",
        width: PreviewWidth::Wide,
        demo: loading_03,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-04",
        title: "Thinking visor",
        width: PreviewWidth::Wide,
        demo: loading_04,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-05",
        title: "One sweep for every skeleton",
        width: PreviewWidth::Wide,
        demo: loading_05,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-06",
        title: "Skeleton presets",
        width: PreviewWidth::Wide,
        demo: loading_06,
    },
    ComponentPage {
        category: "loading",
        category_name: "Loading",
        name: "loading-07",
        title: "Loading gate",
        width: PreviewWidth::Wide,
        demo: loading_07,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-01",
        title: "Invite people",
        width: PreviewWidth::Full,
        demo: modal_01,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-02",
        title: "Invite with a seat limit",
        width: PreviewWidth::Full,
        demo: modal_02,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-03",
        title: "Invite with a link and a QR code",
        width: PreviewWidth::Full,
        demo: modal_03,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-04",
        title: "Invite into a project",
        width: PreviewWidth::Full,
        demo: modal_04,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-05",
        title: "Share a project",
        width: PreviewWidth::Full,
        demo: modal_05,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-06",
        title: "Manage access",
        width: PreviewWidth::Full,
        demo: modal_06,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-07",
        title: "Workspace access",
        width: PreviewWidth::Full,
        demo: modal_07,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-08",
        title: "Add members from the directory",
        width: PreviewWidth::Full,
        demo: modal_08,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-09",
        title: "Give feedback",
        width: PreviewWidth::Full,
        demo: modal_09,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-10",
        title: "Schedule a meeting",
        width: PreviewWidth::Full,
        demo: modal_10,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-11",
        title: "Search people",
        width: PreviewWidth::Full,
        demo: modal_11,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-12",
        title: "Recent searches",
        width: PreviewWidth::Full,
        demo: modal_12,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-13",
        title: "Delete a workspace",
        width: PreviewWidth::Full,
        demo: modal_13,
    },
    ComponentPage {
        category: "modal",
        category_name: "Modal",
        name: "modal-14",
        title: "Payment record",
        width: PreviewWidth::Full,
        demo: modal_14,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-01",
        title: "Simple navbar",
        width: PreviewWidth::Full,
        demo: navbar_01,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-02",
        title: "Navbar with menus",
        width: PreviewWidth::Full,
        demo: navbar_02,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-03",
        title: "Navbar with underline",
        width: PreviewWidth::Full,
        demo: navbar_03,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-04",
        title: "Store navbar",
        width: PreviewWidth::Full,
        demo: navbar_04,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-05",
        title: "Navbar with account",
        width: PreviewWidth::Full,
        demo: navbar_05,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-06",
        title: "Icon navbar",
        width: PreviewWidth::Full,
        demo: navbar_06,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-07",
        title: "Breadcrumb navbar",
        width: PreviewWidth::Full,
        demo: navbar_07,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-08",
        title: "Two-row navbar",
        width: PreviewWidth::Full,
        demo: navbar_08,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-09",
        title: "Messaging navbar",
        width: PreviewWidth::Full,
        demo: navbar_09,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-10",
        title: "Navbar with voice search",
        width: PreviewWidth::Full,
        demo: navbar_10,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-11",
        title: "Navbar with icon links",
        width: PreviewWidth::Full,
        demo: navbar_11,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-12",
        title: "Centred logo navbar",
        width: PreviewWidth::Full,
        demo: navbar_12,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-13",
        title: "Workspace navbar",
        width: PreviewWidth::Full,
        demo: navbar_13,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-14",
        title: "Team navbar",
        width: PreviewWidth::Full,
        demo: navbar_14,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-15",
        title: "Chat navbar",
        width: PreviewWidth::Full,
        demo: navbar_15,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-16",
        title: "Dashboard navbar",
        width: PreviewWidth::Full,
        demo: navbar_16,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-17",
        title: "Report navbar",
        width: PreviewWidth::Full,
        demo: navbar_17,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-18",
        title: "Editor navbar",
        width: PreviewWidth::Full,
        demo: navbar_18,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-19",
        title: "Document navbar",
        width: PreviewWidth::Full,
        demo: navbar_19,
    },
    ComponentPage {
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-20",
        title: "Server navbar",
        width: PreviewWidth::Full,
        demo: navbar_20,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-01",
        title: "Warning notice",
        width: PreviewWidth::Wide,
        demo: notification_01,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-02",
        title: "Error notice",
        width: PreviewWidth::Wide,
        demo: notification_02,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-03",
        title: "Success notice",
        width: PreviewWidth::Wide,
        demo: notification_03,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-04",
        title: "Info notice",
        width: PreviewWidth::Wide,
        demo: notification_04,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-05",
        title: "Warning notice with link",
        width: PreviewWidth::Wide,
        demo: notification_05,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-06",
        title: "Error notice with link",
        width: PreviewWidth::Wide,
        demo: notification_06,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-07",
        title: "Success notice with link",
        width: PreviewWidth::Wide,
        demo: notification_07,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-08",
        title: "Info notice with link",
        width: PreviewWidth::Wide,
        demo: notification_08,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-09",
        title: "Notice with undo",
        width: PreviewWidth::Wide,
        demo: notification_09,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-10",
        title: "Notice with text actions",
        width: PreviewWidth::Wide,
        demo: notification_10,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-11",
        title: "Warning notice with action",
        width: PreviewWidth::Wide,
        demo: notification_11,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-12",
        title: "Error notice with action",
        width: PreviewWidth::Wide,
        demo: notification_12,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-13",
        title: "Success notice with action",
        width: PreviewWidth::Wide,
        demo: notification_13,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-14",
        title: "Info notice with action",
        width: PreviewWidth::Wide,
        demo: notification_14,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-15",
        title: "Cookie notice",
        width: PreviewWidth::Wide,
        demo: notification_15,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-16",
        title: "Update notice",
        width: PreviewWidth::Wide,
        demo: notification_16,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-17",
        title: "Invitation notice",
        width: PreviewWidth::Wide,
        demo: notification_17,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-18",
        title: "Event notice",
        width: PreviewWidth::Wide,
        demo: notification_18,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-19",
        title: "Error toast with retry",
        width: PreviewWidth::Wide,
        demo: notification_19,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-20",
        title: "Toast with timer",
        width: PreviewWidth::Wide,
        demo: notification_20,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-21",
        title: "Toast with undo",
        width: PreviewWidth::Wide,
        demo: notification_21,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-22",
        title: "Custom toast",
        width: PreviewWidth::Wide,
        demo: notification_22,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-23",
        title: "Inbox with unread states",
        width: PreviewWidth::Wide,
        demo: notification_23,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-24",
        title: "Activity grouped by day",
        width: PreviewWidth::Wide,
        demo: notification_24,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-25",
        title: "Bell with filtered inbox",
        width: PreviewWidth::Wide,
        demo: notification_25,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-26",
        title: "Invitation with its answer",
        width: PreviewWidth::Wide,
        demo: notification_26,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-27",
        title: "Task activity thread",
        width: PreviewWidth::Wide,
        demo: notification_27,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-28",
        title: "Stack of notifications",
        width: PreviewWidth::Wide,
        demo: notification_28,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-29",
        title: "Notices in their tone",
        width: PreviewWidth::Wide,
        demo: notification_29,
    },
    ComponentPage {
        category: "notification",
        category_name: "Notification",
        name: "notification-30",
        title: "Notification preferences",
        width: PreviewWidth::Wide,
        demo: notification_30,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-01",
        title: "Previous and next",
        width: PreviewWidth::Wide,
        demo: pagination_01,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-02",
        title: "Previous and next with arrows",
        width: PreviewWidth::Wide,
        demo: pagination_02,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-03",
        title: "Page count between arrows",
        width: PreviewWidth::Wide,
        demo: pagination_03,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-04",
        title: "Compact page count",
        width: PreviewWidth::Wide,
        demo: pagination_04,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-05",
        title: "Page count with text links",
        width: PreviewWidth::Wide,
        demo: pagination_05,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-06",
        title: "Numbered pages",
        width: PreviewWidth::Wide,
        demo: pagination_06,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-07",
        title: "Numbered pages with first and last",
        width: PreviewWidth::Wide,
        demo: pagination_07,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-08",
        title: "Grouped pages",
        width: PreviewWidth::Wide,
        demo: pagination_08,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-09",
        title: "Pages with results per page",
        width: PreviewWidth::Full,
        demo: pagination_09,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-10",
        title: "Table footer",
        width: PreviewWidth::Full,
        demo: pagination_10,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-11",
        title: "Page select",
        width: PreviewWidth::Wide,
        demo: pagination_11,
    },
    ComponentPage {
        category: "pagination",
        category_name: "Pagination",
        name: "pagination-12",
        title: "Go to page",
        width: PreviewWidth::Wide,
        demo: pagination_12,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-01",
        title: "Filter popover",
        width: PreviewWidth::Compact,
        demo: popover_01,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-02",
        title: "Notifications popover",
        width: PreviewWidth::Compact,
        demo: popover_02,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-03",
        title: "Notifications with avatars",
        width: PreviewWidth::Compact,
        demo: popover_03,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-04",
        title: "Hint popover",
        width: PreviewWidth::Compact,
        demo: popover_04,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-05",
        title: "Tips popover",
        width: PreviewWidth::Compact,
        demo: popover_05,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-06",
        title: "Tips with navigation",
        width: PreviewWidth::Compact,
        demo: popover_06,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-07",
        title: "Share popover",
        width: PreviewWidth::Compact,
        demo: popover_07,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-08",
        title: "Feedback popover",
        width: PreviewWidth::Compact,
        demo: popover_08,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-09",
        title: "Guided tour",
        width: PreviewWidth::Compact,
        demo: popover_09,
    },
    ComponentPage {
        category: "popover",
        category_name: "Popover",
        name: "popover-10",
        title: "Emoji field",
        width: PreviewWidth::Compact,
        demo: popover_10,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-01",
        title: "Prompt with a status tray",
        width: PreviewWidth::Wide,
        demo: prompt_01,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-02",
        title: "Composer with modes",
        width: PreviewWidth::Wide,
        demo: prompt_02,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-03",
        title: "Model picker",
        width: PreviewWidth::Wide,
        demo: prompt_03,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-04",
        title: "Model and effort",
        width: PreviewWidth::Wide,
        demo: prompt_04,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-05",
        title: "Ghost text",
        width: PreviewWidth::Wide,
        demo: prompt_05,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-06",
        title: "Rewrite in place",
        width: PreviewWidth::Wide,
        demo: prompt_06,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-07",
        title: "Prompt templates",
        width: PreviewWidth::Full,
        demo: prompt_07,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-08",
        title: "Ask filter",
        width: PreviewWidth::Full,
        demo: prompt_08,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-09",
        title: "Queued prompts",
        width: PreviewWidth::Wide,
        demo: prompt_09,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-10",
        title: "Conversation list",
        width: PreviewWidth::Wide,
        demo: prompt_10,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-11",
        title: "Prompt deck",
        width: PreviewWidth::Wide,
        demo: prompt_11,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-12",
        title: "Mention picker",
        width: PreviewWidth::Wide,
        demo: prompt_12,
    },
    ComponentPage {
        category: "prompt",
        category_name: "Prompt",
        name: "prompt-13",
        title: "Slash commands",
        width: PreviewWidth::Wide,
        demo: prompt_13,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-01",
        title: "Basic radio group",
        width: PreviewWidth::Compact,
        demo: radio_01,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-02",
        title: "Coloured radio group",
        width: PreviewWidth::Compact,
        demo: radio_02,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-03",
        title: "Disabled radio group",
        width: PreviewWidth::Compact,
        demo: radio_03,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-04",
        title: "Radio group with descriptions",
        width: PreviewWidth::Compact,
        demo: radio_04,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-05",
        title: "Radio with field",
        width: PreviewWidth::Compact,
        demo: radio_05,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-06",
        title: "Review filter",
        width: PreviewWidth::Compact,
        demo: radio_06,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-07",
        title: "Colour swatches",
        width: PreviewWidth::Compact,
        demo: radio_07,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-08",
        title: "Radio cards",
        width: PreviewWidth::Compact,
        demo: radio_08,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-09",
        title: "Payment card picker",
        width: PreviewWidth::Compact,
        demo: radio_09,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-10",
        title: "Provider picker",
        width: PreviewWidth::Compact,
        demo: radio_10,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-11",
        title: "Radio tiles",
        width: PreviewWidth::Compact,
        demo: radio_11,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-12",
        title: "Payment method tiles",
        width: PreviewWidth::Compact,
        demo: radio_12,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-13",
        title: "Option tiles",
        width: PreviewWidth::Compact,
        demo: radio_13,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-14",
        title: "Radio chips",
        width: PreviewWidth::Compact,
        demo: radio_14,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-15",
        title: "Plan list",
        width: PreviewWidth::Compact,
        demo: radio_15,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-16",
        title: "Star rating",
        width: PreviewWidth::Compact,
        demo: radio_16,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-17",
        title: "Mood picker",
        width: PreviewWidth::Compact,
        demo: radio_17,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-18",
        title: "Score scale",
        width: PreviewWidth::Compact,
        demo: radio_18,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-19",
        title: "Theme picker",
        width: PreviewWidth::Wide,
        demo: radio_19,
    },
    ComponentPage {
        category: "radio",
        category_name: "Radio",
        name: "radio-20",
        title: "Billing period toggle",
        width: PreviewWidth::Compact,
        demo: radio_20,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-01",
        title: "Approval prompt",
        width: PreviewWidth::Wide,
        demo: review_01,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-02",
        title: "Permission request",
        width: PreviewWidth::Wide,
        demo: review_02,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-03",
        title: "Autonomy dial",
        width: PreviewWidth::Wide,
        demo: review_03,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-04",
        title: "Diff review",
        width: PreviewWidth::Full,
        demo: review_04,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-05",
        title: "Inline diff",
        width: PreviewWidth::Full,
        demo: review_05,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-06",
        title: "Change summary",
        width: PreviewWidth::Wide,
        demo: review_06,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-07",
        title: "Branch graph",
        width: PreviewWidth::Full,
        demo: review_07,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-08",
        title: "Branch conflicts",
        width: PreviewWidth::Full,
        demo: review_08,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-09",
        title: "Extraction review",
        width: PreviewWidth::Full,
        demo: review_09,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-10",
        title: "Computer use viewer",
        width: PreviewWidth::Full,
        demo: review_10,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-11",
        title: "Prose diff",
        width: PreviewWidth::Wide,
        demo: review_11,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-12",
        title: "Agent question",
        width: PreviewWidth::Wide,
        demo: review_12,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-13",
        title: "Staged action",
        width: PreviewWidth::Wide,
        demo: review_13,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-14",
        title: "Secret request",
        width: PreviewWidth::Wide,
        demo: review_14,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-15",
        title: "Guardrail check",
        width: PreviewWidth::Wide,
        demo: review_15,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-16",
        title: "Checkpoint rewind",
        width: PreviewWidth::Wide,
        demo: review_16,
    },
    ComponentPage {
        category: "review",
        category_name: "Review",
        name: "review-17",
        title: "Connect an app",
        width: PreviewWidth::Wide,
        demo: review_17,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-01",
        title: "Tool calls",
        width: PreviewWidth::Wide,
        demo: run_01,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-03",
        title: "Run in sentences",
        width: PreviewWidth::Wide,
        demo: run_03,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-02",
        title: "Trace waterfall",
        width: PreviewWidth::Full,
        demo: run_02,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-05",
        title: "Context window bar",
        width: PreviewWidth::Wide,
        demo: run_05,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-06",
        title: "Context cells",
        width: PreviewWidth::Wide,
        demo: run_06,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-04",
        title: "Agent terminal",
        width: PreviewWidth::Full,
        demo: run_04,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-07",
        title: "Context ring",
        width: PreviewWidth::Wide,
        demo: run_07,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-08",
        title: "Context treemap",
        width: PreviewWidth::Wide,
        demo: run_08,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-09",
        title: "Usage by model",
        width: PreviewWidth::Wide,
        demo: run_09,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-10",
        title: "Agent health",
        width: PreviewWidth::Wide,
        demo: run_10,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-11",
        title: "Error and retry",
        width: PreviewWidth::Wide,
        demo: run_11,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-12",
        title: "Cost tracker",
        width: PreviewWidth::Wide,
        demo: run_12,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-13",
        title: "Sandbox preview",
        width: PreviewWidth::Wide,
        demo: run_13,
    },
    ComponentPage {
        category: "run",
        category_name: "Run",
        name: "run-14",
        title: "Background tasks",
        width: PreviewWidth::Wide,
        demo: run_14,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-01",
        title: "Native select",
        width: PreviewWidth::Compact,
        demo: select_01,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-02",
        title: "Native select with placeholder",
        width: PreviewWidth::Compact,
        demo: select_02,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-03",
        title: "Native select with icon",
        width: PreviewWidth::Compact,
        demo: select_03,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-04",
        title: "Native select with hint",
        width: PreviewWidth::Compact,
        demo: select_04,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-05",
        title: "Native select with brand outline",
        width: PreviewWidth::Compact,
        demo: select_05,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-06",
        title: "Native select with error",
        width: PreviewWidth::Compact,
        demo: select_06,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-07",
        title: "Filled native select",
        width: PreviewWidth::Compact,
        demo: select_07,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-08",
        title: "Disabled native select",
        width: PreviewWidth::Compact,
        demo: select_08,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-09",
        title: "Required native select",
        width: PreviewWidth::Compact,
        demo: select_09,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-10",
        title: "Auto-width native select",
        width: PreviewWidth::Compact,
        demo: select_10,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-11",
        title: "Native select with groups",
        width: PreviewWidth::Compact,
        demo: select_11,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-12",
        title: "Native time zone select",
        width: PreviewWidth::Compact,
        demo: select_12,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-13",
        title: "Native select with floating label",
        width: PreviewWidth::Compact,
        demo: select_13,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-14",
        title: "Native select with inset label",
        width: PreviewWidth::Compact,
        demo: select_14,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-15",
        title: "Select",
        width: PreviewWidth::Compact,
        demo: select_15,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-16",
        title: "Select with placeholder",
        width: PreviewWidth::Compact,
        demo: select_16,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-17",
        title: "Select with icon",
        width: PreviewWidth::Compact,
        demo: select_17,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-18",
        title: "Select with hint",
        width: PreviewWidth::Compact,
        demo: select_18,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-19",
        title: "Select with brand outline",
        width: PreviewWidth::Compact,
        demo: select_19,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-20",
        title: "Select with error",
        width: PreviewWidth::Compact,
        demo: select_20,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-21",
        title: "Filled select",
        width: PreviewWidth::Compact,
        demo: select_21,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-22",
        title: "Disabled select",
        width: PreviewWidth::Compact,
        demo: select_22,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-23",
        title: "Required select",
        width: PreviewWidth::Compact,
        demo: select_23,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-24",
        title: "Auto-width select",
        width: PreviewWidth::Compact,
        demo: select_24,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-25",
        title: "Select with groups",
        width: PreviewWidth::Compact,
        demo: select_25,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-26",
        title: "Select with separator",
        width: PreviewWidth::Compact,
        demo: select_26,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-27",
        title: "Select with disabled options",
        width: PreviewWidth::Compact,
        demo: select_27,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-28",
        title: "Select with floating label",
        width: PreviewWidth::Compact,
        demo: select_28,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-29",
        title: "Select with inset label",
        width: PreviewWidth::Compact,
        demo: select_29,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-30",
        title: "Time zone select",
        width: PreviewWidth::Compact,
        demo: select_30,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-31",
        title: "Select with end mark",
        width: PreviewWidth::Compact,
        demo: select_31,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-32",
        title: "Status select",
        width: PreviewWidth::Compact,
        demo: select_32,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-33",
        title: "Select with prefix",
        width: PreviewWidth::Compact,
        demo: select_33,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-34",
        title: "Select with icons",
        width: PreviewWidth::Compact,
        demo: select_34,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-35",
        title: "Select with icons and end mark",
        width: PreviewWidth::Compact,
        demo: select_35,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-36",
        title: "Select with descriptions",
        width: PreviewWidth::Compact,
        demo: select_36,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-37",
        title: "Country select",
        width: PreviewWidth::Compact,
        demo: select_37,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-38",
        title: "Select with avatars",
        width: PreviewWidth::Compact,
        demo: select_38,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-39",
        title: "Select with initials",
        width: PreviewWidth::Compact,
        demo: select_39,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-40",
        title: "Select with portraits",
        width: PreviewWidth::Compact,
        demo: select_40,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-41",
        title: "Searchable select",
        width: PreviewWidth::Compact,
        demo: select_41,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-42",
        title: "Organization switcher",
        width: PreviewWidth::Compact,
        demo: select_42,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-43",
        title: "Searchable time zone select",
        width: PreviewWidth::Compact,
        demo: select_43,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-44",
        title: "Searchable country select",
        width: PreviewWidth::Compact,
        demo: select_44,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-45",
        title: "Searchable select with counts",
        width: PreviewWidth::Compact,
        demo: select_45,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-46",
        title: "Multiselect",
        width: PreviewWidth::Compact,
        demo: select_46,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-47",
        title: "Multiselect with clear",
        width: PreviewWidth::Compact,
        demo: select_47,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-48",
        title: "Native multiple select",
        width: PreviewWidth::Compact,
        demo: select_48,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-49",
        title: "Listbox",
        width: PreviewWidth::Compact,
        demo: select_49,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-50",
        title: "Multiple listbox",
        width: PreviewWidth::Compact,
        demo: select_50,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-51",
        title: "Listbox with groups",
        width: PreviewWidth::Compact,
        demo: select_51,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-52",
        title: "Popup around the pointer",
        width: PreviewWidth::Compact,
        demo: select_52,
    },
    ComponentPage {
        category: "select",
        category_name: "Select",
        name: "select-53",
        title: "Settings as a sentence",
        width: PreviewWidth::Compact,
        demo: select_53,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-01",
        title: "Basic slider",
        width: PreviewWidth::Compact,
        demo: slider_01,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-02",
        title: "Disabled slider",
        width: PreviewWidth::Compact,
        demo: slider_02,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-03",
        title: "Slider with square thumb",
        width: PreviewWidth::Compact,
        demo: slider_03,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-04",
        title: "Slider with solid thumb",
        width: PreviewWidth::Compact,
        demo: slider_04,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-05",
        title: "Slider with narrow thumb",
        width: PreviewWidth::Compact,
        demo: slider_05,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-06",
        title: "Slider with reference labels",
        width: PreviewWidth::Compact,
        demo: slider_06,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-07",
        title: "Slider with ticks",
        width: PreviewWidth::Compact,
        demo: slider_07,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-08",
        title: "Slider with value",
        width: PreviewWidth::Compact,
        demo: slider_08,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-09",
        title: "Slider with end labels",
        width: PreviewWidth::Compact,
        demo: slider_09,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-10",
        title: "Slider with value bubble",
        width: PreviewWidth::Compact,
        demo: slider_10,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-11",
        title: "Range slider",
        width: PreviewWidth::Compact,
        demo: slider_11,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-12",
        title: "Range slider with values",
        width: PreviewWidth::Compact,
        demo: slider_12,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-13",
        title: "Volume slider",
        width: PreviewWidth::Compact,
        demo: slider_13,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-14",
        title: "Slider with three thumbs",
        width: PreviewWidth::Wide,
        demo: slider_14,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-15",
        title: "Slider with reset",
        width: PreviewWidth::Compact,
        demo: slider_15,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-16",
        title: "Slider with input",
        width: PreviewWidth::Compact,
        demo: slider_16,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-17",
        title: "Rating slider",
        width: PreviewWidth::Compact,
        demo: slider_17,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-18",
        title: "Rating slider with face",
        width: PreviewWidth::Compact,
        demo: slider_18,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-19",
        title: "Range slider with inputs",
        width: PreviewWidth::Compact,
        demo: slider_19,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-20",
        title: "Slider with steppers",
        width: PreviewWidth::Compact,
        demo: slider_20,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-21",
        title: "Price range with apply",
        width: PreviewWidth::Compact,
        demo: slider_21,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-22",
        title: "Vertical slider",
        width: PreviewWidth::Compact,
        demo: slider_22,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-23",
        title: "Vertical slider with input",
        width: PreviewWidth::Compact,
        demo: slider_23,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-24",
        title: "Vertical range slider",
        width: PreviewWidth::Compact,
        demo: slider_24,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-25",
        title: "Position sliders",
        width: PreviewWidth::Compact,
        demo: slider_25,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-26",
        title: "Price slider with histogram",
        width: PreviewWidth::Compact,
        demo: slider_26,
    },
    ComponentPage {
        category: "slider",
        category_name: "Slider",
        name: "slider-27",
        title: "Equalizer",
        width: PreviewWidth::Wide,
        demo: slider_27,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-01",
        title: "Numbered stepper",
        width: PreviewWidth::Full,
        demo: stepper_01,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-02",
        title: "Stepper with checks",
        width: PreviewWidth::Full,
        demo: stepper_02,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-03",
        title: "Compact stepper",
        width: PreviewWidth::Full,
        demo: stepper_03,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-04",
        title: "Controlled stepper",
        width: PreviewWidth::Full,
        demo: stepper_04,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-05",
        title: "Stepper with loading",
        width: PreviewWidth::Full,
        demo: stepper_05,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-06",
        title: "Mixed stepper",
        width: PreviewWidth::Full,
        demo: stepper_06,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-07",
        title: "Labelled bars",
        width: PreviewWidth::Full,
        demo: stepper_07,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-08",
        title: "Paginated stepper",
        width: PreviewWidth::Full,
        demo: stepper_08,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-09",
        title: "Progress stepper",
        width: PreviewWidth::Full,
        demo: stepper_09,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-10",
        title: "Stepper with descriptions",
        width: PreviewWidth::Full,
        demo: stepper_10,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-11",
        title: "Inline titles",
        width: PreviewWidth::Full,
        demo: stepper_11,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-12",
        title: "Inline titles and descriptions",
        width: PreviewWidth::Full,
        demo: stepper_12,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-13",
        title: "Titles before steps",
        width: PreviewWidth::Full,
        demo: stepper_13,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-14",
        title: "Vertical stepper",
        width: PreviewWidth::Wide,
        demo: stepper_14,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-15",
        title: "Controlled vertical stepper",
        width: PreviewWidth::Wide,
        demo: stepper_15,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-16",
        title: "Vertical stepper with titles",
        width: PreviewWidth::Wide,
        demo: stepper_16,
    },
    ComponentPage {
        category: "stepper",
        category_name: "Stepper",
        name: "stepper-17",
        title: "Vertical stepper with descriptions",
        width: PreviewWidth::Wide,
        demo: stepper_17,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-01",
        title: "Checklist with progress ring",
        width: PreviewWidth::Wide,
        demo: subtask_01,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-02",
        title: "Inline add",
        width: PreviewWidth::Wide,
        demo: subtask_02,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-03",
        title: "Reorder by drag",
        width: PreviewWidth::Wide,
        demo: subtask_03,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-04",
        title: "Status and assignees",
        width: PreviewWidth::Wide,
        demo: subtask_04,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-05",
        title: "Nested sub-tasks",
        width: PreviewWidth::Wide,
        demo: subtask_05,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-06",
        title: "Collapsed summary",
        width: PreviewWidth::Wide,
        demo: subtask_06,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-07",
        title: "Convert a note line",
        width: PreviewWidth::Wide,
        demo: subtask_07,
    },
    ComponentPage {
        category: "subtask",
        category_name: "Sub-task",
        name: "subtask-08",
        title: "Live list",
        width: PreviewWidth::Wide,
        demo: subtask_08,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-01",
        title: "Basic switch",
        width: PreviewWidth::Compact,
        demo: switch_01,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-02",
        title: "Small switch",
        width: PreviewWidth::Compact,
        demo: switch_02,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-03",
        title: "Coloured switch",
        width: PreviewWidth::Compact,
        demo: switch_03,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-04",
        title: "Disabled switch",
        width: PreviewWidth::Compact,
        demo: switch_04,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-05",
        title: "Square switch",
        width: PreviewWidth::Compact,
        demo: switch_05,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-06",
        title: "Thin track switch",
        width: PreviewWidth::Compact,
        demo: switch_06,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-07",
        title: "Outlined track switch",
        width: PreviewWidth::Compact,
        demo: switch_07,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-08",
        title: "Switch with state label",
        width: PreviewWidth::Compact,
        demo: switch_08,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-09",
        title: "Switch between labels",
        width: PreviewWidth::Compact,
        demo: switch_09,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-10",
        title: "Switch with icon",
        width: PreviewWidth::Compact,
        demo: switch_10,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-11",
        title: "Switch between icons",
        width: PreviewWidth::Compact,
        demo: switch_11,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-12",
        title: "Segmented switch",
        width: PreviewWidth::Compact,
        demo: switch_12,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-13",
        title: "Wide icon switch",
        width: PreviewWidth::Compact,
        demo: switch_13,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-14",
        title: "Wide labelled switch",
        width: PreviewWidth::Compact,
        demo: switch_14,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-15",
        title: "Switch card",
        width: PreviewWidth::Compact,
        demo: switch_15,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-16",
        title: "Payment card switch",
        width: PreviewWidth::Compact,
        demo: switch_16,
    },
    ComponentPage {
        category: "switch",
        category_name: "Switch",
        name: "switch-17",
        title: "Integration switch",
        width: PreviewWidth::Compact,
        demo: switch_17,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-01",
        title: "Basic table",
        width: PreviewWidth::Full,
        demo: table_01,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-02",
        title: "Table with avatars",
        width: PreviewWidth::Full,
        demo: table_02,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-03",
        title: "Table without row lines",
        width: PreviewWidth::Full,
        demo: table_03,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-04",
        title: "Striped table",
        width: PreviewWidth::Full,
        demo: table_04,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-05",
        title: "Table with column lines",
        width: PreviewWidth::Full,
        demo: table_05,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-06",
        title: "Dense table",
        width: PreviewWidth::Full,
        demo: table_06,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-07",
        title: "Selectable rows",
        width: PreviewWidth::Full,
        demo: table_07,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-08",
        title: "Card table",
        width: PreviewWidth::Full,
        demo: table_08,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-09",
        title: "Vertical table",
        width: PreviewWidth::Full,
        demo: table_09,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-10",
        title: "Sticky header table",
        width: PreviewWidth::Full,
        demo: table_10,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-11",
        title: "Availability matrix",
        width: PreviewWidth::Full,
        demo: table_11,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-12",
        title: "Basic data table",
        width: PreviewWidth::Full,
        demo: table_12,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-13",
        title: "Filterable data table",
        width: PreviewWidth::Full,
        demo: table_13,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-14",
        title: "Resizable columns",
        width: PreviewWidth::Full,
        demo: table_14,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-15",
        title: "Pinnable columns",
        width: PreviewWidth::Full,
        demo: table_15,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-16",
        title: "Reorderable columns",
        width: PreviewWidth::Full,
        demo: table_16,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-17",
        title: "Expandable rows",
        width: PreviewWidth::Full,
        demo: table_17,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-18",
        title: "Paginated table",
        width: PreviewWidth::Full,
        demo: table_18,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-19",
        title: "Numbered pagination",
        width: PreviewWidth::Full,
        demo: table_19,
    },
    ComponentPage {
        category: "table",
        category_name: "Table",
        name: "table-20",
        title: "Complete data table",
        width: PreviewWidth::Full,
        demo: table_20,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-01",
        title: "Segmented tabs",
        width: PreviewWidth::Wide,
        demo: tabs_01,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-02",
        title: "Ghost tabs",
        width: PreviewWidth::Wide,
        demo: tabs_02,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-03",
        title: "Pill tabs",
        width: PreviewWidth::Wide,
        demo: tabs_03,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-04",
        title: "Underline tabs",
        width: PreviewWidth::Wide,
        demo: tabs_04,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-05",
        title: "Underline tabs with hover",
        width: PreviewWidth::Wide,
        demo: tabs_05,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-06",
        title: "Grouped tabs",
        width: PreviewWidth::Wide,
        demo: tabs_06,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-07",
        title: "Folder tabs",
        width: PreviewWidth::Wide,
        demo: tabs_07,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-08",
        title: "Segmented tabs with icons and badges",
        width: PreviewWidth::Wide,
        demo: tabs_08,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-09",
        title: "Pill tabs with icons",
        width: PreviewWidth::Wide,
        demo: tabs_09,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-10",
        title: "Grouped tabs with icons",
        width: PreviewWidth::Wide,
        demo: tabs_10,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-11",
        title: "Folder tabs with icons",
        width: PreviewWidth::Wide,
        demo: tabs_11,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-12",
        title: "Scrolling underline tabs",
        width: PreviewWidth::Wide,
        demo: tabs_12,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-13",
        title: "Stacked underline tabs",
        width: PreviewWidth::Wide,
        demo: tabs_13,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-14",
        title: "Tabs with counts",
        width: PreviewWidth::Wide,
        demo: tabs_14,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-15",
        title: "Icon tabs with tooltips",
        width: PreviewWidth::Wide,
        demo: tabs_15,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-16",
        title: "Vertical icon tabs with tooltips",
        width: PreviewWidth::Wide,
        demo: tabs_16,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-17",
        title: "Vertical segmented tabs",
        width: PreviewWidth::Wide,
        demo: tabs_17,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-18",
        title: "Vertical underline tabs",
        width: PreviewWidth::Wide,
        demo: tabs_18,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-19",
        title: "Vertical tabs with icons",
        width: PreviewWidth::Wide,
        demo: tabs_19,
    },
    ComponentPage {
        category: "tabs",
        category_name: "Tabs",
        name: "tabs-20",
        title: "Vertical ghost tabs",
        width: PreviewWidth::Wide,
        demo: tabs_20,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-01",
        title: "Team card",
        width: PreviewWidth::Wide,
        demo: teams_01,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-02",
        title: "Team switcher",
        width: PreviewWidth::Compact,
        demo: teams_02,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-03",
        title: "Member row",
        width: PreviewWidth::Full,
        demo: teams_03,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-04",
        title: "Members with roles",
        width: PreviewWidth::Wide,
        demo: teams_04,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-05",
        title: "Empty team that invites",
        width: PreviewWidth::Wide,
        demo: teams_05,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-06",
        title: "Team settings",
        width: PreviewWidth::Full,
        demo: teams_06,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-07",
        title: "Member card that flips",
        width: PreviewWidth::Compact,
        demo: teams_07,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-08",
        title: "Workload per member",
        width: PreviewWidth::Wide,
        demo: teams_08,
    },
    ComponentPage {
        category: "teams",
        category_name: "Teams",
        name: "teams-09",
        title: "Team picker with search",
        width: PreviewWidth::Wide,
        demo: teams_09,
    },
    ComponentPage {
        category: "text-effect",
        category_name: "Text effect",
        name: "text-effect-01",
        title: "Typewriter",
        width: PreviewWidth::Wide,
        demo: text_effect_01,
    },
    ComponentPage {
        category: "text-effect",
        category_name: "Text effect",
        name: "text-effect-02",
        title: "Slice text",
        width: PreviewWidth::Wide,
        demo: text_effect_02,
    },
    ComponentPage {
        category: "text-effect",
        category_name: "Text effect",
        name: "text-effect-03",
        title: "Lit find",
        width: PreviewWidth::Wide,
        demo: text_effect_03,
    },
    ComponentPage {
        category: "text-effect",
        category_name: "Text effect",
        name: "text-effect-04",
        title: "Glyph art",
        width: PreviewWidth::Wide,
        demo: text_effect_04,
    },
    ComponentPage {
        category: "text-effect",
        category_name: "Text effect",
        name: "text-effect-05",
        title: "Perspective swap",
        width: PreviewWidth::Wide,
        demo: text_effect_05,
    },
    ComponentPage {
        category: "text-effect",
        category_name: "Text effect",
        name: "text-effect-06",
        title: "Rolling letters",
        width: PreviewWidth::Wide,
        demo: text_effect_06,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-01",
        title: "Basic textarea",
        width: PreviewWidth::Compact,
        demo: textarea_01,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-02",
        title: "Required textarea",
        width: PreviewWidth::Compact,
        demo: textarea_02,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-03",
        title: "Textarea with hint",
        width: PreviewWidth::Compact,
        demo: textarea_03,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-04",
        title: "Optional textarea",
        width: PreviewWidth::Compact,
        demo: textarea_04,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-05",
        title: "Textarea with brand focus",
        width: PreviewWidth::Compact,
        demo: textarea_05,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-06",
        title: "Textarea with error",
        width: PreviewWidth::Compact,
        demo: textarea_06,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-07",
        title: "Filled textarea",
        width: PreviewWidth::Compact,
        demo: textarea_07,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-08",
        title: "Compact textarea",
        width: PreviewWidth::Compact,
        demo: textarea_08,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-09",
        title: "Disabled textarea",
        width: PreviewWidth::Compact,
        demo: textarea_09,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-10",
        title: "Textarea with button",
        width: PreviewWidth::Compact,
        demo: textarea_10,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-11",
        title: "Textarea with end button",
        width: PreviewWidth::Compact,
        demo: textarea_11,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-12",
        title: "Textarea with full-width button",
        width: PreviewWidth::Compact,
        demo: textarea_12,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-13",
        title: "Textarea with overlapping label",
        width: PreviewWidth::Compact,
        demo: textarea_13,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-14",
        title: "Textarea with floating label",
        width: PreviewWidth::Compact,
        demo: textarea_14,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-15",
        title: "Textarea with inset label",
        width: PreviewWidth::Compact,
        demo: textarea_15,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-16",
        title: "Textarea with character limit",
        width: PreviewWidth::Compact,
        demo: textarea_16,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-17",
        title: "Fixed-height textarea",
        width: PreviewWidth::Compact,
        demo: textarea_17,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-18",
        title: "Read-only textarea",
        width: PreviewWidth::Compact,
        demo: textarea_18,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-19",
        title: "Auto-growing textarea",
        width: PreviewWidth::Compact,
        demo: textarea_19,
    },
    ComponentPage {
        category: "textarea",
        category_name: "Textarea",
        name: "textarea-20",
        title: "Rewind",
        width: PreviewWidth::Compact,
        demo: textarea_20,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-01",
        title: "Milestone timeline",
        width: PreviewWidth::Wide,
        demo: timeline_01,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-02",
        title: "Dates on the side",
        width: PreviewWidth::Wide,
        demo: timeline_02,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-03",
        title: "Timeline with dates",
        width: PreviewWidth::Wide,
        demo: timeline_03,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-04",
        title: "Pull request timeline",
        width: PreviewWidth::Wide,
        demo: timeline_04,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-05",
        title: "Checked timeline",
        width: PreviewWidth::Wide,
        demo: timeline_05,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-06",
        title: "Timeline with icons",
        width: PreviewWidth::Wide,
        demo: timeline_06,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-07",
        title: "Comment timeline",
        width: PreviewWidth::Wide,
        demo: timeline_07,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-08",
        title: "Alternating timeline",
        width: PreviewWidth::Wide,
        demo: timeline_08,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-09",
        title: "Event log",
        width: PreviewWidth::Wide,
        demo: timeline_09,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-10",
        title: "Activity feed",
        width: PreviewWidth::Wide,
        demo: timeline_10,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-11",
        title: "Horizontal timeline",
        width: PreviewWidth::Full,
        demo: timeline_11,
    },
    ComponentPage {
        category: "timeline",
        category_name: "Timeline",
        name: "timeline-12",
        title: "Horizontal timeline, dates above",
        width: PreviewWidth::Full,
        demo: timeline_12,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-01",
        title: "Basic tooltip",
        width: PreviewWidth::Compact,
        demo: tooltip_01,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-02",
        title: "Dark tooltip",
        width: PreviewWidth::Compact,
        demo: tooltip_02,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-03",
        title: "Tooltip on a disabled button",
        width: PreviewWidth::Compact,
        demo: tooltip_03,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-04",
        title: "Hover card with a title",
        width: PreviewWidth::Compact,
        demo: tooltip_04,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-05",
        title: "Hover card with an icon",
        width: PreviewWidth::Compact,
        demo: tooltip_05,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-06",
        title: "Hover card with a cover",
        width: PreviewWidth::Compact,
        demo: tooltip_06,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-07",
        title: "Tooltips on four sides",
        width: PreviewWidth::Compact,
        demo: tooltip_07,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-08",
        title: "Hover card with stats",
        width: PreviewWidth::Compact,
        demo: tooltip_08,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-09",
        title: "Chart readout",
        width: PreviewWidth::Wide,
        demo: tooltip_09,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-10",
        title: "Profile hover card",
        width: PreviewWidth::Compact,
        demo: tooltip_10,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-11",
        title: "Person hover card",
        width: PreviewWidth::Compact,
        demo: tooltip_11,
    },
    ComponentPage {
        category: "tooltip",
        category_name: "Tooltip",
        name: "tooltip-12",
        title: "Article hover card",
        width: PreviewWidth::Compact,
        demo: tooltip_12,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-01",
        title: "Basic tree",
        width: PreviewWidth::Compact,
        demo: tree_01,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-02",
        title: "Tree with guide lines",
        width: PreviewWidth::Compact,
        demo: tree_02,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-03",
        title: "Tree with icons",
        width: PreviewWidth::Compact,
        demo: tree_03,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-04",
        title: "Chevron on the right",
        width: PreviewWidth::Compact,
        demo: tree_04,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-05",
        title: "Drag and drop tree",
        width: PreviewWidth::Compact,
        demo: tree_05,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-06",
        title: "Renamable tree",
        width: PreviewWidth::Compact,
        demo: tree_06,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-07",
        title: "Searchable tree",
        width: PreviewWidth::Compact,
        demo: tree_07,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-08",
        title: "Filterable tree",
        width: PreviewWidth::Compact,
        demo: tree_08,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-09",
        title: "Double-click to open",
        width: PreviewWidth::Compact,
        demo: tree_09,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-10",
        title: "Expand and collapse all",
        width: PreviewWidth::Compact,
        demo: tree_10,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-11",
        title: "File explorer",
        width: PreviewWidth::Compact,
        demo: tree_11,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-12",
        title: "Navigation tree",
        width: PreviewWidth::Compact,
        demo: tree_12,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-13",
        title: "Checkboxes on the right",
        width: PreviewWidth::Compact,
        demo: tree_13,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-14",
        title: "Checkboxes on the left",
        width: PreviewWidth::Compact,
        demo: tree_14,
    },
    ComponentPage {
        category: "tree",
        category_name: "Tree",
        name: "tree-15",
        title: "Checkable folders",
        width: PreviewWidth::Compact,
        demo: tree_15,
    },
    ComponentPage {
        category: "voice",
        category_name: "Voice",
        name: "voice-01",
        title: "Voice orb",
        width: PreviewWidth::Wide,
        demo: voice_01,
    },
    ComponentPage {
        category: "voice",
        category_name: "Voice",
        name: "voice-02",
        title: "Voice note",
        width: PreviewWidth::Wide,
        demo: voice_02,
    },
    ComponentPage {
        category: "voice",
        category_name: "Voice",
        name: "voice-03",
        title: "Dictation",
        width: PreviewWidth::Wide,
        demo: voice_03,
    },
    ComponentPage {
        category: "voice",
        category_name: "Voice",
        name: "voice-04",
        title: "Particle orb",
        width: PreviewWidth::Wide,
        demo: voice_04,
    },
    ComponentPage {
        category: "voice",
        category_name: "Voice",
        name: "voice-05",
        title: "Sound ring",
        width: PreviewWidth::Wide,
        demo: voice_05,
    },
];

fn accordion_01() -> Element {
    rsx! {
        Accordion01 {}
    }
}

fn accordion_02() -> Element {
    rsx! {
        Accordion02 {}
    }
}

fn accordion_03() -> Element {
    rsx! {
        Accordion03 {}
    }
}

fn accordion_04() -> Element {
    rsx! {
        Accordion04 {}
    }
}

fn accordion_05() -> Element {
    rsx! {
        Accordion05 {}
    }
}

fn accordion_06() -> Element {
    rsx! {
        Accordion06 {}
    }
}

fn accordion_07() -> Element {
    rsx! {
        Accordion07 {}
    }
}

fn accordion_08() -> Element {
    rsx! {
        Accordion08 {}
    }
}

fn accordion_09() -> Element {
    rsx! {
        Accordion09 {}
    }
}

fn accordion_10() -> Element {
    rsx! {
        Accordion10 {}
    }
}

fn accordion_11() -> Element {
    rsx! {
        Accordion11 {}
    }
}

fn accordion_12() -> Element {
    rsx! {
        Accordion12 {}
    }
}

fn accordion_13() -> Element {
    rsx! {
        Accordion13 {}
    }
}

fn accordion_14() -> Element {
    rsx! {
        Accordion14 {}
    }
}

fn accordion_15() -> Element {
    rsx! {
        Accordion15 {}
    }
}

fn accordion_16() -> Element {
    rsx! {
        Accordion16 {}
    }
}

fn accordion_17() -> Element {
    rsx! {
        Accordion17 {}
    }
}

fn accordion_18() -> Element {
    rsx! {
        Accordion18 {}
    }
}

fn accordion_19() -> Element {
    rsx! {
        Accordion19 {}
    }
}

fn accordion_20() -> Element {
    rsx! {
        Accordion20 {}
    }
}

fn activity_01() -> Element {
    rsx! {
        Activity01 {}
    }
}

fn activity_02() -> Element {
    rsx! {
        Activity02 {}
    }
}

fn activity_03() -> Element {
    rsx! {
        Activity03 {}
    }
}

fn activity_04() -> Element {
    rsx! {
        Activity04 {}
    }
}

fn activity_05() -> Element {
    rsx! {
        Activity05 {}
    }
}

fn activity_06() -> Element {
    rsx! {
        Activity06 {}
    }
}

fn activity_07() -> Element {
    rsx! {
        Activity07 {}
    }
}

fn agent_01() -> Element {
    rsx! {
        Agent01 {}
    }
}

fn agent_02() -> Element {
    rsx! {
        Agent02 {}
    }
}

fn agent_03() -> Element {
    rsx! {
        Agent03 {}
    }
}

fn agent_04() -> Element {
    rsx! {
        Agent04 {}
    }
}

fn agent_05() -> Element {
    rsx! {
        Agent05 {}
    }
}

fn agent_06() -> Element {
    rsx! {
        Agent06 {}
    }
}

fn agent_07() -> Element {
    rsx! {
        Agent07 {}
    }
}

fn agent_08() -> Element {
    rsx! {
        Agent08 {}
    }
}

fn agent_09() -> Element {
    rsx! {
        Agent09 {}
    }
}

fn agent_10() -> Element {
    rsx! {
        Agent10 {}
    }
}

fn agent_11() -> Element {
    rsx! {
        Agent11 {}
    }
}

fn agent_12() -> Element {
    rsx! {
        Agent12 {}
    }
}

fn agent_13() -> Element {
    rsx! {
        Agent13 {}
    }
}

fn alert_01() -> Element {
    rsx! {
        Alert01 {}
    }
}

fn alert_02() -> Element {
    rsx! {
        Alert02 {}
    }
}

fn alert_03() -> Element {
    rsx! {
        Alert03 {}
    }
}

fn alert_04() -> Element {
    rsx! {
        Alert04 {}
    }
}

fn alert_05() -> Element {
    rsx! {
        Alert05 {}
    }
}

fn alert_06() -> Element {
    rsx! {
        Alert06 {}
    }
}

fn alert_07() -> Element {
    rsx! {
        Alert07 {}
    }
}

fn alert_08() -> Element {
    rsx! {
        Alert08 {}
    }
}

fn alert_09() -> Element {
    rsx! {
        Alert09 {}
    }
}

fn alert_10() -> Element {
    rsx! {
        Alert10 {}
    }
}

fn alert_11() -> Element {
    rsx! {
        Alert11 {}
    }
}

fn alert_12() -> Element {
    rsx! {
        Alert12 {}
    }
}

fn answer_01() -> Element {
    rsx! {
        Answer01 {}
    }
}

fn answer_02() -> Element {
    rsx! {
        Answer02 {}
    }
}

fn answer_03() -> Element {
    rsx! {
        Answer03 {}
    }
}

fn answer_04() -> Element {
    rsx! {
        Answer04 {}
    }
}

fn answer_05() -> Element {
    rsx! {
        Answer05 {}
    }
}

fn answer_06() -> Element {
    rsx! {
        Answer06 {}
    }
}

fn answer_07() -> Element {
    rsx! {
        Answer07 {}
    }
}

fn answer_08() -> Element {
    rsx! {
        Answer08 {}
    }
}

fn aside_01() -> Element {
    rsx! {
        Aside01 {}
    }
}

fn aside_02() -> Element {
    rsx! {
        Aside02 {}
    }
}

fn aside_03() -> Element {
    rsx! {
        Aside03 {}
    }
}

fn aside_04() -> Element {
    rsx! {
        Aside04 {}
    }
}

fn aside_05() -> Element {
    rsx! {
        Aside05 {}
    }
}

fn aside_06() -> Element {
    rsx! {
        Aside06 {}
    }
}

fn aside_07() -> Element {
    rsx! {
        Aside07 {}
    }
}

fn avatar_01() -> Element {
    rsx! {
        Avatar01 {}
    }
}

fn avatar_02() -> Element {
    rsx! {
        Avatar02 {}
    }
}

fn avatar_03() -> Element {
    rsx! {
        Avatar03 {}
    }
}

fn avatar_04() -> Element {
    rsx! {
        Avatar04 {}
    }
}

fn avatar_05() -> Element {
    rsx! {
        Avatar05 {}
    }
}

fn avatar_06() -> Element {
    rsx! {
        Avatar06 {}
    }
}

fn avatar_07() -> Element {
    rsx! {
        Avatar07 {}
    }
}

fn avatar_08() -> Element {
    rsx! {
        Avatar08 {}
    }
}

fn avatar_09() -> Element {
    rsx! {
        Avatar09 {}
    }
}

fn avatar_10() -> Element {
    rsx! {
        Avatar10 {}
    }
}

fn avatar_11() -> Element {
    rsx! {
        Avatar11 {}
    }
}

fn avatar_12() -> Element {
    rsx! {
        Avatar12 {}
    }
}

fn avatar_13() -> Element {
    rsx! {
        Avatar13 {}
    }
}

fn avatar_14() -> Element {
    rsx! {
        Avatar14 {}
    }
}

fn avatar_15() -> Element {
    rsx! {
        Avatar15 {}
    }
}

fn avatar_16() -> Element {
    rsx! {
        Avatar16 {}
    }
}

fn avatar_17() -> Element {
    rsx! {
        Avatar17 {}
    }
}

fn avatar_18() -> Element {
    rsx! {
        Avatar18 {}
    }
}

fn avatar_19() -> Element {
    rsx! {
        Avatar19 {}
    }
}

fn avatar_20() -> Element {
    rsx! {
        Avatar20 {}
    }
}

fn avatar_21() -> Element {
    rsx! {
        Avatar21 {}
    }
}

fn avatar_22() -> Element {
    rsx! {
        Avatar22 {}
    }
}

fn avatar_23() -> Element {
    rsx! {
        Avatar23 {}
    }
}

fn background_01() -> Element {
    rsx! {
        Background01 {}
    }
}

fn background_02() -> Element {
    rsx! {
        Background02 {}
    }
}

fn background_03() -> Element {
    rsx! {
        Background03 {}
    }
}

fn background_04() -> Element {
    rsx! {
        Background04 {}
    }
}

fn background_05() -> Element {
    rsx! {
        Background05 {}
    }
}

fn background_06() -> Element {
    rsx! {
        Background06 {}
    }
}

fn background_07() -> Element {
    rsx! {
        Background07 {}
    }
}

fn background_08() -> Element {
    rsx! {
        Background08 {}
    }
}

fn background_09() -> Element {
    rsx! {
        Background09 {}
    }
}

fn background_10() -> Element {
    rsx! {
        Background10 {}
    }
}

fn background_11() -> Element {
    rsx! {
        Background11 {}
    }
}

fn background_12() -> Element {
    rsx! {
        Background12 {}
    }
}

fn badge_01() -> Element {
    rsx! {
        Badge01 {}
    }
}

fn badge_02() -> Element {
    rsx! {
        Badge02 {}
    }
}

fn badge_03() -> Element {
    rsx! {
        Badge03 {}
    }
}

fn badge_04() -> Element {
    rsx! {
        Badge04 {}
    }
}

fn badge_05() -> Element {
    rsx! {
        Badge05 {}
    }
}

fn badge_06() -> Element {
    rsx! {
        Badge06 {}
    }
}

fn badge_07() -> Element {
    rsx! {
        Badge07 {}
    }
}

fn badge_08() -> Element {
    rsx! {
        Badge08 {}
    }
}

fn badge_09() -> Element {
    rsx! {
        Badge09 {}
    }
}

fn badge_10() -> Element {
    rsx! {
        Badge10 {}
    }
}

fn badge_11() -> Element {
    rsx! {
        Badge11 {}
    }
}

fn badge_12() -> Element {
    rsx! {
        Badge12 {}
    }
}

fn badge_13() -> Element {
    rsx! {
        Badge13 {}
    }
}

fn badge_14() -> Element {
    rsx! {
        Badge14 {}
    }
}

fn badge_15() -> Element {
    rsx! {
        Badge15 {}
    }
}

fn badge_16() -> Element {
    rsx! {
        Badge16 {}
    }
}

fn banner_01() -> Element {
    rsx! {
        Banner01 {}
    }
}

fn banner_02() -> Element {
    rsx! {
        Banner02 {}
    }
}

fn banner_03() -> Element {
    rsx! {
        Banner03 {}
    }
}

fn banner_04() -> Element {
    rsx! {
        Banner04 {}
    }
}

fn banner_05() -> Element {
    rsx! {
        Banner05 {}
    }
}

fn banner_06() -> Element {
    rsx! {
        Banner06 {}
    }
}

fn banner_07() -> Element {
    rsx! {
        Banner07 {}
    }
}

fn banner_08() -> Element {
    rsx! {
        Banner08 {}
    }
}

fn banner_09() -> Element {
    rsx! {
        Banner09 {}
    }
}

fn banner_10() -> Element {
    rsx! {
        Banner10 {}
    }
}

fn banner_11() -> Element {
    rsx! {
        Banner11 {}
    }
}

fn banner_12() -> Element {
    rsx! {
        Banner12 {}
    }
}

fn breadcrumb_01() -> Element {
    rsx! {
        Breadcrumb01 {}
    }
}

fn breadcrumb_02() -> Element {
    rsx! {
        Breadcrumb02 {}
    }
}

fn breadcrumb_03() -> Element {
    rsx! {
        Breadcrumb03 {}
    }
}

fn breadcrumb_04() -> Element {
    rsx! {
        Breadcrumb04 {}
    }
}

fn breadcrumb_05() -> Element {
    rsx! {
        Breadcrumb05 {}
    }
}

fn breadcrumb_06() -> Element {
    rsx! {
        Breadcrumb06 {}
    }
}

fn breadcrumb_07() -> Element {
    rsx! {
        Breadcrumb07 {}
    }
}

fn breadcrumb_08() -> Element {
    rsx! {
        Breadcrumb08 {}
    }
}

fn button_01() -> Element {
    rsx! {
        Button01 {}
    }
}

fn button_02() -> Element {
    rsx! {
        Button02 {}
    }
}

fn button_03() -> Element {
    rsx! {
        Button03 {}
    }
}

fn button_04() -> Element {
    rsx! {
        Button04 {}
    }
}

fn button_05() -> Element {
    rsx! {
        Button05 {}
    }
}

fn button_06() -> Element {
    rsx! {
        Button06 {}
    }
}

fn button_07() -> Element {
    rsx! {
        Button07 {}
    }
}

fn button_08() -> Element {
    rsx! {
        Button08 {}
    }
}

fn button_09() -> Element {
    rsx! {
        Button09 {}
    }
}

fn button_10() -> Element {
    rsx! {
        Button10 {}
    }
}

fn button_11() -> Element {
    rsx! {
        Button11 {}
    }
}

fn button_12() -> Element {
    rsx! {
        Button12 {}
    }
}

fn button_13() -> Element {
    rsx! {
        Button13 {}
    }
}

fn button_14() -> Element {
    rsx! {
        Button14 {}
    }
}

fn button_15() -> Element {
    rsx! {
        Button15 {}
    }
}

fn button_16() -> Element {
    rsx! {
        Button16 {}
    }
}

fn button_17() -> Element {
    rsx! {
        Button17 {}
    }
}

fn button_18() -> Element {
    rsx! {
        Button18 {}
    }
}

fn button_19() -> Element {
    rsx! {
        Button19 {}
    }
}

fn button_20() -> Element {
    rsx! {
        Button20 {}
    }
}

fn button_21() -> Element {
    rsx! {
        Button21 {}
    }
}

fn button_22() -> Element {
    rsx! {
        Button22 {}
    }
}

fn button_23() -> Element {
    rsx! {
        Button23 {}
    }
}

fn button_24() -> Element {
    rsx! {
        Button24 {}
    }
}

fn button_25() -> Element {
    rsx! {
        Button25 {}
    }
}

fn button_26() -> Element {
    rsx! {
        Button26 {}
    }
}

fn button_27() -> Element {
    rsx! {
        Button27 {}
    }
}

fn button_28() -> Element {
    rsx! {
        Button28 {}
    }
}

fn button_29() -> Element {
    rsx! {
        Button29 {}
    }
}

fn button_30() -> Element {
    rsx! {
        Button30 {}
    }
}

fn button_31() -> Element {
    rsx! {
        Button31 {}
    }
}

fn button_32() -> Element {
    rsx! {
        Button32 {}
    }
}

fn button_33() -> Element {
    rsx! {
        Button33 {}
    }
}

fn button_34() -> Element {
    rsx! {
        Button34 {}
    }
}

fn button_35() -> Element {
    rsx! {
        Button35 {}
    }
}

fn button_36() -> Element {
    rsx! {
        Button36 {}
    }
}

fn button_37() -> Element {
    rsx! {
        Button37 {}
    }
}

fn button_38() -> Element {
    rsx! {
        Button38 {}
    }
}

fn button_39() -> Element {
    rsx! {
        Button39 {}
    }
}

fn button_40() -> Element {
    rsx! {
        Button40 {}
    }
}

fn button_41() -> Element {
    rsx! {
        Button41 {}
    }
}

fn button_42() -> Element {
    rsx! {
        Button42 {}
    }
}

fn button_43() -> Element {
    rsx! {
        Button43 {}
    }
}

fn button_44() -> Element {
    rsx! {
        Button44 {}
    }
}

fn button_45() -> Element {
    rsx! {
        Button45 {}
    }
}

fn button_46() -> Element {
    rsx! {
        Button46 {}
    }
}

fn button_47() -> Element {
    rsx! {
        Button47 {}
    }
}

fn button_48() -> Element {
    rsx! {
        Button48 {}
    }
}

fn button_49() -> Element {
    rsx! {
        Button49 {}
    }
}

fn button_50() -> Element {
    rsx! {
        Button50 {}
    }
}

fn button_51() -> Element {
    rsx! {
        Button51 {}
    }
}

fn button_52() -> Element {
    rsx! {
        Button52 {}
    }
}

fn button_53() -> Element {
    rsx! {
        Button53 {}
    }
}

fn button_54() -> Element {
    rsx! {
        Button54 {}
    }
}

fn button_55() -> Element {
    rsx! {
        Button55 {}
    }
}

fn button_56() -> Element {
    rsx! {
        Button56 {}
    }
}

fn button_57() -> Element {
    rsx! {
        Button57 {}
    }
}

fn button_58() -> Element {
    rsx! {
        Button58 {}
    }
}

fn button_59() -> Element {
    rsx! {
        Button59 {}
    }
}

fn button_60() -> Element {
    rsx! {
        Button60 {}
    }
}

fn button_61() -> Element {
    rsx! {
        Button61 {}
    }
}

fn button_62() -> Element {
    rsx! {
        Button62 {}
    }
}

fn button_63() -> Element {
    rsx! {
        Button63 {}
    }
}

fn button_64() -> Element {
    rsx! {
        Button64 {}
    }
}

fn button_65() -> Element {
    rsx! {
        Button65 {}
    }
}

fn button_66() -> Element {
    rsx! {
        Button66 {}
    }
}

fn calendar_date_picker_01() -> Element {
    rsx! {
        CalendarDatePicker01 {}
    }
}

fn calendar_date_picker_02() -> Element {
    rsx! {
        CalendarDatePicker02 {}
    }
}

fn calendar_date_picker_03() -> Element {
    rsx! {
        CalendarDatePicker03 {}
    }
}

fn calendar_date_picker_04() -> Element {
    rsx! {
        CalendarDatePicker04 {}
    }
}

fn calendar_date_picker_05() -> Element {
    rsx! {
        CalendarDatePicker05 {}
    }
}

fn calendar_date_picker_06() -> Element {
    rsx! {
        CalendarDatePicker06 {}
    }
}

fn calendar_date_picker_07() -> Element {
    rsx! {
        CalendarDatePicker07 {}
    }
}

fn calendar_date_picker_08() -> Element {
    rsx! {
        CalendarDatePicker08 {}
    }
}

fn calendar_date_picker_09() -> Element {
    rsx! {
        CalendarDatePicker09 {}
    }
}

fn calendar_date_picker_10() -> Element {
    rsx! {
        CalendarDatePicker10 {}
    }
}

fn calendar_date_picker_11() -> Element {
    rsx! {
        CalendarDatePicker11 {}
    }
}

fn calendar_date_picker_12() -> Element {
    rsx! {
        CalendarDatePicker12 {}
    }
}

fn calendar_date_picker_13() -> Element {
    rsx! {
        CalendarDatePicker13 {}
    }
}

fn calendar_date_picker_14() -> Element {
    rsx! {
        CalendarDatePicker14 {}
    }
}

fn calendar_date_picker_15() -> Element {
    rsx! {
        CalendarDatePicker15 {}
    }
}

fn calendar_date_picker_16() -> Element {
    rsx! {
        CalendarDatePicker16 {}
    }
}

fn calendar_date_picker_17() -> Element {
    rsx! {
        CalendarDatePicker17 {}
    }
}

fn calendar_date_picker_18() -> Element {
    rsx! {
        CalendarDatePicker18 {}
    }
}

fn calendar_date_picker_19() -> Element {
    rsx! {
        CalendarDatePicker19 {}
    }
}

fn calendar_date_picker_20() -> Element {
    rsx! {
        CalendarDatePicker20 {}
    }
}

fn calendar_date_picker_21() -> Element {
    rsx! {
        CalendarDatePicker21 {}
    }
}

fn calendar_date_picker_22() -> Element {
    rsx! {
        CalendarDatePicker22 {}
    }
}

fn calendar_date_picker_23() -> Element {
    rsx! {
        CalendarDatePicker23 {}
    }
}

fn calendar_date_picker_24() -> Element {
    rsx! {
        CalendarDatePicker24 {}
    }
}

fn calendar_date_picker_25() -> Element {
    rsx! {
        CalendarDatePicker25 {}
    }
}

fn calendar_date_picker_26() -> Element {
    rsx! {
        CalendarDatePicker26 {}
    }
}

fn calendar_date_picker_27() -> Element {
    rsx! {
        CalendarDatePicker27 {}
    }
}

fn calendar_date_picker_28() -> Element {
    rsx! {
        CalendarDatePicker28 {}
    }
}

fn calendar_date_picker_29() -> Element {
    rsx! {
        CalendarDatePicker29 {}
    }
}

fn calendar_date_picker_30() -> Element {
    rsx! {
        CalendarDatePicker30 {}
    }
}

fn card_01() -> Element {
    rsx! {
        Card01 {}
    }
}

fn card_02() -> Element {
    rsx! {
        Card02 {}
    }
}

fn card_03() -> Element {
    rsx! {
        Card03 {}
    }
}

fn card_04() -> Element {
    rsx! {
        Card04 {}
    }
}

fn card_05() -> Element {
    rsx! {
        Card05 {}
    }
}

fn card_06() -> Element {
    rsx! {
        Card06 {}
    }
}

fn card_07() -> Element {
    rsx! {
        Card07 {}
    }
}

fn card_08() -> Element {
    rsx! {
        Card08 {}
    }
}

fn card_09() -> Element {
    rsx! {
        Card09 {}
    }
}

fn card_10() -> Element {
    rsx! {
        Card10 {}
    }
}

fn card_11() -> Element {
    rsx! {
        Card11 {}
    }
}

fn card_12() -> Element {
    rsx! {
        Card12 {}
    }
}

fn card_13() -> Element {
    rsx! {
        Card13 {}
    }
}

fn card_14() -> Element {
    rsx! {
        Card14 {}
    }
}

fn chart_01() -> Element {
    rsx! {
        Chart01 {}
    }
}

fn chart_02() -> Element {
    rsx! {
        Chart02 {}
    }
}

fn chart_03() -> Element {
    rsx! {
        Chart03 {}
    }
}

fn chart_04() -> Element {
    rsx! {
        Chart04 {}
    }
}

fn chart_05() -> Element {
    rsx! {
        Chart05 {}
    }
}

fn chart_06() -> Element {
    rsx! {
        Chart06 {}
    }
}

fn chart_07() -> Element {
    rsx! {
        Chart07 {}
    }
}

fn chart_08() -> Element {
    rsx! {
        Chart08 {}
    }
}

fn chart_09() -> Element {
    rsx! {
        Chart09 {}
    }
}

fn chart_10() -> Element {
    rsx! {
        Chart10 {}
    }
}

fn chart_11() -> Element {
    rsx! {
        Chart11 {}
    }
}

fn chart_12() -> Element {
    rsx! {
        Chart12 {}
    }
}

fn chart_13() -> Element {
    rsx! {
        Chart13 {}
    }
}

fn chart_14() -> Element {
    rsx! {
        Chart14 {}
    }
}

fn chart_15() -> Element {
    rsx! {
        Chart15 {}
    }
}

fn chart_16() -> Element {
    rsx! {
        Chart16 {}
    }
}

fn checkbox_01() -> Element {
    rsx! {
        Checkbox01 {}
    }
}

fn checkbox_02() -> Element {
    rsx! {
        Checkbox02 {}
    }
}

fn checkbox_03() -> Element {
    rsx! {
        Checkbox03 {}
    }
}

fn checkbox_04() -> Element {
    rsx! {
        Checkbox04 {}
    }
}

fn checkbox_05() -> Element {
    rsx! {
        Checkbox05 {}
    }
}

fn checkbox_06() -> Element {
    rsx! {
        Checkbox06 {}
    }
}

fn checkbox_07() -> Element {
    rsx! {
        Checkbox07 {}
    }
}

fn checkbox_08() -> Element {
    rsx! {
        Checkbox08 {}
    }
}

fn checkbox_09() -> Element {
    rsx! {
        Checkbox09 {}
    }
}

fn checkbox_10() -> Element {
    rsx! {
        Checkbox10 {}
    }
}

fn checkbox_11() -> Element {
    rsx! {
        Checkbox11 {}
    }
}

fn checkbox_12() -> Element {
    rsx! {
        Checkbox12 {}
    }
}

fn checkbox_13() -> Element {
    rsx! {
        Checkbox13 {}
    }
}

fn checkbox_14() -> Element {
    rsx! {
        Checkbox14 {}
    }
}

fn checkbox_15() -> Element {
    rsx! {
        Checkbox15 {}
    }
}

fn checkbox_16() -> Element {
    rsx! {
        Checkbox16 {}
    }
}

fn checkbox_17() -> Element {
    rsx! {
        Checkbox17 {}
    }
}

fn checkbox_18() -> Element {
    rsx! {
        Checkbox18 {}
    }
}

fn checkbox_19() -> Element {
    rsx! {
        Checkbox19 {}
    }
}

fn checkbox_20() -> Element {
    rsx! {
        Checkbox20 {}
    }
}

fn comment_01() -> Element {
    rsx! {
        Comment01 {}
    }
}

fn comment_02() -> Element {
    rsx! {
        Comment02 {}
    }
}

fn comment_03() -> Element {
    rsx! {
        Comment03 {}
    }
}

fn comment_04() -> Element {
    rsx! {
        Comment04 {}
    }
}

fn comment_05() -> Element {
    rsx! {
        Comment05 {}
    }
}

fn comment_06() -> Element {
    rsx! {
        Comment06 {}
    }
}

fn comment_07() -> Element {
    rsx! {
        Comment07 {}
    }
}

fn comment_08() -> Element {
    rsx! {
        Comment08 {}
    }
}

fn dialog_01() -> Element {
    rsx! {
        Dialog01 {}
    }
}

fn dialog_02() -> Element {
    rsx! {
        Dialog02 {}
    }
}

fn dialog_03() -> Element {
    rsx! {
        Dialog03 {}
    }
}

fn dialog_04() -> Element {
    rsx! {
        Dialog04 {}
    }
}

fn dialog_05() -> Element {
    rsx! {
        Dialog05 {}
    }
}

fn dialog_06() -> Element {
    rsx! {
        Dialog06 {}
    }
}

fn dialog_07() -> Element {
    rsx! {
        Dialog07 {}
    }
}

fn dialog_08() -> Element {
    rsx! {
        Dialog08 {}
    }
}

fn dialog_09() -> Element {
    rsx! {
        Dialog09 {}
    }
}

fn dialog_10() -> Element {
    rsx! {
        Dialog10 {}
    }
}

fn dialog_11() -> Element {
    rsx! {
        Dialog11 {}
    }
}

fn dialog_12() -> Element {
    rsx! {
        Dialog12 {}
    }
}

fn dialog_13() -> Element {
    rsx! {
        Dialog13 {}
    }
}

fn dialog_14() -> Element {
    rsx! {
        Dialog14 {}
    }
}

fn dialog_15() -> Element {
    rsx! {
        Dialog15 {}
    }
}

fn dialog_16() -> Element {
    rsx! {
        Dialog16 {}
    }
}

fn dialog_17() -> Element {
    rsx! {
        Dialog17 {}
    }
}

fn dialog_18() -> Element {
    rsx! {
        Dialog18 {}
    }
}

fn dialog_19() -> Element {
    rsx! {
        Dialog19 {}
    }
}

fn dialog_20() -> Element {
    rsx! {
        Dialog20 {}
    }
}

fn dialog_21() -> Element {
    rsx! {
        Dialog21 {}
    }
}

fn dropdown_01() -> Element {
    rsx! {
        Dropdown01 {}
    }
}

fn dropdown_02() -> Element {
    rsx! {
        Dropdown02 {}
    }
}

fn dropdown_03() -> Element {
    rsx! {
        Dropdown03 {}
    }
}

fn dropdown_04() -> Element {
    rsx! {
        Dropdown04 {}
    }
}

fn dropdown_05() -> Element {
    rsx! {
        Dropdown05 {}
    }
}

fn dropdown_06() -> Element {
    rsx! {
        Dropdown06 {}
    }
}

fn dropdown_07() -> Element {
    rsx! {
        Dropdown07 {}
    }
}

fn dropdown_08() -> Element {
    rsx! {
        Dropdown08 {}
    }
}

fn dropdown_09() -> Element {
    rsx! {
        Dropdown09 {}
    }
}

fn dropdown_10() -> Element {
    rsx! {
        Dropdown10 {}
    }
}

fn dropdown_11() -> Element {
    rsx! {
        Dropdown11 {}
    }
}

fn dropdown_12() -> Element {
    rsx! {
        Dropdown12 {}
    }
}

fn dropdown_13() -> Element {
    rsx! {
        Dropdown13 {}
    }
}

fn dropdown_14() -> Element {
    rsx! {
        Dropdown14 {}
    }
}

fn dropdown_15() -> Element {
    rsx! {
        Dropdown15 {}
    }
}

fn effect_01() -> Element {
    rsx! {
        Effect01 {}
    }
}

fn effect_02() -> Element {
    rsx! {
        Effect02 {}
    }
}

fn effect_03() -> Element {
    rsx! {
        Effect03 {}
    }
}

fn effect_04() -> Element {
    rsx! {
        Effect04 {}
    }
}

fn effect_05() -> Element {
    rsx! {
        Effect05 {}
    }
}

fn event_calendar_01() -> Element {
    rsx! {
        EventCalendar01 {}
    }
}

fn event_calendar_02() -> Element {
    rsx! {
        EventCalendar02 {}
    }
}

fn event_calendar_03() -> Element {
    rsx! {
        EventCalendar03 {}
    }
}

fn event_calendar_04() -> Element {
    rsx! {
        EventCalendar04 {}
    }
}

fn event_calendar_05() -> Element {
    rsx! {
        EventCalendar05 {}
    }
}

fn event_calendar_06() -> Element {
    rsx! {
        EventCalendar06 {}
    }
}

fn event_calendar_07() -> Element {
    rsx! {
        EventCalendar07 {}
    }
}

fn file_upload_01() -> Element {
    rsx! {
        FileUpload01 {}
    }
}

fn file_upload_02() -> Element {
    rsx! {
        FileUpload02 {}
    }
}

fn file_upload_03() -> Element {
    rsx! {
        FileUpload03 {}
    }
}

fn file_upload_04() -> Element {
    rsx! {
        FileUpload04 {}
    }
}

fn file_upload_05() -> Element {
    rsx! {
        FileUpload05 {}
    }
}

fn file_upload_06() -> Element {
    rsx! {
        FileUpload06 {}
    }
}

fn file_upload_07() -> Element {
    rsx! {
        FileUpload07 {}
    }
}

fn file_upload_08() -> Element {
    rsx! {
        FileUpload08 {}
    }
}

fn file_upload_09() -> Element {
    rsx! {
        FileUpload09 {}
    }
}

fn file_upload_10() -> Element {
    rsx! {
        FileUpload10 {}
    }
}

fn file_upload_11() -> Element {
    rsx! {
        FileUpload11 {}
    }
}

fn file_upload_12() -> Element {
    rsx! {
        FileUpload12 {}
    }
}

fn file_upload_13() -> Element {
    rsx! {
        FileUpload13 {}
    }
}

fn file_upload_14() -> Element {
    rsx! {
        FileUpload14 {}
    }
}

fn file_upload_15() -> Element {
    rsx! {
        FileUpload15 {}
    }
}

fn illustration_01() -> Element {
    rsx! {
        Illustration01 {}
    }
}

fn illustration_02() -> Element {
    rsx! {
        Illustration02 {}
    }
}

fn illustration_03() -> Element {
    rsx! {
        Illustration03 {}
    }
}

fn illustration_04() -> Element {
    rsx! {
        Illustration04 {}
    }
}

fn illustration_05() -> Element {
    rsx! {
        Illustration05 {}
    }
}

fn illustration_06() -> Element {
    rsx! {
        Illustration06 {}
    }
}

fn illustration_07() -> Element {
    rsx! {
        Illustration07 {}
    }
}

fn illustration_08() -> Element {
    rsx! {
        Illustration08 {}
    }
}

fn illustration_09() -> Element {
    rsx! {
        Illustration09 {}
    }
}

fn illustration_10() -> Element {
    rsx! {
        Illustration10 {}
    }
}

fn illustration_11() -> Element {
    rsx! {
        Illustration11 {}
    }
}

fn illustration_12() -> Element {
    rsx! {
        Illustration12 {}
    }
}

fn image_cropper_01() -> Element {
    rsx! {
        ImageCropper01 {}
    }
}

fn image_cropper_02() -> Element {
    rsx! {
        ImageCropper02 {}
    }
}

fn image_cropper_03() -> Element {
    rsx! {
        ImageCropper03 {}
    }
}

fn image_cropper_04() -> Element {
    rsx! {
        ImageCropper04 {}
    }
}

fn image_cropper_05() -> Element {
    rsx! {
        ImageCropper05 {}
    }
}

fn image_cropper_06() -> Element {
    rsx! {
        ImageCropper06 {}
    }
}

fn image_cropper_07() -> Element {
    rsx! {
        ImageCropper07 {}
    }
}

fn image_cropper_08() -> Element {
    rsx! {
        ImageCropper08 {}
    }
}

fn image_cropper_09() -> Element {
    rsx! {
        ImageCropper09 {}
    }
}

fn image_cropper_10() -> Element {
    rsx! {
        ImageCropper10 {}
    }
}

fn image_cropper_11() -> Element {
    rsx! {
        ImageCropper11 {}
    }
}

fn input_01() -> Element {
    rsx! {
        Input01 {}
    }
}

fn input_02() -> Element {
    rsx! {
        Input02 {}
    }
}

fn input_03() -> Element {
    rsx! {
        Input03 {}
    }
}

fn input_04() -> Element {
    rsx! {
        Input04 {}
    }
}

fn input_05() -> Element {
    rsx! {
        Input05 {}
    }
}

fn input_06() -> Element {
    rsx! {
        Input06 {}
    }
}

fn input_07() -> Element {
    rsx! {
        Input07 {}
    }
}

fn input_08() -> Element {
    rsx! {
        Input08 {}
    }
}

fn input_09() -> Element {
    rsx! {
        Input09 {}
    }
}

fn input_10() -> Element {
    rsx! {
        Input10 {}
    }
}

fn input_11() -> Element {
    rsx! {
        Input11 {}
    }
}

fn input_12() -> Element {
    rsx! {
        Input12 {}
    }
}

fn input_13() -> Element {
    rsx! {
        Input13 {}
    }
}

fn input_14() -> Element {
    rsx! {
        Input14 {}
    }
}

fn input_15() -> Element {
    rsx! {
        Input15 {}
    }
}

fn input_16() -> Element {
    rsx! {
        Input16 {}
    }
}

fn input_17() -> Element {
    rsx! {
        Input17 {}
    }
}

fn input_18() -> Element {
    rsx! {
        Input18 {}
    }
}

fn input_19() -> Element {
    rsx! {
        Input19 {}
    }
}

fn input_20() -> Element {
    rsx! {
        Input20 {}
    }
}

fn input_21() -> Element {
    rsx! {
        Input21 {}
    }
}

fn input_22() -> Element {
    rsx! {
        Input22 {}
    }
}

fn input_23() -> Element {
    rsx! {
        Input23 {}
    }
}

fn input_24() -> Element {
    rsx! {
        Input24 {}
    }
}

fn input_25() -> Element {
    rsx! {
        Input25 {}
    }
}

fn input_26() -> Element {
    rsx! {
        Input26 {}
    }
}

fn input_27() -> Element {
    rsx! {
        Input27 {}
    }
}

fn input_28() -> Element {
    rsx! {
        Input28 {}
    }
}

fn input_29() -> Element {
    rsx! {
        Input29 {}
    }
}

fn input_30() -> Element {
    rsx! {
        Input30 {}
    }
}

fn input_31() -> Element {
    rsx! {
        Input31 {}
    }
}

fn input_32() -> Element {
    rsx! {
        Input32 {}
    }
}

fn input_33() -> Element {
    rsx! {
        Input33 {}
    }
}

fn input_34() -> Element {
    rsx! {
        Input34 {}
    }
}

fn input_35() -> Element {
    rsx! {
        Input35 {}
    }
}

fn input_36() -> Element {
    rsx! {
        Input36 {}
    }
}

fn input_37() -> Element {
    rsx! {
        Input37 {}
    }
}

fn input_38() -> Element {
    rsx! {
        Input38 {}
    }
}

fn input_39() -> Element {
    rsx! {
        Input39 {}
    }
}

fn input_40() -> Element {
    rsx! {
        Input40 {}
    }
}

fn input_41() -> Element {
    rsx! {
        Input41 {}
    }
}

fn input_42() -> Element {
    rsx! {
        Input42 {}
    }
}

fn input_43() -> Element {
    rsx! {
        Input43 {}
    }
}

fn input_44() -> Element {
    rsx! {
        Input44 {}
    }
}

fn input_45() -> Element {
    rsx! {
        Input45 {}
    }
}

fn input_46() -> Element {
    rsx! {
        Input46 {}
    }
}

fn input_47() -> Element {
    rsx! {
        Input47 {}
    }
}

fn input_48() -> Element {
    rsx! {
        Input48 {}
    }
}

fn input_49() -> Element {
    rsx! {
        Input49 {}
    }
}

fn input_50() -> Element {
    rsx! {
        Input50 {}
    }
}

fn input_51() -> Element {
    rsx! {
        Input51 {}
    }
}

fn input_52() -> Element {
    rsx! {
        Input52 {}
    }
}

fn input_53() -> Element {
    rsx! {
        Input53 {}
    }
}

fn input_54() -> Element {
    rsx! {
        Input54 {}
    }
}

fn input_55() -> Element {
    rsx! {
        Input55 {}
    }
}

fn input_56() -> Element {
    rsx! {
        Input56 {}
    }
}

fn input_57() -> Element {
    rsx! {
        Input57 {}
    }
}

fn input_58() -> Element {
    rsx! {
        Input58 {}
    }
}

fn input_59() -> Element {
    rsx! {
        Input59 {}
    }
}

fn input_60() -> Element {
    rsx! {
        Input60 {}
    }
}

fn input_61() -> Element {
    rsx! {
        Input61 {}
    }
}

fn input_62() -> Element {
    rsx! {
        Input62 {}
    }
}

fn input_63() -> Element {
    rsx! {
        Input63 {}
    }
}

fn input_64() -> Element {
    rsx! {
        Input64 {}
    }
}

fn input_65() -> Element {
    rsx! {
        Input65 {}
    }
}

fn input_66() -> Element {
    rsx! {
        Input66 {}
    }
}

fn loading_01() -> Element {
    rsx! {
        Loading01 {}
    }
}

fn loading_02() -> Element {
    rsx! {
        Loading02 {}
    }
}

fn loading_03() -> Element {
    rsx! {
        Loading03 {}
    }
}

fn loading_04() -> Element {
    rsx! {
        Loading04 {}
    }
}

fn loading_05() -> Element {
    rsx! {
        Loading05 {}
    }
}

fn loading_06() -> Element {
    rsx! {
        Loading06 {}
    }
}

fn loading_07() -> Element {
    rsx! {
        Loading07 {}
    }
}

fn modal_01() -> Element {
    rsx! {
        Modal01 {}
    }
}

fn modal_02() -> Element {
    rsx! {
        Modal02 {}
    }
}

fn modal_03() -> Element {
    rsx! {
        Modal03 {}
    }
}

fn modal_04() -> Element {
    rsx! {
        Modal04 {}
    }
}

fn modal_05() -> Element {
    rsx! {
        Modal05 {}
    }
}

fn modal_06() -> Element {
    rsx! {
        Modal06 {}
    }
}

fn modal_07() -> Element {
    rsx! {
        Modal07 {}
    }
}

fn modal_08() -> Element {
    rsx! {
        Modal08 {}
    }
}

fn modal_09() -> Element {
    rsx! {
        Modal09 {}
    }
}

fn modal_10() -> Element {
    rsx! {
        Modal10 {}
    }
}

fn modal_11() -> Element {
    rsx! {
        Modal11 {}
    }
}

fn modal_12() -> Element {
    rsx! {
        Modal12 {}
    }
}

fn modal_13() -> Element {
    rsx! {
        Modal13 {}
    }
}

fn modal_14() -> Element {
    rsx! {
        Modal14 {}
    }
}

fn navbar_01() -> Element {
    rsx! {
        Navbar01 {}
    }
}

fn navbar_02() -> Element {
    rsx! {
        Navbar02 {}
    }
}

fn navbar_03() -> Element {
    rsx! {
        Navbar03 {}
    }
}

fn navbar_04() -> Element {
    rsx! {
        Navbar04 {}
    }
}

fn navbar_05() -> Element {
    rsx! {
        Navbar05 {}
    }
}

fn navbar_06() -> Element {
    rsx! {
        Navbar06 {}
    }
}

fn navbar_07() -> Element {
    rsx! {
        Navbar07 {}
    }
}

fn navbar_08() -> Element {
    rsx! {
        Navbar08 {}
    }
}

fn navbar_09() -> Element {
    rsx! {
        Navbar09 {}
    }
}

fn navbar_10() -> Element {
    rsx! {
        Navbar10 {}
    }
}

fn navbar_11() -> Element {
    rsx! {
        Navbar11 {}
    }
}

fn navbar_12() -> Element {
    rsx! {
        Navbar12 {}
    }
}

fn navbar_13() -> Element {
    rsx! {
        Navbar13 {}
    }
}

fn navbar_14() -> Element {
    rsx! {
        Navbar14 {}
    }
}

fn navbar_15() -> Element {
    rsx! {
        Navbar15 {}
    }
}

fn navbar_16() -> Element {
    rsx! {
        Navbar16 {}
    }
}

fn navbar_17() -> Element {
    rsx! {
        Navbar17 {}
    }
}

fn navbar_18() -> Element {
    rsx! {
        Navbar18 {}
    }
}

fn navbar_19() -> Element {
    rsx! {
        Navbar19 {}
    }
}

fn navbar_20() -> Element {
    rsx! {
        Navbar20 {}
    }
}

fn notification_01() -> Element {
    rsx! {
        Notification01 {}
    }
}

fn notification_02() -> Element {
    rsx! {
        Notification02 {}
    }
}

fn notification_03() -> Element {
    rsx! {
        Notification03 {}
    }
}

fn notification_04() -> Element {
    rsx! {
        Notification04 {}
    }
}

fn notification_05() -> Element {
    rsx! {
        Notification05 {}
    }
}

fn notification_06() -> Element {
    rsx! {
        Notification06 {}
    }
}

fn notification_07() -> Element {
    rsx! {
        Notification07 {}
    }
}

fn notification_08() -> Element {
    rsx! {
        Notification08 {}
    }
}

fn notification_09() -> Element {
    rsx! {
        Notification09 {}
    }
}

fn notification_10() -> Element {
    rsx! {
        Notification10 {}
    }
}

fn notification_11() -> Element {
    rsx! {
        Notification11 {}
    }
}

fn notification_12() -> Element {
    rsx! {
        Notification12 {}
    }
}

fn notification_13() -> Element {
    rsx! {
        Notification13 {}
    }
}

fn notification_14() -> Element {
    rsx! {
        Notification14 {}
    }
}

fn notification_15() -> Element {
    rsx! {
        Notification15 {}
    }
}

fn notification_16() -> Element {
    rsx! {
        Notification16 {}
    }
}

fn notification_17() -> Element {
    rsx! {
        Notification17 {}
    }
}

fn notification_18() -> Element {
    rsx! {
        Notification18 {}
    }
}

fn notification_19() -> Element {
    rsx! {
        Notification19 {}
    }
}

fn notification_20() -> Element {
    rsx! {
        Notification20 {}
    }
}

fn notification_21() -> Element {
    rsx! {
        Notification21 {}
    }
}

fn notification_22() -> Element {
    rsx! {
        Notification22 {}
    }
}

fn notification_23() -> Element {
    rsx! {
        Notification23 {}
    }
}

fn notification_24() -> Element {
    rsx! {
        Notification24 {}
    }
}

fn notification_25() -> Element {
    rsx! {
        Notification25 {}
    }
}

fn notification_26() -> Element {
    rsx! {
        Notification26 {}
    }
}

fn notification_27() -> Element {
    rsx! {
        Notification27 {}
    }
}

fn notification_28() -> Element {
    rsx! {
        Notification28 {}
    }
}

fn notification_29() -> Element {
    rsx! {
        Notification29 {}
    }
}

fn notification_30() -> Element {
    rsx! {
        Notification30 {}
    }
}

fn pagination_01() -> Element {
    rsx! {
        Pagination01 {}
    }
}

fn pagination_02() -> Element {
    rsx! {
        Pagination02 {}
    }
}

fn pagination_03() -> Element {
    rsx! {
        Pagination03 {}
    }
}

fn pagination_04() -> Element {
    rsx! {
        Pagination04 {}
    }
}

fn pagination_05() -> Element {
    rsx! {
        Pagination05 {}
    }
}

fn pagination_06() -> Element {
    rsx! {
        Pagination06 {}
    }
}

fn pagination_07() -> Element {
    rsx! {
        Pagination07 {}
    }
}

fn pagination_08() -> Element {
    rsx! {
        Pagination08 {}
    }
}

fn pagination_09() -> Element {
    rsx! {
        Pagination09 {}
    }
}

fn pagination_10() -> Element {
    rsx! {
        Pagination10 {}
    }
}

fn pagination_11() -> Element {
    rsx! {
        Pagination11 {}
    }
}

fn pagination_12() -> Element {
    rsx! {
        Pagination12 {}
    }
}

fn popover_01() -> Element {
    rsx! {
        Popover01 {}
    }
}

fn popover_02() -> Element {
    rsx! {
        Popover02 {}
    }
}

fn popover_03() -> Element {
    rsx! {
        Popover03 {}
    }
}

fn popover_04() -> Element {
    rsx! {
        Popover04 {}
    }
}

fn popover_05() -> Element {
    rsx! {
        Popover05 {}
    }
}

fn popover_06() -> Element {
    rsx! {
        Popover06 {}
    }
}

fn popover_07() -> Element {
    rsx! {
        Popover07 {}
    }
}

fn popover_08() -> Element {
    rsx! {
        Popover08 {}
    }
}

fn popover_09() -> Element {
    rsx! {
        Popover09 {}
    }
}

fn popover_10() -> Element {
    rsx! {
        Popover10 {}
    }
}

fn prompt_01() -> Element {
    rsx! {
        Prompt01 {}
    }
}

fn prompt_02() -> Element {
    rsx! {
        Prompt02 {}
    }
}

fn prompt_03() -> Element {
    rsx! {
        Prompt03 {}
    }
}

fn prompt_04() -> Element {
    rsx! {
        Prompt04 {}
    }
}

fn prompt_05() -> Element {
    rsx! {
        Prompt05 {}
    }
}

fn prompt_06() -> Element {
    rsx! {
        Prompt06 {}
    }
}

fn prompt_07() -> Element {
    rsx! {
        Prompt07 {}
    }
}

fn prompt_08() -> Element {
    rsx! {
        Prompt08 {}
    }
}

fn prompt_09() -> Element {
    rsx! {
        Prompt09 {}
    }
}

fn prompt_10() -> Element {
    rsx! {
        Prompt10 {}
    }
}

fn prompt_11() -> Element {
    rsx! {
        Prompt11 {}
    }
}

fn prompt_12() -> Element {
    rsx! {
        Prompt12 {}
    }
}

fn prompt_13() -> Element {
    rsx! {
        Prompt13 {}
    }
}

fn radio_01() -> Element {
    rsx! {
        Radio01 {}
    }
}

fn radio_02() -> Element {
    rsx! {
        Radio02 {}
    }
}

fn radio_03() -> Element {
    rsx! {
        Radio03 {}
    }
}

fn radio_04() -> Element {
    rsx! {
        Radio04 {}
    }
}

fn radio_05() -> Element {
    rsx! {
        Radio05 {}
    }
}

fn radio_06() -> Element {
    rsx! {
        Radio06 {}
    }
}

fn radio_07() -> Element {
    rsx! {
        Radio07 {}
    }
}

fn radio_08() -> Element {
    rsx! {
        Radio08 {}
    }
}

fn radio_09() -> Element {
    rsx! {
        Radio09 {}
    }
}

fn radio_10() -> Element {
    rsx! {
        Radio10 {}
    }
}

fn radio_11() -> Element {
    rsx! {
        Radio11 {}
    }
}

fn radio_12() -> Element {
    rsx! {
        Radio12 {}
    }
}

fn radio_13() -> Element {
    rsx! {
        Radio13 {}
    }
}

fn radio_14() -> Element {
    rsx! {
        Radio14 {}
    }
}

fn radio_15() -> Element {
    rsx! {
        Radio15 {}
    }
}

fn radio_16() -> Element {
    rsx! {
        Radio16 {}
    }
}

fn radio_17() -> Element {
    rsx! {
        Radio17 {}
    }
}

fn radio_18() -> Element {
    rsx! {
        Radio18 {}
    }
}

fn radio_19() -> Element {
    rsx! {
        Radio19 {}
    }
}

fn radio_20() -> Element {
    rsx! {
        Radio20 {}
    }
}

fn review_01() -> Element {
    rsx! {
        Review01 {}
    }
}

fn review_02() -> Element {
    rsx! {
        Review02 {}
    }
}

fn review_03() -> Element {
    rsx! {
        Review03 {}
    }
}

fn review_04() -> Element {
    rsx! {
        Review04 {}
    }
}

fn review_05() -> Element {
    rsx! {
        Review05 {}
    }
}

fn review_06() -> Element {
    rsx! {
        Review06 {}
    }
}

fn review_07() -> Element {
    rsx! {
        Review07 {}
    }
}

fn review_08() -> Element {
    rsx! {
        Review08 {}
    }
}

fn review_09() -> Element {
    rsx! {
        Review09 {}
    }
}

fn review_10() -> Element {
    rsx! {
        Review10 {}
    }
}

fn review_11() -> Element {
    rsx! {
        Review11 {}
    }
}

fn review_12() -> Element {
    rsx! {
        Review12 {}
    }
}

fn review_13() -> Element {
    rsx! {
        Review13 {}
    }
}

fn review_14() -> Element {
    rsx! {
        Review14 {}
    }
}

fn review_15() -> Element {
    rsx! {
        Review15 {}
    }
}

fn review_16() -> Element {
    rsx! {
        Review16 {}
    }
}

fn review_17() -> Element {
    rsx! {
        Review17 {}
    }
}

fn run_01() -> Element {
    rsx! {
        Run01 {}
    }
}

fn run_03() -> Element {
    rsx! {
        Run03 {}
    }
}

fn run_02() -> Element {
    rsx! {
        Run02 {}
    }
}

fn run_05() -> Element {
    rsx! {
        Run05 {}
    }
}

fn run_06() -> Element {
    rsx! {
        Run06 {}
    }
}

fn run_04() -> Element {
    rsx! {
        Run04 {}
    }
}

fn run_07() -> Element {
    rsx! {
        Run07 {}
    }
}

fn run_08() -> Element {
    rsx! {
        Run08 {}
    }
}

fn run_09() -> Element {
    rsx! {
        Run09 {}
    }
}

fn run_10() -> Element {
    rsx! {
        Run10 {}
    }
}

fn run_11() -> Element {
    rsx! {
        Run11 {}
    }
}

fn run_12() -> Element {
    rsx! {
        Run12 {}
    }
}

fn run_13() -> Element {
    rsx! {
        Run13 {}
    }
}

fn run_14() -> Element {
    rsx! {
        Run14 {}
    }
}

fn select_01() -> Element {
    rsx! {
        Select01 {}
    }
}

fn select_02() -> Element {
    rsx! {
        Select02 {}
    }
}

fn select_03() -> Element {
    rsx! {
        Select03 {}
    }
}

fn select_04() -> Element {
    rsx! {
        Select04 {}
    }
}

fn select_05() -> Element {
    rsx! {
        Select05 {}
    }
}

fn select_06() -> Element {
    rsx! {
        Select06 {}
    }
}

fn select_07() -> Element {
    rsx! {
        Select07 {}
    }
}

fn select_08() -> Element {
    rsx! {
        Select08 {}
    }
}

fn select_09() -> Element {
    rsx! {
        Select09 {}
    }
}

fn select_10() -> Element {
    rsx! {
        Select10 {}
    }
}

fn select_11() -> Element {
    rsx! {
        Select11 {}
    }
}

fn select_12() -> Element {
    rsx! {
        Select12 {}
    }
}

fn select_13() -> Element {
    rsx! {
        Select13 {}
    }
}

fn select_14() -> Element {
    rsx! {
        Select14 {}
    }
}

fn select_15() -> Element {
    rsx! {
        Select15 {}
    }
}

fn select_16() -> Element {
    rsx! {
        Select16 {}
    }
}

fn select_17() -> Element {
    rsx! {
        Select17 {}
    }
}

fn select_18() -> Element {
    rsx! {
        Select18 {}
    }
}

fn select_19() -> Element {
    rsx! {
        Select19 {}
    }
}

fn select_20() -> Element {
    rsx! {
        Select20 {}
    }
}

fn select_21() -> Element {
    rsx! {
        Select21 {}
    }
}

fn select_22() -> Element {
    rsx! {
        Select22 {}
    }
}

fn select_23() -> Element {
    rsx! {
        Select23 {}
    }
}

fn select_24() -> Element {
    rsx! {
        Select24 {}
    }
}

fn select_25() -> Element {
    rsx! {
        Select25 {}
    }
}

fn select_26() -> Element {
    rsx! {
        Select26 {}
    }
}

fn select_27() -> Element {
    rsx! {
        Select27 {}
    }
}

fn select_28() -> Element {
    rsx! {
        Select28 {}
    }
}

fn select_29() -> Element {
    rsx! {
        Select29 {}
    }
}

fn select_30() -> Element {
    rsx! {
        Select30 {}
    }
}

fn select_31() -> Element {
    rsx! {
        Select31 {}
    }
}

fn select_32() -> Element {
    rsx! {
        Select32 {}
    }
}

fn select_33() -> Element {
    rsx! {
        Select33 {}
    }
}

fn select_34() -> Element {
    rsx! {
        Select34 {}
    }
}

fn select_35() -> Element {
    rsx! {
        Select35 {}
    }
}

fn select_36() -> Element {
    rsx! {
        Select36 {}
    }
}

fn select_37() -> Element {
    rsx! {
        Select37 {}
    }
}

fn select_38() -> Element {
    rsx! {
        Select38 {}
    }
}

fn select_39() -> Element {
    rsx! {
        Select39 {}
    }
}

fn select_40() -> Element {
    rsx! {
        Select40 {}
    }
}

fn select_41() -> Element {
    rsx! {
        Select41 {}
    }
}

fn select_42() -> Element {
    rsx! {
        Select42 {}
    }
}

fn select_43() -> Element {
    rsx! {
        Select43 {}
    }
}

fn select_44() -> Element {
    rsx! {
        Select44 {}
    }
}

fn select_45() -> Element {
    rsx! {
        Select45 {}
    }
}

fn select_46() -> Element {
    rsx! {
        Select46 {}
    }
}

fn select_47() -> Element {
    rsx! {
        Select47 {}
    }
}

fn select_48() -> Element {
    rsx! {
        Select48 {}
    }
}

fn select_49() -> Element {
    rsx! {
        Select49 {}
    }
}

fn select_50() -> Element {
    rsx! {
        Select50 {}
    }
}

fn select_51() -> Element {
    rsx! {
        Select51 {}
    }
}

fn select_52() -> Element {
    rsx! {
        Select52 {}
    }
}

fn select_53() -> Element {
    rsx! {
        Select53 {}
    }
}

fn slider_01() -> Element {
    rsx! {
        Slider01 {}
    }
}

fn slider_02() -> Element {
    rsx! {
        Slider02 {}
    }
}

fn slider_03() -> Element {
    rsx! {
        Slider03 {}
    }
}

fn slider_04() -> Element {
    rsx! {
        Slider04 {}
    }
}

fn slider_05() -> Element {
    rsx! {
        Slider05 {}
    }
}

fn slider_06() -> Element {
    rsx! {
        Slider06 {}
    }
}

fn slider_07() -> Element {
    rsx! {
        Slider07 {}
    }
}

fn slider_08() -> Element {
    rsx! {
        Slider08 {}
    }
}

fn slider_09() -> Element {
    rsx! {
        Slider09 {}
    }
}

fn slider_10() -> Element {
    rsx! {
        Slider10 {}
    }
}

fn slider_11() -> Element {
    rsx! {
        Slider11 {}
    }
}

fn slider_12() -> Element {
    rsx! {
        Slider12 {}
    }
}

fn slider_13() -> Element {
    rsx! {
        Slider13 {}
    }
}

fn slider_14() -> Element {
    rsx! {
        Slider14 {}
    }
}

fn slider_15() -> Element {
    rsx! {
        Slider15 {}
    }
}

fn slider_16() -> Element {
    rsx! {
        Slider16 {}
    }
}

fn slider_17() -> Element {
    rsx! {
        Slider17 {}
    }
}

fn slider_18() -> Element {
    rsx! {
        Slider18 {}
    }
}

fn slider_19() -> Element {
    rsx! {
        Slider19 {}
    }
}

fn slider_20() -> Element {
    rsx! {
        Slider20 {}
    }
}

fn slider_21() -> Element {
    rsx! {
        Slider21 {}
    }
}

fn slider_22() -> Element {
    rsx! {
        Slider22 {}
    }
}

fn slider_23() -> Element {
    rsx! {
        Slider23 {}
    }
}

fn slider_24() -> Element {
    rsx! {
        Slider24 {}
    }
}

fn slider_25() -> Element {
    rsx! {
        Slider25 {}
    }
}

fn slider_26() -> Element {
    rsx! {
        Slider26 {}
    }
}

fn slider_27() -> Element {
    rsx! {
        Slider27 {}
    }
}

fn stepper_01() -> Element {
    rsx! {
        Stepper01 {}
    }
}

fn stepper_02() -> Element {
    rsx! {
        Stepper02 {}
    }
}

fn stepper_03() -> Element {
    rsx! {
        Stepper03 {}
    }
}

fn stepper_04() -> Element {
    rsx! {
        Stepper04 {}
    }
}

fn stepper_05() -> Element {
    rsx! {
        Stepper05 {}
    }
}

fn stepper_06() -> Element {
    rsx! {
        Stepper06 {}
    }
}

fn stepper_07() -> Element {
    rsx! {
        Stepper07 {}
    }
}

fn stepper_08() -> Element {
    rsx! {
        Stepper08 {}
    }
}

fn stepper_09() -> Element {
    rsx! {
        Stepper09 {}
    }
}

fn stepper_10() -> Element {
    rsx! {
        Stepper10 {}
    }
}

fn stepper_11() -> Element {
    rsx! {
        Stepper11 {}
    }
}

fn stepper_12() -> Element {
    rsx! {
        Stepper12 {}
    }
}

fn stepper_13() -> Element {
    rsx! {
        Stepper13 {}
    }
}

fn stepper_14() -> Element {
    rsx! {
        Stepper14 {}
    }
}

fn stepper_15() -> Element {
    rsx! {
        Stepper15 {}
    }
}

fn stepper_16() -> Element {
    rsx! {
        Stepper16 {}
    }
}

fn stepper_17() -> Element {
    rsx! {
        Stepper17 {}
    }
}

fn subtask_01() -> Element {
    rsx! {
        Subtask01 {}
    }
}

fn subtask_02() -> Element {
    rsx! {
        Subtask02 {}
    }
}

fn subtask_03() -> Element {
    rsx! {
        Subtask03 {}
    }
}

fn subtask_04() -> Element {
    rsx! {
        Subtask04 {}
    }
}

fn subtask_05() -> Element {
    rsx! {
        Subtask05 {}
    }
}

fn subtask_06() -> Element {
    rsx! {
        Subtask06 {}
    }
}

fn subtask_07() -> Element {
    rsx! {
        Subtask07 {}
    }
}

fn subtask_08() -> Element {
    rsx! {
        Subtask08 {}
    }
}

fn switch_01() -> Element {
    rsx! {
        Switch01 {}
    }
}

fn switch_02() -> Element {
    rsx! {
        Switch02 {}
    }
}

fn switch_03() -> Element {
    rsx! {
        Switch03 {}
    }
}

fn switch_04() -> Element {
    rsx! {
        Switch04 {}
    }
}

fn switch_05() -> Element {
    rsx! {
        Switch05 {}
    }
}

fn switch_06() -> Element {
    rsx! {
        Switch06 {}
    }
}

fn switch_07() -> Element {
    rsx! {
        Switch07 {}
    }
}

fn switch_08() -> Element {
    rsx! {
        Switch08 {}
    }
}

fn switch_09() -> Element {
    rsx! {
        Switch09 {}
    }
}

fn switch_10() -> Element {
    rsx! {
        Switch10 {}
    }
}

fn switch_11() -> Element {
    rsx! {
        Switch11 {}
    }
}

fn switch_12() -> Element {
    rsx! {
        Switch12 {}
    }
}

fn switch_13() -> Element {
    rsx! {
        Switch13 {}
    }
}

fn switch_14() -> Element {
    rsx! {
        Switch14 {}
    }
}

fn switch_15() -> Element {
    rsx! {
        Switch15 {}
    }
}

fn switch_16() -> Element {
    rsx! {
        Switch16 {}
    }
}

fn switch_17() -> Element {
    rsx! {
        Switch17 {}
    }
}

fn table_01() -> Element {
    rsx! {
        Table01 {}
    }
}

fn table_02() -> Element {
    rsx! {
        Table02 {}
    }
}

fn table_03() -> Element {
    rsx! {
        Table03 {}
    }
}

fn table_04() -> Element {
    rsx! {
        Table04 {}
    }
}

fn table_05() -> Element {
    rsx! {
        Table05 {}
    }
}

fn table_06() -> Element {
    rsx! {
        Table06 {}
    }
}

fn table_07() -> Element {
    rsx! {
        Table07 {}
    }
}

fn table_08() -> Element {
    rsx! {
        Table08 {}
    }
}

fn table_09() -> Element {
    rsx! {
        Table09 {}
    }
}

fn table_10() -> Element {
    rsx! {
        Table10 {}
    }
}

fn table_11() -> Element {
    rsx! {
        Table11 {}
    }
}

fn table_12() -> Element {
    rsx! {
        Table12 {}
    }
}

fn table_13() -> Element {
    rsx! {
        Table13 {}
    }
}

fn table_14() -> Element {
    rsx! {
        Table14 {}
    }
}

fn table_15() -> Element {
    rsx! {
        Table15 {}
    }
}

fn table_16() -> Element {
    rsx! {
        Table16 {}
    }
}

fn table_17() -> Element {
    rsx! {
        Table17 {}
    }
}

fn table_18() -> Element {
    rsx! {
        Table18 {}
    }
}

fn table_19() -> Element {
    rsx! {
        Table19 {}
    }
}

fn table_20() -> Element {
    rsx! {
        Table20 {}
    }
}

fn tabs_01() -> Element {
    rsx! {
        Tabs01 {}
    }
}

fn tabs_02() -> Element {
    rsx! {
        Tabs02 {}
    }
}

fn tabs_03() -> Element {
    rsx! {
        Tabs03 {}
    }
}

fn tabs_04() -> Element {
    rsx! {
        Tabs04 {}
    }
}

fn tabs_05() -> Element {
    rsx! {
        Tabs05 {}
    }
}

fn tabs_06() -> Element {
    rsx! {
        Tabs06 {}
    }
}

fn tabs_07() -> Element {
    rsx! {
        Tabs07 {}
    }
}

fn tabs_08() -> Element {
    rsx! {
        Tabs08 {}
    }
}

fn tabs_09() -> Element {
    rsx! {
        Tabs09 {}
    }
}

fn tabs_10() -> Element {
    rsx! {
        Tabs10 {}
    }
}

fn tabs_11() -> Element {
    rsx! {
        Tabs11 {}
    }
}

fn tabs_12() -> Element {
    rsx! {
        Tabs12 {}
    }
}

fn tabs_13() -> Element {
    rsx! {
        Tabs13 {}
    }
}

fn tabs_14() -> Element {
    rsx! {
        Tabs14 {}
    }
}

fn tabs_15() -> Element {
    rsx! {
        Tabs15 {}
    }
}

fn tabs_16() -> Element {
    rsx! {
        Tabs16 {}
    }
}

fn tabs_17() -> Element {
    rsx! {
        Tabs17 {}
    }
}

fn tabs_18() -> Element {
    rsx! {
        Tabs18 {}
    }
}

fn tabs_19() -> Element {
    rsx! {
        Tabs19 {}
    }
}

fn tabs_20() -> Element {
    rsx! {
        Tabs20 {}
    }
}

fn teams_01() -> Element {
    rsx! {
        Teams01 {}
    }
}

fn teams_02() -> Element {
    rsx! {
        Teams02 {}
    }
}

fn teams_03() -> Element {
    rsx! {
        Teams03 {}
    }
}

fn teams_04() -> Element {
    rsx! {
        Teams04 {}
    }
}

fn teams_05() -> Element {
    rsx! {
        Teams05 {}
    }
}

fn teams_06() -> Element {
    rsx! {
        Teams06 {}
    }
}

fn teams_07() -> Element {
    rsx! {
        Teams07 {}
    }
}

fn teams_08() -> Element {
    rsx! {
        Teams08 {}
    }
}

fn teams_09() -> Element {
    rsx! {
        Teams09 {}
    }
}

fn text_effect_01() -> Element {
    rsx! {
        TextEffect01 {}
    }
}

fn text_effect_02() -> Element {
    rsx! {
        TextEffect02 {}
    }
}

fn text_effect_03() -> Element {
    rsx! {
        TextEffect03 {}
    }
}

fn text_effect_04() -> Element {
    rsx! {
        TextEffect04 {}
    }
}

fn text_effect_05() -> Element {
    rsx! {
        TextEffect05 {}
    }
}

fn text_effect_06() -> Element {
    rsx! {
        TextEffect06 {}
    }
}

fn textarea_01() -> Element {
    rsx! {
        Textarea01 {}
    }
}

fn textarea_02() -> Element {
    rsx! {
        Textarea02 {}
    }
}

fn textarea_03() -> Element {
    rsx! {
        Textarea03 {}
    }
}

fn textarea_04() -> Element {
    rsx! {
        Textarea04 {}
    }
}

fn textarea_05() -> Element {
    rsx! {
        Textarea05 {}
    }
}

fn textarea_06() -> Element {
    rsx! {
        Textarea06 {}
    }
}

fn textarea_07() -> Element {
    rsx! {
        Textarea07 {}
    }
}

fn textarea_08() -> Element {
    rsx! {
        Textarea08 {}
    }
}

fn textarea_09() -> Element {
    rsx! {
        Textarea09 {}
    }
}

fn textarea_10() -> Element {
    rsx! {
        Textarea10 {}
    }
}

fn textarea_11() -> Element {
    rsx! {
        Textarea11 {}
    }
}

fn textarea_12() -> Element {
    rsx! {
        Textarea12 {}
    }
}

fn textarea_13() -> Element {
    rsx! {
        Textarea13 {}
    }
}

fn textarea_14() -> Element {
    rsx! {
        Textarea14 {}
    }
}

fn textarea_15() -> Element {
    rsx! {
        Textarea15 {}
    }
}

fn textarea_16() -> Element {
    rsx! {
        Textarea16 {}
    }
}

fn textarea_17() -> Element {
    rsx! {
        Textarea17 {}
    }
}

fn textarea_18() -> Element {
    rsx! {
        Textarea18 {}
    }
}

fn textarea_19() -> Element {
    rsx! {
        Textarea19 {}
    }
}

fn textarea_20() -> Element {
    rsx! {
        Textarea20 {}
    }
}

fn timeline_01() -> Element {
    rsx! {
        Timeline01 {}
    }
}

fn timeline_02() -> Element {
    rsx! {
        Timeline02 {}
    }
}

fn timeline_03() -> Element {
    rsx! {
        Timeline03 {}
    }
}

fn timeline_04() -> Element {
    rsx! {
        Timeline04 {}
    }
}

fn timeline_05() -> Element {
    rsx! {
        Timeline05 {}
    }
}

fn timeline_06() -> Element {
    rsx! {
        Timeline06 {}
    }
}

fn timeline_07() -> Element {
    rsx! {
        Timeline07 {}
    }
}

fn timeline_08() -> Element {
    rsx! {
        Timeline08 {}
    }
}

fn timeline_09() -> Element {
    rsx! {
        Timeline09 {}
    }
}

fn timeline_10() -> Element {
    rsx! {
        Timeline10 {}
    }
}

fn timeline_11() -> Element {
    rsx! {
        Timeline11 {}
    }
}

fn timeline_12() -> Element {
    rsx! {
        Timeline12 {}
    }
}

fn tooltip_01() -> Element {
    rsx! {
        Tooltip01 {}
    }
}

fn tooltip_02() -> Element {
    rsx! {
        Tooltip02 {}
    }
}

fn tooltip_03() -> Element {
    rsx! {
        Tooltip03 {}
    }
}

fn tooltip_04() -> Element {
    rsx! {
        Tooltip04 {}
    }
}

fn tooltip_05() -> Element {
    rsx! {
        Tooltip05 {}
    }
}

fn tooltip_06() -> Element {
    rsx! {
        Tooltip06 {}
    }
}

fn tooltip_07() -> Element {
    rsx! {
        Tooltip07 {}
    }
}

fn tooltip_08() -> Element {
    rsx! {
        Tooltip08 {}
    }
}

fn tooltip_09() -> Element {
    rsx! {
        Tooltip09 {}
    }
}

fn tooltip_10() -> Element {
    rsx! {
        Tooltip10 {}
    }
}

fn tooltip_11() -> Element {
    rsx! {
        Tooltip11 {}
    }
}

fn tooltip_12() -> Element {
    rsx! {
        Tooltip12 {}
    }
}

fn tree_01() -> Element {
    rsx! {
        Tree01 {}
    }
}

fn tree_02() -> Element {
    rsx! {
        Tree02 {}
    }
}

fn tree_03() -> Element {
    rsx! {
        Tree03 {}
    }
}

fn tree_04() -> Element {
    rsx! {
        Tree04 {}
    }
}

fn tree_05() -> Element {
    rsx! {
        Tree05 {}
    }
}

fn tree_06() -> Element {
    rsx! {
        Tree06 {}
    }
}

fn tree_07() -> Element {
    rsx! {
        Tree07 {}
    }
}

fn tree_08() -> Element {
    rsx! {
        Tree08 {}
    }
}

fn tree_09() -> Element {
    rsx! {
        Tree09 {}
    }
}

fn tree_10() -> Element {
    rsx! {
        Tree10 {}
    }
}

fn tree_11() -> Element {
    rsx! {
        Tree11 {}
    }
}

fn tree_12() -> Element {
    rsx! {
        Tree12 {}
    }
}

fn tree_13() -> Element {
    rsx! {
        Tree13 {}
    }
}

fn tree_14() -> Element {
    rsx! {
        Tree14 {}
    }
}

fn tree_15() -> Element {
    rsx! {
        Tree15 {}
    }
}

fn voice_01() -> Element {
    rsx! {
        Voice01 {}
    }
}

fn voice_02() -> Element {
    rsx! {
        Voice02 {}
    }
}

fn voice_03() -> Element {
    rsx! {
        Voice03 {}
    }
}

fn voice_04() -> Element {
    rsx! {
        Voice04 {}
    }
}

fn voice_05() -> Element {
    rsx! {
        Voice05 {}
    }
}
