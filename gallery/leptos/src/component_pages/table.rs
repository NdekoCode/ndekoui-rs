use leptos::prelude::*;
use wasm_split_helpers::{SplitLoaderError, wasm_split};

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
use crate::components::ai_studio::ai_studio_01::AiStudio01;
use crate::components::ai_studio::ai_studio_02::AiStudio02;
use crate::components::ai_studio::ai_studio_03::AiStudio03;
use crate::components::ai_studio::ai_studio_04::AiStudio04;
use crate::components::ai_studio::ai_studio_05::AiStudio05;
use crate::components::ai_studio::ai_studio_06::AiStudio06;
use crate::components::ai_studio::ai_studio_07::AiStudio07;
use crate::components::ai_studio::ai_studio_08::AiStudio08;
use crate::components::ai_studio::ai_studio_09::AiStudio09;
use crate::components::ai_studio::ai_studio_10::AiStudio10;
use crate::components::ai_studio::ai_studio_11::AiStudio11;
use crate::components::ai_studio::ai_studio_12::AiStudio12;
use crate::components::ai_studio::ai_studio_13::AiStudio13;
use crate::components::ai_studio::ai_studio_14::AiStudio14;
use crate::components::ai_studio::ai_studio_15::AiStudio15;
use crate::components::ai_studio::ai_studio_16::AiStudio16;
use crate::components::ai_studio::ai_studio_17::AiStudio17;
use crate::components::ai_studio::ai_studio_18::AiStudio18;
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
use crate::components::assistant::assistant_01::Assistant01;
use crate::components::assistant::assistant_02::Assistant02;
use crate::components::assistant::assistant_03::Assistant03;
use crate::components::assistant::assistant_04::Assistant04;
use crate::components::assistant::assistant_05::Assistant05;
use crate::components::assistant::assistant_06::Assistant06;
use crate::components::assistant::assistant_07::Assistant07;
use crate::components::assistant::assistant_08::Assistant08;
use crate::components::assistant::assistant_09::Assistant09;
use crate::components::assistant::assistant_10::Assistant10;
use crate::components::assistant::assistant_11::Assistant11;
use crate::components::assistant::assistant_12::Assistant12;
use crate::components::audio_player::audio_player_01::AudioPlayer01;
use crate::components::audio_player::audio_player_02::AudioPlayer02;
use crate::components::audio_player::audio_player_03::AudioPlayer03;
use crate::components::audio_player::audio_player_04::AudioPlayer04;
use crate::components::audio_player::audio_player_05::AudioPlayer05;
use crate::components::audio_player::audio_player_06::AudioPlayer06;
use crate::components::audio_player::audio_player_07::AudioPlayer07;
use crate::components::audio_player::audio_player_08::AudioPlayer08;
use crate::components::audio_player::audio_player_09::AudioPlayer09;
use crate::components::audio_player::audio_player_10::AudioPlayer10;
use crate::components::audio_player::audio_player_11::AudioPlayer11;
use crate::components::audio_player::audio_player_12::AudioPlayer12;
use crate::components::auth_kit::auth_kit_01::AuthKit01;
use crate::components::auth_kit::auth_kit_02::AuthKit02;
use crate::components::auth_kit::auth_kit_03::AuthKit03;
use crate::components::auth_kit::auth_kit_04::AuthKit04;
use crate::components::auth_kit::auth_kit_05::AuthKit05;
use crate::components::auth_kit::auth_kit_06::AuthKit06;
use crate::components::auth_kit::auth_kit_07::AuthKit07;
use crate::components::auth_kit::auth_kit_08::AuthKit08;
use crate::components::auth_kit::auth_kit_09::AuthKit09;
use crate::components::auth_kit::auth_kit_10::AuthKit10;
use crate::components::auth_kit::auth_kit_11::AuthKit11;
use crate::components::auth_kit::auth_kit_12::AuthKit12;
use crate::components::auth_kit::auth_kit_13::AuthKit13;
use crate::components::auth_kit::auth_kit_14::AuthKit14;
use crate::components::auth_kit::auth_kit_15::AuthKit15;
use crate::components::auth_kit::auth_kit_16::AuthKit16;
use crate::components::auth_kit::auth_kit_17::AuthKit17;
use crate::components::auth_kit::auth_kit_18::AuthKit18;
use crate::components::auth_kit::auth_kit_19::AuthKit19;
use crate::components::auth_kit::auth_kit_20::AuthKit20;
use crate::components::auth_kit::auth_kit_21::AuthKit21;
use crate::components::auth_kit::auth_kit_22::AuthKit22;
use crate::components::auth_kit::auth_kit_23::AuthKit23;
use crate::components::auth_kit::auth_kit_24::AuthKit24;
use crate::components::auth_kit::auth_kit_25::AuthKit25;
use crate::components::auth_kit::auth_kit_26::AuthKit26;
use crate::components::auth_kit::auth_kit_27::AuthKit27;
use crate::components::auth_kit::auth_kit_28::AuthKit28;
use crate::components::auth_kit::auth_kit_29::AuthKit29;
use crate::components::auth_kit::auth_kit_30::AuthKit30;
use crate::components::auth_kit::auth_kit_31::AuthKit31;
use crate::components::auth_kit::auth_kit_32::AuthKit32;
use crate::components::auth_kit::auth_kit_33::AuthKit33;
use crate::components::auth_kit::auth_kit_34::AuthKit34;
use crate::components::auth_kit::auth_kit_35::AuthKit35;
use crate::components::auth_kit::auth_kit_36::AuthKit36;
use crate::components::auth_kit::auth_kit_37::AuthKit37;
use crate::components::auth_kit::auth_kit_38::AuthKit38;
use crate::components::auth_kit::auth_kit_39::AuthKit39;
use crate::components::auth_kit::auth_kit_40::AuthKit40;
use crate::components::auth_kit::auth_kit_41::AuthKit41;
use crate::components::auth_kit::auth_kit_42::AuthKit42;
use crate::components::auth_kit::auth_kit_43::AuthKit43;
use crate::components::auth_kit::auth_kit_44::AuthKit44;
use crate::components::auth_kit::auth_kit_45::AuthKit45;
use crate::components::auth_kit::auth_kit_46::AuthKit46;
use crate::components::auth_kit::auth_kit_47::AuthKit47;
use crate::components::auth_kit::auth_kit_48::AuthKit48;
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
use crate::components::avatar_generator::avatar_generator_01::AvatarGenerator01;
use crate::components::avatar_generator::avatar_generator_02::AvatarGenerator02;
use crate::components::avatar_generator::avatar_generator_03::AvatarGenerator03;
use crate::components::avatar_generator::avatar_generator_04::AvatarGenerator04;
use crate::components::avatar_generator::avatar_generator_05::AvatarGenerator05;
use crate::components::avatar_generator::avatar_generator_06::AvatarGenerator06;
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
use crate::components::carousel::carousel_01::Carousel01;
use crate::components::carousel::carousel_02::Carousel02;
use crate::components::carousel::carousel_03::Carousel03;
use crate::components::carousel::carousel_04::Carousel04;
use crate::components::cascader::cascader_01::Cascader01;
use crate::components::cascader::cascader_02::Cascader02;
use crate::components::cascader::cascader_03::Cascader03;
use crate::components::cascader::cascader_04::Cascader04;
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
use crate::components::color_picker::color_picker_01::ColorPicker01;
use crate::components::color_picker::color_picker_02::ColorPicker02;
use crate::components::color_picker::color_picker_03::ColorPicker03;
use crate::components::color_picker::color_picker_04::ColorPicker04;
use crate::components::color_picker::color_picker_05::ColorPicker05;
use crate::components::color_picker::color_picker_06::ColorPicker06;
use crate::components::color_picker::color_picker_07::ColorPicker07;
use crate::components::color_picker::color_picker_08::ColorPicker08;
use crate::components::command_palette::command_palette_01::CommandPalette01;
use crate::components::command_palette::command_palette_02::CommandPalette02;
use crate::components::command_palette::command_palette_03::CommandPalette03;
use crate::components::command_palette::command_palette_04::CommandPalette04;
use crate::components::command_palette::command_palette_05::CommandPalette05;
use crate::components::command_palette::command_palette_06::CommandPalette06;
use crate::components::comment::comment_01::Comment01;
use crate::components::comment::comment_02::Comment02;
use crate::components::comment::comment_03::Comment03;
use crate::components::comment::comment_04::Comment04;
use crate::components::comment::comment_05::Comment05;
use crate::components::comment::comment_06::Comment06;
use crate::components::comment::comment_07::Comment07;
use crate::components::comment::comment_08::Comment08;
use crate::components::context_menu::context_menu_01::ContextMenu01;
use crate::components::context_menu::context_menu_02::ContextMenu02;
use crate::components::context_menu::context_menu_03::ContextMenu03;
use crate::components::context_menu::context_menu_04::ContextMenu04;
use crate::components::crypto::crypto_01::Crypto01;
use crate::components::crypto::crypto_02::Crypto02;
use crate::components::crypto::crypto_03::Crypto03;
use crate::components::crypto::crypto_04::Crypto04;
use crate::components::crypto::crypto_05::Crypto05;
use crate::components::crypto::crypto_06::Crypto06;
use crate::components::crypto::crypto_07::Crypto07;
use crate::components::crypto::crypto_08::Crypto08;
use crate::components::crypto::crypto_09::Crypto09;
use crate::components::crypto::crypto_10::Crypto10;
use crate::components::crypto::crypto_11::Crypto11;
use crate::components::crypto::crypto_12::Crypto12;
use crate::components::crypto::crypto_13::Crypto13;
use crate::components::crypto::crypto_14::Crypto14;
use crate::components::crypto::crypto_15::Crypto15;
use crate::components::crypto::crypto_16::Crypto16;
use crate::components::crypto::crypto_17::Crypto17;
use crate::components::crypto::crypto_18::Crypto18;
use crate::components::crypto::crypto_19::Crypto19;
use crate::components::crypto::crypto_20::Crypto20;
use crate::components::data_grid::data_grid_01::DataGrid01;
use crate::components::data_grid::data_grid_02::DataGrid02;
use crate::components::data_grid::data_grid_03::DataGrid03;
use crate::components::data_grid::data_grid_04::DataGrid04;
use crate::components::data_grid::data_grid_05::DataGrid05;
use crate::components::data_grid::data_grid_06::DataGrid06;
use crate::components::data_grid::data_grid_07::DataGrid07;
use crate::components::data_grid::data_grid_08::DataGrid08;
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
use crate::components::diff_viewer::diff_viewer_01::DiffViewer01;
use crate::components::diff_viewer::diff_viewer_02::DiffViewer02;
use crate::components::diff_viewer::diff_viewer_03::DiffViewer03;
use crate::components::diff_viewer::diff_viewer_04::DiffViewer04;
use crate::components::dock::dock_01::Dock01;
use crate::components::dock::dock_02::Dock02;
use crate::components::dock::dock_03::Dock03;
use crate::components::dock::dock_04::Dock04;
use crate::components::drawer::drawer_01::Drawer01;
use crate::components::drawer::drawer_02::Drawer02;
use crate::components::drawer::drawer_03::Drawer03;
use crate::components::drawer::drawer_04::Drawer04;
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
use crate::components::editor::editor_01::Editor01;
use crate::components::editor::editor_02::Editor02;
use crate::components::editor::editor_03::Editor03;
use crate::components::editor::editor_04::Editor04;
use crate::components::editor::editor_05::Editor05;
use crate::components::editor::editor_06::Editor06;
use crate::components::editor::editor_07::Editor07;
use crate::components::editor::editor_08::Editor08;
use crate::components::effect::effect_01::Effect01;
use crate::components::effect::effect_02::Effect02;
use crate::components::effect::effect_03::Effect03;
use crate::components::effect::effect_04::Effect04;
use crate::components::effect::effect_05::Effect05;
use crate::components::emoji_picker::emoji_picker_01::EmojiPicker01;
use crate::components::emoji_picker::emoji_picker_02::EmojiPicker02;
use crate::components::emoji_picker::emoji_picker_03::EmojiPicker03;
use crate::components::emoji_picker::emoji_picker_04::EmojiPicker04;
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
use crate::components::gantt::gantt_01::Gantt01;
use crate::components::gantt::gantt_02::Gantt02;
use crate::components::gantt::gantt_03::Gantt03;
use crate::components::gantt::gantt_04::Gantt04;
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
use crate::components::kanban::kanban_01::Kanban01;
use crate::components::kanban::kanban_02::Kanban02;
use crate::components::kanban::kanban_03::Kanban03;
use crate::components::kanban::kanban_04::Kanban04;
use crate::components::kanban::kanban_05::Kanban05;
use crate::components::kanban::kanban_06::Kanban06;
use crate::components::kanban::kanban_07::Kanban07;
use crate::components::kanban::kanban_08::Kanban08;
use crate::components::loading::loading_01::Loading01;
use crate::components::loading::loading_02::Loading02;
use crate::components::loading::loading_03::Loading03;
use crate::components::loading::loading_04::Loading04;
use crate::components::loading::loading_05::Loading05;
use crate::components::loading::loading_06::Loading06;
use crate::components::loading::loading_07::Loading07;
use crate::components::menubar::menubar_01::Menubar01;
use crate::components::menubar::menubar_02::Menubar02;
use crate::components::menubar::menubar_03::Menubar03;
use crate::components::menubar::menubar_04::Menubar04;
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
use crate::components::navbar::navbar_21::Navbar21;
use crate::components::notes::notes_01::Notes01;
use crate::components::notes::notes_02::Notes02;
use crate::components::notes::notes_03::Notes03;
use crate::components::notes::notes_04::Notes04;
use crate::components::notes::notes_05::Notes05;
use crate::components::notes::notes_06::Notes06;
use crate::components::notes::notes_07::Notes07;
use crate::components::notes::notes_08::Notes08;
use crate::components::notes::notes_09::Notes09;
use crate::components::notes::notes_10::Notes10;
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
use crate::components::number_field::number_field_01::NumberField01;
use crate::components::number_field::number_field_02::NumberField02;
use crate::components::number_field::number_field_03::NumberField03;
use crate::components::number_field::number_field_04::NumberField04;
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
use crate::components::payment::payment_01::Payment01;
use crate::components::payment::payment_02::Payment02;
use crate::components::payment::payment_03::Payment03;
use crate::components::payment::payment_04::Payment04;
use crate::components::payment::payment_05::Payment05;
use crate::components::payment::payment_06::Payment06;
use crate::components::payment::payment_07::Payment07;
use crate::components::payment::payment_08::Payment08;
use crate::components::payment::payment_09::Payment09;
use crate::components::payment::payment_10::Payment10;
use crate::components::phone_input::phone_input_01::PhoneInput01;
use crate::components::phone_input::phone_input_02::PhoneInput02;
use crate::components::phone_input::phone_input_03::PhoneInput03;
use crate::components::phone_input::phone_input_04::PhoneInput04;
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
use crate::components::query_builder::query_builder_01::QueryBuilder01;
use crate::components::query_builder::query_builder_02::QueryBuilder02;
use crate::components::query_builder::query_builder_03::QueryBuilder03;
use crate::components::query_builder::query_builder_04::QueryBuilder04;
use crate::components::questionnaire::questionnaire_01::Questionnaire01;
use crate::components::questionnaire::questionnaire_02::Questionnaire02;
use crate::components::questionnaire::questionnaire_03::Questionnaire03;
use crate::components::questionnaire::questionnaire_04::Questionnaire04;
use crate::components::questionnaire::questionnaire_05::Questionnaire05;
use crate::components::questionnaire::questionnaire_06::Questionnaire06;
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
use crate::components::rating::rating_01::Rating01;
use crate::components::rating::rating_02::Rating02;
use crate::components::rating::rating_03::Rating03;
use crate::components::rating::rating_04::Rating04;
use crate::components::resizable::resizable_01::Resizable01;
use crate::components::resizable::resizable_02::Resizable02;
use crate::components::resizable::resizable_03::Resizable03;
use crate::components::resizable::resizable_04::Resizable04;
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
use crate::components::scrollspy::scrollspy_01::Scrollspy01;
use crate::components::scrollspy::scrollspy_02::Scrollspy02;
use crate::components::scrollspy::scrollspy_03::Scrollspy03;
use crate::components::scrollspy::scrollspy_04::Scrollspy04;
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
use crate::components::sidebar::sidebar_01::Sidebar01;
use crate::components::sidebar::sidebar_02::Sidebar02;
use crate::components::sidebar::sidebar_03::Sidebar03;
use crate::components::sidebar::sidebar_04::Sidebar04;
use crate::components::sidebar::sidebar_05::Sidebar05;
use crate::components::sidebar::sidebar_06::Sidebar06;
use crate::components::sidebar::sidebar_07::Sidebar07;
use crate::components::sidebar::sidebar_08::Sidebar08;
use crate::components::sidebar::sidebar_09::Sidebar09;
use crate::components::sidebar::sidebar_10::Sidebar10;
use crate::components::sidebar::sidebar_11::Sidebar11;
use crate::components::sidebar::sidebar_12::Sidebar12;
use crate::components::sidebar::sidebar_13::Sidebar13;
use crate::components::sidebar::sidebar_14::Sidebar14;
use crate::components::sidebar::sidebar_15::Sidebar15;
use crate::components::sidebar::sidebar_16::Sidebar16;
use crate::components::signature::signature_01::Signature01;
use crate::components::signature::signature_02::Signature02;
use crate::components::signature::signature_03::Signature03;
use crate::components::signature::signature_04::Signature04;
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
use crate::components::sortable::sortable_01::Sortable01;
use crate::components::sortable::sortable_02::Sortable02;
use crate::components::sortable::sortable_03::Sortable03;
use crate::components::sortable::sortable_04::Sortable04;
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
use crate::components::tags_input::tags_input_01::TagsInput01;
use crate::components::tags_input::tags_input_02::TagsInput02;
use crate::components::tags_input::tags_input_03::TagsInput03;
use crate::components::tags_input::tags_input_04::TagsInput04;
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
use crate::components::time_picker::time_picker_01::TimePicker01;
use crate::components::time_picker::time_picker_02::TimePicker02;
use crate::components::time_picker::time_picker_03::TimePicker03;
use crate::components::time_picker::time_picker_04::TimePicker04;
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
use crate::components::tour::tour_01::Tour01;
use crate::components::tour::tour_02::Tour02;
use crate::components::tour::tour_03::Tour03;
use crate::components::tour::tour_04::Tour04;
use crate::components::trace::trace_01::Trace01;
use crate::components::trace::trace_02::Trace02;
use crate::components::trace::trace_03::Trace03;
use crate::components::trace::trace_04::Trace04;
use crate::components::trace::trace_05::Trace05;
use crate::components::trace::trace_06::Trace06;
use crate::components::trading::trading_01::Trading01;
use crate::components::trading::trading_02::Trading02;
use crate::components::trading::trading_03::Trading03;
use crate::components::trading::trading_04::Trading04;
use crate::components::trading::trading_05::Trading05;
use crate::components::trading::trading_06::Trading06;
use crate::components::trading::trading_07::Trading07;
use crate::components::trading::trading_08::Trading08;
use crate::components::trading::trading_09::Trading09;
use crate::components::trading::trading_10::Trading10;
use crate::components::trading::trading_11::Trading11;
use crate::components::trading::trading_12::Trading12;
use crate::components::trading::trading_13::Trading13;
use crate::components::trading::trading_14::Trading14;
use crate::components::trading::trading_15::Trading15;
use crate::components::trading::trading_16::Trading16;
use crate::components::trading::trading_17::Trading17;
use crate::components::trading::trading_18::Trading18;
use crate::components::trading::trading_19::Trading19;
use crate::components::trading::trading_20::Trading20;
use crate::components::trading::trading_21::Trading21;
use crate::components::trading::trading_22::Trading22;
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
use crate::components::user_menu::user_menu_01::UserMenu01;
use crate::components::user_menu::user_menu_02::UserMenu02;
use crate::components::user_menu::user_menu_03::UserMenu03;
use crate::components::user_menu::user_menu_04::UserMenu04;
use crate::components::user_menu::user_menu_05::UserMenu05;
use crate::components::user_menu::user_menu_06::UserMenu06;
use crate::components::user_menu::user_menu_07::UserMenu07;
use crate::components::user_menu::user_menu_08::UserMenu08;
use crate::components::user_menu::user_menu_09::UserMenu09;
use crate::components::user_menu::user_menu_10::UserMenu10;
use crate::components::user_menu::user_menu_11::UserMenu11;
use crate::components::user_menu::user_menu_12::UserMenu12;
use crate::components::video_player::video_player_01::VideoPlayer01;
use crate::components::video_player::video_player_02::VideoPlayer02;
use crate::components::video_player::video_player_03::VideoPlayer03;
use crate::components::video_player::video_player_04::VideoPlayer04;
use crate::components::video_player::video_player_05::VideoPlayer05;
use crate::components::video_player::video_player_06::VideoPlayer06;
use crate::components::video_player::video_player_07::VideoPlayer07;
use crate::components::video_player::video_player_08::VideoPlayer08;
use crate::components::video_player::video_player_09::VideoPlayer09;
use crate::components::video_player::video_player_10::VideoPlayer10;
use crate::components::voice::voice_01::Voice01;
use crate::components::voice::voice_02::Voice02;
use crate::components::voice::voice_03::Voice03;
use crate::components::voice::voice_04::Voice04;
use crate::components::voice::voice_05::Voice05;
use crate::components::workspace_switcher::workspace_switcher_01::WorkspaceSwitcher01;
use crate::components::workspace_switcher::workspace_switcher_02::WorkspaceSwitcher02;
use crate::components::workspace_switcher::workspace_switcher_03::WorkspaceSwitcher03;
use crate::components::workspace_switcher::workspace_switcher_04::WorkspaceSwitcher04;
use crate::components::workspace_switcher::workspace_switcher_05::WorkspaceSwitcher05;
use crate::components::workspace_switcher::workspace_switcher_06::WorkspaceSwitcher06;
use crate::components::workspace_switcher::workspace_switcher_07::WorkspaceSwitcher07;
use crate::components::workspace_switcher::workspace_switcher_08::WorkspaceSwitcher08;
use crate::kit::PreviewWidth;
use crate::lazy_demo::{Demo, lazy_demo};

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
        category: "navbar",
        category_name: "Navbar",
        name: "navbar-21",
        title: "Navbar with picture panels",
        width: PreviewWidth::Full,
        demo: navbar_21,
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
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-01",
        title: "Prompt playground",
        width: PreviewWidth::Wide,
        demo: ai_studio_01,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-02",
        title: "Compare models",
        width: PreviewWidth::Wide,
        demo: ai_studio_02,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-03",
        title: "Prompt versions",
        width: PreviewWidth::Wide,
        demo: ai_studio_03,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-04",
        title: "Label the examples",
        width: PreviewWidth::Wide,
        demo: ai_studio_04,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-05",
        title: "Evaluation run",
        width: PreviewWidth::Wide,
        demo: ai_studio_05,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-06",
        title: "Fine-tune job",
        width: PreviewWidth::Wide,
        demo: ai_studio_06,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-07",
        title: "Picture variations",
        width: PreviewWidth::Wide,
        demo: ai_studio_07,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-08",
        title: "Repaint a picture",
        width: PreviewWidth::Wide,
        demo: ai_studio_08,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-09",
        title: "Read a text aloud",
        width: PreviewWidth::Wide,
        demo: ai_studio_09,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-10",
        title: "Correct the speakers",
        width: PreviewWidth::Wide,
        demo: ai_studio_10,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-11",
        title: "Retrieval inspector",
        width: PreviewWidth::Wide,
        demo: ai_studio_11,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-12",
        title: "Token counter",
        width: PreviewWidth::Wide,
        demo: ai_studio_12,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-13",
        title: "System prompt builder",
        width: PreviewWidth::Wide,
        demo: ai_studio_13,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-14",
        title: "Guardrails with a test",
        width: PreviewWidth::Wide,
        demo: ai_studio_14,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-15",
        title: "Usage and budget",
        width: PreviewWidth::Wide,
        demo: ai_studio_15,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-16",
        title: "Model router",
        width: PreviewWidth::Wide,
        demo: ai_studio_16,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-17",
        title: "Shape of the reply",
        width: PreviewWidth::Wide,
        demo: ai_studio_17,
    },
    ComponentPage {
        category: "ai-studio",
        category_name: "AI studio",
        name: "ai-studio-18",
        title: "Live log",
        width: PreviewWidth::Wide,
        demo: ai_studio_18,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-01",
        title: "Assistant that folds away",
        width: PreviewWidth::Wide,
        demo: assistant_01,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-02",
        title: "Suggestions for the page",
        width: PreviewWidth::Compact,
        demo: assistant_02,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-03",
        title: "Meeting notes",
        width: PreviewWidth::Wide,
        demo: assistant_03,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-04",
        title: "Email draft",
        width: PreviewWidth::Wide,
        demo: assistant_04,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-05",
        title: "Form from a sentence",
        width: PreviewWidth::Wide,
        demo: assistant_05,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-06",
        title: "Ask the table",
        width: PreviewWidth::Wide,
        demo: assistant_06,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-07",
        title: "Find a time",
        width: PreviewWidth::Wide,
        demo: assistant_07,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-08",
        title: "What it remembers",
        width: PreviewWidth::Wide,
        demo: assistant_08,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-09",
        title: "Ask a document",
        width: PreviewWidth::Wide,
        demo: assistant_09,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-10",
        title: "Homes in the chat",
        width: PreviewWidth::Wide,
        demo: assistant_10,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-11",
        title: "Permission in the chat",
        width: PreviewWidth::Wide,
        demo: assistant_11,
    },
    ComponentPage {
        category: "assistant",
        category_name: "Assistant",
        name: "assistant-12",
        title: "Hand over to a person",
        width: PreviewWidth::Compact,
        demo: assistant_12,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-01",
        title: "Compact player card",
        width: PreviewWidth::Compact,
        demo: audio_player_01,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-02",
        title: "Waveform track",
        width: PreviewWidth::Wide,
        demo: audio_player_02,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-03",
        title: "Album with track list",
        width: PreviewWidth::Wide,
        demo: audio_player_03,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-04",
        title: "Docked mini player",
        width: PreviewWidth::Compact,
        demo: audio_player_04,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-05",
        title: "Podcast with chapters",
        width: PreviewWidth::Compact,
        demo: audio_player_05,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-06",
        title: "Reorderable queue",
        width: PreviewWidth::Compact,
        demo: audio_player_06,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-07",
        title: "Synced lyrics",
        width: PreviewWidth::Compact,
        demo: audio_player_07,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-08",
        title: "Voice message bubbles",
        width: PreviewWidth::Compact,
        demo: audio_player_08,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-09",
        title: "Mix comparison",
        width: PreviewWidth::Wide,
        demo: audio_player_09,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-10",
        title: "Voice recorder",
        width: PreviewWidth::Compact,
        demo: audio_player_10,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-11",
        title: "Sleep timer",
        width: PreviewWidth::Compact,
        demo: audio_player_11,
    },
    ComponentPage {
        category: "audio-player",
        category_name: "Audio player",
        name: "audio-player-12",
        title: "Equaliser with presets",
        width: PreviewWidth::Compact,
        demo: audio_player_12,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-01",
        title: "Sign in",
        width: PreviewWidth::Compact,
        demo: auth_kit_01,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-02",
        title: "Password for a known email",
        width: PreviewWidth::Compact,
        demo: auth_kit_02,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-03",
        title: "Sign up with password rules",
        width: PreviewWidth::Compact,
        demo: auth_kit_03,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-04",
        title: "Email code",
        width: PreviewWidth::Compact,
        demo: auth_kit_04,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-05",
        title: "Magic link",
        width: PreviewWidth::Compact,
        demo: auth_kit_05,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-06",
        title: "Passkey creation",
        width: PreviewWidth::Compact,
        demo: auth_kit_06,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-07",
        title: "One tap prompt",
        width: PreviewWidth::Wide,
        demo: auth_kit_07,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-08",
        title: "Account chooser",
        width: PreviewWidth::Compact,
        demo: auth_kit_08,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-09",
        title: "Single sign-on by domain",
        width: PreviewWidth::Compact,
        demo: auth_kit_09,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-10",
        title: "Single sign-on required",
        width: PreviewWidth::Compact,
        demo: auth_kit_10,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-11",
        title: "Forgot password",
        width: PreviewWidth::Compact,
        demo: auth_kit_11,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-12",
        title: "New password",
        width: PreviewWidth::Compact,
        demo: auth_kit_12,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-13",
        title: "Two-factor set-up",
        width: PreviewWidth::Wide,
        demo: auth_kit_13,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-14",
        title: "Backup codes",
        width: PreviewWidth::Compact,
        demo: auth_kit_14,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-15",
        title: "Two-factor challenge",
        width: PreviewWidth::Compact,
        demo: auth_kit_15,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-16",
        title: "Phone sign in",
        width: PreviewWidth::Compact,
        demo: auth_kit_16,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-17",
        title: "Connect a device",
        width: PreviewWidth::Compact,
        demo: auth_kit_17,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-18",
        title: "App permissions",
        width: PreviewWidth::Compact,
        demo: auth_kit_18,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-19",
        title: "Waitlist",
        width: PreviewWidth::Compact,
        demo: auth_kit_19,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-20",
        title: "Session expired",
        width: PreviewWidth::Wide,
        demo: auth_kit_20,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-21",
        title: "Account locked",
        width: PreviewWidth::Compact,
        demo: auth_kit_21,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-22",
        title: "Confirm it is you",
        width: PreviewWidth::Wide,
        demo: auth_kit_22,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-23",
        title: "Wallet sign in",
        width: PreviewWidth::Compact,
        demo: auth_kit_23,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-24",
        title: "Hold to verify",
        width: PreviewWidth::Compact,
        demo: auth_kit_24,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-25",
        title: "Create an organisation",
        width: PreviewWidth::Wide,
        demo: auth_kit_25,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-26",
        title: "Choose an organisation",
        width: PreviewWidth::Compact,
        demo: auth_kit_26,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-27",
        title: "Accept an invitation",
        width: PreviewWidth::Compact,
        demo: auth_kit_27,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-28",
        title: "Invite by email list",
        width: PreviewWidth::Wide,
        demo: auth_kit_28,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-29",
        title: "Members table",
        width: PreviewWidth::Full,
        demo: auth_kit_29,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-30",
        title: "Roles and permissions",
        width: PreviewWidth::Full,
        demo: auth_kit_30,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-31",
        title: "User profile panel",
        width: PreviewWidth::Wide,
        demo: auth_kit_31,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-32",
        title: "Passkeys manager",
        width: PreviewWidth::Wide,
        demo: auth_kit_32,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-33",
        title: "Active devices",
        width: PreviewWidth::Wide,
        demo: auth_kit_33,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-34",
        title: "Change password",
        width: PreviewWidth::Compact,
        demo: auth_kit_34,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-35",
        title: "Delete account",
        width: PreviewWidth::Wide,
        demo: auth_kit_35,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-36",
        title: "Connected accounts",
        width: PreviewWidth::Wide,
        demo: auth_kit_36,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-37",
        title: "Domain verification",
        width: PreviewWidth::Wide,
        demo: auth_kit_37,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-38",
        title: "Single sign-on set-up",
        width: PreviewWidth::Wide,
        demo: auth_kit_38,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-39",
        title: "Directory sync",
        width: PreviewWidth::Wide,
        demo: auth_kit_39,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-40",
        title: "API keys",
        width: PreviewWidth::Wide,
        demo: auth_kit_40,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-41",
        title: "Audit log",
        width: PreviewWidth::Wide,
        demo: auth_kit_41,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-42",
        title: "Impersonation banner",
        width: PreviewWidth::Wide,
        demo: auth_kit_42,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-43",
        title: "Two-factor policy",
        width: PreviewWidth::Wide,
        demo: auth_kit_43,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-44",
        title: "Verify email banner",
        width: PreviewWidth::Wide,
        demo: auth_kit_44,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-45",
        title: "Complete your profile",
        width: PreviewWidth::Compact,
        demo: auth_kit_45,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-46",
        title: "Request workspace access",
        width: PreviewWidth::Compact,
        demo: auth_kit_46,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-47",
        title: "Security overview",
        width: PreviewWidth::Wide,
        demo: auth_kit_47,
    },
    ComponentPage {
        category: "auth-kit",
        category_name: "Auth kit",
        name: "auth-kit-48",
        title: "New sign in notice",
        width: PreviewWidth::Compact,
        demo: auth_kit_48,
    },
    ComponentPage {
        category: "avatar-generator",
        category_name: "Avatar generator",
        name: "avatar-generator-01",
        title: "Style and seed",
        width: PreviewWidth::Compact,
        demo: avatar_generator_01,
    },
    ComponentPage {
        category: "avatar-generator",
        category_name: "Avatar generator",
        name: "avatar-generator-02",
        title: "Face builder",
        width: PreviewWidth::Wide,
        demo: avatar_generator_02,
    },
    ComponentPage {
        category: "avatar-generator",
        category_name: "Avatar generator",
        name: "avatar-generator-03",
        title: "Team set from names",
        width: PreviewWidth::Full,
        demo: avatar_generator_03,
    },
    ComponentPage {
        category: "avatar-generator",
        category_name: "Avatar generator",
        name: "avatar-generator-04",
        title: "Palette choice",
        width: PreviewWidth::Wide,
        demo: avatar_generator_04,
    },
    ComponentPage {
        category: "avatar-generator",
        category_name: "Avatar generator",
        name: "avatar-generator-05",
        title: "Export as SVG",
        width: PreviewWidth::Compact,
        demo: avatar_generator_05,
    },
    ComponentPage {
        category: "avatar-generator",
        category_name: "Avatar generator",
        name: "avatar-generator-06",
        title: "Avatar in a profile form",
        width: PreviewWidth::Compact,
        demo: avatar_generator_06,
    },
    ComponentPage {
        category: "carousel",
        category_name: "Carousel",
        name: "carousel-01",
        title: "Photos of a stay",
        width: PreviewWidth::Compact,
        demo: carousel_01,
    },
    ComponentPage {
        category: "carousel",
        category_name: "Carousel",
        name: "carousel-02",
        title: "Steps with timers",
        width: PreviewWidth::Compact,
        demo: carousel_02,
    },
    ComponentPage {
        category: "carousel",
        category_name: "Carousel",
        name: "carousel-03",
        title: "Days of the week",
        width: PreviewWidth::Wide,
        demo: carousel_03,
    },
    ComponentPage {
        category: "carousel",
        category_name: "Carousel",
        name: "carousel-04",
        title: "Three questions",
        width: PreviewWidth::Compact,
        demo: carousel_04,
    },
    ComponentPage {
        category: "cascader",
        category_name: "Cascader",
        name: "cascader-01",
        title: "Columns in a popover",
        width: PreviewWidth::Compact,
        demo: cascader_01,
    },
    ComponentPage {
        category: "cascader",
        category_name: "Cascader",
        name: "cascader-02",
        title: "Search by path",
        width: PreviewWidth::Compact,
        demo: cascader_02,
    },
    ComponentPage {
        category: "cascader",
        category_name: "Cascader",
        name: "cascader-03",
        title: "Several at once",
        width: PreviewWidth::Wide,
        demo: cascader_03,
    },
    ComponentPage {
        category: "cascader",
        category_name: "Cascader",
        name: "cascader-04",
        title: "One panel that loads",
        width: PreviewWidth::Compact,
        demo: cascader_04,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-01",
        title: "Color field",
        width: PreviewWidth::Compact,
        demo: color_picker_01,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-02",
        title: "Swatches by family",
        width: PreviewWidth::Compact,
        demo: color_picker_02,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-03",
        title: "Full panel",
        width: PreviewWidth::Compact,
        demo: color_picker_03,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-04",
        title: "Gradient builder",
        width: PreviewWidth::Wide,
        demo: color_picker_04,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-05",
        title: "Palette from one color",
        width: PreviewWidth::Full,
        demo: color_picker_05,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-06",
        title: "Theme tokens",
        width: PreviewWidth::Wide,
        demo: color_picker_06,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-07",
        title: "Recent and kept colors",
        width: PreviewWidth::Wide,
        demo: color_picker_07,
    },
    ComponentPage {
        category: "color-picker",
        category_name: "Color picker",
        name: "color-picker-08",
        title: "Contrast checker",
        width: PreviewWidth::Compact,
        demo: color_picker_08,
    },
    ComponentPage {
        category: "command-palette",
        category_name: "Command palette",
        name: "command-palette-01",
        title: "Actions with shortcuts",
        width: PreviewWidth::Compact,
        demo: command_palette_01,
    },
    ComponentPage {
        category: "command-palette",
        category_name: "Command palette",
        name: "command-palette-02",
        title: "Nested pages",
        width: PreviewWidth::Compact,
        demo: command_palette_02,
    },
    ComponentPage {
        category: "command-palette",
        category_name: "Command palette",
        name: "command-palette-03",
        title: "Recent and pinned",
        width: PreviewWidth::Wide,
        demo: command_palette_03,
    },
    ComponentPage {
        category: "command-palette",
        category_name: "Command palette",
        name: "command-palette-04",
        title: "Results with a preview",
        width: PreviewWidth::Wide,
        demo: command_palette_04,
    },
    ComponentPage {
        category: "command-palette",
        category_name: "Command palette",
        name: "command-palette-05",
        title: "Search or ask",
        width: PreviewWidth::Wide,
        demo: command_palette_05,
    },
    ComponentPage {
        category: "command-palette",
        category_name: "Command palette",
        name: "command-palette-06",
        title: "Inside a page",
        width: PreviewWidth::Wide,
        demo: command_palette_06,
    },
    ComponentPage {
        category: "context-menu",
        category_name: "Context menu",
        name: "context-menu-01",
        title: "Files of a project",
        width: PreviewWidth::Compact,
        demo: context_menu_01,
    },
    ComponentPage {
        category: "context-menu",
        category_name: "Context menu",
        name: "context-menu-02",
        title: "Floor plan view",
        width: PreviewWidth::Wide,
        demo: context_menu_02,
    },
    ComponentPage {
        category: "context-menu",
        category_name: "Context menu",
        name: "context-menu-03",
        title: "Chat messages",
        width: PreviewWidth::Compact,
        demo: context_menu_03,
    },
    ComponentPage {
        category: "context-menu",
        category_name: "Context menu",
        name: "context-menu-04",
        title: "Shift planner",
        width: PreviewWidth::Compact,
        demo: context_menu_04,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-01",
        title: "Connect a wallet",
        width: PreviewWidth::Compact,
        demo: crypto_01,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-02",
        title: "Balance card",
        width: PreviewWidth::Compact,
        demo: crypto_02,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-03",
        title: "Token list",
        width: PreviewWidth::Compact,
        demo: crypto_03,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-04",
        title: "Send in steps",
        width: PreviewWidth::Compact,
        demo: crypto_04,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-05",
        title: "Receive tokens",
        width: PreviewWidth::Compact,
        demo: crypto_05,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-06",
        title: "Token swap",
        width: PreviewWidth::Compact,
        demo: crypto_06,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-07",
        title: "Transaction review",
        width: PreviewWidth::Compact,
        demo: crypto_07,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-08",
        title: "Transaction tracker",
        width: PreviewWidth::Compact,
        demo: crypto_08,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-09",
        title: "Activity by day",
        width: PreviewWidth::Compact,
        demo: crypto_09,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-10",
        title: "Network switcher",
        width: PreviewWidth::Compact,
        demo: crypto_10,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-11",
        title: "Network bridge",
        width: PreviewWidth::Compact,
        demo: crypto_11,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-12",
        title: "Staking form",
        width: PreviewWidth::Compact,
        demo: crypto_12,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-13",
        title: "Collectibles gallery",
        width: PreviewWidth::Wide,
        demo: crypto_13,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-14",
        title: "Recovery phrase",
        width: PreviewWidth::Compact,
        demo: crypto_14,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-15",
        title: "App permissions",
        width: PreviewWidth::Compact,
        demo: crypto_15,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-16",
        title: "Network fees",
        width: PreviewWidth::Compact,
        demo: crypto_16,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-17",
        title: "Shared approval",
        width: PreviewWidth::Compact,
        demo: crypto_17,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-18",
        title: "Address book",
        width: PreviewWidth::Compact,
        demo: crypto_18,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-19",
        title: "Portfolio by network",
        width: PreviewWidth::Compact,
        demo: crypto_19,
    },
    ComponentPage {
        category: "crypto",
        category_name: "Crypto",
        name: "crypto-20",
        title: "Risky signature",
        width: PreviewWidth::Compact,
        demo: crypto_20,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-01",
        title: "Sort and resize",
        width: PreviewWidth::Full,
        demo: data_grid_01,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-02",
        title: "Pinned column",
        width: PreviewWidth::Full,
        demo: data_grid_02,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-03",
        title: "Selection and bulk actions",
        width: PreviewWidth::Full,
        demo: data_grid_03,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-04",
        title: "Inline cell editing",
        width: PreviewWidth::Full,
        demo: data_grid_04,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-05",
        title: "Groups with totals",
        width: PreviewWidth::Full,
        demo: data_grid_05,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-06",
        title: "Columns shown and ordered",
        width: PreviewWidth::Full,
        demo: data_grid_06,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-07",
        title: "Filters as chips",
        width: PreviewWidth::Full,
        demo: data_grid_07,
    },
    ComponentPage {
        category: "data-grid",
        category_name: "Data grid",
        name: "data-grid-08",
        title: "Long list by window",
        width: PreviewWidth::Full,
        demo: data_grid_08,
    },
    ComponentPage {
        category: "diff-viewer",
        category_name: "Diff viewer",
        name: "diff-viewer-01",
        title: "Side by side",
        width: PreviewWidth::Full,
        demo: diff_viewer_01,
    },
    ComponentPage {
        category: "diff-viewer",
        category_name: "Diff viewer",
        name: "diff-viewer-02",
        title: "One column",
        width: PreviewWidth::Wide,
        demo: diff_viewer_02,
    },
    ComponentPage {
        category: "diff-viewer",
        category_name: "Diff viewer",
        name: "diff-viewer-03",
        title: "Word by word",
        width: PreviewWidth::Wide,
        demo: diff_viewer_03,
    },
    ComponentPage {
        category: "diff-viewer",
        category_name: "Diff viewer",
        name: "diff-viewer-04",
        title: "Files with comments",
        width: PreviewWidth::Full,
        demo: diff_viewer_04,
    },
    ComponentPage {
        category: "dock",
        category_name: "Dock",
        name: "dock-01",
        title: "Magnifying dock",
        width: PreviewWidth::Wide,
        demo: dock_01,
    },
    ComponentPage {
        category: "dock",
        category_name: "Dock",
        name: "dock-02",
        title: "Tool dock on a board",
        width: PreviewWidth::Wide,
        demo: dock_02,
    },
    ComponentPage {
        category: "dock",
        category_name: "Dock",
        name: "dock-03",
        title: "Tab dock for phones",
        width: PreviewWidth::Compact,
        demo: dock_03,
    },
    ComponentPage {
        category: "dock",
        category_name: "Dock",
        name: "dock-04",
        title: "Activity dock",
        width: PreviewWidth::Compact,
        demo: dock_04,
    },
    ComponentPage {
        category: "drawer",
        category_name: "Drawer",
        name: "drawer-01",
        title: "Cafe order",
        width: PreviewWidth::Compact,
        demo: drawer_01,
    },
    ComponentPage {
        category: "drawer",
        category_name: "Drawer",
        name: "drawer-02",
        title: "Bike docks on a map",
        width: PreviewWidth::Compact,
        demo: drawer_02,
    },
    ComponentPage {
        category: "drawer",
        category_name: "Drawer",
        name: "drawer-03",
        title: "Stay filters",
        width: PreviewWidth::Compact,
        demo: drawer_03,
    },
    ComponentPage {
        category: "drawer",
        category_name: "Drawer",
        name: "drawer-04",
        title: "Parcel problem",
        width: PreviewWidth::Compact,
        demo: drawer_04,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-01",
        title: "Floating toolbar",
        width: PreviewWidth::Wide,
        demo: editor_01,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-02",
        title: "Slash menu",
        width: PreviewWidth::Wide,
        demo: editor_02,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-03",
        title: "Markdown and preview",
        width: PreviewWidth::Full,
        demo: editor_03,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-04",
        title: "Code editor",
        width: PreviewWidth::Full,
        demo: editor_04,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-05",
        title: "Comments beside the text",
        width: PreviewWidth::Full,
        demo: editor_05,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-06",
        title: "Suggested changes",
        width: PreviewWidth::Wide,
        demo: editor_06,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-07",
        title: "Mentions and links",
        width: PreviewWidth::Wide,
        demo: editor_07,
    },
    ComponentPage {
        category: "editor",
        category_name: "Editor",
        name: "editor-08",
        title: "Outline and reading time",
        width: PreviewWidth::Full,
        demo: editor_08,
    },
    ComponentPage {
        category: "emoji-picker",
        category_name: "Emoji picker",
        name: "emoji-picker-01",
        title: "Picker beside a message",
        width: PreviewWidth::Compact,
        demo: emoji_picker_01,
    },
    ComponentPage {
        category: "emoji-picker",
        category_name: "Emoji picker",
        name: "emoji-picker-02",
        title: "Reaction bar",
        width: PreviewWidth::Compact,
        demo: emoji_picker_02,
    },
    ComponentPage {
        category: "emoji-picker",
        category_name: "Emoji picker",
        name: "emoji-picker-03",
        title: "Reactions on messages",
        width: PreviewWidth::Wide,
        demo: emoji_picker_03,
    },
    ComponentPage {
        category: "emoji-picker",
        category_name: "Emoji picker",
        name: "emoji-picker-04",
        title: "Page icon",
        width: PreviewWidth::Wide,
        demo: emoji_picker_04,
    },
    ComponentPage {
        category: "gantt",
        category_name: "Gantt",
        name: "gantt-01",
        title: "Days, weeks or months",
        width: PreviewWidth::Full,
        demo: gantt_01,
    },
    ComponentPage {
        category: "gantt",
        category_name: "Gantt",
        name: "gantt-02",
        title: "Steps that depend",
        width: PreviewWidth::Full,
        demo: gantt_02,
    },
    ComponentPage {
        category: "gantt",
        category_name: "Gantt",
        name: "gantt-03",
        title: "Move and stretch",
        width: PreviewWidth::Full,
        demo: gantt_03,
    },
    ComponentPage {
        category: "gantt",
        category_name: "Gantt",
        name: "gantt-04",
        title: "Progress and milestones",
        width: PreviewWidth::Full,
        demo: gantt_04,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-01",
        title: "Repair board",
        width: PreviewWidth::Full,
        demo: kanban_01,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-02",
        title: "Lanes per cook",
        width: PreviewWidth::Full,
        demo: kanban_02,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-03",
        title: "Limits per column",
        width: PreviewWidth::Full,
        demo: kanban_03,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-04",
        title: "Cards with a checklist",
        width: PreviewWidth::Full,
        demo: kanban_04,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-05",
        title: "Folded columns",
        width: PreviewWidth::Full,
        demo: kanban_05,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-06",
        title: "Add in place",
        width: PreviewWidth::Full,
        demo: kanban_06,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-07",
        title: "Move several at once",
        width: PreviewWidth::Full,
        demo: kanban_07,
    },
    ComponentPage {
        category: "kanban",
        category_name: "Kanban",
        name: "kanban-08",
        title: "Filter by person and label",
        width: PreviewWidth::Full,
        demo: kanban_08,
    },
    ComponentPage {
        category: "menubar",
        category_name: "Menubar",
        name: "menubar-01",
        title: "Text page editor",
        width: PreviewWidth::Wide,
        demo: menubar_01,
    },
    ComponentPage {
        category: "menubar",
        category_name: "Menubar",
        name: "menubar-02",
        title: "Shape editor",
        width: PreviewWidth::Wide,
        demo: menubar_02,
    },
    ComponentPage {
        category: "menubar",
        category_name: "Menubar",
        name: "menubar-03",
        title: "Tool loans table",
        width: PreviewWidth::Wide,
        demo: menubar_03,
    },
    ComponentPage {
        category: "menubar",
        category_name: "Menubar",
        name: "menubar-04",
        title: "Music player",
        width: PreviewWidth::Compact,
        demo: menubar_04,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-01",
        title: "List with search and preview",
        width: PreviewWidth::Full,
        demo: notes_01,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-02",
        title: "Sticky notes board",
        width: PreviewWidth::Full,
        demo: notes_02,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-03",
        title: "Note editor",
        width: PreviewWidth::Wide,
        demo: notes_03,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-04",
        title: "Checklist note",
        width: PreviewWidth::Compact,
        demo: notes_04,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-05",
        title: "Tags and filters",
        width: PreviewWidth::Full,
        demo: notes_05,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-06",
        title: "Quick capture",
        width: PreviewWidth::Compact,
        demo: notes_06,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-07",
        title: "Pinned grid",
        width: PreviewWidth::Full,
        demo: notes_07,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-08",
        title: "Version history",
        width: PreviewWidth::Full,
        demo: notes_08,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-09",
        title: "Linked notes",
        width: PreviewWidth::Wide,
        demo: notes_09,
    },
    ComponentPage {
        category: "notes",
        category_name: "Notes",
        name: "notes-10",
        title: "Share with roles",
        width: PreviewWidth::Compact,
        demo: notes_10,
    },
    ComponentPage {
        category: "number-field",
        category_name: "Number field",
        name: "number-field-01",
        title: "Quote lines",
        width: PreviewWidth::Wide,
        demo: number_field_01,
    },
    ComponentPage {
        category: "number-field",
        category_name: "Number field",
        name: "number-field-02",
        title: "Recipe scaler",
        width: PreviewWidth::Compact,
        demo: number_field_02,
    },
    ComponentPage {
        category: "number-field",
        category_name: "Number field",
        name: "number-field-03",
        title: "Loan calculator",
        width: PreviewWidth::Wide,
        demo: number_field_03,
    },
    ComponentPage {
        category: "number-field",
        category_name: "Number field",
        name: "number-field-04",
        title: "Stock transfer",
        width: PreviewWidth::Compact,
        demo: number_field_04,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-01",
        title: "Card with preview",
        width: PreviewWidth::Compact,
        demo: payment_01,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-02",
        title: "Card checks",
        width: PreviewWidth::Compact,
        demo: payment_02,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-03",
        title: "Saved methods",
        width: PreviewWidth::Wide,
        demo: payment_03,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-04",
        title: "Split payment",
        width: PreviewWidth::Compact,
        demo: payment_04,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-05",
        title: "Payment sheet",
        width: PreviewWidth::Compact,
        demo: payment_05,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-06",
        title: "Invoice payment",
        width: PreviewWidth::Compact,
        demo: payment_06,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-07",
        title: "Order refund",
        width: PreviewWidth::Compact,
        demo: payment_07,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-08",
        title: "Payout schedule",
        width: PreviewWidth::Compact,
        demo: payment_08,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-09",
        title: "Plan change",
        width: PreviewWidth::Compact,
        demo: payment_09,
    },
    ComponentPage {
        category: "payment",
        category_name: "Payment",
        name: "payment-10",
        title: "Payment link",
        width: PreviewWidth::Compact,
        demo: payment_10,
    },
    ComponentPage {
        category: "phone-input",
        category_name: "Phone input",
        name: "phone-input-01",
        title: "Confirm a number",
        width: PreviewWidth::Compact,
        demo: phone_input_01,
    },
    ComponentPage {
        category: "phone-input",
        category_name: "Phone input",
        name: "phone-input-02",
        title: "Emergency contacts",
        width: PreviewWidth::Compact,
        demo: phone_input_02,
    },
    ComponentPage {
        category: "phone-input",
        category_name: "Phone input",
        name: "phone-input-03",
        title: "Text reminders",
        width: PreviewWidth::Wide,
        demo: phone_input_03,
    },
    ComponentPage {
        category: "phone-input",
        category_name: "Phone input",
        name: "phone-input-04",
        title: "Call me back",
        width: PreviewWidth::Compact,
        demo: phone_input_04,
    },
    ComponentPage {
        category: "query-builder",
        category_name: "Query builder",
        name: "query-builder-01",
        title: "Nested rules",
        width: PreviewWidth::Wide,
        demo: query_builder_01,
    },
    ComponentPage {
        category: "query-builder",
        category_name: "Query builder",
        name: "query-builder-02",
        title: "Saved filters",
        width: PreviewWidth::Wide,
        demo: query_builder_02,
    },
    ComponentPage {
        category: "query-builder",
        category_name: "Query builder",
        name: "query-builder-03",
        title: "Filter as a sentence",
        width: PreviewWidth::Wide,
        demo: query_builder_03,
    },
    ComponentPage {
        category: "query-builder",
        category_name: "Query builder",
        name: "query-builder-04",
        title: "Segment with a count",
        width: PreviewWidth::Full,
        demo: query_builder_04,
    },
    ComponentPage {
        category: "questionnaire",
        category_name: "Questionnaire",
        name: "questionnaire-01",
        title: "One question at a time",
        width: PreviewWidth::Compact,
        demo: questionnaire_01,
    },
    ComponentPage {
        category: "questionnaire",
        category_name: "Questionnaire",
        name: "questionnaire-02",
        title: "Scale with reasons",
        width: PreviewWidth::Wide,
        demo: questionnaire_02,
    },
    ComponentPage {
        category: "questionnaire",
        category_name: "Questionnaire",
        name: "questionnaire-03",
        title: "Agreement matrix",
        width: PreviewWidth::Wide,
        demo: questionnaire_03,
    },
    ComponentPage {
        category: "questionnaire",
        category_name: "Questionnaire",
        name: "questionnaire-04",
        title: "Ranking by drag",
        width: PreviewWidth::Compact,
        demo: questionnaire_04,
    },
    ComponentPage {
        category: "questionnaire",
        category_name: "Questionnaire",
        name: "questionnaire-05",
        title: "Branching finder",
        width: PreviewWidth::Wide,
        demo: questionnaire_05,
    },
    ComponentPage {
        category: "questionnaire",
        category_name: "Questionnaire",
        name: "questionnaire-06",
        title: "Review of the answers",
        width: PreviewWidth::Compact,
        demo: questionnaire_06,
    },
    ComponentPage {
        category: "rating",
        category_name: "Rating",
        name: "rating-01",
        title: "Review of a stay",
        width: PreviewWidth::Compact,
        demo: rating_01,
    },
    ComponentPage {
        category: "rating",
        category_name: "Rating",
        name: "rating-02",
        title: "Delivery rating",
        width: PreviewWidth::Compact,
        demo: rating_02,
    },
    ComponentPage {
        category: "rating",
        category_name: "Rating",
        name: "rating-03",
        title: "Reading shelf",
        width: PreviewWidth::Wide,
        demo: rating_03,
    },
    ComponentPage {
        category: "rating",
        category_name: "Rating",
        name: "rating-04",
        title: "Skill review",
        width: PreviewWidth::Wide,
        demo: rating_04,
    },
    ComponentPage {
        category: "resizable",
        category_name: "Resizable",
        name: "resizable-01",
        title: "Mail in three panes",
        width: PreviewWidth::Wide,
        demo: resizable_01,
    },
    ComponentPage {
        category: "resizable",
        category_name: "Resizable",
        name: "resizable-02",
        title: "Code editor",
        width: PreviewWidth::Wide,
        demo: resizable_02,
    },
    ComponentPage {
        category: "resizable",
        category_name: "Resizable",
        name: "resizable-03",
        title: "Translation desk",
        width: PreviewWidth::Wide,
        demo: resizable_03,
    },
    ComponentPage {
        category: "resizable",
        category_name: "Resizable",
        name: "resizable-04",
        title: "Festival budget",
        width: PreviewWidth::Wide,
        demo: resizable_04,
    },
    ComponentPage {
        category: "scrollspy",
        category_name: "Scrollspy",
        name: "scrollspy-01",
        title: "Table of contents",
        width: PreviewWidth::Wide,
        demo: scrollspy_01,
    },
    ComponentPage {
        category: "scrollspy",
        category_name: "Scrollspy",
        name: "scrollspy-02",
        title: "Reading progress",
        width: PreviewWidth::Wide,
        demo: scrollspy_02,
    },
    ComponentPage {
        category: "scrollspy",
        category_name: "Scrollspy",
        name: "scrollspy-03",
        title: "Section dots",
        width: PreviewWidth::Wide,
        demo: scrollspy_03,
    },
    ComponentPage {
        category: "scrollspy",
        category_name: "Scrollspy",
        name: "scrollspy-04",
        title: "Docs side list",
        width: PreviewWidth::Full,
        demo: scrollspy_04,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-01",
        title: "Grouped navigation",
        width: PreviewWidth::Wide,
        demo: sidebar_01,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-02",
        title: "Folds to icons",
        width: PreviewWidth::Wide,
        demo: sidebar_02,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-03",
        title: "Sections that open",
        width: PreviewWidth::Wide,
        demo: sidebar_03,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-04",
        title: "Workspace and account",
        width: PreviewWidth::Wide,
        demo: sidebar_04,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-05",
        title: "Rail and panel",
        width: PreviewWidth::Wide,
        demo: sidebar_05,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-06",
        title: "File tree",
        width: PreviewWidth::Wide,
        demo: sidebar_06,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-07",
        title: "Floating with search",
        width: PreviewWidth::Wide,
        demo: sidebar_07,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-08",
        title: "Inset with page header",
        width: PreviewWidth::Wide,
        demo: sidebar_08,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-09",
        title: "Chat history",
        width: PreviewWidth::Wide,
        demo: sidebar_09,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-10",
        title: "Ordered favourites",
        width: PreviewWidth::Wide,
        demo: sidebar_10,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-11",
        title: "Trial and usage",
        width: PreviewWidth::Wide,
        demo: sidebar_11,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-12",
        title: "Settings navigation",
        width: PreviewWidth::Wide,
        demo: sidebar_12,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-13",
        title: "Documentation tree",
        width: PreviewWidth::Wide,
        demo: sidebar_13,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-14",
        title: "Details on the right",
        width: PreviewWidth::Wide,
        demo: sidebar_14,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-15",
        title: "Team channels",
        width: PreviewWidth::Wide,
        demo: sidebar_15,
    },
    ComponentPage {
        category: "sidebar",
        category_name: "Sidebar",
        name: "sidebar-16",
        title: "Resizable by its edge",
        width: PreviewWidth::Wide,
        demo: sidebar_16,
    },
    ComponentPage {
        category: "signature",
        category_name: "Signature",
        name: "signature-01",
        title: "Draw a signature",
        width: PreviewWidth::Compact,
        demo: signature_01,
    },
    ComponentPage {
        category: "signature",
        category_name: "Signature",
        name: "signature-02",
        title: "Type or draw",
        width: PreviewWidth::Compact,
        demo: signature_02,
    },
    ComponentPage {
        category: "signature",
        category_name: "Signature",
        name: "signature-03",
        title: "Sign a document",
        width: PreviewWidth::Wide,
        demo: signature_03,
    },
    ComponentPage {
        category: "signature",
        category_name: "Signature",
        name: "signature-04",
        title: "Initials in several places",
        width: PreviewWidth::Wide,
        demo: signature_04,
    },
    ComponentPage {
        category: "sortable",
        category_name: "Sortable",
        name: "sortable-01",
        title: "Song queue",
        width: PreviewWidth::Compact,
        demo: sortable_01,
    },
    ComponentPage {
        category: "sortable",
        category_name: "Sortable",
        name: "sortable-02",
        title: "Bakery dashboard",
        width: PreviewWidth::Wide,
        demo: sortable_02,
    },
    ComponentPage {
        category: "sortable",
        category_name: "Sortable",
        name: "sortable-03",
        title: "On-call order",
        width: PreviewWidth::Compact,
        demo: sortable_03,
    },
    ComponentPage {
        category: "sortable",
        category_name: "Sortable",
        name: "sortable-04",
        title: "Delivery round",
        width: PreviewWidth::Wide,
        demo: sortable_04,
    },
    ComponentPage {
        category: "tags-input",
        category_name: "Tags input",
        name: "tags-input-01",
        title: "Invite people",
        width: PreviewWidth::Wide,
        demo: tags_input_01,
    },
    ComponentPage {
        category: "tags-input",
        category_name: "Tags input",
        name: "tags-input-02",
        title: "Cook with what you have",
        width: PreviewWidth::Wide,
        demo: tags_input_02,
    },
    ComponentPage {
        category: "tags-input",
        category_name: "Tags input",
        name: "tags-input-03",
        title: "Words to watch",
        width: PreviewWidth::Wide,
        demo: tags_input_03,
    },
    ComponentPage {
        category: "tags-input",
        category_name: "Tags input",
        name: "tags-input-04",
        title: "Story details",
        width: PreviewWidth::Wide,
        demo: tags_input_04,
    },
    ComponentPage {
        category: "time-picker",
        category_name: "Time picker",
        name: "time-picker-01",
        title: "Opening hours",
        width: PreviewWidth::Wide,
        demo: time_picker_01,
    },
    ComponentPage {
        category: "time-picker",
        category_name: "Time picker",
        name: "time-picker-02",
        title: "Hall booking",
        width: PreviewWidth::Wide,
        demo: time_picker_02,
    },
    ComponentPage {
        category: "time-picker",
        category_name: "Time picker",
        name: "time-picker-03",
        title: "Medicine reminders",
        width: PreviewWidth::Compact,
        demo: time_picker_03,
    },
    ComponentPage {
        category: "time-picker",
        category_name: "Time picker",
        name: "time-picker-04",
        title: "Meeting across time zones",
        width: PreviewWidth::Wide,
        demo: time_picker_04,
    },
    ComponentPage {
        category: "tour",
        category_name: "Product tour",
        name: "tour-01",
        title: "Spotlight tour",
        width: PreviewWidth::Wide,
        demo: tour_01,
    },
    ComponentPage {
        category: "tour",
        category_name: "Product tour",
        name: "tour-02",
        title: "Getting started checklist",
        width: PreviewWidth::Compact,
        demo: tour_02,
    },
    ComponentPage {
        category: "tour",
        category_name: "Product tour",
        name: "tour-03",
        title: "Hint dots",
        width: PreviewWidth::Compact,
        demo: tour_03,
    },
    ComponentPage {
        category: "tour",
        category_name: "Product tour",
        name: "tour-04",
        title: "What is new",
        width: PreviewWidth::Compact,
        demo: tour_04,
    },
    ComponentPage {
        category: "trace",
        category_name: "Trace",
        name: "trace-01",
        title: "Waterfall of spans",
        width: PreviewWidth::Full,
        demo: trace_01,
    },
    ComponentPage {
        category: "trace",
        category_name: "Trace",
        name: "trace-02",
        title: "Agent run",
        width: PreviewWidth::Full,
        demo: trace_02,
    },
    ComponentPage {
        category: "trace",
        category_name: "Trace",
        name: "trace-03",
        title: "Live log",
        width: PreviewWidth::Full,
        demo: trace_03,
    },
    ComponentPage {
        category: "trace",
        category_name: "Trace",
        name: "trace-04",
        title: "Status by day",
        width: PreviewWidth::Wide,
        demo: trace_04,
    },
    ComponentPage {
        category: "trace",
        category_name: "Trace",
        name: "trace-05",
        title: "Incident timeline",
        width: PreviewWidth::Wide,
        demo: trace_05,
    },
    ComponentPage {
        category: "trace",
        category_name: "Trace",
        name: "trace-06",
        title: "Two runs compared",
        width: PreviewWidth::Wide,
        demo: trace_06,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-01",
        title: "Live watchlist",
        width: PreviewWidth::Compact,
        demo: trading_01,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-02",
        title: "Candle chart with indicators",
        width: PreviewWidth::Full,
        demo: trading_02,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-03",
        title: "Live order book",
        width: PreviewWidth::Compact,
        demo: trading_03,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-04",
        title: "Order ticket",
        width: PreviewWidth::Compact,
        demo: trading_04,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-05",
        title: "Hold to place",
        width: PreviewWidth::Compact,
        demo: trading_05,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-06",
        title: "Positions table",
        width: PreviewWidth::Full,
        demo: trading_06,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-07",
        title: "Open orders",
        width: PreviewWidth::Compact,
        demo: trading_07,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-08",
        title: "Trade tape",
        width: PreviewWidth::Compact,
        demo: trading_08,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-09",
        title: "Depth chart",
        width: PreviewWidth::Wide,
        demo: trading_09,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-10",
        title: "Market movers",
        width: PreviewWidth::Compact,
        demo: trading_10,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-11",
        title: "Ticker tape",
        width: PreviewWidth::Full,
        demo: trading_11,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-12",
        title: "Price alert",
        width: PreviewWidth::Compact,
        demo: trading_12,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-13",
        title: "Symbol search",
        width: PreviewWidth::Compact,
        demo: trading_13,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-14",
        title: "Rebalance an allocation",
        width: PreviewWidth::Wide,
        demo: trading_14,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-15",
        title: "Performance against an index",
        width: PreviewWidth::Wide,
        demo: trading_15,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-16",
        title: "Position size calculator",
        width: PreviewWidth::Wide,
        demo: trading_16,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-17",
        title: "Economic calendar",
        width: PreviewWidth::Wide,
        demo: trading_17,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-18",
        title: "Options chain",
        width: PreviewWidth::Wide,
        demo: trading_18,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-19",
        title: "Sector heat map",
        width: PreviewWidth::Full,
        demo: trading_19,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-20",
        title: "News by symbol",
        width: PreviewWidth::Compact,
        demo: trading_20,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-21",
        title: "Stop and target by drag",
        width: PreviewWidth::Full,
        demo: trading_21,
    },
    ComponentPage {
        category: "trading",
        category_name: "Trading",
        name: "trading-22",
        title: "Margin meter",
        width: PreviewWidth::Compact,
        demo: trading_22,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-01",
        title: "Name and plan",
        width: PreviewWidth::Compact,
        demo: user_menu_01,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-02",
        title: "Status with expiry",
        width: PreviewWidth::Compact,
        demo: user_menu_02,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-03",
        title: "Theme in the menu",
        width: PreviewWidth::Compact,
        demo: user_menu_03,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-04",
        title: "Several accounts",
        width: PreviewWidth::Compact,
        demo: user_menu_04,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-05",
        title: "Avatar only",
        width: PreviewWidth::Compact,
        demo: user_menu_05,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-06",
        title: "Opens to the side",
        width: PreviewWidth::Compact,
        demo: user_menu_06,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-07",
        title: "Usage and upgrade",
        width: PreviewWidth::Compact,
        demo: user_menu_07,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-08",
        title: "Organisation and role",
        width: PreviewWidth::Compact,
        demo: user_menu_08,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-09",
        title: "Keyboard shortcuts",
        width: PreviewWidth::Compact,
        demo: user_menu_09,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-10",
        title: "Sign out confirmation",
        width: PreviewWidth::Compact,
        demo: user_menu_10,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-11",
        title: "Mobile sheet",
        width: PreviewWidth::Compact,
        demo: user_menu_11,
    },
    ComponentPage {
        category: "user-menu",
        category_name: "User menu",
        name: "user-menu-12",
        title: "Presence and focus",
        width: PreviewWidth::Compact,
        demo: user_menu_12,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-01",
        title: "Full video controls",
        width: PreviewWidth::Wide,
        demo: video_player_01,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-02",
        title: "Chapters with preview",
        width: PreviewWidth::Wide,
        demo: video_player_02,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-03",
        title: "Caption settings",
        width: PreviewWidth::Wide,
        demo: video_player_03,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-04",
        title: "Theatre and corner view",
        width: PreviewWidth::Full,
        demo: video_player_04,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-05",
        title: "Video message with reactions",
        width: PreviewWidth::Compact,
        demo: video_player_05,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-06",
        title: "Course lesson",
        width: PreviewWidth::Full,
        demo: video_player_06,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-07",
        title: "Clip trimmer",
        width: PreviewWidth::Wide,
        demo: video_player_07,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-08",
        title: "Cut comparison",
        width: PreviewWidth::Wide,
        demo: video_player_08,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-09",
        title: "Live broadcast",
        width: PreviewWidth::Wide,
        demo: video_player_09,
    },
    ComponentPage {
        category: "video-player",
        category_name: "Video player",
        name: "video-player-10",
        title: "Timed comments",
        width: PreviewWidth::Full,
        demo: video_player_10,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-01",
        title: "Simple list",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_01,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-02",
        title: "Search among many",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_02,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-03",
        title: "Organisations and projects",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_03,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-04",
        title: "Environment with guard",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_04,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-05",
        title: "Create in place",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_05,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-06",
        title: "Pending invitations",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_06,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-07",
        title: "Recent, then all",
        width: PreviewWidth::Compact,
        demo: workspace_switcher_07,
    },
    ComponentPage {
        category: "workspace-switcher",
        category_name: "Workspace switcher",
        name: "workspace-switcher-08",
        title: "Breadcrumb of menus",
        width: PreviewWidth::Wide,
        demo: workspace_switcher_08,
    },
];

fn accordion_01_view() -> AnyView {
    view! { <Accordion01 /> }.into_any()
}

fn accordion_02_view() -> AnyView {
    view! { <Accordion02 /> }.into_any()
}

fn accordion_03_view() -> AnyView {
    view! { <Accordion03 /> }.into_any()
}

fn accordion_04_view() -> AnyView {
    view! { <Accordion04 /> }.into_any()
}

fn accordion_05_view() -> AnyView {
    view! { <Accordion05 /> }.into_any()
}

fn accordion_06_view() -> AnyView {
    view! { <Accordion06 /> }.into_any()
}

fn accordion_07_view() -> AnyView {
    view! { <Accordion07 /> }.into_any()
}

fn accordion_08_view() -> AnyView {
    view! { <Accordion08 /> }.into_any()
}

fn accordion_09_view() -> AnyView {
    view! { <Accordion09 /> }.into_any()
}

fn accordion_10_view() -> AnyView {
    view! { <Accordion10 /> }.into_any()
}

fn accordion_11_view() -> AnyView {
    view! { <Accordion11 /> }.into_any()
}

fn accordion_12_view() -> AnyView {
    view! { <Accordion12 /> }.into_any()
}

fn accordion_13_view() -> AnyView {
    view! { <Accordion13 /> }.into_any()
}

fn accordion_14_view() -> AnyView {
    view! { <Accordion14 /> }.into_any()
}

fn accordion_15_view() -> AnyView {
    view! { <Accordion15 /> }.into_any()
}

fn accordion_16_view() -> AnyView {
    view! { <Accordion16 /> }.into_any()
}

fn accordion_17_view() -> AnyView {
    view! { <Accordion17 /> }.into_any()
}

fn accordion_18_view() -> AnyView {
    view! { <Accordion18 /> }.into_any()
}

fn accordion_19_view() -> AnyView {
    view! { <Accordion19 /> }.into_any()
}

fn accordion_20_view() -> AnyView {
    view! { <Accordion20 /> }.into_any()
}

fn activity_01_view() -> AnyView {
    view! { <Activity01 /> }.into_any()
}

fn activity_02_view() -> AnyView {
    view! { <Activity02 /> }.into_any()
}

fn activity_03_view() -> AnyView {
    view! { <Activity03 /> }.into_any()
}

fn activity_04_view() -> AnyView {
    view! { <Activity04 /> }.into_any()
}

fn activity_05_view() -> AnyView {
    view! { <Activity05 /> }.into_any()
}

fn activity_06_view() -> AnyView {
    view! { <Activity06 /> }.into_any()
}

fn activity_07_view() -> AnyView {
    view! { <Activity07 /> }.into_any()
}

fn agent_01_view() -> AnyView {
    view! { <Agent01 /> }.into_any()
}

fn agent_02_view() -> AnyView {
    view! { <Agent02 /> }.into_any()
}

fn agent_03_view() -> AnyView {
    view! { <Agent03 /> }.into_any()
}

fn agent_04_view() -> AnyView {
    view! { <Agent04 /> }.into_any()
}

fn agent_05_view() -> AnyView {
    view! { <Agent05 /> }.into_any()
}

fn agent_06_view() -> AnyView {
    view! { <Agent06 /> }.into_any()
}

fn agent_07_view() -> AnyView {
    view! { <Agent07 /> }.into_any()
}

fn agent_08_view() -> AnyView {
    view! { <Agent08 /> }.into_any()
}

fn agent_09_view() -> AnyView {
    view! { <Agent09 /> }.into_any()
}

fn agent_10_view() -> AnyView {
    view! { <Agent10 /> }.into_any()
}

fn agent_11_view() -> AnyView {
    view! { <Agent11 /> }.into_any()
}

fn agent_12_view() -> AnyView {
    view! { <Agent12 /> }.into_any()
}

fn agent_13_view() -> AnyView {
    view! { <Agent13 /> }.into_any()
}

fn alert_01_view() -> AnyView {
    view! { <Alert01 /> }.into_any()
}

fn alert_02_view() -> AnyView {
    view! { <Alert02 /> }.into_any()
}

fn alert_03_view() -> AnyView {
    view! { <Alert03 /> }.into_any()
}

fn alert_04_view() -> AnyView {
    view! { <Alert04 /> }.into_any()
}

fn alert_05_view() -> AnyView {
    view! { <Alert05 /> }.into_any()
}

fn alert_06_view() -> AnyView {
    view! { <Alert06 /> }.into_any()
}

fn alert_07_view() -> AnyView {
    view! { <Alert07 /> }.into_any()
}

fn alert_08_view() -> AnyView {
    view! { <Alert08 /> }.into_any()
}

fn alert_09_view() -> AnyView {
    view! { <Alert09 /> }.into_any()
}

fn alert_10_view() -> AnyView {
    view! { <Alert10 /> }.into_any()
}

fn alert_11_view() -> AnyView {
    view! { <Alert11 /> }.into_any()
}

fn alert_12_view() -> AnyView {
    view! { <Alert12 /> }.into_any()
}

fn answer_01_view() -> AnyView {
    view! { <Answer01 /> }.into_any()
}

fn answer_02_view() -> AnyView {
    view! { <Answer02 /> }.into_any()
}

fn answer_03_view() -> AnyView {
    view! { <Answer03 /> }.into_any()
}

fn answer_04_view() -> AnyView {
    view! { <Answer04 /> }.into_any()
}

fn answer_05_view() -> AnyView {
    view! { <Answer05 /> }.into_any()
}

fn answer_06_view() -> AnyView {
    view! { <Answer06 /> }.into_any()
}

fn answer_07_view() -> AnyView {
    view! { <Answer07 /> }.into_any()
}

fn answer_08_view() -> AnyView {
    view! { <Answer08 /> }.into_any()
}

fn aside_01_view() -> AnyView {
    view! { <Aside01 /> }.into_any()
}

fn aside_02_view() -> AnyView {
    view! { <Aside02 /> }.into_any()
}

fn aside_03_view() -> AnyView {
    view! { <Aside03 /> }.into_any()
}

fn aside_04_view() -> AnyView {
    view! { <Aside04 /> }.into_any()
}

fn aside_05_view() -> AnyView {
    view! { <Aside05 /> }.into_any()
}

fn aside_06_view() -> AnyView {
    view! { <Aside06 /> }.into_any()
}

fn aside_07_view() -> AnyView {
    view! { <Aside07 /> }.into_any()
}

fn avatar_01_view() -> AnyView {
    view! { <Avatar01 /> }.into_any()
}

fn avatar_02_view() -> AnyView {
    view! { <Avatar02 /> }.into_any()
}

fn avatar_03_view() -> AnyView {
    view! { <Avatar03 /> }.into_any()
}

fn avatar_04_view() -> AnyView {
    view! { <Avatar04 /> }.into_any()
}

fn avatar_05_view() -> AnyView {
    view! { <Avatar05 /> }.into_any()
}

fn avatar_06_view() -> AnyView {
    view! { <Avatar06 /> }.into_any()
}

fn avatar_07_view() -> AnyView {
    view! { <Avatar07 /> }.into_any()
}

fn avatar_08_view() -> AnyView {
    view! { <Avatar08 /> }.into_any()
}

fn avatar_09_view() -> AnyView {
    view! { <Avatar09 /> }.into_any()
}

fn avatar_10_view() -> AnyView {
    view! { <Avatar10 /> }.into_any()
}

fn avatar_11_view() -> AnyView {
    view! { <Avatar11 /> }.into_any()
}

fn avatar_12_view() -> AnyView {
    view! { <Avatar12 /> }.into_any()
}

fn avatar_13_view() -> AnyView {
    view! { <Avatar13 /> }.into_any()
}

fn avatar_14_view() -> AnyView {
    view! { <Avatar14 /> }.into_any()
}

fn avatar_15_view() -> AnyView {
    view! { <Avatar15 /> }.into_any()
}

fn avatar_16_view() -> AnyView {
    view! { <Avatar16 /> }.into_any()
}

fn avatar_17_view() -> AnyView {
    view! { <Avatar17 /> }.into_any()
}

fn avatar_18_view() -> AnyView {
    view! { <Avatar18 /> }.into_any()
}

fn avatar_19_view() -> AnyView {
    view! { <Avatar19 /> }.into_any()
}

fn avatar_20_view() -> AnyView {
    view! { <Avatar20 /> }.into_any()
}

fn avatar_21_view() -> AnyView {
    view! { <Avatar21 /> }.into_any()
}

fn avatar_22_view() -> AnyView {
    view! { <Avatar22 /> }.into_any()
}

fn avatar_23_view() -> AnyView {
    view! { <Avatar23 /> }.into_any()
}

fn background_01_view() -> AnyView {
    view! { <Background01 /> }.into_any()
}

fn background_02_view() -> AnyView {
    view! { <Background02 /> }.into_any()
}

fn background_03_view() -> AnyView {
    view! { <Background03 /> }.into_any()
}

fn background_04_view() -> AnyView {
    view! { <Background04 /> }.into_any()
}

fn background_05_view() -> AnyView {
    view! { <Background05 /> }.into_any()
}

fn background_06_view() -> AnyView {
    view! { <Background06 /> }.into_any()
}

fn background_07_view() -> AnyView {
    view! { <Background07 /> }.into_any()
}

fn background_08_view() -> AnyView {
    view! { <Background08 /> }.into_any()
}

fn background_09_view() -> AnyView {
    view! { <Background09 /> }.into_any()
}

fn background_10_view() -> AnyView {
    view! { <Background10 /> }.into_any()
}

fn background_11_view() -> AnyView {
    view! { <Background11 /> }.into_any()
}

fn background_12_view() -> AnyView {
    view! { <Background12 /> }.into_any()
}

fn badge_01_view() -> AnyView {
    view! { <Badge01 /> }.into_any()
}

fn badge_02_view() -> AnyView {
    view! { <Badge02 /> }.into_any()
}

fn badge_03_view() -> AnyView {
    view! { <Badge03 /> }.into_any()
}

fn badge_04_view() -> AnyView {
    view! { <Badge04 /> }.into_any()
}

fn badge_05_view() -> AnyView {
    view! { <Badge05 /> }.into_any()
}

fn badge_06_view() -> AnyView {
    view! { <Badge06 /> }.into_any()
}

fn badge_07_view() -> AnyView {
    view! { <Badge07 /> }.into_any()
}

fn badge_08_view() -> AnyView {
    view! { <Badge08 /> }.into_any()
}

fn badge_09_view() -> AnyView {
    view! { <Badge09 /> }.into_any()
}

fn badge_10_view() -> AnyView {
    view! { <Badge10 /> }.into_any()
}

fn badge_11_view() -> AnyView {
    view! { <Badge11 /> }.into_any()
}

fn badge_12_view() -> AnyView {
    view! { <Badge12 /> }.into_any()
}

fn badge_13_view() -> AnyView {
    view! { <Badge13 /> }.into_any()
}

fn badge_14_view() -> AnyView {
    view! { <Badge14 /> }.into_any()
}

fn badge_15_view() -> AnyView {
    view! { <Badge15 /> }.into_any()
}

fn badge_16_view() -> AnyView {
    view! { <Badge16 /> }.into_any()
}

fn banner_01_view() -> AnyView {
    view! { <Banner01 /> }.into_any()
}

fn banner_02_view() -> AnyView {
    view! { <Banner02 /> }.into_any()
}

fn banner_03_view() -> AnyView {
    view! { <Banner03 /> }.into_any()
}

fn banner_04_view() -> AnyView {
    view! { <Banner04 /> }.into_any()
}

fn banner_05_view() -> AnyView {
    view! { <Banner05 /> }.into_any()
}

fn banner_06_view() -> AnyView {
    view! { <Banner06 /> }.into_any()
}

fn banner_07_view() -> AnyView {
    view! { <Banner07 /> }.into_any()
}

fn banner_08_view() -> AnyView {
    view! { <Banner08 /> }.into_any()
}

fn banner_09_view() -> AnyView {
    view! { <Banner09 /> }.into_any()
}

fn banner_10_view() -> AnyView {
    view! { <Banner10 /> }.into_any()
}

fn banner_11_view() -> AnyView {
    view! { <Banner11 /> }.into_any()
}

fn banner_12_view() -> AnyView {
    view! { <Banner12 /> }.into_any()
}

fn breadcrumb_01_view() -> AnyView {
    view! { <Breadcrumb01 /> }.into_any()
}

fn breadcrumb_02_view() -> AnyView {
    view! { <Breadcrumb02 /> }.into_any()
}

fn breadcrumb_03_view() -> AnyView {
    view! { <Breadcrumb03 /> }.into_any()
}

fn breadcrumb_04_view() -> AnyView {
    view! { <Breadcrumb04 /> }.into_any()
}

fn breadcrumb_05_view() -> AnyView {
    view! { <Breadcrumb05 /> }.into_any()
}

fn breadcrumb_06_view() -> AnyView {
    view! { <Breadcrumb06 /> }.into_any()
}

fn breadcrumb_07_view() -> AnyView {
    view! { <Breadcrumb07 /> }.into_any()
}

fn breadcrumb_08_view() -> AnyView {
    view! { <Breadcrumb08 /> }.into_any()
}

fn button_01_view() -> AnyView {
    view! { <Button01 /> }.into_any()
}

fn button_02_view() -> AnyView {
    view! { <Button02 /> }.into_any()
}

fn button_03_view() -> AnyView {
    view! { <Button03 /> }.into_any()
}

fn button_04_view() -> AnyView {
    view! { <Button04 /> }.into_any()
}

fn button_05_view() -> AnyView {
    view! { <Button05 /> }.into_any()
}

fn button_06_view() -> AnyView {
    view! { <Button06 /> }.into_any()
}

fn button_07_view() -> AnyView {
    view! { <Button07 /> }.into_any()
}

fn button_08_view() -> AnyView {
    view! { <Button08 /> }.into_any()
}

fn button_09_view() -> AnyView {
    view! { <Button09 /> }.into_any()
}

fn button_10_view() -> AnyView {
    view! { <Button10 /> }.into_any()
}

fn button_11_view() -> AnyView {
    view! { <Button11 /> }.into_any()
}

fn button_12_view() -> AnyView {
    view! { <Button12 /> }.into_any()
}

fn button_13_view() -> AnyView {
    view! { <Button13 /> }.into_any()
}

fn button_14_view() -> AnyView {
    view! { <Button14 /> }.into_any()
}

fn button_15_view() -> AnyView {
    view! { <Button15 /> }.into_any()
}

fn button_16_view() -> AnyView {
    view! { <Button16 /> }.into_any()
}

fn button_17_view() -> AnyView {
    view! { <Button17 /> }.into_any()
}

fn button_18_view() -> AnyView {
    view! { <Button18 /> }.into_any()
}

fn button_19_view() -> AnyView {
    view! { <Button19 /> }.into_any()
}

fn button_20_view() -> AnyView {
    view! { <Button20 /> }.into_any()
}

fn button_21_view() -> AnyView {
    view! { <Button21 /> }.into_any()
}

fn button_22_view() -> AnyView {
    view! { <Button22 /> }.into_any()
}

fn button_23_view() -> AnyView {
    view! { <Button23 /> }.into_any()
}

fn button_24_view() -> AnyView {
    view! { <Button24 /> }.into_any()
}

fn button_25_view() -> AnyView {
    view! { <Button25 /> }.into_any()
}

fn button_26_view() -> AnyView {
    view! { <Button26 /> }.into_any()
}

fn button_27_view() -> AnyView {
    view! { <Button27 /> }.into_any()
}

fn button_28_view() -> AnyView {
    view! { <Button28 /> }.into_any()
}

fn button_29_view() -> AnyView {
    view! { <Button29 /> }.into_any()
}

fn button_30_view() -> AnyView {
    view! { <Button30 /> }.into_any()
}

fn button_31_view() -> AnyView {
    view! { <Button31 /> }.into_any()
}

fn button_32_view() -> AnyView {
    view! { <Button32 /> }.into_any()
}

fn button_33_view() -> AnyView {
    view! { <Button33 /> }.into_any()
}

fn button_34_view() -> AnyView {
    view! { <Button34 /> }.into_any()
}

fn button_35_view() -> AnyView {
    view! { <Button35 /> }.into_any()
}

fn button_36_view() -> AnyView {
    view! { <Button36 /> }.into_any()
}

fn button_37_view() -> AnyView {
    view! { <Button37 /> }.into_any()
}

fn button_38_view() -> AnyView {
    view! { <Button38 /> }.into_any()
}

fn button_39_view() -> AnyView {
    view! { <Button39 /> }.into_any()
}

fn button_40_view() -> AnyView {
    view! { <Button40 /> }.into_any()
}

fn button_41_view() -> AnyView {
    view! { <Button41 /> }.into_any()
}

fn button_42_view() -> AnyView {
    view! { <Button42 /> }.into_any()
}

fn button_43_view() -> AnyView {
    view! { <Button43 /> }.into_any()
}

fn button_44_view() -> AnyView {
    view! { <Button44 /> }.into_any()
}

fn button_45_view() -> AnyView {
    view! { <Button45 /> }.into_any()
}

fn button_46_view() -> AnyView {
    view! { <Button46 /> }.into_any()
}

fn button_47_view() -> AnyView {
    view! { <Button47 /> }.into_any()
}

fn button_48_view() -> AnyView {
    view! { <Button48 /> }.into_any()
}

fn button_49_view() -> AnyView {
    view! { <Button49 /> }.into_any()
}

fn button_50_view() -> AnyView {
    view! { <Button50 /> }.into_any()
}

fn button_51_view() -> AnyView {
    view! { <Button51 /> }.into_any()
}

fn button_52_view() -> AnyView {
    view! { <Button52 /> }.into_any()
}

fn button_53_view() -> AnyView {
    view! { <Button53 /> }.into_any()
}

fn button_54_view() -> AnyView {
    view! { <Button54 /> }.into_any()
}

fn button_55_view() -> AnyView {
    view! { <Button55 /> }.into_any()
}

fn button_56_view() -> AnyView {
    view! { <Button56 /> }.into_any()
}

fn button_57_view() -> AnyView {
    view! { <Button57 /> }.into_any()
}

fn button_58_view() -> AnyView {
    view! { <Button58 /> }.into_any()
}

fn button_59_view() -> AnyView {
    view! { <Button59 /> }.into_any()
}

fn button_60_view() -> AnyView {
    view! { <Button60 /> }.into_any()
}

fn button_61_view() -> AnyView {
    view! { <Button61 /> }.into_any()
}

fn button_62_view() -> AnyView {
    view! { <Button62 /> }.into_any()
}

fn button_63_view() -> AnyView {
    view! { <Button63 /> }.into_any()
}

fn button_64_view() -> AnyView {
    view! { <Button64 /> }.into_any()
}

fn button_65_view() -> AnyView {
    view! { <Button65 /> }.into_any()
}

fn button_66_view() -> AnyView {
    view! { <Button66 /> }.into_any()
}

fn calendar_date_picker_01_view() -> AnyView {
    view! { <CalendarDatePicker01 /> }.into_any()
}

fn calendar_date_picker_02_view() -> AnyView {
    view! { <CalendarDatePicker02 /> }.into_any()
}

fn calendar_date_picker_03_view() -> AnyView {
    view! { <CalendarDatePicker03 /> }.into_any()
}

fn calendar_date_picker_04_view() -> AnyView {
    view! { <CalendarDatePicker04 /> }.into_any()
}

fn calendar_date_picker_05_view() -> AnyView {
    view! { <CalendarDatePicker05 /> }.into_any()
}

fn calendar_date_picker_06_view() -> AnyView {
    view! { <CalendarDatePicker06 /> }.into_any()
}

fn calendar_date_picker_07_view() -> AnyView {
    view! { <CalendarDatePicker07 /> }.into_any()
}

fn calendar_date_picker_08_view() -> AnyView {
    view! { <CalendarDatePicker08 /> }.into_any()
}

fn calendar_date_picker_09_view() -> AnyView {
    view! { <CalendarDatePicker09 /> }.into_any()
}

fn calendar_date_picker_10_view() -> AnyView {
    view! { <CalendarDatePicker10 /> }.into_any()
}

fn calendar_date_picker_11_view() -> AnyView {
    view! { <CalendarDatePicker11 /> }.into_any()
}

fn calendar_date_picker_12_view() -> AnyView {
    view! { <CalendarDatePicker12 /> }.into_any()
}

fn calendar_date_picker_13_view() -> AnyView {
    view! { <CalendarDatePicker13 /> }.into_any()
}

fn calendar_date_picker_14_view() -> AnyView {
    view! { <CalendarDatePicker14 /> }.into_any()
}

fn calendar_date_picker_15_view() -> AnyView {
    view! { <CalendarDatePicker15 /> }.into_any()
}

fn calendar_date_picker_16_view() -> AnyView {
    view! { <CalendarDatePicker16 /> }.into_any()
}

fn calendar_date_picker_17_view() -> AnyView {
    view! { <CalendarDatePicker17 /> }.into_any()
}

fn calendar_date_picker_18_view() -> AnyView {
    view! { <CalendarDatePicker18 /> }.into_any()
}

fn calendar_date_picker_19_view() -> AnyView {
    view! { <CalendarDatePicker19 /> }.into_any()
}

fn calendar_date_picker_20_view() -> AnyView {
    view! { <CalendarDatePicker20 /> }.into_any()
}

fn calendar_date_picker_21_view() -> AnyView {
    view! { <CalendarDatePicker21 /> }.into_any()
}

fn calendar_date_picker_22_view() -> AnyView {
    view! { <CalendarDatePicker22 /> }.into_any()
}

fn calendar_date_picker_23_view() -> AnyView {
    view! { <CalendarDatePicker23 /> }.into_any()
}

fn calendar_date_picker_24_view() -> AnyView {
    view! { <CalendarDatePicker24 /> }.into_any()
}

fn calendar_date_picker_25_view() -> AnyView {
    view! { <CalendarDatePicker25 /> }.into_any()
}

fn calendar_date_picker_26_view() -> AnyView {
    view! { <CalendarDatePicker26 /> }.into_any()
}

fn calendar_date_picker_27_view() -> AnyView {
    view! { <CalendarDatePicker27 /> }.into_any()
}

fn calendar_date_picker_28_view() -> AnyView {
    view! { <CalendarDatePicker28 /> }.into_any()
}

fn calendar_date_picker_29_view() -> AnyView {
    view! { <CalendarDatePicker29 /> }.into_any()
}

fn calendar_date_picker_30_view() -> AnyView {
    view! { <CalendarDatePicker30 /> }.into_any()
}

fn card_01_view() -> AnyView {
    view! { <Card01 /> }.into_any()
}

fn card_02_view() -> AnyView {
    view! { <Card02 /> }.into_any()
}

fn card_03_view() -> AnyView {
    view! { <Card03 /> }.into_any()
}

fn card_04_view() -> AnyView {
    view! { <Card04 /> }.into_any()
}

fn card_05_view() -> AnyView {
    view! { <Card05 /> }.into_any()
}

fn card_06_view() -> AnyView {
    view! { <Card06 /> }.into_any()
}

fn card_07_view() -> AnyView {
    view! { <Card07 /> }.into_any()
}

fn card_08_view() -> AnyView {
    view! { <Card08 /> }.into_any()
}

fn card_09_view() -> AnyView {
    view! { <Card09 /> }.into_any()
}

fn card_10_view() -> AnyView {
    view! { <Card10 /> }.into_any()
}

fn card_11_view() -> AnyView {
    view! { <Card11 /> }.into_any()
}

fn card_12_view() -> AnyView {
    view! { <Card12 /> }.into_any()
}

fn card_13_view() -> AnyView {
    view! { <Card13 /> }.into_any()
}

fn card_14_view() -> AnyView {
    view! { <Card14 /> }.into_any()
}

fn chart_01_view() -> AnyView {
    view! { <Chart01 /> }.into_any()
}

fn chart_02_view() -> AnyView {
    view! { <Chart02 /> }.into_any()
}

fn chart_03_view() -> AnyView {
    view! { <Chart03 /> }.into_any()
}

fn chart_04_view() -> AnyView {
    view! { <Chart04 /> }.into_any()
}

fn chart_05_view() -> AnyView {
    view! { <Chart05 /> }.into_any()
}

fn chart_06_view() -> AnyView {
    view! { <Chart06 /> }.into_any()
}

fn chart_07_view() -> AnyView {
    view! { <Chart07 /> }.into_any()
}

fn chart_08_view() -> AnyView {
    view! { <Chart08 /> }.into_any()
}

fn chart_09_view() -> AnyView {
    view! { <Chart09 /> }.into_any()
}

fn chart_10_view() -> AnyView {
    view! { <Chart10 /> }.into_any()
}

fn chart_11_view() -> AnyView {
    view! { <Chart11 /> }.into_any()
}

fn chart_12_view() -> AnyView {
    view! { <Chart12 /> }.into_any()
}

fn chart_13_view() -> AnyView {
    view! { <Chart13 /> }.into_any()
}

fn chart_14_view() -> AnyView {
    view! { <Chart14 /> }.into_any()
}

fn chart_15_view() -> AnyView {
    view! { <Chart15 /> }.into_any()
}

fn chart_16_view() -> AnyView {
    view! { <Chart16 /> }.into_any()
}

fn checkbox_01_view() -> AnyView {
    view! { <Checkbox01 /> }.into_any()
}

fn checkbox_02_view() -> AnyView {
    view! { <Checkbox02 /> }.into_any()
}

fn checkbox_03_view() -> AnyView {
    view! { <Checkbox03 /> }.into_any()
}

fn checkbox_04_view() -> AnyView {
    view! { <Checkbox04 /> }.into_any()
}

fn checkbox_05_view() -> AnyView {
    view! { <Checkbox05 /> }.into_any()
}

fn checkbox_06_view() -> AnyView {
    view! { <Checkbox06 /> }.into_any()
}

fn checkbox_07_view() -> AnyView {
    view! { <Checkbox07 /> }.into_any()
}

fn checkbox_08_view() -> AnyView {
    view! { <Checkbox08 /> }.into_any()
}

fn checkbox_09_view() -> AnyView {
    view! { <Checkbox09 /> }.into_any()
}

fn checkbox_10_view() -> AnyView {
    view! { <Checkbox10 /> }.into_any()
}

fn checkbox_11_view() -> AnyView {
    view! { <Checkbox11 /> }.into_any()
}

fn checkbox_12_view() -> AnyView {
    view! { <Checkbox12 /> }.into_any()
}

fn checkbox_13_view() -> AnyView {
    view! { <Checkbox13 /> }.into_any()
}

fn checkbox_14_view() -> AnyView {
    view! { <Checkbox14 /> }.into_any()
}

fn checkbox_15_view() -> AnyView {
    view! { <Checkbox15 /> }.into_any()
}

fn checkbox_16_view() -> AnyView {
    view! { <Checkbox16 /> }.into_any()
}

fn checkbox_17_view() -> AnyView {
    view! { <Checkbox17 /> }.into_any()
}

fn checkbox_18_view() -> AnyView {
    view! { <Checkbox18 /> }.into_any()
}

fn checkbox_19_view() -> AnyView {
    view! { <Checkbox19 /> }.into_any()
}

fn checkbox_20_view() -> AnyView {
    view! { <Checkbox20 /> }.into_any()
}

fn comment_01_view() -> AnyView {
    view! { <Comment01 /> }.into_any()
}

fn comment_02_view() -> AnyView {
    view! { <Comment02 /> }.into_any()
}

fn comment_03_view() -> AnyView {
    view! { <Comment03 /> }.into_any()
}

fn comment_04_view() -> AnyView {
    view! { <Comment04 /> }.into_any()
}

fn comment_05_view() -> AnyView {
    view! { <Comment05 /> }.into_any()
}

fn comment_06_view() -> AnyView {
    view! { <Comment06 /> }.into_any()
}

fn comment_07_view() -> AnyView {
    view! { <Comment07 /> }.into_any()
}

fn comment_08_view() -> AnyView {
    view! { <Comment08 /> }.into_any()
}

fn dialog_01_view() -> AnyView {
    view! { <Dialog01 /> }.into_any()
}

fn dialog_02_view() -> AnyView {
    view! { <Dialog02 /> }.into_any()
}

fn dialog_03_view() -> AnyView {
    view! { <Dialog03 /> }.into_any()
}

fn dialog_04_view() -> AnyView {
    view! { <Dialog04 /> }.into_any()
}

fn dialog_05_view() -> AnyView {
    view! { <Dialog05 /> }.into_any()
}

fn dialog_06_view() -> AnyView {
    view! { <Dialog06 /> }.into_any()
}

fn dialog_07_view() -> AnyView {
    view! { <Dialog07 /> }.into_any()
}

fn dialog_08_view() -> AnyView {
    view! { <Dialog08 /> }.into_any()
}

fn dialog_09_view() -> AnyView {
    view! { <Dialog09 /> }.into_any()
}

fn dialog_10_view() -> AnyView {
    view! { <Dialog10 /> }.into_any()
}

fn dialog_11_view() -> AnyView {
    view! { <Dialog11 /> }.into_any()
}

fn dialog_12_view() -> AnyView {
    view! { <Dialog12 /> }.into_any()
}

fn dialog_13_view() -> AnyView {
    view! { <Dialog13 /> }.into_any()
}

fn dialog_14_view() -> AnyView {
    view! { <Dialog14 /> }.into_any()
}

fn dialog_15_view() -> AnyView {
    view! { <Dialog15 /> }.into_any()
}

fn dialog_16_view() -> AnyView {
    view! { <Dialog16 /> }.into_any()
}

fn dialog_17_view() -> AnyView {
    view! { <Dialog17 /> }.into_any()
}

fn dialog_18_view() -> AnyView {
    view! { <Dialog18 /> }.into_any()
}

fn dialog_19_view() -> AnyView {
    view! { <Dialog19 /> }.into_any()
}

fn dialog_20_view() -> AnyView {
    view! { <Dialog20 /> }.into_any()
}

fn dialog_21_view() -> AnyView {
    view! { <Dialog21 /> }.into_any()
}

fn dropdown_01_view() -> AnyView {
    view! { <Dropdown01 /> }.into_any()
}

fn dropdown_02_view() -> AnyView {
    view! { <Dropdown02 /> }.into_any()
}

fn dropdown_03_view() -> AnyView {
    view! { <Dropdown03 /> }.into_any()
}

fn dropdown_04_view() -> AnyView {
    view! { <Dropdown04 /> }.into_any()
}

fn dropdown_05_view() -> AnyView {
    view! { <Dropdown05 /> }.into_any()
}

fn dropdown_06_view() -> AnyView {
    view! { <Dropdown06 /> }.into_any()
}

fn dropdown_07_view() -> AnyView {
    view! { <Dropdown07 /> }.into_any()
}

fn dropdown_08_view() -> AnyView {
    view! { <Dropdown08 /> }.into_any()
}

fn dropdown_09_view() -> AnyView {
    view! { <Dropdown09 /> }.into_any()
}

fn dropdown_10_view() -> AnyView {
    view! { <Dropdown10 /> }.into_any()
}

fn dropdown_11_view() -> AnyView {
    view! { <Dropdown11 /> }.into_any()
}

fn dropdown_12_view() -> AnyView {
    view! { <Dropdown12 /> }.into_any()
}

fn dropdown_13_view() -> AnyView {
    view! { <Dropdown13 /> }.into_any()
}

fn dropdown_14_view() -> AnyView {
    view! { <Dropdown14 /> }.into_any()
}

fn dropdown_15_view() -> AnyView {
    view! { <Dropdown15 /> }.into_any()
}

fn effect_01_view() -> AnyView {
    view! { <Effect01 /> }.into_any()
}

fn effect_02_view() -> AnyView {
    view! { <Effect02 /> }.into_any()
}

fn effect_03_view() -> AnyView {
    view! { <Effect03 /> }.into_any()
}

fn effect_04_view() -> AnyView {
    view! { <Effect04 /> }.into_any()
}

fn effect_05_view() -> AnyView {
    view! { <Effect05 /> }.into_any()
}

fn event_calendar_01_view() -> AnyView {
    view! { <EventCalendar01 /> }.into_any()
}

fn event_calendar_02_view() -> AnyView {
    view! { <EventCalendar02 /> }.into_any()
}

fn event_calendar_03_view() -> AnyView {
    view! { <EventCalendar03 /> }.into_any()
}

fn event_calendar_04_view() -> AnyView {
    view! { <EventCalendar04 /> }.into_any()
}

fn event_calendar_05_view() -> AnyView {
    view! { <EventCalendar05 /> }.into_any()
}

fn event_calendar_06_view() -> AnyView {
    view! { <EventCalendar06 /> }.into_any()
}

fn event_calendar_07_view() -> AnyView {
    view! { <EventCalendar07 /> }.into_any()
}

fn file_upload_01_view() -> AnyView {
    view! { <FileUpload01 /> }.into_any()
}

fn file_upload_02_view() -> AnyView {
    view! { <FileUpload02 /> }.into_any()
}

fn file_upload_03_view() -> AnyView {
    view! { <FileUpload03 /> }.into_any()
}

fn file_upload_04_view() -> AnyView {
    view! { <FileUpload04 /> }.into_any()
}

fn file_upload_05_view() -> AnyView {
    view! { <FileUpload05 /> }.into_any()
}

fn file_upload_06_view() -> AnyView {
    view! { <FileUpload06 /> }.into_any()
}

fn file_upload_07_view() -> AnyView {
    view! { <FileUpload07 /> }.into_any()
}

fn file_upload_08_view() -> AnyView {
    view! { <FileUpload08 /> }.into_any()
}

fn file_upload_09_view() -> AnyView {
    view! { <FileUpload09 /> }.into_any()
}

fn file_upload_10_view() -> AnyView {
    view! { <FileUpload10 /> }.into_any()
}

fn file_upload_11_view() -> AnyView {
    view! { <FileUpload11 /> }.into_any()
}

fn file_upload_12_view() -> AnyView {
    view! { <FileUpload12 /> }.into_any()
}

fn file_upload_13_view() -> AnyView {
    view! { <FileUpload13 /> }.into_any()
}

fn file_upload_14_view() -> AnyView {
    view! { <FileUpload14 /> }.into_any()
}

fn file_upload_15_view() -> AnyView {
    view! { <FileUpload15 /> }.into_any()
}

fn illustration_01_view() -> AnyView {
    view! { <Illustration01 /> }.into_any()
}

fn illustration_02_view() -> AnyView {
    view! { <Illustration02 /> }.into_any()
}

fn illustration_03_view() -> AnyView {
    view! { <Illustration03 /> }.into_any()
}

fn illustration_04_view() -> AnyView {
    view! { <Illustration04 /> }.into_any()
}

fn illustration_05_view() -> AnyView {
    view! { <Illustration05 /> }.into_any()
}

fn illustration_06_view() -> AnyView {
    view! { <Illustration06 /> }.into_any()
}

fn illustration_07_view() -> AnyView {
    view! { <Illustration07 /> }.into_any()
}

fn illustration_08_view() -> AnyView {
    view! { <Illustration08 /> }.into_any()
}

fn illustration_09_view() -> AnyView {
    view! { <Illustration09 /> }.into_any()
}

fn illustration_10_view() -> AnyView {
    view! { <Illustration10 /> }.into_any()
}

fn illustration_11_view() -> AnyView {
    view! { <Illustration11 /> }.into_any()
}

fn illustration_12_view() -> AnyView {
    view! { <Illustration12 /> }.into_any()
}

fn image_cropper_01_view() -> AnyView {
    view! { <ImageCropper01 /> }.into_any()
}

fn image_cropper_02_view() -> AnyView {
    view! { <ImageCropper02 /> }.into_any()
}

fn image_cropper_03_view() -> AnyView {
    view! { <ImageCropper03 /> }.into_any()
}

fn image_cropper_04_view() -> AnyView {
    view! { <ImageCropper04 /> }.into_any()
}

fn image_cropper_05_view() -> AnyView {
    view! { <ImageCropper05 /> }.into_any()
}

fn image_cropper_06_view() -> AnyView {
    view! { <ImageCropper06 /> }.into_any()
}

fn image_cropper_07_view() -> AnyView {
    view! { <ImageCropper07 /> }.into_any()
}

fn image_cropper_08_view() -> AnyView {
    view! { <ImageCropper08 /> }.into_any()
}

fn image_cropper_09_view() -> AnyView {
    view! { <ImageCropper09 /> }.into_any()
}

fn image_cropper_10_view() -> AnyView {
    view! { <ImageCropper10 /> }.into_any()
}

fn image_cropper_11_view() -> AnyView {
    view! { <ImageCropper11 /> }.into_any()
}

fn input_01_view() -> AnyView {
    view! { <Input01 /> }.into_any()
}

fn input_02_view() -> AnyView {
    view! { <Input02 /> }.into_any()
}

fn input_03_view() -> AnyView {
    view! { <Input03 /> }.into_any()
}

fn input_04_view() -> AnyView {
    view! { <Input04 /> }.into_any()
}

fn input_05_view() -> AnyView {
    view! { <Input05 /> }.into_any()
}

fn input_06_view() -> AnyView {
    view! { <Input06 /> }.into_any()
}

fn input_07_view() -> AnyView {
    view! { <Input07 /> }.into_any()
}

fn input_08_view() -> AnyView {
    view! { <Input08 /> }.into_any()
}

fn input_09_view() -> AnyView {
    view! { <Input09 /> }.into_any()
}

fn input_10_view() -> AnyView {
    view! { <Input10 /> }.into_any()
}

fn input_11_view() -> AnyView {
    view! { <Input11 /> }.into_any()
}

fn input_12_view() -> AnyView {
    view! { <Input12 /> }.into_any()
}

fn input_13_view() -> AnyView {
    view! { <Input13 /> }.into_any()
}

fn input_14_view() -> AnyView {
    view! { <Input14 /> }.into_any()
}

fn input_15_view() -> AnyView {
    view! { <Input15 /> }.into_any()
}

fn input_16_view() -> AnyView {
    view! { <Input16 /> }.into_any()
}

fn input_17_view() -> AnyView {
    view! { <Input17 /> }.into_any()
}

fn input_18_view() -> AnyView {
    view! { <Input18 /> }.into_any()
}

fn input_19_view() -> AnyView {
    view! { <Input19 /> }.into_any()
}

fn input_20_view() -> AnyView {
    view! { <Input20 /> }.into_any()
}

fn input_21_view() -> AnyView {
    view! { <Input21 /> }.into_any()
}

fn input_22_view() -> AnyView {
    view! { <Input22 /> }.into_any()
}

fn input_23_view() -> AnyView {
    view! { <Input23 /> }.into_any()
}

fn input_24_view() -> AnyView {
    view! { <Input24 /> }.into_any()
}

fn input_25_view() -> AnyView {
    view! { <Input25 /> }.into_any()
}

fn input_26_view() -> AnyView {
    view! { <Input26 /> }.into_any()
}

fn input_27_view() -> AnyView {
    view! { <Input27 /> }.into_any()
}

fn input_28_view() -> AnyView {
    view! { <Input28 /> }.into_any()
}

fn input_29_view() -> AnyView {
    view! { <Input29 /> }.into_any()
}

fn input_30_view() -> AnyView {
    view! { <Input30 /> }.into_any()
}

fn input_31_view() -> AnyView {
    view! { <Input31 /> }.into_any()
}

fn input_32_view() -> AnyView {
    view! { <Input32 /> }.into_any()
}

fn input_33_view() -> AnyView {
    view! { <Input33 /> }.into_any()
}

fn input_34_view() -> AnyView {
    view! { <Input34 /> }.into_any()
}

fn input_35_view() -> AnyView {
    view! { <Input35 /> }.into_any()
}

fn input_36_view() -> AnyView {
    view! { <Input36 /> }.into_any()
}

fn input_37_view() -> AnyView {
    view! { <Input37 /> }.into_any()
}

fn input_38_view() -> AnyView {
    view! { <Input38 /> }.into_any()
}

fn input_39_view() -> AnyView {
    view! { <Input39 /> }.into_any()
}

fn input_40_view() -> AnyView {
    view! { <Input40 /> }.into_any()
}

fn input_41_view() -> AnyView {
    view! { <Input41 /> }.into_any()
}

fn input_42_view() -> AnyView {
    view! { <Input42 /> }.into_any()
}

fn input_43_view() -> AnyView {
    view! { <Input43 /> }.into_any()
}

fn input_44_view() -> AnyView {
    view! { <Input44 /> }.into_any()
}

fn input_45_view() -> AnyView {
    view! { <Input45 /> }.into_any()
}

fn input_46_view() -> AnyView {
    view! { <Input46 /> }.into_any()
}

fn input_47_view() -> AnyView {
    view! { <Input47 /> }.into_any()
}

fn input_48_view() -> AnyView {
    view! { <Input48 /> }.into_any()
}

fn input_49_view() -> AnyView {
    view! { <Input49 /> }.into_any()
}

fn input_50_view() -> AnyView {
    view! { <Input50 /> }.into_any()
}

fn input_51_view() -> AnyView {
    view! { <Input51 /> }.into_any()
}

fn input_52_view() -> AnyView {
    view! { <Input52 /> }.into_any()
}

fn input_53_view() -> AnyView {
    view! { <Input53 /> }.into_any()
}

fn input_54_view() -> AnyView {
    view! { <Input54 /> }.into_any()
}

fn input_55_view() -> AnyView {
    view! { <Input55 /> }.into_any()
}

fn input_56_view() -> AnyView {
    view! { <Input56 /> }.into_any()
}

fn input_57_view() -> AnyView {
    view! { <Input57 /> }.into_any()
}

fn input_58_view() -> AnyView {
    view! { <Input58 /> }.into_any()
}

fn input_59_view() -> AnyView {
    view! { <Input59 /> }.into_any()
}

fn input_60_view() -> AnyView {
    view! { <Input60 /> }.into_any()
}

fn input_61_view() -> AnyView {
    view! { <Input61 /> }.into_any()
}

fn input_62_view() -> AnyView {
    view! { <Input62 /> }.into_any()
}

fn input_63_view() -> AnyView {
    view! { <Input63 /> }.into_any()
}

fn input_64_view() -> AnyView {
    view! { <Input64 /> }.into_any()
}

fn input_65_view() -> AnyView {
    view! { <Input65 /> }.into_any()
}

fn input_66_view() -> AnyView {
    view! { <Input66 /> }.into_any()
}

fn loading_01_view() -> AnyView {
    view! { <Loading01 /> }.into_any()
}

fn loading_02_view() -> AnyView {
    view! { <Loading02 /> }.into_any()
}

fn loading_03_view() -> AnyView {
    view! { <Loading03 /> }.into_any()
}

fn loading_04_view() -> AnyView {
    view! { <Loading04 /> }.into_any()
}

fn loading_05_view() -> AnyView {
    view! { <Loading05 /> }.into_any()
}

fn loading_06_view() -> AnyView {
    view! { <Loading06 /> }.into_any()
}

fn loading_07_view() -> AnyView {
    view! { <Loading07 /> }.into_any()
}

fn modal_01_view() -> AnyView {
    view! { <Modal01 /> }.into_any()
}

fn modal_02_view() -> AnyView {
    view! { <Modal02 /> }.into_any()
}

fn modal_03_view() -> AnyView {
    view! { <Modal03 /> }.into_any()
}

fn modal_04_view() -> AnyView {
    view! { <Modal04 /> }.into_any()
}

fn modal_05_view() -> AnyView {
    view! { <Modal05 /> }.into_any()
}

fn modal_06_view() -> AnyView {
    view! { <Modal06 /> }.into_any()
}

fn modal_07_view() -> AnyView {
    view! { <Modal07 /> }.into_any()
}

fn modal_08_view() -> AnyView {
    view! { <Modal08 /> }.into_any()
}

fn modal_09_view() -> AnyView {
    view! { <Modal09 /> }.into_any()
}

fn modal_10_view() -> AnyView {
    view! { <Modal10 /> }.into_any()
}

fn modal_11_view() -> AnyView {
    view! { <Modal11 /> }.into_any()
}

fn modal_12_view() -> AnyView {
    view! { <Modal12 /> }.into_any()
}

fn modal_13_view() -> AnyView {
    view! { <Modal13 /> }.into_any()
}

fn modal_14_view() -> AnyView {
    view! { <Modal14 /> }.into_any()
}

fn navbar_01_view() -> AnyView {
    view! { <Navbar01 /> }.into_any()
}

fn navbar_02_view() -> AnyView {
    view! { <Navbar02 /> }.into_any()
}

fn navbar_03_view() -> AnyView {
    view! { <Navbar03 /> }.into_any()
}

fn navbar_04_view() -> AnyView {
    view! { <Navbar04 /> }.into_any()
}

fn navbar_05_view() -> AnyView {
    view! { <Navbar05 /> }.into_any()
}

fn navbar_06_view() -> AnyView {
    view! { <Navbar06 /> }.into_any()
}

fn navbar_07_view() -> AnyView {
    view! { <Navbar07 /> }.into_any()
}

fn navbar_08_view() -> AnyView {
    view! { <Navbar08 /> }.into_any()
}

fn navbar_09_view() -> AnyView {
    view! { <Navbar09 /> }.into_any()
}

fn navbar_10_view() -> AnyView {
    view! { <Navbar10 /> }.into_any()
}

fn navbar_11_view() -> AnyView {
    view! { <Navbar11 /> }.into_any()
}

fn navbar_12_view() -> AnyView {
    view! { <Navbar12 /> }.into_any()
}

fn navbar_13_view() -> AnyView {
    view! { <Navbar13 /> }.into_any()
}

fn navbar_14_view() -> AnyView {
    view! { <Navbar14 /> }.into_any()
}

fn navbar_15_view() -> AnyView {
    view! { <Navbar15 /> }.into_any()
}

fn navbar_16_view() -> AnyView {
    view! { <Navbar16 /> }.into_any()
}

fn navbar_17_view() -> AnyView {
    view! { <Navbar17 /> }.into_any()
}

fn navbar_18_view() -> AnyView {
    view! { <Navbar18 /> }.into_any()
}

fn navbar_19_view() -> AnyView {
    view! { <Navbar19 /> }.into_any()
}

fn navbar_20_view() -> AnyView {
    view! { <Navbar20 /> }.into_any()
}

fn navbar_21_view() -> AnyView {
    view! { <Navbar21 /> }.into_any()
}

fn notification_01_view() -> AnyView {
    view! { <Notification01 /> }.into_any()
}

fn notification_02_view() -> AnyView {
    view! { <Notification02 /> }.into_any()
}

fn notification_03_view() -> AnyView {
    view! { <Notification03 /> }.into_any()
}

fn notification_04_view() -> AnyView {
    view! { <Notification04 /> }.into_any()
}

fn notification_05_view() -> AnyView {
    view! { <Notification05 /> }.into_any()
}

fn notification_06_view() -> AnyView {
    view! { <Notification06 /> }.into_any()
}

fn notification_07_view() -> AnyView {
    view! { <Notification07 /> }.into_any()
}

fn notification_08_view() -> AnyView {
    view! { <Notification08 /> }.into_any()
}

fn notification_09_view() -> AnyView {
    view! { <Notification09 /> }.into_any()
}

fn notification_10_view() -> AnyView {
    view! { <Notification10 /> }.into_any()
}

fn notification_11_view() -> AnyView {
    view! { <Notification11 /> }.into_any()
}

fn notification_12_view() -> AnyView {
    view! { <Notification12 /> }.into_any()
}

fn notification_13_view() -> AnyView {
    view! { <Notification13 /> }.into_any()
}

fn notification_14_view() -> AnyView {
    view! { <Notification14 /> }.into_any()
}

fn notification_15_view() -> AnyView {
    view! { <Notification15 /> }.into_any()
}

fn notification_16_view() -> AnyView {
    view! { <Notification16 /> }.into_any()
}

fn notification_17_view() -> AnyView {
    view! { <Notification17 /> }.into_any()
}

fn notification_18_view() -> AnyView {
    view! { <Notification18 /> }.into_any()
}

fn notification_19_view() -> AnyView {
    view! { <Notification19 /> }.into_any()
}

fn notification_20_view() -> AnyView {
    view! { <Notification20 /> }.into_any()
}

fn notification_21_view() -> AnyView {
    view! { <Notification21 /> }.into_any()
}

fn notification_22_view() -> AnyView {
    view! { <Notification22 /> }.into_any()
}

fn notification_23_view() -> AnyView {
    view! { <Notification23 /> }.into_any()
}

fn notification_24_view() -> AnyView {
    view! { <Notification24 /> }.into_any()
}

fn notification_25_view() -> AnyView {
    view! { <Notification25 /> }.into_any()
}

fn notification_26_view() -> AnyView {
    view! { <Notification26 /> }.into_any()
}

fn notification_27_view() -> AnyView {
    view! { <Notification27 /> }.into_any()
}

fn notification_28_view() -> AnyView {
    view! { <Notification28 /> }.into_any()
}

fn notification_29_view() -> AnyView {
    view! { <Notification29 /> }.into_any()
}

fn notification_30_view() -> AnyView {
    view! { <Notification30 /> }.into_any()
}

fn pagination_01_view() -> AnyView {
    view! { <Pagination01 /> }.into_any()
}

fn pagination_02_view() -> AnyView {
    view! { <Pagination02 /> }.into_any()
}

fn pagination_03_view() -> AnyView {
    view! { <Pagination03 /> }.into_any()
}

fn pagination_04_view() -> AnyView {
    view! { <Pagination04 /> }.into_any()
}

fn pagination_05_view() -> AnyView {
    view! { <Pagination05 /> }.into_any()
}

fn pagination_06_view() -> AnyView {
    view! { <Pagination06 /> }.into_any()
}

fn pagination_07_view() -> AnyView {
    view! { <Pagination07 /> }.into_any()
}

fn pagination_08_view() -> AnyView {
    view! { <Pagination08 /> }.into_any()
}

fn pagination_09_view() -> AnyView {
    view! { <Pagination09 /> }.into_any()
}

fn pagination_10_view() -> AnyView {
    view! { <Pagination10 /> }.into_any()
}

fn pagination_11_view() -> AnyView {
    view! { <Pagination11 /> }.into_any()
}

fn pagination_12_view() -> AnyView {
    view! { <Pagination12 /> }.into_any()
}

fn popover_01_view() -> AnyView {
    view! { <Popover01 /> }.into_any()
}

fn popover_02_view() -> AnyView {
    view! { <Popover02 /> }.into_any()
}

fn popover_03_view() -> AnyView {
    view! { <Popover03 /> }.into_any()
}

fn popover_04_view() -> AnyView {
    view! { <Popover04 /> }.into_any()
}

fn popover_05_view() -> AnyView {
    view! { <Popover05 /> }.into_any()
}

fn popover_06_view() -> AnyView {
    view! { <Popover06 /> }.into_any()
}

fn popover_07_view() -> AnyView {
    view! { <Popover07 /> }.into_any()
}

fn popover_08_view() -> AnyView {
    view! { <Popover08 /> }.into_any()
}

fn popover_09_view() -> AnyView {
    view! { <Popover09 /> }.into_any()
}

fn popover_10_view() -> AnyView {
    view! { <Popover10 /> }.into_any()
}

fn prompt_01_view() -> AnyView {
    view! { <Prompt01 /> }.into_any()
}

fn prompt_02_view() -> AnyView {
    view! { <Prompt02 /> }.into_any()
}

fn prompt_03_view() -> AnyView {
    view! { <Prompt03 /> }.into_any()
}

fn prompt_04_view() -> AnyView {
    view! { <Prompt04 /> }.into_any()
}

fn prompt_05_view() -> AnyView {
    view! { <Prompt05 /> }.into_any()
}

fn prompt_06_view() -> AnyView {
    view! { <Prompt06 /> }.into_any()
}

fn prompt_07_view() -> AnyView {
    view! { <Prompt07 /> }.into_any()
}

fn prompt_08_view() -> AnyView {
    view! { <Prompt08 /> }.into_any()
}

fn prompt_09_view() -> AnyView {
    view! { <Prompt09 /> }.into_any()
}

fn prompt_10_view() -> AnyView {
    view! { <Prompt10 /> }.into_any()
}

fn prompt_11_view() -> AnyView {
    view! { <Prompt11 /> }.into_any()
}

fn prompt_12_view() -> AnyView {
    view! { <Prompt12 /> }.into_any()
}

fn prompt_13_view() -> AnyView {
    view! { <Prompt13 /> }.into_any()
}

fn radio_01_view() -> AnyView {
    view! { <Radio01 /> }.into_any()
}

fn radio_02_view() -> AnyView {
    view! { <Radio02 /> }.into_any()
}

fn radio_03_view() -> AnyView {
    view! { <Radio03 /> }.into_any()
}

fn radio_04_view() -> AnyView {
    view! { <Radio04 /> }.into_any()
}

fn radio_05_view() -> AnyView {
    view! { <Radio05 /> }.into_any()
}

fn radio_06_view() -> AnyView {
    view! { <Radio06 /> }.into_any()
}

fn radio_07_view() -> AnyView {
    view! { <Radio07 /> }.into_any()
}

fn radio_08_view() -> AnyView {
    view! { <Radio08 /> }.into_any()
}

fn radio_09_view() -> AnyView {
    view! { <Radio09 /> }.into_any()
}

fn radio_10_view() -> AnyView {
    view! { <Radio10 /> }.into_any()
}

fn radio_11_view() -> AnyView {
    view! { <Radio11 /> }.into_any()
}

fn radio_12_view() -> AnyView {
    view! { <Radio12 /> }.into_any()
}

fn radio_13_view() -> AnyView {
    view! { <Radio13 /> }.into_any()
}

fn radio_14_view() -> AnyView {
    view! { <Radio14 /> }.into_any()
}

fn radio_15_view() -> AnyView {
    view! { <Radio15 /> }.into_any()
}

fn radio_16_view() -> AnyView {
    view! { <Radio16 /> }.into_any()
}

fn radio_17_view() -> AnyView {
    view! { <Radio17 /> }.into_any()
}

fn radio_18_view() -> AnyView {
    view! { <Radio18 /> }.into_any()
}

fn radio_19_view() -> AnyView {
    view! { <Radio19 /> }.into_any()
}

fn radio_20_view() -> AnyView {
    view! { <Radio20 /> }.into_any()
}

fn review_01_view() -> AnyView {
    view! { <Review01 /> }.into_any()
}

fn review_02_view() -> AnyView {
    view! { <Review02 /> }.into_any()
}

fn review_03_view() -> AnyView {
    view! { <Review03 /> }.into_any()
}

fn review_04_view() -> AnyView {
    view! { <Review04 /> }.into_any()
}

fn review_05_view() -> AnyView {
    view! { <Review05 /> }.into_any()
}

fn review_06_view() -> AnyView {
    view! { <Review06 /> }.into_any()
}

fn review_07_view() -> AnyView {
    view! { <Review07 /> }.into_any()
}

fn review_08_view() -> AnyView {
    view! { <Review08 /> }.into_any()
}

fn review_09_view() -> AnyView {
    view! { <Review09 /> }.into_any()
}

fn review_10_view() -> AnyView {
    view! { <Review10 /> }.into_any()
}

fn review_11_view() -> AnyView {
    view! { <Review11 /> }.into_any()
}

fn review_12_view() -> AnyView {
    view! { <Review12 /> }.into_any()
}

fn review_13_view() -> AnyView {
    view! { <Review13 /> }.into_any()
}

fn review_14_view() -> AnyView {
    view! { <Review14 /> }.into_any()
}

fn review_15_view() -> AnyView {
    view! { <Review15 /> }.into_any()
}

fn review_16_view() -> AnyView {
    view! { <Review16 /> }.into_any()
}

fn review_17_view() -> AnyView {
    view! { <Review17 /> }.into_any()
}

fn run_01_view() -> AnyView {
    view! { <Run01 /> }.into_any()
}

fn run_03_view() -> AnyView {
    view! { <Run03 /> }.into_any()
}

fn run_02_view() -> AnyView {
    view! { <Run02 /> }.into_any()
}

fn run_05_view() -> AnyView {
    view! { <Run05 /> }.into_any()
}

fn run_06_view() -> AnyView {
    view! { <Run06 /> }.into_any()
}

fn run_04_view() -> AnyView {
    view! { <Run04 /> }.into_any()
}

fn run_07_view() -> AnyView {
    view! { <Run07 /> }.into_any()
}

fn run_08_view() -> AnyView {
    view! { <Run08 /> }.into_any()
}

fn run_09_view() -> AnyView {
    view! { <Run09 /> }.into_any()
}

fn run_10_view() -> AnyView {
    view! { <Run10 /> }.into_any()
}

fn run_11_view() -> AnyView {
    view! { <Run11 /> }.into_any()
}

fn run_12_view() -> AnyView {
    view! { <Run12 /> }.into_any()
}

fn run_13_view() -> AnyView {
    view! { <Run13 /> }.into_any()
}

fn run_14_view() -> AnyView {
    view! { <Run14 /> }.into_any()
}

fn select_01_view() -> AnyView {
    view! { <Select01 /> }.into_any()
}

fn select_02_view() -> AnyView {
    view! { <Select02 /> }.into_any()
}

fn select_03_view() -> AnyView {
    view! { <Select03 /> }.into_any()
}

fn select_04_view() -> AnyView {
    view! { <Select04 /> }.into_any()
}

fn select_05_view() -> AnyView {
    view! { <Select05 /> }.into_any()
}

fn select_06_view() -> AnyView {
    view! { <Select06 /> }.into_any()
}

fn select_07_view() -> AnyView {
    view! { <Select07 /> }.into_any()
}

fn select_08_view() -> AnyView {
    view! { <Select08 /> }.into_any()
}

fn select_09_view() -> AnyView {
    view! { <Select09 /> }.into_any()
}

fn select_10_view() -> AnyView {
    view! { <Select10 /> }.into_any()
}

fn select_11_view() -> AnyView {
    view! { <Select11 /> }.into_any()
}

fn select_12_view() -> AnyView {
    view! { <Select12 /> }.into_any()
}

fn select_13_view() -> AnyView {
    view! { <Select13 /> }.into_any()
}

fn select_14_view() -> AnyView {
    view! { <Select14 /> }.into_any()
}

fn select_15_view() -> AnyView {
    view! { <Select15 /> }.into_any()
}

fn select_16_view() -> AnyView {
    view! { <Select16 /> }.into_any()
}

fn select_17_view() -> AnyView {
    view! { <Select17 /> }.into_any()
}

fn select_18_view() -> AnyView {
    view! { <Select18 /> }.into_any()
}

fn select_19_view() -> AnyView {
    view! { <Select19 /> }.into_any()
}

fn select_20_view() -> AnyView {
    view! { <Select20 /> }.into_any()
}

fn select_21_view() -> AnyView {
    view! { <Select21 /> }.into_any()
}

fn select_22_view() -> AnyView {
    view! { <Select22 /> }.into_any()
}

fn select_23_view() -> AnyView {
    view! { <Select23 /> }.into_any()
}

fn select_24_view() -> AnyView {
    view! { <Select24 /> }.into_any()
}

fn select_25_view() -> AnyView {
    view! { <Select25 /> }.into_any()
}

fn select_26_view() -> AnyView {
    view! { <Select26 /> }.into_any()
}

fn select_27_view() -> AnyView {
    view! { <Select27 /> }.into_any()
}

fn select_28_view() -> AnyView {
    view! { <Select28 /> }.into_any()
}

fn select_29_view() -> AnyView {
    view! { <Select29 /> }.into_any()
}

fn select_30_view() -> AnyView {
    view! { <Select30 /> }.into_any()
}

fn select_31_view() -> AnyView {
    view! { <Select31 /> }.into_any()
}

fn select_32_view() -> AnyView {
    view! { <Select32 /> }.into_any()
}

fn select_33_view() -> AnyView {
    view! { <Select33 /> }.into_any()
}

fn select_34_view() -> AnyView {
    view! { <Select34 /> }.into_any()
}

fn select_35_view() -> AnyView {
    view! { <Select35 /> }.into_any()
}

fn select_36_view() -> AnyView {
    view! { <Select36 /> }.into_any()
}

fn select_37_view() -> AnyView {
    view! { <Select37 /> }.into_any()
}

fn select_38_view() -> AnyView {
    view! { <Select38 /> }.into_any()
}

fn select_39_view() -> AnyView {
    view! { <Select39 /> }.into_any()
}

fn select_40_view() -> AnyView {
    view! { <Select40 /> }.into_any()
}

fn select_41_view() -> AnyView {
    view! { <Select41 /> }.into_any()
}

fn select_42_view() -> AnyView {
    view! { <Select42 /> }.into_any()
}

fn select_43_view() -> AnyView {
    view! { <Select43 /> }.into_any()
}

fn select_44_view() -> AnyView {
    view! { <Select44 /> }.into_any()
}

fn select_45_view() -> AnyView {
    view! { <Select45 /> }.into_any()
}

fn select_46_view() -> AnyView {
    view! { <Select46 /> }.into_any()
}

fn select_47_view() -> AnyView {
    view! { <Select47 /> }.into_any()
}

fn select_48_view() -> AnyView {
    view! { <Select48 /> }.into_any()
}

fn select_49_view() -> AnyView {
    view! { <Select49 /> }.into_any()
}

fn select_50_view() -> AnyView {
    view! { <Select50 /> }.into_any()
}

fn select_51_view() -> AnyView {
    view! { <Select51 /> }.into_any()
}

fn select_52_view() -> AnyView {
    view! { <Select52 /> }.into_any()
}

fn select_53_view() -> AnyView {
    view! { <Select53 /> }.into_any()
}

fn slider_01_view() -> AnyView {
    view! { <Slider01 /> }.into_any()
}

fn slider_02_view() -> AnyView {
    view! { <Slider02 /> }.into_any()
}

fn slider_03_view() -> AnyView {
    view! { <Slider03 /> }.into_any()
}

fn slider_04_view() -> AnyView {
    view! { <Slider04 /> }.into_any()
}

fn slider_05_view() -> AnyView {
    view! { <Slider05 /> }.into_any()
}

fn slider_06_view() -> AnyView {
    view! { <Slider06 /> }.into_any()
}

fn slider_07_view() -> AnyView {
    view! { <Slider07 /> }.into_any()
}

fn slider_08_view() -> AnyView {
    view! { <Slider08 /> }.into_any()
}

fn slider_09_view() -> AnyView {
    view! { <Slider09 /> }.into_any()
}

fn slider_10_view() -> AnyView {
    view! { <Slider10 /> }.into_any()
}

fn slider_11_view() -> AnyView {
    view! { <Slider11 /> }.into_any()
}

fn slider_12_view() -> AnyView {
    view! { <Slider12 /> }.into_any()
}

fn slider_13_view() -> AnyView {
    view! { <Slider13 /> }.into_any()
}

fn slider_14_view() -> AnyView {
    view! { <Slider14 /> }.into_any()
}

fn slider_15_view() -> AnyView {
    view! { <Slider15 /> }.into_any()
}

fn slider_16_view() -> AnyView {
    view! { <Slider16 /> }.into_any()
}

fn slider_17_view() -> AnyView {
    view! { <Slider17 /> }.into_any()
}

fn slider_18_view() -> AnyView {
    view! { <Slider18 /> }.into_any()
}

fn slider_19_view() -> AnyView {
    view! { <Slider19 /> }.into_any()
}

fn slider_20_view() -> AnyView {
    view! { <Slider20 /> }.into_any()
}

fn slider_21_view() -> AnyView {
    view! { <Slider21 /> }.into_any()
}

fn slider_22_view() -> AnyView {
    view! { <Slider22 /> }.into_any()
}

fn slider_23_view() -> AnyView {
    view! { <Slider23 /> }.into_any()
}

fn slider_24_view() -> AnyView {
    view! { <Slider24 /> }.into_any()
}

fn slider_25_view() -> AnyView {
    view! { <Slider25 /> }.into_any()
}

fn slider_26_view() -> AnyView {
    view! { <Slider26 /> }.into_any()
}

fn slider_27_view() -> AnyView {
    view! { <Slider27 /> }.into_any()
}

fn stepper_01_view() -> AnyView {
    view! { <Stepper01 /> }.into_any()
}

fn stepper_02_view() -> AnyView {
    view! { <Stepper02 /> }.into_any()
}

fn stepper_03_view() -> AnyView {
    view! { <Stepper03 /> }.into_any()
}

fn stepper_04_view() -> AnyView {
    view! { <Stepper04 /> }.into_any()
}

fn stepper_05_view() -> AnyView {
    view! { <Stepper05 /> }.into_any()
}

fn stepper_06_view() -> AnyView {
    view! { <Stepper06 /> }.into_any()
}

fn stepper_07_view() -> AnyView {
    view! { <Stepper07 /> }.into_any()
}

fn stepper_08_view() -> AnyView {
    view! { <Stepper08 /> }.into_any()
}

fn stepper_09_view() -> AnyView {
    view! { <Stepper09 /> }.into_any()
}

fn stepper_10_view() -> AnyView {
    view! { <Stepper10 /> }.into_any()
}

fn stepper_11_view() -> AnyView {
    view! { <Stepper11 /> }.into_any()
}

fn stepper_12_view() -> AnyView {
    view! { <Stepper12 /> }.into_any()
}

fn stepper_13_view() -> AnyView {
    view! { <Stepper13 /> }.into_any()
}

fn stepper_14_view() -> AnyView {
    view! { <Stepper14 /> }.into_any()
}

fn stepper_15_view() -> AnyView {
    view! { <Stepper15 /> }.into_any()
}

fn stepper_16_view() -> AnyView {
    view! { <Stepper16 /> }.into_any()
}

fn stepper_17_view() -> AnyView {
    view! { <Stepper17 /> }.into_any()
}

fn subtask_01_view() -> AnyView {
    view! { <Subtask01 /> }.into_any()
}

fn subtask_02_view() -> AnyView {
    view! { <Subtask02 /> }.into_any()
}

fn subtask_03_view() -> AnyView {
    view! { <Subtask03 /> }.into_any()
}

fn subtask_04_view() -> AnyView {
    view! { <Subtask04 /> }.into_any()
}

fn subtask_05_view() -> AnyView {
    view! { <Subtask05 /> }.into_any()
}

fn subtask_06_view() -> AnyView {
    view! { <Subtask06 /> }.into_any()
}

fn subtask_07_view() -> AnyView {
    view! { <Subtask07 /> }.into_any()
}

fn subtask_08_view() -> AnyView {
    view! { <Subtask08 /> }.into_any()
}

fn switch_01_view() -> AnyView {
    view! { <Switch01 /> }.into_any()
}

fn switch_02_view() -> AnyView {
    view! { <Switch02 /> }.into_any()
}

fn switch_03_view() -> AnyView {
    view! { <Switch03 /> }.into_any()
}

fn switch_04_view() -> AnyView {
    view! { <Switch04 /> }.into_any()
}

fn switch_05_view() -> AnyView {
    view! { <Switch05 /> }.into_any()
}

fn switch_06_view() -> AnyView {
    view! { <Switch06 /> }.into_any()
}

fn switch_07_view() -> AnyView {
    view! { <Switch07 /> }.into_any()
}

fn switch_08_view() -> AnyView {
    view! { <Switch08 /> }.into_any()
}

fn switch_09_view() -> AnyView {
    view! { <Switch09 /> }.into_any()
}

fn switch_10_view() -> AnyView {
    view! { <Switch10 /> }.into_any()
}

fn switch_11_view() -> AnyView {
    view! { <Switch11 /> }.into_any()
}

fn switch_12_view() -> AnyView {
    view! { <Switch12 /> }.into_any()
}

fn switch_13_view() -> AnyView {
    view! { <Switch13 /> }.into_any()
}

fn switch_14_view() -> AnyView {
    view! { <Switch14 /> }.into_any()
}

fn switch_15_view() -> AnyView {
    view! { <Switch15 /> }.into_any()
}

fn switch_16_view() -> AnyView {
    view! { <Switch16 /> }.into_any()
}

fn switch_17_view() -> AnyView {
    view! { <Switch17 /> }.into_any()
}

fn table_01_view() -> AnyView {
    view! { <Table01 /> }.into_any()
}

fn table_02_view() -> AnyView {
    view! { <Table02 /> }.into_any()
}

fn table_03_view() -> AnyView {
    view! { <Table03 /> }.into_any()
}

fn table_04_view() -> AnyView {
    view! { <Table04 /> }.into_any()
}

fn table_05_view() -> AnyView {
    view! { <Table05 /> }.into_any()
}

fn table_06_view() -> AnyView {
    view! { <Table06 /> }.into_any()
}

fn table_07_view() -> AnyView {
    view! { <Table07 /> }.into_any()
}

fn table_08_view() -> AnyView {
    view! { <Table08 /> }.into_any()
}

fn table_09_view() -> AnyView {
    view! { <Table09 /> }.into_any()
}

fn table_10_view() -> AnyView {
    view! { <Table10 /> }.into_any()
}

fn table_11_view() -> AnyView {
    view! { <Table11 /> }.into_any()
}

fn table_12_view() -> AnyView {
    view! { <Table12 /> }.into_any()
}

fn table_13_view() -> AnyView {
    view! { <Table13 /> }.into_any()
}

fn table_14_view() -> AnyView {
    view! { <Table14 /> }.into_any()
}

fn table_15_view() -> AnyView {
    view! { <Table15 /> }.into_any()
}

fn table_16_view() -> AnyView {
    view! { <Table16 /> }.into_any()
}

fn table_17_view() -> AnyView {
    view! { <Table17 /> }.into_any()
}

fn table_18_view() -> AnyView {
    view! { <Table18 /> }.into_any()
}

fn table_19_view() -> AnyView {
    view! { <Table19 /> }.into_any()
}

fn table_20_view() -> AnyView {
    view! { <Table20 /> }.into_any()
}

fn tabs_01_view() -> AnyView {
    view! { <Tabs01 /> }.into_any()
}

fn tabs_02_view() -> AnyView {
    view! { <Tabs02 /> }.into_any()
}

fn tabs_03_view() -> AnyView {
    view! { <Tabs03 /> }.into_any()
}

fn tabs_04_view() -> AnyView {
    view! { <Tabs04 /> }.into_any()
}

fn tabs_05_view() -> AnyView {
    view! { <Tabs05 /> }.into_any()
}

fn tabs_06_view() -> AnyView {
    view! { <Tabs06 /> }.into_any()
}

fn tabs_07_view() -> AnyView {
    view! { <Tabs07 /> }.into_any()
}

fn tabs_08_view() -> AnyView {
    view! { <Tabs08 /> }.into_any()
}

fn tabs_09_view() -> AnyView {
    view! { <Tabs09 /> }.into_any()
}

fn tabs_10_view() -> AnyView {
    view! { <Tabs10 /> }.into_any()
}

fn tabs_11_view() -> AnyView {
    view! { <Tabs11 /> }.into_any()
}

fn tabs_12_view() -> AnyView {
    view! { <Tabs12 /> }.into_any()
}

fn tabs_13_view() -> AnyView {
    view! { <Tabs13 /> }.into_any()
}

fn tabs_14_view() -> AnyView {
    view! { <Tabs14 /> }.into_any()
}

fn tabs_15_view() -> AnyView {
    view! { <Tabs15 /> }.into_any()
}

fn tabs_16_view() -> AnyView {
    view! { <Tabs16 /> }.into_any()
}

fn tabs_17_view() -> AnyView {
    view! { <Tabs17 /> }.into_any()
}

fn tabs_18_view() -> AnyView {
    view! { <Tabs18 /> }.into_any()
}

fn tabs_19_view() -> AnyView {
    view! { <Tabs19 /> }.into_any()
}

fn tabs_20_view() -> AnyView {
    view! { <Tabs20 /> }.into_any()
}

fn teams_01_view() -> AnyView {
    view! { <Teams01 /> }.into_any()
}

fn teams_02_view() -> AnyView {
    view! { <Teams02 /> }.into_any()
}

fn teams_03_view() -> AnyView {
    view! { <Teams03 /> }.into_any()
}

fn teams_04_view() -> AnyView {
    view! { <Teams04 /> }.into_any()
}

fn teams_05_view() -> AnyView {
    view! { <Teams05 /> }.into_any()
}

fn teams_06_view() -> AnyView {
    view! { <Teams06 /> }.into_any()
}

fn teams_07_view() -> AnyView {
    view! { <Teams07 /> }.into_any()
}

fn teams_08_view() -> AnyView {
    view! { <Teams08 /> }.into_any()
}

fn teams_09_view() -> AnyView {
    view! { <Teams09 /> }.into_any()
}

fn text_effect_01_view() -> AnyView {
    view! { <TextEffect01 /> }.into_any()
}

fn text_effect_02_view() -> AnyView {
    view! { <TextEffect02 /> }.into_any()
}

fn text_effect_03_view() -> AnyView {
    view! { <TextEffect03 /> }.into_any()
}

fn text_effect_04_view() -> AnyView {
    view! { <TextEffect04 /> }.into_any()
}

fn text_effect_05_view() -> AnyView {
    view! { <TextEffect05 /> }.into_any()
}

fn text_effect_06_view() -> AnyView {
    view! { <TextEffect06 /> }.into_any()
}

fn textarea_01_view() -> AnyView {
    view! { <Textarea01 /> }.into_any()
}

fn textarea_02_view() -> AnyView {
    view! { <Textarea02 /> }.into_any()
}

fn textarea_03_view() -> AnyView {
    view! { <Textarea03 /> }.into_any()
}

fn textarea_04_view() -> AnyView {
    view! { <Textarea04 /> }.into_any()
}

fn textarea_05_view() -> AnyView {
    view! { <Textarea05 /> }.into_any()
}

fn textarea_06_view() -> AnyView {
    view! { <Textarea06 /> }.into_any()
}

fn textarea_07_view() -> AnyView {
    view! { <Textarea07 /> }.into_any()
}

fn textarea_08_view() -> AnyView {
    view! { <Textarea08 /> }.into_any()
}

fn textarea_09_view() -> AnyView {
    view! { <Textarea09 /> }.into_any()
}

fn textarea_10_view() -> AnyView {
    view! { <Textarea10 /> }.into_any()
}

fn textarea_11_view() -> AnyView {
    view! { <Textarea11 /> }.into_any()
}

fn textarea_12_view() -> AnyView {
    view! { <Textarea12 /> }.into_any()
}

fn textarea_13_view() -> AnyView {
    view! { <Textarea13 /> }.into_any()
}

fn textarea_14_view() -> AnyView {
    view! { <Textarea14 /> }.into_any()
}

fn textarea_15_view() -> AnyView {
    view! { <Textarea15 /> }.into_any()
}

fn textarea_16_view() -> AnyView {
    view! { <Textarea16 /> }.into_any()
}

fn textarea_17_view() -> AnyView {
    view! { <Textarea17 /> }.into_any()
}

fn textarea_18_view() -> AnyView {
    view! { <Textarea18 /> }.into_any()
}

fn textarea_19_view() -> AnyView {
    view! { <Textarea19 /> }.into_any()
}

fn textarea_20_view() -> AnyView {
    view! { <Textarea20 /> }.into_any()
}

fn timeline_01_view() -> AnyView {
    view! { <Timeline01 /> }.into_any()
}

fn timeline_02_view() -> AnyView {
    view! { <Timeline02 /> }.into_any()
}

fn timeline_03_view() -> AnyView {
    view! { <Timeline03 /> }.into_any()
}

fn timeline_04_view() -> AnyView {
    view! { <Timeline04 /> }.into_any()
}

fn timeline_05_view() -> AnyView {
    view! { <Timeline05 /> }.into_any()
}

fn timeline_06_view() -> AnyView {
    view! { <Timeline06 /> }.into_any()
}

fn timeline_07_view() -> AnyView {
    view! { <Timeline07 /> }.into_any()
}

fn timeline_08_view() -> AnyView {
    view! { <Timeline08 /> }.into_any()
}

fn timeline_09_view() -> AnyView {
    view! { <Timeline09 /> }.into_any()
}

fn timeline_10_view() -> AnyView {
    view! { <Timeline10 /> }.into_any()
}

fn timeline_11_view() -> AnyView {
    view! { <Timeline11 /> }.into_any()
}

fn timeline_12_view() -> AnyView {
    view! { <Timeline12 /> }.into_any()
}

fn tooltip_01_view() -> AnyView {
    view! { <Tooltip01 /> }.into_any()
}

fn tooltip_02_view() -> AnyView {
    view! { <Tooltip02 /> }.into_any()
}

fn tooltip_03_view() -> AnyView {
    view! { <Tooltip03 /> }.into_any()
}

fn tooltip_04_view() -> AnyView {
    view! { <Tooltip04 /> }.into_any()
}

fn tooltip_05_view() -> AnyView {
    view! { <Tooltip05 /> }.into_any()
}

fn tooltip_06_view() -> AnyView {
    view! { <Tooltip06 /> }.into_any()
}

fn tooltip_07_view() -> AnyView {
    view! { <Tooltip07 /> }.into_any()
}

fn tooltip_08_view() -> AnyView {
    view! { <Tooltip08 /> }.into_any()
}

fn tooltip_09_view() -> AnyView {
    view! { <Tooltip09 /> }.into_any()
}

fn tooltip_10_view() -> AnyView {
    view! { <Tooltip10 /> }.into_any()
}

fn tooltip_11_view() -> AnyView {
    view! { <Tooltip11 /> }.into_any()
}

fn tooltip_12_view() -> AnyView {
    view! { <Tooltip12 /> }.into_any()
}

fn tree_01_view() -> AnyView {
    view! { <Tree01 /> }.into_any()
}

fn tree_02_view() -> AnyView {
    view! { <Tree02 /> }.into_any()
}

fn tree_03_view() -> AnyView {
    view! { <Tree03 /> }.into_any()
}

fn tree_04_view() -> AnyView {
    view! { <Tree04 /> }.into_any()
}

fn tree_05_view() -> AnyView {
    view! { <Tree05 /> }.into_any()
}

fn tree_06_view() -> AnyView {
    view! { <Tree06 /> }.into_any()
}

fn tree_07_view() -> AnyView {
    view! { <Tree07 /> }.into_any()
}

fn tree_08_view() -> AnyView {
    view! { <Tree08 /> }.into_any()
}

fn tree_09_view() -> AnyView {
    view! { <Tree09 /> }.into_any()
}

fn tree_10_view() -> AnyView {
    view! { <Tree10 /> }.into_any()
}

fn tree_11_view() -> AnyView {
    view! { <Tree11 /> }.into_any()
}

fn tree_12_view() -> AnyView {
    view! { <Tree12 /> }.into_any()
}

fn tree_13_view() -> AnyView {
    view! { <Tree13 /> }.into_any()
}

fn tree_14_view() -> AnyView {
    view! { <Tree14 /> }.into_any()
}

fn tree_15_view() -> AnyView {
    view! { <Tree15 /> }.into_any()
}

fn voice_01_view() -> AnyView {
    view! { <Voice01 /> }.into_any()
}

fn voice_02_view() -> AnyView {
    view! { <Voice02 /> }.into_any()
}

fn voice_03_view() -> AnyView {
    view! { <Voice03 /> }.into_any()
}

fn voice_04_view() -> AnyView {
    view! { <Voice04 /> }.into_any()
}

fn voice_05_view() -> AnyView {
    view! { <Voice05 /> }.into_any()
}

fn ai_studio_01_view() -> AnyView {
    view! { <AiStudio01 /> }.into_any()
}

fn ai_studio_02_view() -> AnyView {
    view! { <AiStudio02 /> }.into_any()
}

fn ai_studio_03_view() -> AnyView {
    view! { <AiStudio03 /> }.into_any()
}

fn ai_studio_04_view() -> AnyView {
    view! { <AiStudio04 /> }.into_any()
}

fn ai_studio_05_view() -> AnyView {
    view! { <AiStudio05 /> }.into_any()
}

fn ai_studio_06_view() -> AnyView {
    view! { <AiStudio06 /> }.into_any()
}

fn ai_studio_07_view() -> AnyView {
    view! { <AiStudio07 /> }.into_any()
}

fn ai_studio_08_view() -> AnyView {
    view! { <AiStudio08 /> }.into_any()
}

fn ai_studio_09_view() -> AnyView {
    view! { <AiStudio09 /> }.into_any()
}

fn ai_studio_10_view() -> AnyView {
    view! { <AiStudio10 /> }.into_any()
}

fn ai_studio_11_view() -> AnyView {
    view! { <AiStudio11 /> }.into_any()
}

fn ai_studio_12_view() -> AnyView {
    view! { <AiStudio12 /> }.into_any()
}

fn ai_studio_13_view() -> AnyView {
    view! { <AiStudio13 /> }.into_any()
}

fn ai_studio_14_view() -> AnyView {
    view! { <AiStudio14 /> }.into_any()
}

fn ai_studio_15_view() -> AnyView {
    view! { <AiStudio15 /> }.into_any()
}

fn ai_studio_16_view() -> AnyView {
    view! { <AiStudio16 /> }.into_any()
}

fn ai_studio_17_view() -> AnyView {
    view! { <AiStudio17 /> }.into_any()
}

fn ai_studio_18_view() -> AnyView {
    view! { <AiStudio18 /> }.into_any()
}

fn assistant_01_view() -> AnyView {
    view! { <Assistant01 /> }.into_any()
}

fn assistant_02_view() -> AnyView {
    view! { <Assistant02 /> }.into_any()
}

fn assistant_03_view() -> AnyView {
    view! { <Assistant03 /> }.into_any()
}

fn assistant_04_view() -> AnyView {
    view! { <Assistant04 /> }.into_any()
}

fn assistant_05_view() -> AnyView {
    view! { <Assistant05 /> }.into_any()
}

fn assistant_06_view() -> AnyView {
    view! { <Assistant06 /> }.into_any()
}

fn assistant_07_view() -> AnyView {
    view! { <Assistant07 /> }.into_any()
}

fn assistant_08_view() -> AnyView {
    view! { <Assistant08 /> }.into_any()
}

fn assistant_09_view() -> AnyView {
    view! { <Assistant09 /> }.into_any()
}

fn assistant_10_view() -> AnyView {
    view! { <Assistant10 /> }.into_any()
}

fn assistant_11_view() -> AnyView {
    view! { <Assistant11 /> }.into_any()
}

fn assistant_12_view() -> AnyView {
    view! { <Assistant12 /> }.into_any()
}

fn audio_player_01_view() -> AnyView {
    view! { <AudioPlayer01 /> }.into_any()
}

fn audio_player_02_view() -> AnyView {
    view! { <AudioPlayer02 /> }.into_any()
}

fn audio_player_03_view() -> AnyView {
    view! { <AudioPlayer03 /> }.into_any()
}

fn audio_player_04_view() -> AnyView {
    view! { <AudioPlayer04 /> }.into_any()
}

fn audio_player_05_view() -> AnyView {
    view! { <AudioPlayer05 /> }.into_any()
}

fn audio_player_06_view() -> AnyView {
    view! { <AudioPlayer06 /> }.into_any()
}

fn audio_player_07_view() -> AnyView {
    view! { <AudioPlayer07 /> }.into_any()
}

fn audio_player_08_view() -> AnyView {
    view! { <AudioPlayer08 /> }.into_any()
}

fn audio_player_09_view() -> AnyView {
    view! { <AudioPlayer09 /> }.into_any()
}

fn audio_player_10_view() -> AnyView {
    view! { <AudioPlayer10 /> }.into_any()
}

fn audio_player_11_view() -> AnyView {
    view! { <AudioPlayer11 /> }.into_any()
}

fn audio_player_12_view() -> AnyView {
    view! { <AudioPlayer12 /> }.into_any()
}

fn auth_kit_01_view() -> AnyView {
    view! { <AuthKit01 /> }.into_any()
}

fn auth_kit_02_view() -> AnyView {
    view! { <AuthKit02 /> }.into_any()
}

fn auth_kit_03_view() -> AnyView {
    view! { <AuthKit03 /> }.into_any()
}

fn auth_kit_04_view() -> AnyView {
    view! { <AuthKit04 /> }.into_any()
}

fn auth_kit_05_view() -> AnyView {
    view! { <AuthKit05 /> }.into_any()
}

fn auth_kit_06_view() -> AnyView {
    view! { <AuthKit06 /> }.into_any()
}

fn auth_kit_07_view() -> AnyView {
    view! { <AuthKit07 /> }.into_any()
}

fn auth_kit_08_view() -> AnyView {
    view! { <AuthKit08 /> }.into_any()
}

fn auth_kit_09_view() -> AnyView {
    view! { <AuthKit09 /> }.into_any()
}

fn auth_kit_10_view() -> AnyView {
    view! { <AuthKit10 /> }.into_any()
}

fn auth_kit_11_view() -> AnyView {
    view! { <AuthKit11 /> }.into_any()
}

fn auth_kit_12_view() -> AnyView {
    view! { <AuthKit12 /> }.into_any()
}

fn auth_kit_13_view() -> AnyView {
    view! { <AuthKit13 /> }.into_any()
}

fn auth_kit_14_view() -> AnyView {
    view! { <AuthKit14 /> }.into_any()
}

fn auth_kit_15_view() -> AnyView {
    view! { <AuthKit15 /> }.into_any()
}

fn auth_kit_16_view() -> AnyView {
    view! { <AuthKit16 /> }.into_any()
}

fn auth_kit_17_view() -> AnyView {
    view! { <AuthKit17 /> }.into_any()
}

fn auth_kit_18_view() -> AnyView {
    view! { <AuthKit18 /> }.into_any()
}

fn auth_kit_19_view() -> AnyView {
    view! { <AuthKit19 /> }.into_any()
}

fn auth_kit_20_view() -> AnyView {
    view! { <AuthKit20 /> }.into_any()
}

fn auth_kit_21_view() -> AnyView {
    view! { <AuthKit21 /> }.into_any()
}

fn auth_kit_22_view() -> AnyView {
    view! { <AuthKit22 /> }.into_any()
}

fn auth_kit_23_view() -> AnyView {
    view! { <AuthKit23 /> }.into_any()
}

fn auth_kit_24_view() -> AnyView {
    view! { <AuthKit24 /> }.into_any()
}

fn auth_kit_25_view() -> AnyView {
    view! { <AuthKit25 /> }.into_any()
}

fn auth_kit_26_view() -> AnyView {
    view! { <AuthKit26 /> }.into_any()
}

fn auth_kit_27_view() -> AnyView {
    view! { <AuthKit27 /> }.into_any()
}

fn auth_kit_28_view() -> AnyView {
    view! { <AuthKit28 /> }.into_any()
}

fn auth_kit_29_view() -> AnyView {
    view! { <AuthKit29 /> }.into_any()
}

fn auth_kit_30_view() -> AnyView {
    view! { <AuthKit30 /> }.into_any()
}

fn auth_kit_31_view() -> AnyView {
    view! { <AuthKit31 /> }.into_any()
}

fn auth_kit_32_view() -> AnyView {
    view! { <AuthKit32 /> }.into_any()
}

fn auth_kit_33_view() -> AnyView {
    view! { <AuthKit33 /> }.into_any()
}

fn auth_kit_34_view() -> AnyView {
    view! { <AuthKit34 /> }.into_any()
}

fn auth_kit_35_view() -> AnyView {
    view! { <AuthKit35 /> }.into_any()
}

fn auth_kit_36_view() -> AnyView {
    view! { <AuthKit36 /> }.into_any()
}

fn auth_kit_37_view() -> AnyView {
    view! { <AuthKit37 /> }.into_any()
}

fn auth_kit_38_view() -> AnyView {
    view! { <AuthKit38 /> }.into_any()
}

fn auth_kit_39_view() -> AnyView {
    view! { <AuthKit39 /> }.into_any()
}

fn auth_kit_40_view() -> AnyView {
    view! { <AuthKit40 /> }.into_any()
}

fn auth_kit_41_view() -> AnyView {
    view! { <AuthKit41 /> }.into_any()
}

fn auth_kit_42_view() -> AnyView {
    view! { <AuthKit42 /> }.into_any()
}

fn auth_kit_43_view() -> AnyView {
    view! { <AuthKit43 /> }.into_any()
}

fn auth_kit_44_view() -> AnyView {
    view! { <AuthKit44 /> }.into_any()
}

fn auth_kit_45_view() -> AnyView {
    view! { <AuthKit45 /> }.into_any()
}

fn auth_kit_46_view() -> AnyView {
    view! { <AuthKit46 /> }.into_any()
}

fn auth_kit_47_view() -> AnyView {
    view! { <AuthKit47 /> }.into_any()
}

fn auth_kit_48_view() -> AnyView {
    view! { <AuthKit48 /> }.into_any()
}

fn avatar_generator_01_view() -> AnyView {
    view! { <AvatarGenerator01 /> }.into_any()
}

fn avatar_generator_02_view() -> AnyView {
    view! { <AvatarGenerator02 /> }.into_any()
}

fn avatar_generator_03_view() -> AnyView {
    view! { <AvatarGenerator03 /> }.into_any()
}

fn avatar_generator_04_view() -> AnyView {
    view! { <AvatarGenerator04 /> }.into_any()
}

fn avatar_generator_05_view() -> AnyView {
    view! { <AvatarGenerator05 /> }.into_any()
}

fn avatar_generator_06_view() -> AnyView {
    view! { <AvatarGenerator06 /> }.into_any()
}

fn carousel_01_view() -> AnyView {
    view! { <Carousel01 /> }.into_any()
}

fn carousel_02_view() -> AnyView {
    view! { <Carousel02 /> }.into_any()
}

fn carousel_03_view() -> AnyView {
    view! { <Carousel03 /> }.into_any()
}

fn carousel_04_view() -> AnyView {
    view! { <Carousel04 /> }.into_any()
}

fn cascader_01_view() -> AnyView {
    view! { <Cascader01 /> }.into_any()
}

fn cascader_02_view() -> AnyView {
    view! { <Cascader02 /> }.into_any()
}

fn cascader_03_view() -> AnyView {
    view! { <Cascader03 /> }.into_any()
}

fn cascader_04_view() -> AnyView {
    view! { <Cascader04 /> }.into_any()
}

fn color_picker_01_view() -> AnyView {
    view! { <ColorPicker01 /> }.into_any()
}

fn color_picker_02_view() -> AnyView {
    view! { <ColorPicker02 /> }.into_any()
}

fn color_picker_03_view() -> AnyView {
    view! { <ColorPicker03 /> }.into_any()
}

fn color_picker_04_view() -> AnyView {
    view! { <ColorPicker04 /> }.into_any()
}

fn color_picker_05_view() -> AnyView {
    view! { <ColorPicker05 /> }.into_any()
}

fn color_picker_06_view() -> AnyView {
    view! { <ColorPicker06 /> }.into_any()
}

fn color_picker_07_view() -> AnyView {
    view! { <ColorPicker07 /> }.into_any()
}

fn color_picker_08_view() -> AnyView {
    view! { <ColorPicker08 /> }.into_any()
}

fn command_palette_01_view() -> AnyView {
    view! { <CommandPalette01 /> }.into_any()
}

fn command_palette_02_view() -> AnyView {
    view! { <CommandPalette02 /> }.into_any()
}

fn command_palette_03_view() -> AnyView {
    view! { <CommandPalette03 /> }.into_any()
}

fn command_palette_04_view() -> AnyView {
    view! { <CommandPalette04 /> }.into_any()
}

fn command_palette_05_view() -> AnyView {
    view! { <CommandPalette05 /> }.into_any()
}

fn command_palette_06_view() -> AnyView {
    view! { <CommandPalette06 /> }.into_any()
}

fn context_menu_01_view() -> AnyView {
    view! { <ContextMenu01 /> }.into_any()
}

fn context_menu_02_view() -> AnyView {
    view! { <ContextMenu02 /> }.into_any()
}

fn context_menu_03_view() -> AnyView {
    view! { <ContextMenu03 /> }.into_any()
}

fn context_menu_04_view() -> AnyView {
    view! { <ContextMenu04 /> }.into_any()
}

fn crypto_01_view() -> AnyView {
    view! { <Crypto01 /> }.into_any()
}

fn crypto_02_view() -> AnyView {
    view! { <Crypto02 /> }.into_any()
}

fn crypto_03_view() -> AnyView {
    view! { <Crypto03 /> }.into_any()
}

fn crypto_04_view() -> AnyView {
    view! { <Crypto04 /> }.into_any()
}

fn crypto_05_view() -> AnyView {
    view! { <Crypto05 /> }.into_any()
}

fn crypto_06_view() -> AnyView {
    view! { <Crypto06 /> }.into_any()
}

fn crypto_07_view() -> AnyView {
    view! { <Crypto07 /> }.into_any()
}

fn crypto_08_view() -> AnyView {
    view! { <Crypto08 /> }.into_any()
}

fn crypto_09_view() -> AnyView {
    view! { <Crypto09 /> }.into_any()
}

fn crypto_10_view() -> AnyView {
    view! { <Crypto10 /> }.into_any()
}

fn crypto_11_view() -> AnyView {
    view! { <Crypto11 /> }.into_any()
}

fn crypto_12_view() -> AnyView {
    view! { <Crypto12 /> }.into_any()
}

fn crypto_13_view() -> AnyView {
    view! { <Crypto13 /> }.into_any()
}

fn crypto_14_view() -> AnyView {
    view! { <Crypto14 /> }.into_any()
}

fn crypto_15_view() -> AnyView {
    view! { <Crypto15 /> }.into_any()
}

fn crypto_16_view() -> AnyView {
    view! { <Crypto16 /> }.into_any()
}

fn crypto_17_view() -> AnyView {
    view! { <Crypto17 /> }.into_any()
}

fn crypto_18_view() -> AnyView {
    view! { <Crypto18 /> }.into_any()
}

fn crypto_19_view() -> AnyView {
    view! { <Crypto19 /> }.into_any()
}

fn crypto_20_view() -> AnyView {
    view! { <Crypto20 /> }.into_any()
}

fn data_grid_01_view() -> AnyView {
    view! { <DataGrid01 /> }.into_any()
}

fn data_grid_02_view() -> AnyView {
    view! { <DataGrid02 /> }.into_any()
}

fn data_grid_03_view() -> AnyView {
    view! { <DataGrid03 /> }.into_any()
}

fn data_grid_04_view() -> AnyView {
    view! { <DataGrid04 /> }.into_any()
}

fn data_grid_05_view() -> AnyView {
    view! { <DataGrid05 /> }.into_any()
}

fn data_grid_06_view() -> AnyView {
    view! { <DataGrid06 /> }.into_any()
}

fn data_grid_07_view() -> AnyView {
    view! { <DataGrid07 /> }.into_any()
}

fn data_grid_08_view() -> AnyView {
    view! { <DataGrid08 /> }.into_any()
}

fn diff_viewer_01_view() -> AnyView {
    view! { <DiffViewer01 /> }.into_any()
}

fn diff_viewer_02_view() -> AnyView {
    view! { <DiffViewer02 /> }.into_any()
}

fn diff_viewer_03_view() -> AnyView {
    view! { <DiffViewer03 /> }.into_any()
}

fn diff_viewer_04_view() -> AnyView {
    view! { <DiffViewer04 /> }.into_any()
}

fn dock_01_view() -> AnyView {
    view! { <Dock01 /> }.into_any()
}

fn dock_02_view() -> AnyView {
    view! { <Dock02 /> }.into_any()
}

fn dock_03_view() -> AnyView {
    view! { <Dock03 /> }.into_any()
}

fn dock_04_view() -> AnyView {
    view! { <Dock04 /> }.into_any()
}

fn drawer_01_view() -> AnyView {
    view! { <Drawer01 /> }.into_any()
}

fn drawer_02_view() -> AnyView {
    view! { <Drawer02 /> }.into_any()
}

fn drawer_03_view() -> AnyView {
    view! { <Drawer03 /> }.into_any()
}

fn drawer_04_view() -> AnyView {
    view! { <Drawer04 /> }.into_any()
}

fn editor_01_view() -> AnyView {
    view! { <Editor01 /> }.into_any()
}

fn editor_02_view() -> AnyView {
    view! { <Editor02 /> }.into_any()
}

fn editor_03_view() -> AnyView {
    view! { <Editor03 /> }.into_any()
}

fn editor_04_view() -> AnyView {
    view! { <Editor04 /> }.into_any()
}

fn editor_05_view() -> AnyView {
    view! { <Editor05 /> }.into_any()
}

fn editor_06_view() -> AnyView {
    view! { <Editor06 /> }.into_any()
}

fn editor_07_view() -> AnyView {
    view! { <Editor07 /> }.into_any()
}

fn editor_08_view() -> AnyView {
    view! { <Editor08 /> }.into_any()
}

fn emoji_picker_01_view() -> AnyView {
    view! { <EmojiPicker01 /> }.into_any()
}

fn emoji_picker_02_view() -> AnyView {
    view! { <EmojiPicker02 /> }.into_any()
}

fn emoji_picker_03_view() -> AnyView {
    view! { <EmojiPicker03 /> }.into_any()
}

fn emoji_picker_04_view() -> AnyView {
    view! { <EmojiPicker04 /> }.into_any()
}

fn gantt_01_view() -> AnyView {
    view! { <Gantt01 /> }.into_any()
}

fn gantt_02_view() -> AnyView {
    view! { <Gantt02 /> }.into_any()
}

fn gantt_03_view() -> AnyView {
    view! { <Gantt03 /> }.into_any()
}

fn gantt_04_view() -> AnyView {
    view! { <Gantt04 /> }.into_any()
}

fn kanban_01_view() -> AnyView {
    view! { <Kanban01 /> }.into_any()
}

fn kanban_02_view() -> AnyView {
    view! { <Kanban02 /> }.into_any()
}

fn kanban_03_view() -> AnyView {
    view! { <Kanban03 /> }.into_any()
}

fn kanban_04_view() -> AnyView {
    view! { <Kanban04 /> }.into_any()
}

fn kanban_05_view() -> AnyView {
    view! { <Kanban05 /> }.into_any()
}

fn kanban_06_view() -> AnyView {
    view! { <Kanban06 /> }.into_any()
}

fn kanban_07_view() -> AnyView {
    view! { <Kanban07 /> }.into_any()
}

fn kanban_08_view() -> AnyView {
    view! { <Kanban08 /> }.into_any()
}

fn menubar_01_view() -> AnyView {
    view! { <Menubar01 /> }.into_any()
}

fn menubar_02_view() -> AnyView {
    view! { <Menubar02 /> }.into_any()
}

fn menubar_03_view() -> AnyView {
    view! { <Menubar03 /> }.into_any()
}

fn menubar_04_view() -> AnyView {
    view! { <Menubar04 /> }.into_any()
}

fn notes_01_view() -> AnyView {
    view! { <Notes01 /> }.into_any()
}

fn notes_02_view() -> AnyView {
    view! { <Notes02 /> }.into_any()
}

fn notes_03_view() -> AnyView {
    view! { <Notes03 /> }.into_any()
}

fn notes_04_view() -> AnyView {
    view! { <Notes04 /> }.into_any()
}

fn notes_05_view() -> AnyView {
    view! { <Notes05 /> }.into_any()
}

fn notes_06_view() -> AnyView {
    view! { <Notes06 /> }.into_any()
}

fn notes_07_view() -> AnyView {
    view! { <Notes07 /> }.into_any()
}

fn notes_08_view() -> AnyView {
    view! { <Notes08 /> }.into_any()
}

fn notes_09_view() -> AnyView {
    view! { <Notes09 /> }.into_any()
}

fn notes_10_view() -> AnyView {
    view! { <Notes10 /> }.into_any()
}

fn number_field_01_view() -> AnyView {
    view! { <NumberField01 /> }.into_any()
}

fn number_field_02_view() -> AnyView {
    view! { <NumberField02 /> }.into_any()
}

fn number_field_03_view() -> AnyView {
    view! { <NumberField03 /> }.into_any()
}

fn number_field_04_view() -> AnyView {
    view! { <NumberField04 /> }.into_any()
}

fn payment_01_view() -> AnyView {
    view! { <Payment01 /> }.into_any()
}

fn payment_02_view() -> AnyView {
    view! { <Payment02 /> }.into_any()
}

fn payment_03_view() -> AnyView {
    view! { <Payment03 /> }.into_any()
}

fn payment_04_view() -> AnyView {
    view! { <Payment04 /> }.into_any()
}

fn payment_05_view() -> AnyView {
    view! { <Payment05 /> }.into_any()
}

fn payment_06_view() -> AnyView {
    view! { <Payment06 /> }.into_any()
}

fn payment_07_view() -> AnyView {
    view! { <Payment07 /> }.into_any()
}

fn payment_08_view() -> AnyView {
    view! { <Payment08 /> }.into_any()
}

fn payment_09_view() -> AnyView {
    view! { <Payment09 /> }.into_any()
}

fn payment_10_view() -> AnyView {
    view! { <Payment10 /> }.into_any()
}

fn phone_input_01_view() -> AnyView {
    view! { <PhoneInput01 /> }.into_any()
}

fn phone_input_02_view() -> AnyView {
    view! { <PhoneInput02 /> }.into_any()
}

fn phone_input_03_view() -> AnyView {
    view! { <PhoneInput03 /> }.into_any()
}

fn phone_input_04_view() -> AnyView {
    view! { <PhoneInput04 /> }.into_any()
}

fn query_builder_01_view() -> AnyView {
    view! { <QueryBuilder01 /> }.into_any()
}

fn query_builder_02_view() -> AnyView {
    view! { <QueryBuilder02 /> }.into_any()
}

fn query_builder_03_view() -> AnyView {
    view! { <QueryBuilder03 /> }.into_any()
}

fn query_builder_04_view() -> AnyView {
    view! { <QueryBuilder04 /> }.into_any()
}

fn questionnaire_01_view() -> AnyView {
    view! { <Questionnaire01 /> }.into_any()
}

fn questionnaire_02_view() -> AnyView {
    view! { <Questionnaire02 /> }.into_any()
}

fn questionnaire_03_view() -> AnyView {
    view! { <Questionnaire03 /> }.into_any()
}

fn questionnaire_04_view() -> AnyView {
    view! { <Questionnaire04 /> }.into_any()
}

fn questionnaire_05_view() -> AnyView {
    view! { <Questionnaire05 /> }.into_any()
}

fn questionnaire_06_view() -> AnyView {
    view! { <Questionnaire06 /> }.into_any()
}

fn rating_01_view() -> AnyView {
    view! { <Rating01 /> }.into_any()
}

fn rating_02_view() -> AnyView {
    view! { <Rating02 /> }.into_any()
}

fn rating_03_view() -> AnyView {
    view! { <Rating03 /> }.into_any()
}

fn rating_04_view() -> AnyView {
    view! { <Rating04 /> }.into_any()
}

fn resizable_01_view() -> AnyView {
    view! { <Resizable01 /> }.into_any()
}

fn resizable_02_view() -> AnyView {
    view! { <Resizable02 /> }.into_any()
}

fn resizable_03_view() -> AnyView {
    view! { <Resizable03 /> }.into_any()
}

fn resizable_04_view() -> AnyView {
    view! { <Resizable04 /> }.into_any()
}

fn scrollspy_01_view() -> AnyView {
    view! { <Scrollspy01 /> }.into_any()
}

fn scrollspy_02_view() -> AnyView {
    view! { <Scrollspy02 /> }.into_any()
}

fn scrollspy_03_view() -> AnyView {
    view! { <Scrollspy03 /> }.into_any()
}

fn scrollspy_04_view() -> AnyView {
    view! { <Scrollspy04 /> }.into_any()
}

fn sidebar_01_view() -> AnyView {
    view! { <Sidebar01 /> }.into_any()
}

fn sidebar_02_view() -> AnyView {
    view! { <Sidebar02 /> }.into_any()
}

fn sidebar_03_view() -> AnyView {
    view! { <Sidebar03 /> }.into_any()
}

fn sidebar_04_view() -> AnyView {
    view! { <Sidebar04 /> }.into_any()
}

fn sidebar_05_view() -> AnyView {
    view! { <Sidebar05 /> }.into_any()
}

fn sidebar_06_view() -> AnyView {
    view! { <Sidebar06 /> }.into_any()
}

fn sidebar_07_view() -> AnyView {
    view! { <Sidebar07 /> }.into_any()
}

fn sidebar_08_view() -> AnyView {
    view! { <Sidebar08 /> }.into_any()
}

fn sidebar_09_view() -> AnyView {
    view! { <Sidebar09 /> }.into_any()
}

fn sidebar_10_view() -> AnyView {
    view! { <Sidebar10 /> }.into_any()
}

fn sidebar_11_view() -> AnyView {
    view! { <Sidebar11 /> }.into_any()
}

fn sidebar_12_view() -> AnyView {
    view! { <Sidebar12 /> }.into_any()
}

fn sidebar_13_view() -> AnyView {
    view! { <Sidebar13 /> }.into_any()
}

fn sidebar_14_view() -> AnyView {
    view! { <Sidebar14 /> }.into_any()
}

fn sidebar_15_view() -> AnyView {
    view! { <Sidebar15 /> }.into_any()
}

fn sidebar_16_view() -> AnyView {
    view! { <Sidebar16 /> }.into_any()
}

fn signature_01_view() -> AnyView {
    view! { <Signature01 /> }.into_any()
}

fn signature_02_view() -> AnyView {
    view! { <Signature02 /> }.into_any()
}

fn signature_03_view() -> AnyView {
    view! { <Signature03 /> }.into_any()
}

fn signature_04_view() -> AnyView {
    view! { <Signature04 /> }.into_any()
}

fn sortable_01_view() -> AnyView {
    view! { <Sortable01 /> }.into_any()
}

fn sortable_02_view() -> AnyView {
    view! { <Sortable02 /> }.into_any()
}

fn sortable_03_view() -> AnyView {
    view! { <Sortable03 /> }.into_any()
}

fn sortable_04_view() -> AnyView {
    view! { <Sortable04 /> }.into_any()
}

fn tags_input_01_view() -> AnyView {
    view! { <TagsInput01 /> }.into_any()
}

fn tags_input_02_view() -> AnyView {
    view! { <TagsInput02 /> }.into_any()
}

fn tags_input_03_view() -> AnyView {
    view! { <TagsInput03 /> }.into_any()
}

fn tags_input_04_view() -> AnyView {
    view! { <TagsInput04 /> }.into_any()
}

fn time_picker_01_view() -> AnyView {
    view! { <TimePicker01 /> }.into_any()
}

fn time_picker_02_view() -> AnyView {
    view! { <TimePicker02 /> }.into_any()
}

fn time_picker_03_view() -> AnyView {
    view! { <TimePicker03 /> }.into_any()
}

fn time_picker_04_view() -> AnyView {
    view! { <TimePicker04 /> }.into_any()
}

fn tour_01_view() -> AnyView {
    view! { <Tour01 /> }.into_any()
}

fn tour_02_view() -> AnyView {
    view! { <Tour02 /> }.into_any()
}

fn tour_03_view() -> AnyView {
    view! { <Tour03 /> }.into_any()
}

fn tour_04_view() -> AnyView {
    view! { <Tour04 /> }.into_any()
}

fn trace_01_view() -> AnyView {
    view! { <Trace01 /> }.into_any()
}

fn trace_02_view() -> AnyView {
    view! { <Trace02 /> }.into_any()
}

fn trace_03_view() -> AnyView {
    view! { <Trace03 /> }.into_any()
}

fn trace_04_view() -> AnyView {
    view! { <Trace04 /> }.into_any()
}

fn trace_05_view() -> AnyView {
    view! { <Trace05 /> }.into_any()
}

fn trace_06_view() -> AnyView {
    view! { <Trace06 /> }.into_any()
}

fn trading_01_view() -> AnyView {
    view! { <Trading01 /> }.into_any()
}

fn trading_02_view() -> AnyView {
    view! { <Trading02 /> }.into_any()
}

fn trading_03_view() -> AnyView {
    view! { <Trading03 /> }.into_any()
}

fn trading_04_view() -> AnyView {
    view! { <Trading04 /> }.into_any()
}

fn trading_05_view() -> AnyView {
    view! { <Trading05 /> }.into_any()
}

fn trading_06_view() -> AnyView {
    view! { <Trading06 /> }.into_any()
}

fn trading_07_view() -> AnyView {
    view! { <Trading07 /> }.into_any()
}

fn trading_08_view() -> AnyView {
    view! { <Trading08 /> }.into_any()
}

fn trading_09_view() -> AnyView {
    view! { <Trading09 /> }.into_any()
}

fn trading_10_view() -> AnyView {
    view! { <Trading10 /> }.into_any()
}

fn trading_11_view() -> AnyView {
    view! { <Trading11 /> }.into_any()
}

fn trading_12_view() -> AnyView {
    view! { <Trading12 /> }.into_any()
}

fn trading_13_view() -> AnyView {
    view! { <Trading13 /> }.into_any()
}

fn trading_14_view() -> AnyView {
    view! { <Trading14 /> }.into_any()
}

fn trading_15_view() -> AnyView {
    view! { <Trading15 /> }.into_any()
}

fn trading_16_view() -> AnyView {
    view! { <Trading16 /> }.into_any()
}

fn trading_17_view() -> AnyView {
    view! { <Trading17 /> }.into_any()
}

fn trading_18_view() -> AnyView {
    view! { <Trading18 /> }.into_any()
}

fn trading_19_view() -> AnyView {
    view! { <Trading19 /> }.into_any()
}

fn trading_20_view() -> AnyView {
    view! { <Trading20 /> }.into_any()
}

fn trading_21_view() -> AnyView {
    view! { <Trading21 /> }.into_any()
}

fn trading_22_view() -> AnyView {
    view! { <Trading22 /> }.into_any()
}

fn user_menu_01_view() -> AnyView {
    view! { <UserMenu01 /> }.into_any()
}

fn user_menu_02_view() -> AnyView {
    view! { <UserMenu02 /> }.into_any()
}

fn user_menu_03_view() -> AnyView {
    view! { <UserMenu03 /> }.into_any()
}

fn user_menu_04_view() -> AnyView {
    view! { <UserMenu04 /> }.into_any()
}

fn user_menu_05_view() -> AnyView {
    view! { <UserMenu05 /> }.into_any()
}

fn user_menu_06_view() -> AnyView {
    view! { <UserMenu06 /> }.into_any()
}

fn user_menu_07_view() -> AnyView {
    view! { <UserMenu07 /> }.into_any()
}

fn user_menu_08_view() -> AnyView {
    view! { <UserMenu08 /> }.into_any()
}

fn user_menu_09_view() -> AnyView {
    view! { <UserMenu09 /> }.into_any()
}

fn user_menu_10_view() -> AnyView {
    view! { <UserMenu10 /> }.into_any()
}

fn user_menu_11_view() -> AnyView {
    view! { <UserMenu11 /> }.into_any()
}

fn user_menu_12_view() -> AnyView {
    view! { <UserMenu12 /> }.into_any()
}

fn video_player_01_view() -> AnyView {
    view! { <VideoPlayer01 /> }.into_any()
}

fn video_player_02_view() -> AnyView {
    view! { <VideoPlayer02 /> }.into_any()
}

fn video_player_03_view() -> AnyView {
    view! { <VideoPlayer03 /> }.into_any()
}

fn video_player_04_view() -> AnyView {
    view! { <VideoPlayer04 /> }.into_any()
}

fn video_player_05_view() -> AnyView {
    view! { <VideoPlayer05 /> }.into_any()
}

fn video_player_06_view() -> AnyView {
    view! { <VideoPlayer06 /> }.into_any()
}

fn video_player_07_view() -> AnyView {
    view! { <VideoPlayer07 /> }.into_any()
}

fn video_player_08_view() -> AnyView {
    view! { <VideoPlayer08 /> }.into_any()
}

fn video_player_09_view() -> AnyView {
    view! { <VideoPlayer09 /> }.into_any()
}

fn video_player_10_view() -> AnyView {
    view! { <VideoPlayer10 /> }.into_any()
}

fn workspace_switcher_01_view() -> AnyView {
    view! { <WorkspaceSwitcher01 /> }.into_any()
}

fn workspace_switcher_02_view() -> AnyView {
    view! { <WorkspaceSwitcher02 /> }.into_any()
}

fn workspace_switcher_03_view() -> AnyView {
    view! { <WorkspaceSwitcher03 /> }.into_any()
}

fn workspace_switcher_04_view() -> AnyView {
    view! { <WorkspaceSwitcher04 /> }.into_any()
}

fn workspace_switcher_05_view() -> AnyView {
    view! { <WorkspaceSwitcher05 /> }.into_any()
}

fn workspace_switcher_06_view() -> AnyView {
    view! { <WorkspaceSwitcher06 /> }.into_any()
}

fn workspace_switcher_07_view() -> AnyView {
    view! { <WorkspaceSwitcher07 /> }.into_any()
}

fn workspace_switcher_08_view() -> AnyView {
    view! { <WorkspaceSwitcher08 /> }.into_any()
}

fn accordion_01() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-01")))
}

fn accordion_02() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-02")))
}

fn accordion_03() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-03")))
}

fn accordion_04() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-04")))
}

fn accordion_05() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-05")))
}

fn accordion_06() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-06")))
}

fn accordion_07() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-07")))
}

fn accordion_08() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-08")))
}

fn accordion_09() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-09")))
}

fn accordion_10() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-10")))
}

fn accordion_11() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-11")))
}

fn accordion_12() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-12")))
}

fn accordion_13() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-13")))
}

fn accordion_14() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-14")))
}

fn accordion_15() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-15")))
}

fn accordion_16() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-16")))
}

fn accordion_17() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-17")))
}

fn accordion_18() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-18")))
}

fn accordion_19() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-19")))
}

fn accordion_20() -> AnyView {
    lazy_demo(|| Box::pin(accordion_part("accordion-20")))
}

#[wasm_split(accordion, fallible)]
fn accordion_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "accordion-01" => accordion_01_view,
        "accordion-02" => accordion_02_view,
        "accordion-03" => accordion_03_view,
        "accordion-04" => accordion_04_view,
        "accordion-05" => accordion_05_view,
        "accordion-06" => accordion_06_view,
        "accordion-07" => accordion_07_view,
        "accordion-08" => accordion_08_view,
        "accordion-09" => accordion_09_view,
        "accordion-10" => accordion_10_view,
        "accordion-11" => accordion_11_view,
        "accordion-12" => accordion_12_view,
        "accordion-13" => accordion_13_view,
        "accordion-14" => accordion_14_view,
        "accordion-15" => accordion_15_view,
        "accordion-16" => accordion_16_view,
        "accordion-17" => accordion_17_view,
        "accordion-18" => accordion_18_view,
        "accordion-19" => accordion_19_view,
        "accordion-20" => accordion_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn activity_01() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-01")))
}

fn activity_02() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-02")))
}

fn activity_03() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-03")))
}

fn activity_04() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-04")))
}

fn activity_05() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-05")))
}

fn activity_06() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-06")))
}

fn activity_07() -> AnyView {
    lazy_demo(|| Box::pin(activity_part("activity-07")))
}

#[wasm_split(activity, fallible)]
fn activity_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "activity-01" => activity_01_view,
        "activity-02" => activity_02_view,
        "activity-03" => activity_03_view,
        "activity-04" => activity_04_view,
        "activity-05" => activity_05_view,
        "activity-06" => activity_06_view,
        "activity-07" => activity_07_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn agent_01() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-01")))
}

fn agent_02() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-02")))
}

fn agent_03() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-03")))
}

fn agent_04() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-04")))
}

fn agent_05() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-05")))
}

fn agent_06() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-06")))
}

fn agent_07() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-07")))
}

fn agent_08() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-08")))
}

fn agent_09() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-09")))
}

fn agent_10() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-10")))
}

fn agent_11() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-11")))
}

fn agent_12() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-12")))
}

fn agent_13() -> AnyView {
    lazy_demo(|| Box::pin(agent_part("agent-13")))
}

#[wasm_split(agent, fallible)]
fn agent_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "agent-01" => agent_01_view,
        "agent-02" => agent_02_view,
        "agent-03" => agent_03_view,
        "agent-04" => agent_04_view,
        "agent-05" => agent_05_view,
        "agent-06" => agent_06_view,
        "agent-07" => agent_07_view,
        "agent-08" => agent_08_view,
        "agent-09" => agent_09_view,
        "agent-10" => agent_10_view,
        "agent-11" => agent_11_view,
        "agent-12" => agent_12_view,
        "agent-13" => agent_13_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn alert_01() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-01")))
}

fn alert_02() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-02")))
}

fn alert_03() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-03")))
}

fn alert_04() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-04")))
}

fn alert_05() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-05")))
}

fn alert_06() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-06")))
}

fn alert_07() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-07")))
}

fn alert_08() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-08")))
}

fn alert_09() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-09")))
}

fn alert_10() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-10")))
}

fn alert_11() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-11")))
}

fn alert_12() -> AnyView {
    lazy_demo(|| Box::pin(alert_part("alert-12")))
}

#[wasm_split(alert, fallible)]
fn alert_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "alert-01" => alert_01_view,
        "alert-02" => alert_02_view,
        "alert-03" => alert_03_view,
        "alert-04" => alert_04_view,
        "alert-05" => alert_05_view,
        "alert-06" => alert_06_view,
        "alert-07" => alert_07_view,
        "alert-08" => alert_08_view,
        "alert-09" => alert_09_view,
        "alert-10" => alert_10_view,
        "alert-11" => alert_11_view,
        "alert-12" => alert_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn answer_01() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-01")))
}

fn answer_02() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-02")))
}

fn answer_03() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-03")))
}

fn answer_04() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-04")))
}

fn answer_05() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-05")))
}

fn answer_06() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-06")))
}

fn answer_07() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-07")))
}

fn answer_08() -> AnyView {
    lazy_demo(|| Box::pin(answer_part("answer-08")))
}

#[wasm_split(answer, fallible)]
fn answer_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "answer-01" => answer_01_view,
        "answer-02" => answer_02_view,
        "answer-03" => answer_03_view,
        "answer-04" => answer_04_view,
        "answer-05" => answer_05_view,
        "answer-06" => answer_06_view,
        "answer-07" => answer_07_view,
        "answer-08" => answer_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn aside_01() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-01")))
}

fn aside_02() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-02")))
}

fn aside_03() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-03")))
}

fn aside_04() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-04")))
}

fn aside_05() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-05")))
}

fn aside_06() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-06")))
}

fn aside_07() -> AnyView {
    lazy_demo(|| Box::pin(aside_part("aside-07")))
}

#[wasm_split(aside, fallible)]
fn aside_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "aside-01" => aside_01_view,
        "aside-02" => aside_02_view,
        "aside-03" => aside_03_view,
        "aside-04" => aside_04_view,
        "aside-05" => aside_05_view,
        "aside-06" => aside_06_view,
        "aside-07" => aside_07_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn avatar_01() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-01")))
}

fn avatar_02() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-02")))
}

fn avatar_03() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-03")))
}

fn avatar_04() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-04")))
}

fn avatar_05() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-05")))
}

fn avatar_06() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-06")))
}

fn avatar_07() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-07")))
}

fn avatar_08() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-08")))
}

fn avatar_09() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-09")))
}

fn avatar_10() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-10")))
}

fn avatar_11() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-11")))
}

fn avatar_12() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-12")))
}

fn avatar_13() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-13")))
}

fn avatar_14() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-14")))
}

fn avatar_15() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-15")))
}

fn avatar_16() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-16")))
}

fn avatar_17() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-17")))
}

fn avatar_18() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-18")))
}

fn avatar_19() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-19")))
}

fn avatar_20() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-20")))
}

fn avatar_21() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-21")))
}

fn avatar_22() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-22")))
}

fn avatar_23() -> AnyView {
    lazy_demo(|| Box::pin(avatar_part("avatar-23")))
}

#[wasm_split(avatar, fallible)]
fn avatar_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "avatar-01" => avatar_01_view,
        "avatar-02" => avatar_02_view,
        "avatar-03" => avatar_03_view,
        "avatar-04" => avatar_04_view,
        "avatar-05" => avatar_05_view,
        "avatar-06" => avatar_06_view,
        "avatar-07" => avatar_07_view,
        "avatar-08" => avatar_08_view,
        "avatar-09" => avatar_09_view,
        "avatar-10" => avatar_10_view,
        "avatar-11" => avatar_11_view,
        "avatar-12" => avatar_12_view,
        "avatar-13" => avatar_13_view,
        "avatar-14" => avatar_14_view,
        "avatar-15" => avatar_15_view,
        "avatar-16" => avatar_16_view,
        "avatar-17" => avatar_17_view,
        "avatar-18" => avatar_18_view,
        "avatar-19" => avatar_19_view,
        "avatar-20" => avatar_20_view,
        "avatar-21" => avatar_21_view,
        "avatar-22" => avatar_22_view,
        "avatar-23" => avatar_23_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn background_01() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-01")))
}

fn background_02() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-02")))
}

fn background_03() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-03")))
}

fn background_04() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-04")))
}

fn background_05() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-05")))
}

fn background_06() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-06")))
}

fn background_07() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-07")))
}

fn background_08() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-08")))
}

fn background_09() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-09")))
}

fn background_10() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-10")))
}

fn background_11() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-11")))
}

fn background_12() -> AnyView {
    lazy_demo(|| Box::pin(background_part("background-12")))
}

#[wasm_split(background, fallible)]
fn background_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "background-01" => background_01_view,
        "background-02" => background_02_view,
        "background-03" => background_03_view,
        "background-04" => background_04_view,
        "background-05" => background_05_view,
        "background-06" => background_06_view,
        "background-07" => background_07_view,
        "background-08" => background_08_view,
        "background-09" => background_09_view,
        "background-10" => background_10_view,
        "background-11" => background_11_view,
        "background-12" => background_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn badge_01() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-01")))
}

fn badge_02() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-02")))
}

fn badge_03() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-03")))
}

fn badge_04() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-04")))
}

fn badge_05() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-05")))
}

fn badge_06() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-06")))
}

fn badge_07() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-07")))
}

fn badge_08() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-08")))
}

fn badge_09() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-09")))
}

fn badge_10() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-10")))
}

fn badge_11() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-11")))
}

fn badge_12() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-12")))
}

fn badge_13() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-13")))
}

fn badge_14() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-14")))
}

fn badge_15() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-15")))
}

fn badge_16() -> AnyView {
    lazy_demo(|| Box::pin(badge_part("badge-16")))
}

#[wasm_split(badge, fallible)]
fn badge_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "badge-01" => badge_01_view,
        "badge-02" => badge_02_view,
        "badge-03" => badge_03_view,
        "badge-04" => badge_04_view,
        "badge-05" => badge_05_view,
        "badge-06" => badge_06_view,
        "badge-07" => badge_07_view,
        "badge-08" => badge_08_view,
        "badge-09" => badge_09_view,
        "badge-10" => badge_10_view,
        "badge-11" => badge_11_view,
        "badge-12" => badge_12_view,
        "badge-13" => badge_13_view,
        "badge-14" => badge_14_view,
        "badge-15" => badge_15_view,
        "badge-16" => badge_16_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn banner_01() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-01")))
}

fn banner_02() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-02")))
}

fn banner_03() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-03")))
}

fn banner_04() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-04")))
}

fn banner_05() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-05")))
}

fn banner_06() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-06")))
}

fn banner_07() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-07")))
}

fn banner_08() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-08")))
}

fn banner_09() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-09")))
}

fn banner_10() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-10")))
}

fn banner_11() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-11")))
}

fn banner_12() -> AnyView {
    lazy_demo(|| Box::pin(banner_part("banner-12")))
}

#[wasm_split(banner, fallible)]
fn banner_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "banner-01" => banner_01_view,
        "banner-02" => banner_02_view,
        "banner-03" => banner_03_view,
        "banner-04" => banner_04_view,
        "banner-05" => banner_05_view,
        "banner-06" => banner_06_view,
        "banner-07" => banner_07_view,
        "banner-08" => banner_08_view,
        "banner-09" => banner_09_view,
        "banner-10" => banner_10_view,
        "banner-11" => banner_11_view,
        "banner-12" => banner_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn breadcrumb_01() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-01")))
}

fn breadcrumb_02() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-02")))
}

fn breadcrumb_03() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-03")))
}

fn breadcrumb_04() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-04")))
}

fn breadcrumb_05() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-05")))
}

fn breadcrumb_06() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-06")))
}

fn breadcrumb_07() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-07")))
}

fn breadcrumb_08() -> AnyView {
    lazy_demo(|| Box::pin(breadcrumb_part("breadcrumb-08")))
}

#[wasm_split(breadcrumb, fallible)]
fn breadcrumb_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "breadcrumb-01" => breadcrumb_01_view,
        "breadcrumb-02" => breadcrumb_02_view,
        "breadcrumb-03" => breadcrumb_03_view,
        "breadcrumb-04" => breadcrumb_04_view,
        "breadcrumb-05" => breadcrumb_05_view,
        "breadcrumb-06" => breadcrumb_06_view,
        "breadcrumb-07" => breadcrumb_07_view,
        "breadcrumb-08" => breadcrumb_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn button_01() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-01")))
}

fn button_02() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-02")))
}

fn button_03() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-03")))
}

fn button_04() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-04")))
}

fn button_05() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-05")))
}

fn button_06() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-06")))
}

fn button_07() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-07")))
}

fn button_08() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-08")))
}

fn button_09() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-09")))
}

fn button_10() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-10")))
}

fn button_11() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-11")))
}

fn button_12() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-12")))
}

fn button_13() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-13")))
}

fn button_14() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-14")))
}

fn button_15() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-15")))
}

fn button_16() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-16")))
}

fn button_17() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-17")))
}

fn button_18() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-18")))
}

fn button_19() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-19")))
}

fn button_20() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-20")))
}

fn button_21() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-21")))
}

fn button_22() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-22")))
}

fn button_23() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-23")))
}

fn button_24() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-24")))
}

fn button_25() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-25")))
}

fn button_26() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-26")))
}

fn button_27() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-27")))
}

fn button_28() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-28")))
}

fn button_29() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-29")))
}

fn button_30() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-30")))
}

fn button_31() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-31")))
}

fn button_32() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-32")))
}

fn button_33() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-33")))
}

fn button_34() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-34")))
}

fn button_35() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-35")))
}

fn button_36() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-36")))
}

fn button_37() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-37")))
}

fn button_38() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-38")))
}

fn button_39() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-39")))
}

fn button_40() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-40")))
}

fn button_41() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-41")))
}

fn button_42() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-42")))
}

fn button_43() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-43")))
}

fn button_44() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-44")))
}

fn button_45() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-45")))
}

fn button_46() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-46")))
}

fn button_47() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-47")))
}

fn button_48() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-48")))
}

fn button_49() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-49")))
}

fn button_50() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-50")))
}

fn button_51() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-51")))
}

fn button_52() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-52")))
}

fn button_53() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-53")))
}

fn button_54() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-54")))
}

fn button_55() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-55")))
}

fn button_56() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-56")))
}

fn button_57() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-57")))
}

fn button_58() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-58")))
}

fn button_59() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-59")))
}

fn button_60() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-60")))
}

fn button_61() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-61")))
}

fn button_62() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-62")))
}

fn button_63() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-63")))
}

fn button_64() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-64")))
}

fn button_65() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-65")))
}

fn button_66() -> AnyView {
    lazy_demo(|| Box::pin(button_part("button-66")))
}

#[wasm_split(button, fallible)]
fn button_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "button-01" => button_01_view,
        "button-02" => button_02_view,
        "button-03" => button_03_view,
        "button-04" => button_04_view,
        "button-05" => button_05_view,
        "button-06" => button_06_view,
        "button-07" => button_07_view,
        "button-08" => button_08_view,
        "button-09" => button_09_view,
        "button-10" => button_10_view,
        "button-11" => button_11_view,
        "button-12" => button_12_view,
        "button-13" => button_13_view,
        "button-14" => button_14_view,
        "button-15" => button_15_view,
        "button-16" => button_16_view,
        "button-17" => button_17_view,
        "button-18" => button_18_view,
        "button-19" => button_19_view,
        "button-20" => button_20_view,
        "button-21" => button_21_view,
        "button-22" => button_22_view,
        "button-23" => button_23_view,
        "button-24" => button_24_view,
        "button-25" => button_25_view,
        "button-26" => button_26_view,
        "button-27" => button_27_view,
        "button-28" => button_28_view,
        "button-29" => button_29_view,
        "button-30" => button_30_view,
        "button-31" => button_31_view,
        "button-32" => button_32_view,
        "button-33" => button_33_view,
        "button-34" => button_34_view,
        "button-35" => button_35_view,
        "button-36" => button_36_view,
        "button-37" => button_37_view,
        "button-38" => button_38_view,
        "button-39" => button_39_view,
        "button-40" => button_40_view,
        "button-41" => button_41_view,
        "button-42" => button_42_view,
        "button-43" => button_43_view,
        "button-44" => button_44_view,
        "button-45" => button_45_view,
        "button-46" => button_46_view,
        "button-47" => button_47_view,
        "button-48" => button_48_view,
        "button-49" => button_49_view,
        "button-50" => button_50_view,
        "button-51" => button_51_view,
        "button-52" => button_52_view,
        "button-53" => button_53_view,
        "button-54" => button_54_view,
        "button-55" => button_55_view,
        "button-56" => button_56_view,
        "button-57" => button_57_view,
        "button-58" => button_58_view,
        "button-59" => button_59_view,
        "button-60" => button_60_view,
        "button-61" => button_61_view,
        "button-62" => button_62_view,
        "button-63" => button_63_view,
        "button-64" => button_64_view,
        "button-65" => button_65_view,
        "button-66" => button_66_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn calendar_date_picker_01() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-01")))
}

fn calendar_date_picker_02() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-02")))
}

fn calendar_date_picker_03() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-03")))
}

fn calendar_date_picker_04() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-04")))
}

fn calendar_date_picker_05() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-05")))
}

fn calendar_date_picker_06() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-06")))
}

fn calendar_date_picker_07() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-07")))
}

fn calendar_date_picker_08() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-08")))
}

fn calendar_date_picker_09() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-09")))
}

fn calendar_date_picker_10() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-10")))
}

fn calendar_date_picker_11() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-11")))
}

fn calendar_date_picker_12() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-12")))
}

fn calendar_date_picker_13() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-13")))
}

fn calendar_date_picker_14() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-14")))
}

fn calendar_date_picker_15() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-15")))
}

fn calendar_date_picker_16() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-16")))
}

fn calendar_date_picker_17() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-17")))
}

fn calendar_date_picker_18() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-18")))
}

fn calendar_date_picker_19() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-19")))
}

fn calendar_date_picker_20() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-20")))
}

fn calendar_date_picker_21() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-21")))
}

fn calendar_date_picker_22() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-22")))
}

fn calendar_date_picker_23() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-23")))
}

fn calendar_date_picker_24() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-24")))
}

fn calendar_date_picker_25() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-25")))
}

fn calendar_date_picker_26() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-26")))
}

fn calendar_date_picker_27() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-27")))
}

fn calendar_date_picker_28() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-28")))
}

fn calendar_date_picker_29() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-29")))
}

fn calendar_date_picker_30() -> AnyView {
    lazy_demo(|| Box::pin(calendar_date_picker_part("calendar-date-picker-30")))
}

#[wasm_split(calendar_date_picker, fallible)]
fn calendar_date_picker_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "calendar-date-picker-01" => calendar_date_picker_01_view,
        "calendar-date-picker-02" => calendar_date_picker_02_view,
        "calendar-date-picker-03" => calendar_date_picker_03_view,
        "calendar-date-picker-04" => calendar_date_picker_04_view,
        "calendar-date-picker-05" => calendar_date_picker_05_view,
        "calendar-date-picker-06" => calendar_date_picker_06_view,
        "calendar-date-picker-07" => calendar_date_picker_07_view,
        "calendar-date-picker-08" => calendar_date_picker_08_view,
        "calendar-date-picker-09" => calendar_date_picker_09_view,
        "calendar-date-picker-10" => calendar_date_picker_10_view,
        "calendar-date-picker-11" => calendar_date_picker_11_view,
        "calendar-date-picker-12" => calendar_date_picker_12_view,
        "calendar-date-picker-13" => calendar_date_picker_13_view,
        "calendar-date-picker-14" => calendar_date_picker_14_view,
        "calendar-date-picker-15" => calendar_date_picker_15_view,
        "calendar-date-picker-16" => calendar_date_picker_16_view,
        "calendar-date-picker-17" => calendar_date_picker_17_view,
        "calendar-date-picker-18" => calendar_date_picker_18_view,
        "calendar-date-picker-19" => calendar_date_picker_19_view,
        "calendar-date-picker-20" => calendar_date_picker_20_view,
        "calendar-date-picker-21" => calendar_date_picker_21_view,
        "calendar-date-picker-22" => calendar_date_picker_22_view,
        "calendar-date-picker-23" => calendar_date_picker_23_view,
        "calendar-date-picker-24" => calendar_date_picker_24_view,
        "calendar-date-picker-25" => calendar_date_picker_25_view,
        "calendar-date-picker-26" => calendar_date_picker_26_view,
        "calendar-date-picker-27" => calendar_date_picker_27_view,
        "calendar-date-picker-28" => calendar_date_picker_28_view,
        "calendar-date-picker-29" => calendar_date_picker_29_view,
        "calendar-date-picker-30" => calendar_date_picker_30_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn card_01() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-01")))
}

fn card_02() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-02")))
}

fn card_03() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-03")))
}

fn card_04() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-04")))
}

fn card_05() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-05")))
}

fn card_06() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-06")))
}

fn card_07() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-07")))
}

fn card_08() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-08")))
}

fn card_09() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-09")))
}

fn card_10() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-10")))
}

fn card_11() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-11")))
}

fn card_12() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-12")))
}

fn card_13() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-13")))
}

fn card_14() -> AnyView {
    lazy_demo(|| Box::pin(card_part("card-14")))
}

#[wasm_split(card, fallible)]
fn card_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "card-01" => card_01_view,
        "card-02" => card_02_view,
        "card-03" => card_03_view,
        "card-04" => card_04_view,
        "card-05" => card_05_view,
        "card-06" => card_06_view,
        "card-07" => card_07_view,
        "card-08" => card_08_view,
        "card-09" => card_09_view,
        "card-10" => card_10_view,
        "card-11" => card_11_view,
        "card-12" => card_12_view,
        "card-13" => card_13_view,
        "card-14" => card_14_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn chart_01() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-01")))
}

fn chart_02() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-02")))
}

fn chart_03() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-03")))
}

fn chart_04() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-04")))
}

fn chart_05() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-05")))
}

fn chart_06() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-06")))
}

fn chart_07() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-07")))
}

fn chart_08() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-08")))
}

fn chart_09() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-09")))
}

fn chart_10() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-10")))
}

fn chart_11() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-11")))
}

fn chart_12() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-12")))
}

fn chart_13() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-13")))
}

fn chart_14() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-14")))
}

fn chart_15() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-15")))
}

fn chart_16() -> AnyView {
    lazy_demo(|| Box::pin(chart_part("chart-16")))
}

#[wasm_split(chart, fallible)]
fn chart_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "chart-01" => chart_01_view,
        "chart-02" => chart_02_view,
        "chart-03" => chart_03_view,
        "chart-04" => chart_04_view,
        "chart-05" => chart_05_view,
        "chart-06" => chart_06_view,
        "chart-07" => chart_07_view,
        "chart-08" => chart_08_view,
        "chart-09" => chart_09_view,
        "chart-10" => chart_10_view,
        "chart-11" => chart_11_view,
        "chart-12" => chart_12_view,
        "chart-13" => chart_13_view,
        "chart-14" => chart_14_view,
        "chart-15" => chart_15_view,
        "chart-16" => chart_16_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn checkbox_01() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-01")))
}

fn checkbox_02() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-02")))
}

fn checkbox_03() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-03")))
}

fn checkbox_04() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-04")))
}

fn checkbox_05() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-05")))
}

fn checkbox_06() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-06")))
}

fn checkbox_07() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-07")))
}

fn checkbox_08() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-08")))
}

fn checkbox_09() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-09")))
}

fn checkbox_10() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-10")))
}

fn checkbox_11() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-11")))
}

fn checkbox_12() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-12")))
}

fn checkbox_13() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-13")))
}

fn checkbox_14() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-14")))
}

fn checkbox_15() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-15")))
}

fn checkbox_16() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-16")))
}

fn checkbox_17() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-17")))
}

fn checkbox_18() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-18")))
}

fn checkbox_19() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-19")))
}

fn checkbox_20() -> AnyView {
    lazy_demo(|| Box::pin(checkbox_part("checkbox-20")))
}

#[wasm_split(checkbox, fallible)]
fn checkbox_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "checkbox-01" => checkbox_01_view,
        "checkbox-02" => checkbox_02_view,
        "checkbox-03" => checkbox_03_view,
        "checkbox-04" => checkbox_04_view,
        "checkbox-05" => checkbox_05_view,
        "checkbox-06" => checkbox_06_view,
        "checkbox-07" => checkbox_07_view,
        "checkbox-08" => checkbox_08_view,
        "checkbox-09" => checkbox_09_view,
        "checkbox-10" => checkbox_10_view,
        "checkbox-11" => checkbox_11_view,
        "checkbox-12" => checkbox_12_view,
        "checkbox-13" => checkbox_13_view,
        "checkbox-14" => checkbox_14_view,
        "checkbox-15" => checkbox_15_view,
        "checkbox-16" => checkbox_16_view,
        "checkbox-17" => checkbox_17_view,
        "checkbox-18" => checkbox_18_view,
        "checkbox-19" => checkbox_19_view,
        "checkbox-20" => checkbox_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn comment_01() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-01")))
}

fn comment_02() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-02")))
}

fn comment_03() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-03")))
}

fn comment_04() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-04")))
}

fn comment_05() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-05")))
}

fn comment_06() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-06")))
}

fn comment_07() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-07")))
}

fn comment_08() -> AnyView {
    lazy_demo(|| Box::pin(comment_part("comment-08")))
}

#[wasm_split(comment, fallible)]
fn comment_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "comment-01" => comment_01_view,
        "comment-02" => comment_02_view,
        "comment-03" => comment_03_view,
        "comment-04" => comment_04_view,
        "comment-05" => comment_05_view,
        "comment-06" => comment_06_view,
        "comment-07" => comment_07_view,
        "comment-08" => comment_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn dialog_01() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-01")))
}

fn dialog_02() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-02")))
}

fn dialog_03() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-03")))
}

fn dialog_04() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-04")))
}

fn dialog_05() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-05")))
}

fn dialog_06() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-06")))
}

fn dialog_07() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-07")))
}

fn dialog_08() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-08")))
}

fn dialog_09() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-09")))
}

fn dialog_10() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-10")))
}

fn dialog_11() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-11")))
}

fn dialog_12() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-12")))
}

fn dialog_13() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-13")))
}

fn dialog_14() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-14")))
}

fn dialog_15() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-15")))
}

fn dialog_16() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-16")))
}

fn dialog_17() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-17")))
}

fn dialog_18() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-18")))
}

fn dialog_19() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-19")))
}

fn dialog_20() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-20")))
}

fn dialog_21() -> AnyView {
    lazy_demo(|| Box::pin(dialog_part("dialog-21")))
}

#[wasm_split(dialog, fallible)]
fn dialog_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "dialog-01" => dialog_01_view,
        "dialog-02" => dialog_02_view,
        "dialog-03" => dialog_03_view,
        "dialog-04" => dialog_04_view,
        "dialog-05" => dialog_05_view,
        "dialog-06" => dialog_06_view,
        "dialog-07" => dialog_07_view,
        "dialog-08" => dialog_08_view,
        "dialog-09" => dialog_09_view,
        "dialog-10" => dialog_10_view,
        "dialog-11" => dialog_11_view,
        "dialog-12" => dialog_12_view,
        "dialog-13" => dialog_13_view,
        "dialog-14" => dialog_14_view,
        "dialog-15" => dialog_15_view,
        "dialog-16" => dialog_16_view,
        "dialog-17" => dialog_17_view,
        "dialog-18" => dialog_18_view,
        "dialog-19" => dialog_19_view,
        "dialog-20" => dialog_20_view,
        "dialog-21" => dialog_21_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn dropdown_01() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-01")))
}

fn dropdown_02() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-02")))
}

fn dropdown_03() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-03")))
}

fn dropdown_04() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-04")))
}

fn dropdown_05() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-05")))
}

fn dropdown_06() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-06")))
}

fn dropdown_07() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-07")))
}

fn dropdown_08() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-08")))
}

fn dropdown_09() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-09")))
}

fn dropdown_10() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-10")))
}

fn dropdown_11() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-11")))
}

fn dropdown_12() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-12")))
}

fn dropdown_13() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-13")))
}

fn dropdown_14() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-14")))
}

fn dropdown_15() -> AnyView {
    lazy_demo(|| Box::pin(dropdown_part("dropdown-15")))
}

#[wasm_split(dropdown, fallible)]
fn dropdown_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "dropdown-01" => dropdown_01_view,
        "dropdown-02" => dropdown_02_view,
        "dropdown-03" => dropdown_03_view,
        "dropdown-04" => dropdown_04_view,
        "dropdown-05" => dropdown_05_view,
        "dropdown-06" => dropdown_06_view,
        "dropdown-07" => dropdown_07_view,
        "dropdown-08" => dropdown_08_view,
        "dropdown-09" => dropdown_09_view,
        "dropdown-10" => dropdown_10_view,
        "dropdown-11" => dropdown_11_view,
        "dropdown-12" => dropdown_12_view,
        "dropdown-13" => dropdown_13_view,
        "dropdown-14" => dropdown_14_view,
        "dropdown-15" => dropdown_15_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn effect_01() -> AnyView {
    lazy_demo(|| Box::pin(effect_part("effect-01")))
}

fn effect_02() -> AnyView {
    lazy_demo(|| Box::pin(effect_part("effect-02")))
}

fn effect_03() -> AnyView {
    lazy_demo(|| Box::pin(effect_part("effect-03")))
}

fn effect_04() -> AnyView {
    lazy_demo(|| Box::pin(effect_part("effect-04")))
}

fn effect_05() -> AnyView {
    lazy_demo(|| Box::pin(effect_part("effect-05")))
}

#[wasm_split(effect, fallible)]
fn effect_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "effect-01" => effect_01_view,
        "effect-02" => effect_02_view,
        "effect-03" => effect_03_view,
        "effect-04" => effect_04_view,
        "effect-05" => effect_05_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn event_calendar_01() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-01")))
}

fn event_calendar_02() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-02")))
}

fn event_calendar_03() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-03")))
}

fn event_calendar_04() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-04")))
}

fn event_calendar_05() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-05")))
}

fn event_calendar_06() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-06")))
}

fn event_calendar_07() -> AnyView {
    lazy_demo(|| Box::pin(event_calendar_part("event-calendar-07")))
}

#[wasm_split(event_calendar, fallible)]
fn event_calendar_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "event-calendar-01" => event_calendar_01_view,
        "event-calendar-02" => event_calendar_02_view,
        "event-calendar-03" => event_calendar_03_view,
        "event-calendar-04" => event_calendar_04_view,
        "event-calendar-05" => event_calendar_05_view,
        "event-calendar-06" => event_calendar_06_view,
        "event-calendar-07" => event_calendar_07_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn file_upload_01() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-01")))
}

fn file_upload_02() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-02")))
}

fn file_upload_03() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-03")))
}

fn file_upload_04() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-04")))
}

fn file_upload_05() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-05")))
}

fn file_upload_06() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-06")))
}

fn file_upload_07() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-07")))
}

fn file_upload_08() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-08")))
}

fn file_upload_09() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-09")))
}

fn file_upload_10() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-10")))
}

fn file_upload_11() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-11")))
}

fn file_upload_12() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-12")))
}

fn file_upload_13() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-13")))
}

fn file_upload_14() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-14")))
}

fn file_upload_15() -> AnyView {
    lazy_demo(|| Box::pin(file_upload_part("file-upload-15")))
}

#[wasm_split(file_upload, fallible)]
fn file_upload_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "file-upload-01" => file_upload_01_view,
        "file-upload-02" => file_upload_02_view,
        "file-upload-03" => file_upload_03_view,
        "file-upload-04" => file_upload_04_view,
        "file-upload-05" => file_upload_05_view,
        "file-upload-06" => file_upload_06_view,
        "file-upload-07" => file_upload_07_view,
        "file-upload-08" => file_upload_08_view,
        "file-upload-09" => file_upload_09_view,
        "file-upload-10" => file_upload_10_view,
        "file-upload-11" => file_upload_11_view,
        "file-upload-12" => file_upload_12_view,
        "file-upload-13" => file_upload_13_view,
        "file-upload-14" => file_upload_14_view,
        "file-upload-15" => file_upload_15_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn illustration_01() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-01")))
}

fn illustration_02() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-02")))
}

fn illustration_03() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-03")))
}

fn illustration_04() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-04")))
}

fn illustration_05() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-05")))
}

fn illustration_06() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-06")))
}

fn illustration_07() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-07")))
}

fn illustration_08() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-08")))
}

fn illustration_09() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-09")))
}

fn illustration_10() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-10")))
}

fn illustration_11() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-11")))
}

fn illustration_12() -> AnyView {
    lazy_demo(|| Box::pin(illustration_part("illustration-12")))
}

#[wasm_split(illustration, fallible)]
fn illustration_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "illustration-01" => illustration_01_view,
        "illustration-02" => illustration_02_view,
        "illustration-03" => illustration_03_view,
        "illustration-04" => illustration_04_view,
        "illustration-05" => illustration_05_view,
        "illustration-06" => illustration_06_view,
        "illustration-07" => illustration_07_view,
        "illustration-08" => illustration_08_view,
        "illustration-09" => illustration_09_view,
        "illustration-10" => illustration_10_view,
        "illustration-11" => illustration_11_view,
        "illustration-12" => illustration_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn image_cropper_01() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-01")))
}

fn image_cropper_02() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-02")))
}

fn image_cropper_03() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-03")))
}

fn image_cropper_04() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-04")))
}

fn image_cropper_05() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-05")))
}

fn image_cropper_06() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-06")))
}

fn image_cropper_07() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-07")))
}

fn image_cropper_08() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-08")))
}

fn image_cropper_09() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-09")))
}

fn image_cropper_10() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-10")))
}

fn image_cropper_11() -> AnyView {
    lazy_demo(|| Box::pin(image_cropper_part("image-cropper-11")))
}

#[wasm_split(image_cropper, fallible)]
fn image_cropper_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "image-cropper-01" => image_cropper_01_view,
        "image-cropper-02" => image_cropper_02_view,
        "image-cropper-03" => image_cropper_03_view,
        "image-cropper-04" => image_cropper_04_view,
        "image-cropper-05" => image_cropper_05_view,
        "image-cropper-06" => image_cropper_06_view,
        "image-cropper-07" => image_cropper_07_view,
        "image-cropper-08" => image_cropper_08_view,
        "image-cropper-09" => image_cropper_09_view,
        "image-cropper-10" => image_cropper_10_view,
        "image-cropper-11" => image_cropper_11_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn input_01() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-01")))
}

fn input_02() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-02")))
}

fn input_03() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-03")))
}

fn input_04() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-04")))
}

fn input_05() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-05")))
}

fn input_06() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-06")))
}

fn input_07() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-07")))
}

fn input_08() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-08")))
}

fn input_09() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-09")))
}

fn input_10() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-10")))
}

fn input_11() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-11")))
}

fn input_12() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-12")))
}

fn input_13() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-13")))
}

fn input_14() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-14")))
}

fn input_15() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-15")))
}

fn input_16() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-16")))
}

fn input_17() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-17")))
}

fn input_18() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-18")))
}

fn input_19() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-19")))
}

fn input_20() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-20")))
}

fn input_21() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-21")))
}

fn input_22() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-22")))
}

fn input_23() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-23")))
}

fn input_24() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-24")))
}

fn input_25() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-25")))
}

fn input_26() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-26")))
}

fn input_27() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-27")))
}

fn input_28() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-28")))
}

fn input_29() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-29")))
}

fn input_30() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-30")))
}

fn input_31() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-31")))
}

fn input_32() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-32")))
}

fn input_33() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-33")))
}

fn input_34() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-34")))
}

fn input_35() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-35")))
}

fn input_36() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-36")))
}

fn input_37() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-37")))
}

fn input_38() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-38")))
}

fn input_39() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-39")))
}

fn input_40() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-40")))
}

fn input_41() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-41")))
}

fn input_42() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-42")))
}

fn input_43() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-43")))
}

fn input_44() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-44")))
}

fn input_45() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-45")))
}

fn input_46() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-46")))
}

fn input_47() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-47")))
}

fn input_48() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-48")))
}

fn input_49() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-49")))
}

fn input_50() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-50")))
}

fn input_51() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-51")))
}

fn input_52() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-52")))
}

fn input_53() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-53")))
}

fn input_54() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-54")))
}

fn input_55() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-55")))
}

fn input_56() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-56")))
}

fn input_57() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-57")))
}

fn input_58() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-58")))
}

fn input_59() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-59")))
}

fn input_60() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-60")))
}

fn input_61() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-61")))
}

fn input_62() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-62")))
}

fn input_63() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-63")))
}

fn input_64() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-64")))
}

fn input_65() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-65")))
}

fn input_66() -> AnyView {
    lazy_demo(|| Box::pin(input_part("input-66")))
}

#[wasm_split(input, fallible)]
fn input_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "input-01" => input_01_view,
        "input-02" => input_02_view,
        "input-03" => input_03_view,
        "input-04" => input_04_view,
        "input-05" => input_05_view,
        "input-06" => input_06_view,
        "input-07" => input_07_view,
        "input-08" => input_08_view,
        "input-09" => input_09_view,
        "input-10" => input_10_view,
        "input-11" => input_11_view,
        "input-12" => input_12_view,
        "input-13" => input_13_view,
        "input-14" => input_14_view,
        "input-15" => input_15_view,
        "input-16" => input_16_view,
        "input-17" => input_17_view,
        "input-18" => input_18_view,
        "input-19" => input_19_view,
        "input-20" => input_20_view,
        "input-21" => input_21_view,
        "input-22" => input_22_view,
        "input-23" => input_23_view,
        "input-24" => input_24_view,
        "input-25" => input_25_view,
        "input-26" => input_26_view,
        "input-27" => input_27_view,
        "input-28" => input_28_view,
        "input-29" => input_29_view,
        "input-30" => input_30_view,
        "input-31" => input_31_view,
        "input-32" => input_32_view,
        "input-33" => input_33_view,
        "input-34" => input_34_view,
        "input-35" => input_35_view,
        "input-36" => input_36_view,
        "input-37" => input_37_view,
        "input-38" => input_38_view,
        "input-39" => input_39_view,
        "input-40" => input_40_view,
        "input-41" => input_41_view,
        "input-42" => input_42_view,
        "input-43" => input_43_view,
        "input-44" => input_44_view,
        "input-45" => input_45_view,
        "input-46" => input_46_view,
        "input-47" => input_47_view,
        "input-48" => input_48_view,
        "input-49" => input_49_view,
        "input-50" => input_50_view,
        "input-51" => input_51_view,
        "input-52" => input_52_view,
        "input-53" => input_53_view,
        "input-54" => input_54_view,
        "input-55" => input_55_view,
        "input-56" => input_56_view,
        "input-57" => input_57_view,
        "input-58" => input_58_view,
        "input-59" => input_59_view,
        "input-60" => input_60_view,
        "input-61" => input_61_view,
        "input-62" => input_62_view,
        "input-63" => input_63_view,
        "input-64" => input_64_view,
        "input-65" => input_65_view,
        "input-66" => input_66_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn loading_01() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-01")))
}

fn loading_02() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-02")))
}

fn loading_03() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-03")))
}

fn loading_04() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-04")))
}

fn loading_05() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-05")))
}

fn loading_06() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-06")))
}

fn loading_07() -> AnyView {
    lazy_demo(|| Box::pin(loading_part("loading-07")))
}

#[wasm_split(loading, fallible)]
fn loading_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "loading-01" => loading_01_view,
        "loading-02" => loading_02_view,
        "loading-03" => loading_03_view,
        "loading-04" => loading_04_view,
        "loading-05" => loading_05_view,
        "loading-06" => loading_06_view,
        "loading-07" => loading_07_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn modal_01() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-01")))
}

fn modal_02() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-02")))
}

fn modal_03() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-03")))
}

fn modal_04() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-04")))
}

fn modal_05() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-05")))
}

fn modal_06() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-06")))
}

fn modal_07() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-07")))
}

fn modal_08() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-08")))
}

fn modal_09() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-09")))
}

fn modal_10() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-10")))
}

fn modal_11() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-11")))
}

fn modal_12() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-12")))
}

fn modal_13() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-13")))
}

fn modal_14() -> AnyView {
    lazy_demo(|| Box::pin(modal_part("modal-14")))
}

#[wasm_split(modal, fallible)]
fn modal_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "modal-01" => modal_01_view,
        "modal-02" => modal_02_view,
        "modal-03" => modal_03_view,
        "modal-04" => modal_04_view,
        "modal-05" => modal_05_view,
        "modal-06" => modal_06_view,
        "modal-07" => modal_07_view,
        "modal-08" => modal_08_view,
        "modal-09" => modal_09_view,
        "modal-10" => modal_10_view,
        "modal-11" => modal_11_view,
        "modal-12" => modal_12_view,
        "modal-13" => modal_13_view,
        "modal-14" => modal_14_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn navbar_01() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-01")))
}

fn navbar_02() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-02")))
}

fn navbar_03() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-03")))
}

fn navbar_04() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-04")))
}

fn navbar_05() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-05")))
}

fn navbar_06() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-06")))
}

fn navbar_07() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-07")))
}

fn navbar_08() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-08")))
}

fn navbar_09() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-09")))
}

fn navbar_10() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-10")))
}

fn navbar_11() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-11")))
}

fn navbar_12() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-12")))
}

fn navbar_13() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-13")))
}

fn navbar_14() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-14")))
}

fn navbar_15() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-15")))
}

fn navbar_16() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-16")))
}

fn navbar_17() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-17")))
}

fn navbar_18() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-18")))
}

fn navbar_19() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-19")))
}

fn navbar_20() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-20")))
}

fn navbar_21() -> AnyView {
    lazy_demo(|| Box::pin(navbar_part("navbar-21")))
}

#[wasm_split(navbar, fallible)]
fn navbar_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "navbar-01" => navbar_01_view,
        "navbar-02" => navbar_02_view,
        "navbar-03" => navbar_03_view,
        "navbar-04" => navbar_04_view,
        "navbar-05" => navbar_05_view,
        "navbar-06" => navbar_06_view,
        "navbar-07" => navbar_07_view,
        "navbar-08" => navbar_08_view,
        "navbar-09" => navbar_09_view,
        "navbar-10" => navbar_10_view,
        "navbar-11" => navbar_11_view,
        "navbar-12" => navbar_12_view,
        "navbar-13" => navbar_13_view,
        "navbar-14" => navbar_14_view,
        "navbar-15" => navbar_15_view,
        "navbar-16" => navbar_16_view,
        "navbar-17" => navbar_17_view,
        "navbar-18" => navbar_18_view,
        "navbar-19" => navbar_19_view,
        "navbar-20" => navbar_20_view,
        "navbar-21" => navbar_21_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn notification_01() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-01")))
}

fn notification_02() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-02")))
}

fn notification_03() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-03")))
}

fn notification_04() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-04")))
}

fn notification_05() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-05")))
}

fn notification_06() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-06")))
}

fn notification_07() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-07")))
}

fn notification_08() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-08")))
}

fn notification_09() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-09")))
}

fn notification_10() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-10")))
}

fn notification_11() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-11")))
}

fn notification_12() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-12")))
}

fn notification_13() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-13")))
}

fn notification_14() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-14")))
}

fn notification_15() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-15")))
}

fn notification_16() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-16")))
}

fn notification_17() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-17")))
}

fn notification_18() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-18")))
}

fn notification_19() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-19")))
}

fn notification_20() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-20")))
}

fn notification_21() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-21")))
}

fn notification_22() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-22")))
}

fn notification_23() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-23")))
}

fn notification_24() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-24")))
}

fn notification_25() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-25")))
}

fn notification_26() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-26")))
}

fn notification_27() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-27")))
}

fn notification_28() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-28")))
}

fn notification_29() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-29")))
}

fn notification_30() -> AnyView {
    lazy_demo(|| Box::pin(notification_part("notification-30")))
}

#[wasm_split(notification, fallible)]
fn notification_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "notification-01" => notification_01_view,
        "notification-02" => notification_02_view,
        "notification-03" => notification_03_view,
        "notification-04" => notification_04_view,
        "notification-05" => notification_05_view,
        "notification-06" => notification_06_view,
        "notification-07" => notification_07_view,
        "notification-08" => notification_08_view,
        "notification-09" => notification_09_view,
        "notification-10" => notification_10_view,
        "notification-11" => notification_11_view,
        "notification-12" => notification_12_view,
        "notification-13" => notification_13_view,
        "notification-14" => notification_14_view,
        "notification-15" => notification_15_view,
        "notification-16" => notification_16_view,
        "notification-17" => notification_17_view,
        "notification-18" => notification_18_view,
        "notification-19" => notification_19_view,
        "notification-20" => notification_20_view,
        "notification-21" => notification_21_view,
        "notification-22" => notification_22_view,
        "notification-23" => notification_23_view,
        "notification-24" => notification_24_view,
        "notification-25" => notification_25_view,
        "notification-26" => notification_26_view,
        "notification-27" => notification_27_view,
        "notification-28" => notification_28_view,
        "notification-29" => notification_29_view,
        "notification-30" => notification_30_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn pagination_01() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-01")))
}

fn pagination_02() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-02")))
}

fn pagination_03() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-03")))
}

fn pagination_04() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-04")))
}

fn pagination_05() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-05")))
}

fn pagination_06() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-06")))
}

fn pagination_07() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-07")))
}

fn pagination_08() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-08")))
}

fn pagination_09() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-09")))
}

fn pagination_10() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-10")))
}

fn pagination_11() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-11")))
}

fn pagination_12() -> AnyView {
    lazy_demo(|| Box::pin(pagination_part("pagination-12")))
}

#[wasm_split(pagination, fallible)]
fn pagination_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "pagination-01" => pagination_01_view,
        "pagination-02" => pagination_02_view,
        "pagination-03" => pagination_03_view,
        "pagination-04" => pagination_04_view,
        "pagination-05" => pagination_05_view,
        "pagination-06" => pagination_06_view,
        "pagination-07" => pagination_07_view,
        "pagination-08" => pagination_08_view,
        "pagination-09" => pagination_09_view,
        "pagination-10" => pagination_10_view,
        "pagination-11" => pagination_11_view,
        "pagination-12" => pagination_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn popover_01() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-01")))
}

fn popover_02() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-02")))
}

fn popover_03() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-03")))
}

fn popover_04() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-04")))
}

fn popover_05() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-05")))
}

fn popover_06() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-06")))
}

fn popover_07() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-07")))
}

fn popover_08() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-08")))
}

fn popover_09() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-09")))
}

fn popover_10() -> AnyView {
    lazy_demo(|| Box::pin(popover_part("popover-10")))
}

#[wasm_split(popover, fallible)]
fn popover_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "popover-01" => popover_01_view,
        "popover-02" => popover_02_view,
        "popover-03" => popover_03_view,
        "popover-04" => popover_04_view,
        "popover-05" => popover_05_view,
        "popover-06" => popover_06_view,
        "popover-07" => popover_07_view,
        "popover-08" => popover_08_view,
        "popover-09" => popover_09_view,
        "popover-10" => popover_10_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn prompt_01() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-01")))
}

fn prompt_02() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-02")))
}

fn prompt_03() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-03")))
}

fn prompt_04() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-04")))
}

fn prompt_05() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-05")))
}

fn prompt_06() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-06")))
}

fn prompt_07() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-07")))
}

fn prompt_08() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-08")))
}

fn prompt_09() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-09")))
}

fn prompt_10() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-10")))
}

fn prompt_11() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-11")))
}

fn prompt_12() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-12")))
}

fn prompt_13() -> AnyView {
    lazy_demo(|| Box::pin(prompt_part("prompt-13")))
}

#[wasm_split(prompt, fallible)]
fn prompt_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "prompt-01" => prompt_01_view,
        "prompt-02" => prompt_02_view,
        "prompt-03" => prompt_03_view,
        "prompt-04" => prompt_04_view,
        "prompt-05" => prompt_05_view,
        "prompt-06" => prompt_06_view,
        "prompt-07" => prompt_07_view,
        "prompt-08" => prompt_08_view,
        "prompt-09" => prompt_09_view,
        "prompt-10" => prompt_10_view,
        "prompt-11" => prompt_11_view,
        "prompt-12" => prompt_12_view,
        "prompt-13" => prompt_13_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn radio_01() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-01")))
}

fn radio_02() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-02")))
}

fn radio_03() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-03")))
}

fn radio_04() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-04")))
}

fn radio_05() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-05")))
}

fn radio_06() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-06")))
}

fn radio_07() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-07")))
}

fn radio_08() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-08")))
}

fn radio_09() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-09")))
}

fn radio_10() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-10")))
}

fn radio_11() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-11")))
}

fn radio_12() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-12")))
}

fn radio_13() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-13")))
}

fn radio_14() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-14")))
}

fn radio_15() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-15")))
}

fn radio_16() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-16")))
}

fn radio_17() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-17")))
}

fn radio_18() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-18")))
}

fn radio_19() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-19")))
}

fn radio_20() -> AnyView {
    lazy_demo(|| Box::pin(radio_part("radio-20")))
}

#[wasm_split(radio, fallible)]
fn radio_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "radio-01" => radio_01_view,
        "radio-02" => radio_02_view,
        "radio-03" => radio_03_view,
        "radio-04" => radio_04_view,
        "radio-05" => radio_05_view,
        "radio-06" => radio_06_view,
        "radio-07" => radio_07_view,
        "radio-08" => radio_08_view,
        "radio-09" => radio_09_view,
        "radio-10" => radio_10_view,
        "radio-11" => radio_11_view,
        "radio-12" => radio_12_view,
        "radio-13" => radio_13_view,
        "radio-14" => radio_14_view,
        "radio-15" => radio_15_view,
        "radio-16" => radio_16_view,
        "radio-17" => radio_17_view,
        "radio-18" => radio_18_view,
        "radio-19" => radio_19_view,
        "radio-20" => radio_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn review_01() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-01")))
}

fn review_02() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-02")))
}

fn review_03() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-03")))
}

fn review_04() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-04")))
}

fn review_05() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-05")))
}

fn review_06() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-06")))
}

fn review_07() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-07")))
}

fn review_08() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-08")))
}

fn review_09() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-09")))
}

fn review_10() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-10")))
}

fn review_11() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-11")))
}

fn review_12() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-12")))
}

fn review_13() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-13")))
}

fn review_14() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-14")))
}

fn review_15() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-15")))
}

fn review_16() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-16")))
}

fn review_17() -> AnyView {
    lazy_demo(|| Box::pin(review_part("review-17")))
}

#[wasm_split(review, fallible)]
fn review_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "review-01" => review_01_view,
        "review-02" => review_02_view,
        "review-03" => review_03_view,
        "review-04" => review_04_view,
        "review-05" => review_05_view,
        "review-06" => review_06_view,
        "review-07" => review_07_view,
        "review-08" => review_08_view,
        "review-09" => review_09_view,
        "review-10" => review_10_view,
        "review-11" => review_11_view,
        "review-12" => review_12_view,
        "review-13" => review_13_view,
        "review-14" => review_14_view,
        "review-15" => review_15_view,
        "review-16" => review_16_view,
        "review-17" => review_17_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn run_01() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-01")))
}

fn run_03() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-03")))
}

fn run_02() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-02")))
}

fn run_05() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-05")))
}

fn run_06() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-06")))
}

fn run_04() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-04")))
}

fn run_07() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-07")))
}

fn run_08() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-08")))
}

fn run_09() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-09")))
}

fn run_10() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-10")))
}

fn run_11() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-11")))
}

fn run_12() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-12")))
}

fn run_13() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-13")))
}

fn run_14() -> AnyView {
    lazy_demo(|| Box::pin(run_part("run-14")))
}

#[wasm_split(run, fallible)]
fn run_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "run-01" => run_01_view,
        "run-03" => run_03_view,
        "run-02" => run_02_view,
        "run-05" => run_05_view,
        "run-06" => run_06_view,
        "run-04" => run_04_view,
        "run-07" => run_07_view,
        "run-08" => run_08_view,
        "run-09" => run_09_view,
        "run-10" => run_10_view,
        "run-11" => run_11_view,
        "run-12" => run_12_view,
        "run-13" => run_13_view,
        "run-14" => run_14_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn select_01() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-01")))
}

fn select_02() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-02")))
}

fn select_03() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-03")))
}

fn select_04() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-04")))
}

fn select_05() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-05")))
}

fn select_06() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-06")))
}

fn select_07() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-07")))
}

fn select_08() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-08")))
}

fn select_09() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-09")))
}

fn select_10() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-10")))
}

fn select_11() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-11")))
}

fn select_12() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-12")))
}

fn select_13() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-13")))
}

fn select_14() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-14")))
}

fn select_15() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-15")))
}

fn select_16() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-16")))
}

fn select_17() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-17")))
}

fn select_18() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-18")))
}

fn select_19() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-19")))
}

fn select_20() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-20")))
}

fn select_21() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-21")))
}

fn select_22() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-22")))
}

fn select_23() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-23")))
}

fn select_24() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-24")))
}

fn select_25() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-25")))
}

fn select_26() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-26")))
}

fn select_27() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-27")))
}

fn select_28() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-28")))
}

fn select_29() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-29")))
}

fn select_30() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-30")))
}

fn select_31() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-31")))
}

fn select_32() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-32")))
}

fn select_33() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-33")))
}

fn select_34() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-34")))
}

fn select_35() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-35")))
}

fn select_36() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-36")))
}

fn select_37() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-37")))
}

fn select_38() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-38")))
}

fn select_39() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-39")))
}

fn select_40() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-40")))
}

fn select_41() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-41")))
}

fn select_42() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-42")))
}

fn select_43() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-43")))
}

fn select_44() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-44")))
}

fn select_45() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-45")))
}

fn select_46() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-46")))
}

fn select_47() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-47")))
}

fn select_48() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-48")))
}

fn select_49() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-49")))
}

fn select_50() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-50")))
}

fn select_51() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-51")))
}

fn select_52() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-52")))
}

fn select_53() -> AnyView {
    lazy_demo(|| Box::pin(select_part("select-53")))
}

#[wasm_split(select, fallible)]
fn select_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "select-01" => select_01_view,
        "select-02" => select_02_view,
        "select-03" => select_03_view,
        "select-04" => select_04_view,
        "select-05" => select_05_view,
        "select-06" => select_06_view,
        "select-07" => select_07_view,
        "select-08" => select_08_view,
        "select-09" => select_09_view,
        "select-10" => select_10_view,
        "select-11" => select_11_view,
        "select-12" => select_12_view,
        "select-13" => select_13_view,
        "select-14" => select_14_view,
        "select-15" => select_15_view,
        "select-16" => select_16_view,
        "select-17" => select_17_view,
        "select-18" => select_18_view,
        "select-19" => select_19_view,
        "select-20" => select_20_view,
        "select-21" => select_21_view,
        "select-22" => select_22_view,
        "select-23" => select_23_view,
        "select-24" => select_24_view,
        "select-25" => select_25_view,
        "select-26" => select_26_view,
        "select-27" => select_27_view,
        "select-28" => select_28_view,
        "select-29" => select_29_view,
        "select-30" => select_30_view,
        "select-31" => select_31_view,
        "select-32" => select_32_view,
        "select-33" => select_33_view,
        "select-34" => select_34_view,
        "select-35" => select_35_view,
        "select-36" => select_36_view,
        "select-37" => select_37_view,
        "select-38" => select_38_view,
        "select-39" => select_39_view,
        "select-40" => select_40_view,
        "select-41" => select_41_view,
        "select-42" => select_42_view,
        "select-43" => select_43_view,
        "select-44" => select_44_view,
        "select-45" => select_45_view,
        "select-46" => select_46_view,
        "select-47" => select_47_view,
        "select-48" => select_48_view,
        "select-49" => select_49_view,
        "select-50" => select_50_view,
        "select-51" => select_51_view,
        "select-52" => select_52_view,
        "select-53" => select_53_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn slider_01() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-01")))
}

fn slider_02() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-02")))
}

fn slider_03() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-03")))
}

fn slider_04() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-04")))
}

fn slider_05() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-05")))
}

fn slider_06() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-06")))
}

fn slider_07() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-07")))
}

fn slider_08() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-08")))
}

fn slider_09() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-09")))
}

fn slider_10() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-10")))
}

fn slider_11() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-11")))
}

fn slider_12() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-12")))
}

fn slider_13() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-13")))
}

fn slider_14() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-14")))
}

fn slider_15() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-15")))
}

fn slider_16() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-16")))
}

fn slider_17() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-17")))
}

fn slider_18() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-18")))
}

fn slider_19() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-19")))
}

fn slider_20() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-20")))
}

fn slider_21() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-21")))
}

fn slider_22() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-22")))
}

fn slider_23() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-23")))
}

fn slider_24() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-24")))
}

fn slider_25() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-25")))
}

fn slider_26() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-26")))
}

fn slider_27() -> AnyView {
    lazy_demo(|| Box::pin(slider_part("slider-27")))
}

#[wasm_split(slider, fallible)]
fn slider_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "slider-01" => slider_01_view,
        "slider-02" => slider_02_view,
        "slider-03" => slider_03_view,
        "slider-04" => slider_04_view,
        "slider-05" => slider_05_view,
        "slider-06" => slider_06_view,
        "slider-07" => slider_07_view,
        "slider-08" => slider_08_view,
        "slider-09" => slider_09_view,
        "slider-10" => slider_10_view,
        "slider-11" => slider_11_view,
        "slider-12" => slider_12_view,
        "slider-13" => slider_13_view,
        "slider-14" => slider_14_view,
        "slider-15" => slider_15_view,
        "slider-16" => slider_16_view,
        "slider-17" => slider_17_view,
        "slider-18" => slider_18_view,
        "slider-19" => slider_19_view,
        "slider-20" => slider_20_view,
        "slider-21" => slider_21_view,
        "slider-22" => slider_22_view,
        "slider-23" => slider_23_view,
        "slider-24" => slider_24_view,
        "slider-25" => slider_25_view,
        "slider-26" => slider_26_view,
        "slider-27" => slider_27_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn stepper_01() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-01")))
}

fn stepper_02() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-02")))
}

fn stepper_03() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-03")))
}

fn stepper_04() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-04")))
}

fn stepper_05() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-05")))
}

fn stepper_06() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-06")))
}

fn stepper_07() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-07")))
}

fn stepper_08() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-08")))
}

fn stepper_09() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-09")))
}

fn stepper_10() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-10")))
}

fn stepper_11() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-11")))
}

fn stepper_12() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-12")))
}

fn stepper_13() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-13")))
}

fn stepper_14() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-14")))
}

fn stepper_15() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-15")))
}

fn stepper_16() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-16")))
}

fn stepper_17() -> AnyView {
    lazy_demo(|| Box::pin(stepper_part("stepper-17")))
}

#[wasm_split(stepper, fallible)]
fn stepper_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "stepper-01" => stepper_01_view,
        "stepper-02" => stepper_02_view,
        "stepper-03" => stepper_03_view,
        "stepper-04" => stepper_04_view,
        "stepper-05" => stepper_05_view,
        "stepper-06" => stepper_06_view,
        "stepper-07" => stepper_07_view,
        "stepper-08" => stepper_08_view,
        "stepper-09" => stepper_09_view,
        "stepper-10" => stepper_10_view,
        "stepper-11" => stepper_11_view,
        "stepper-12" => stepper_12_view,
        "stepper-13" => stepper_13_view,
        "stepper-14" => stepper_14_view,
        "stepper-15" => stepper_15_view,
        "stepper-16" => stepper_16_view,
        "stepper-17" => stepper_17_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn subtask_01() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-01")))
}

fn subtask_02() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-02")))
}

fn subtask_03() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-03")))
}

fn subtask_04() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-04")))
}

fn subtask_05() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-05")))
}

fn subtask_06() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-06")))
}

fn subtask_07() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-07")))
}

fn subtask_08() -> AnyView {
    lazy_demo(|| Box::pin(subtask_part("subtask-08")))
}

#[wasm_split(subtask, fallible)]
fn subtask_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "subtask-01" => subtask_01_view,
        "subtask-02" => subtask_02_view,
        "subtask-03" => subtask_03_view,
        "subtask-04" => subtask_04_view,
        "subtask-05" => subtask_05_view,
        "subtask-06" => subtask_06_view,
        "subtask-07" => subtask_07_view,
        "subtask-08" => subtask_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn switch_01() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-01")))
}

fn switch_02() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-02")))
}

fn switch_03() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-03")))
}

fn switch_04() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-04")))
}

fn switch_05() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-05")))
}

fn switch_06() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-06")))
}

fn switch_07() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-07")))
}

fn switch_08() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-08")))
}

fn switch_09() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-09")))
}

fn switch_10() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-10")))
}

fn switch_11() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-11")))
}

fn switch_12() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-12")))
}

fn switch_13() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-13")))
}

fn switch_14() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-14")))
}

fn switch_15() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-15")))
}

fn switch_16() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-16")))
}

fn switch_17() -> AnyView {
    lazy_demo(|| Box::pin(switch_part("switch-17")))
}

#[wasm_split(switch, fallible)]
fn switch_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "switch-01" => switch_01_view,
        "switch-02" => switch_02_view,
        "switch-03" => switch_03_view,
        "switch-04" => switch_04_view,
        "switch-05" => switch_05_view,
        "switch-06" => switch_06_view,
        "switch-07" => switch_07_view,
        "switch-08" => switch_08_view,
        "switch-09" => switch_09_view,
        "switch-10" => switch_10_view,
        "switch-11" => switch_11_view,
        "switch-12" => switch_12_view,
        "switch-13" => switch_13_view,
        "switch-14" => switch_14_view,
        "switch-15" => switch_15_view,
        "switch-16" => switch_16_view,
        "switch-17" => switch_17_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn table_01() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-01")))
}

fn table_02() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-02")))
}

fn table_03() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-03")))
}

fn table_04() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-04")))
}

fn table_05() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-05")))
}

fn table_06() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-06")))
}

fn table_07() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-07")))
}

fn table_08() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-08")))
}

fn table_09() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-09")))
}

fn table_10() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-10")))
}

fn table_11() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-11")))
}

fn table_12() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-12")))
}

fn table_13() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-13")))
}

fn table_14() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-14")))
}

fn table_15() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-15")))
}

fn table_16() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-16")))
}

fn table_17() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-17")))
}

fn table_18() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-18")))
}

fn table_19() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-19")))
}

fn table_20() -> AnyView {
    lazy_demo(|| Box::pin(table_part("table-20")))
}

#[wasm_split(table, fallible)]
fn table_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "table-01" => table_01_view,
        "table-02" => table_02_view,
        "table-03" => table_03_view,
        "table-04" => table_04_view,
        "table-05" => table_05_view,
        "table-06" => table_06_view,
        "table-07" => table_07_view,
        "table-08" => table_08_view,
        "table-09" => table_09_view,
        "table-10" => table_10_view,
        "table-11" => table_11_view,
        "table-12" => table_12_view,
        "table-13" => table_13_view,
        "table-14" => table_14_view,
        "table-15" => table_15_view,
        "table-16" => table_16_view,
        "table-17" => table_17_view,
        "table-18" => table_18_view,
        "table-19" => table_19_view,
        "table-20" => table_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn tabs_01() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-01")))
}

fn tabs_02() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-02")))
}

fn tabs_03() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-03")))
}

fn tabs_04() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-04")))
}

fn tabs_05() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-05")))
}

fn tabs_06() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-06")))
}

fn tabs_07() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-07")))
}

fn tabs_08() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-08")))
}

fn tabs_09() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-09")))
}

fn tabs_10() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-10")))
}

fn tabs_11() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-11")))
}

fn tabs_12() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-12")))
}

fn tabs_13() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-13")))
}

fn tabs_14() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-14")))
}

fn tabs_15() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-15")))
}

fn tabs_16() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-16")))
}

fn tabs_17() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-17")))
}

fn tabs_18() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-18")))
}

fn tabs_19() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-19")))
}

fn tabs_20() -> AnyView {
    lazy_demo(|| Box::pin(tabs_part("tabs-20")))
}

#[wasm_split(tabs, fallible)]
fn tabs_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "tabs-01" => tabs_01_view,
        "tabs-02" => tabs_02_view,
        "tabs-03" => tabs_03_view,
        "tabs-04" => tabs_04_view,
        "tabs-05" => tabs_05_view,
        "tabs-06" => tabs_06_view,
        "tabs-07" => tabs_07_view,
        "tabs-08" => tabs_08_view,
        "tabs-09" => tabs_09_view,
        "tabs-10" => tabs_10_view,
        "tabs-11" => tabs_11_view,
        "tabs-12" => tabs_12_view,
        "tabs-13" => tabs_13_view,
        "tabs-14" => tabs_14_view,
        "tabs-15" => tabs_15_view,
        "tabs-16" => tabs_16_view,
        "tabs-17" => tabs_17_view,
        "tabs-18" => tabs_18_view,
        "tabs-19" => tabs_19_view,
        "tabs-20" => tabs_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn teams_01() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-01")))
}

fn teams_02() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-02")))
}

fn teams_03() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-03")))
}

fn teams_04() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-04")))
}

fn teams_05() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-05")))
}

fn teams_06() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-06")))
}

fn teams_07() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-07")))
}

fn teams_08() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-08")))
}

fn teams_09() -> AnyView {
    lazy_demo(|| Box::pin(teams_part("teams-09")))
}

#[wasm_split(teams, fallible)]
fn teams_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "teams-01" => teams_01_view,
        "teams-02" => teams_02_view,
        "teams-03" => teams_03_view,
        "teams-04" => teams_04_view,
        "teams-05" => teams_05_view,
        "teams-06" => teams_06_view,
        "teams-07" => teams_07_view,
        "teams-08" => teams_08_view,
        "teams-09" => teams_09_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn text_effect_01() -> AnyView {
    lazy_demo(|| Box::pin(text_effect_part("text-effect-01")))
}

fn text_effect_02() -> AnyView {
    lazy_demo(|| Box::pin(text_effect_part("text-effect-02")))
}

fn text_effect_03() -> AnyView {
    lazy_demo(|| Box::pin(text_effect_part("text-effect-03")))
}

fn text_effect_04() -> AnyView {
    lazy_demo(|| Box::pin(text_effect_part("text-effect-04")))
}

fn text_effect_05() -> AnyView {
    lazy_demo(|| Box::pin(text_effect_part("text-effect-05")))
}

fn text_effect_06() -> AnyView {
    lazy_demo(|| Box::pin(text_effect_part("text-effect-06")))
}

#[wasm_split(text_effect, fallible)]
fn text_effect_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "text-effect-01" => text_effect_01_view,
        "text-effect-02" => text_effect_02_view,
        "text-effect-03" => text_effect_03_view,
        "text-effect-04" => text_effect_04_view,
        "text-effect-05" => text_effect_05_view,
        "text-effect-06" => text_effect_06_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn textarea_01() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-01")))
}

fn textarea_02() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-02")))
}

fn textarea_03() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-03")))
}

fn textarea_04() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-04")))
}

fn textarea_05() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-05")))
}

fn textarea_06() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-06")))
}

fn textarea_07() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-07")))
}

fn textarea_08() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-08")))
}

fn textarea_09() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-09")))
}

fn textarea_10() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-10")))
}

fn textarea_11() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-11")))
}

fn textarea_12() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-12")))
}

fn textarea_13() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-13")))
}

fn textarea_14() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-14")))
}

fn textarea_15() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-15")))
}

fn textarea_16() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-16")))
}

fn textarea_17() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-17")))
}

fn textarea_18() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-18")))
}

fn textarea_19() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-19")))
}

fn textarea_20() -> AnyView {
    lazy_demo(|| Box::pin(textarea_part("textarea-20")))
}

#[wasm_split(textarea, fallible)]
fn textarea_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "textarea-01" => textarea_01_view,
        "textarea-02" => textarea_02_view,
        "textarea-03" => textarea_03_view,
        "textarea-04" => textarea_04_view,
        "textarea-05" => textarea_05_view,
        "textarea-06" => textarea_06_view,
        "textarea-07" => textarea_07_view,
        "textarea-08" => textarea_08_view,
        "textarea-09" => textarea_09_view,
        "textarea-10" => textarea_10_view,
        "textarea-11" => textarea_11_view,
        "textarea-12" => textarea_12_view,
        "textarea-13" => textarea_13_view,
        "textarea-14" => textarea_14_view,
        "textarea-15" => textarea_15_view,
        "textarea-16" => textarea_16_view,
        "textarea-17" => textarea_17_view,
        "textarea-18" => textarea_18_view,
        "textarea-19" => textarea_19_view,
        "textarea-20" => textarea_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn timeline_01() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-01")))
}

fn timeline_02() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-02")))
}

fn timeline_03() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-03")))
}

fn timeline_04() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-04")))
}

fn timeline_05() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-05")))
}

fn timeline_06() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-06")))
}

fn timeline_07() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-07")))
}

fn timeline_08() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-08")))
}

fn timeline_09() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-09")))
}

fn timeline_10() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-10")))
}

fn timeline_11() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-11")))
}

fn timeline_12() -> AnyView {
    lazy_demo(|| Box::pin(timeline_part("timeline-12")))
}

#[wasm_split(timeline, fallible)]
fn timeline_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "timeline-01" => timeline_01_view,
        "timeline-02" => timeline_02_view,
        "timeline-03" => timeline_03_view,
        "timeline-04" => timeline_04_view,
        "timeline-05" => timeline_05_view,
        "timeline-06" => timeline_06_view,
        "timeline-07" => timeline_07_view,
        "timeline-08" => timeline_08_view,
        "timeline-09" => timeline_09_view,
        "timeline-10" => timeline_10_view,
        "timeline-11" => timeline_11_view,
        "timeline-12" => timeline_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn tooltip_01() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-01")))
}

fn tooltip_02() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-02")))
}

fn tooltip_03() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-03")))
}

fn tooltip_04() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-04")))
}

fn tooltip_05() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-05")))
}

fn tooltip_06() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-06")))
}

fn tooltip_07() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-07")))
}

fn tooltip_08() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-08")))
}

fn tooltip_09() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-09")))
}

fn tooltip_10() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-10")))
}

fn tooltip_11() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-11")))
}

fn tooltip_12() -> AnyView {
    lazy_demo(|| Box::pin(tooltip_part("tooltip-12")))
}

#[wasm_split(tooltip, fallible)]
fn tooltip_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "tooltip-01" => tooltip_01_view,
        "tooltip-02" => tooltip_02_view,
        "tooltip-03" => tooltip_03_view,
        "tooltip-04" => tooltip_04_view,
        "tooltip-05" => tooltip_05_view,
        "tooltip-06" => tooltip_06_view,
        "tooltip-07" => tooltip_07_view,
        "tooltip-08" => tooltip_08_view,
        "tooltip-09" => tooltip_09_view,
        "tooltip-10" => tooltip_10_view,
        "tooltip-11" => tooltip_11_view,
        "tooltip-12" => tooltip_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn tree_01() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-01")))
}

fn tree_02() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-02")))
}

fn tree_03() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-03")))
}

fn tree_04() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-04")))
}

fn tree_05() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-05")))
}

fn tree_06() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-06")))
}

fn tree_07() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-07")))
}

fn tree_08() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-08")))
}

fn tree_09() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-09")))
}

fn tree_10() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-10")))
}

fn tree_11() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-11")))
}

fn tree_12() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-12")))
}

fn tree_13() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-13")))
}

fn tree_14() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-14")))
}

fn tree_15() -> AnyView {
    lazy_demo(|| Box::pin(tree_part("tree-15")))
}

#[wasm_split(tree, fallible)]
fn tree_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "tree-01" => tree_01_view,
        "tree-02" => tree_02_view,
        "tree-03" => tree_03_view,
        "tree-04" => tree_04_view,
        "tree-05" => tree_05_view,
        "tree-06" => tree_06_view,
        "tree-07" => tree_07_view,
        "tree-08" => tree_08_view,
        "tree-09" => tree_09_view,
        "tree-10" => tree_10_view,
        "tree-11" => tree_11_view,
        "tree-12" => tree_12_view,
        "tree-13" => tree_13_view,
        "tree-14" => tree_14_view,
        "tree-15" => tree_15_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn voice_01() -> AnyView {
    lazy_demo(|| Box::pin(voice_part("voice-01")))
}

fn voice_02() -> AnyView {
    lazy_demo(|| Box::pin(voice_part("voice-02")))
}

fn voice_03() -> AnyView {
    lazy_demo(|| Box::pin(voice_part("voice-03")))
}

fn voice_04() -> AnyView {
    lazy_demo(|| Box::pin(voice_part("voice-04")))
}

fn voice_05() -> AnyView {
    lazy_demo(|| Box::pin(voice_part("voice-05")))
}

#[wasm_split(voice, fallible)]
fn voice_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "voice-01" => voice_01_view,
        "voice-02" => voice_02_view,
        "voice-03" => voice_03_view,
        "voice-04" => voice_04_view,
        "voice-05" => voice_05_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn ai_studio_01() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-01")))
}

fn ai_studio_02() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-02")))
}

fn ai_studio_03() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-03")))
}

fn ai_studio_04() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-04")))
}

fn ai_studio_05() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-05")))
}

fn ai_studio_06() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-06")))
}

fn ai_studio_07() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-07")))
}

fn ai_studio_08() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-08")))
}

fn ai_studio_09() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-09")))
}

fn ai_studio_10() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-10")))
}

fn ai_studio_11() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-11")))
}

fn ai_studio_12() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-12")))
}

fn ai_studio_13() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-13")))
}

fn ai_studio_14() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-14")))
}

fn ai_studio_15() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-15")))
}

fn ai_studio_16() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-16")))
}

fn ai_studio_17() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-17")))
}

fn ai_studio_18() -> AnyView {
    lazy_demo(|| Box::pin(ai_studio_part("ai-studio-18")))
}

#[wasm_split(ai_studio, fallible)]
fn ai_studio_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "ai-studio-01" => ai_studio_01_view,
        "ai-studio-02" => ai_studio_02_view,
        "ai-studio-03" => ai_studio_03_view,
        "ai-studio-04" => ai_studio_04_view,
        "ai-studio-05" => ai_studio_05_view,
        "ai-studio-06" => ai_studio_06_view,
        "ai-studio-07" => ai_studio_07_view,
        "ai-studio-08" => ai_studio_08_view,
        "ai-studio-09" => ai_studio_09_view,
        "ai-studio-10" => ai_studio_10_view,
        "ai-studio-11" => ai_studio_11_view,
        "ai-studio-12" => ai_studio_12_view,
        "ai-studio-13" => ai_studio_13_view,
        "ai-studio-14" => ai_studio_14_view,
        "ai-studio-15" => ai_studio_15_view,
        "ai-studio-16" => ai_studio_16_view,
        "ai-studio-17" => ai_studio_17_view,
        "ai-studio-18" => ai_studio_18_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn assistant_01() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-01")))
}

fn assistant_02() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-02")))
}

fn assistant_03() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-03")))
}

fn assistant_04() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-04")))
}

fn assistant_05() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-05")))
}

fn assistant_06() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-06")))
}

fn assistant_07() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-07")))
}

fn assistant_08() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-08")))
}

fn assistant_09() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-09")))
}

fn assistant_10() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-10")))
}

fn assistant_11() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-11")))
}

fn assistant_12() -> AnyView {
    lazy_demo(|| Box::pin(assistant_part("assistant-12")))
}

#[wasm_split(assistant, fallible)]
fn assistant_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "assistant-01" => assistant_01_view,
        "assistant-02" => assistant_02_view,
        "assistant-03" => assistant_03_view,
        "assistant-04" => assistant_04_view,
        "assistant-05" => assistant_05_view,
        "assistant-06" => assistant_06_view,
        "assistant-07" => assistant_07_view,
        "assistant-08" => assistant_08_view,
        "assistant-09" => assistant_09_view,
        "assistant-10" => assistant_10_view,
        "assistant-11" => assistant_11_view,
        "assistant-12" => assistant_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn audio_player_01() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-01")))
}

fn audio_player_02() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-02")))
}

fn audio_player_03() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-03")))
}

fn audio_player_04() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-04")))
}

fn audio_player_05() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-05")))
}

fn audio_player_06() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-06")))
}

fn audio_player_07() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-07")))
}

fn audio_player_08() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-08")))
}

fn audio_player_09() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-09")))
}

fn audio_player_10() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-10")))
}

fn audio_player_11() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-11")))
}

fn audio_player_12() -> AnyView {
    lazy_demo(|| Box::pin(audio_player_part("audio-player-12")))
}

#[wasm_split(audio_player, fallible)]
fn audio_player_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "audio-player-01" => audio_player_01_view,
        "audio-player-02" => audio_player_02_view,
        "audio-player-03" => audio_player_03_view,
        "audio-player-04" => audio_player_04_view,
        "audio-player-05" => audio_player_05_view,
        "audio-player-06" => audio_player_06_view,
        "audio-player-07" => audio_player_07_view,
        "audio-player-08" => audio_player_08_view,
        "audio-player-09" => audio_player_09_view,
        "audio-player-10" => audio_player_10_view,
        "audio-player-11" => audio_player_11_view,
        "audio-player-12" => audio_player_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn auth_kit_01() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-01")))
}

fn auth_kit_02() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-02")))
}

fn auth_kit_03() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-03")))
}

fn auth_kit_04() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-04")))
}

fn auth_kit_05() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-05")))
}

fn auth_kit_06() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-06")))
}

fn auth_kit_07() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-07")))
}

fn auth_kit_08() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-08")))
}

fn auth_kit_09() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-09")))
}

fn auth_kit_10() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-10")))
}

fn auth_kit_11() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-11")))
}

fn auth_kit_12() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-12")))
}

fn auth_kit_13() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-13")))
}

fn auth_kit_14() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-14")))
}

fn auth_kit_15() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-15")))
}

fn auth_kit_16() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-16")))
}

fn auth_kit_17() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-17")))
}

fn auth_kit_18() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-18")))
}

fn auth_kit_19() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-19")))
}

fn auth_kit_20() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-20")))
}

fn auth_kit_21() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-21")))
}

fn auth_kit_22() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-22")))
}

fn auth_kit_23() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-23")))
}

fn auth_kit_24() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-24")))
}

fn auth_kit_25() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-25")))
}

fn auth_kit_26() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-26")))
}

fn auth_kit_27() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-27")))
}

fn auth_kit_28() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-28")))
}

fn auth_kit_29() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-29")))
}

fn auth_kit_30() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-30")))
}

fn auth_kit_31() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-31")))
}

fn auth_kit_32() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-32")))
}

fn auth_kit_33() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-33")))
}

fn auth_kit_34() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-34")))
}

fn auth_kit_35() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-35")))
}

fn auth_kit_36() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-36")))
}

fn auth_kit_37() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-37")))
}

fn auth_kit_38() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-38")))
}

fn auth_kit_39() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-39")))
}

fn auth_kit_40() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-40")))
}

fn auth_kit_41() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-41")))
}

fn auth_kit_42() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-42")))
}

fn auth_kit_43() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-43")))
}

fn auth_kit_44() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-44")))
}

fn auth_kit_45() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-45")))
}

fn auth_kit_46() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-46")))
}

fn auth_kit_47() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-47")))
}

fn auth_kit_48() -> AnyView {
    lazy_demo(|| Box::pin(auth_kit_part("auth-kit-48")))
}

#[wasm_split(auth_kit, fallible)]
fn auth_kit_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "auth-kit-01" => auth_kit_01_view,
        "auth-kit-02" => auth_kit_02_view,
        "auth-kit-03" => auth_kit_03_view,
        "auth-kit-04" => auth_kit_04_view,
        "auth-kit-05" => auth_kit_05_view,
        "auth-kit-06" => auth_kit_06_view,
        "auth-kit-07" => auth_kit_07_view,
        "auth-kit-08" => auth_kit_08_view,
        "auth-kit-09" => auth_kit_09_view,
        "auth-kit-10" => auth_kit_10_view,
        "auth-kit-11" => auth_kit_11_view,
        "auth-kit-12" => auth_kit_12_view,
        "auth-kit-13" => auth_kit_13_view,
        "auth-kit-14" => auth_kit_14_view,
        "auth-kit-15" => auth_kit_15_view,
        "auth-kit-16" => auth_kit_16_view,
        "auth-kit-17" => auth_kit_17_view,
        "auth-kit-18" => auth_kit_18_view,
        "auth-kit-19" => auth_kit_19_view,
        "auth-kit-20" => auth_kit_20_view,
        "auth-kit-21" => auth_kit_21_view,
        "auth-kit-22" => auth_kit_22_view,
        "auth-kit-23" => auth_kit_23_view,
        "auth-kit-24" => auth_kit_24_view,
        "auth-kit-25" => auth_kit_25_view,
        "auth-kit-26" => auth_kit_26_view,
        "auth-kit-27" => auth_kit_27_view,
        "auth-kit-28" => auth_kit_28_view,
        "auth-kit-29" => auth_kit_29_view,
        "auth-kit-30" => auth_kit_30_view,
        "auth-kit-31" => auth_kit_31_view,
        "auth-kit-32" => auth_kit_32_view,
        "auth-kit-33" => auth_kit_33_view,
        "auth-kit-34" => auth_kit_34_view,
        "auth-kit-35" => auth_kit_35_view,
        "auth-kit-36" => auth_kit_36_view,
        "auth-kit-37" => auth_kit_37_view,
        "auth-kit-38" => auth_kit_38_view,
        "auth-kit-39" => auth_kit_39_view,
        "auth-kit-40" => auth_kit_40_view,
        "auth-kit-41" => auth_kit_41_view,
        "auth-kit-42" => auth_kit_42_view,
        "auth-kit-43" => auth_kit_43_view,
        "auth-kit-44" => auth_kit_44_view,
        "auth-kit-45" => auth_kit_45_view,
        "auth-kit-46" => auth_kit_46_view,
        "auth-kit-47" => auth_kit_47_view,
        "auth-kit-48" => auth_kit_48_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn avatar_generator_01() -> AnyView {
    lazy_demo(|| Box::pin(avatar_generator_part("avatar-generator-01")))
}

fn avatar_generator_02() -> AnyView {
    lazy_demo(|| Box::pin(avatar_generator_part("avatar-generator-02")))
}

fn avatar_generator_03() -> AnyView {
    lazy_demo(|| Box::pin(avatar_generator_part("avatar-generator-03")))
}

fn avatar_generator_04() -> AnyView {
    lazy_demo(|| Box::pin(avatar_generator_part("avatar-generator-04")))
}

fn avatar_generator_05() -> AnyView {
    lazy_demo(|| Box::pin(avatar_generator_part("avatar-generator-05")))
}

fn avatar_generator_06() -> AnyView {
    lazy_demo(|| Box::pin(avatar_generator_part("avatar-generator-06")))
}

#[wasm_split(avatar_generator, fallible)]
fn avatar_generator_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "avatar-generator-01" => avatar_generator_01_view,
        "avatar-generator-02" => avatar_generator_02_view,
        "avatar-generator-03" => avatar_generator_03_view,
        "avatar-generator-04" => avatar_generator_04_view,
        "avatar-generator-05" => avatar_generator_05_view,
        "avatar-generator-06" => avatar_generator_06_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn carousel_01() -> AnyView {
    lazy_demo(|| Box::pin(carousel_part("carousel-01")))
}

fn carousel_02() -> AnyView {
    lazy_demo(|| Box::pin(carousel_part("carousel-02")))
}

fn carousel_03() -> AnyView {
    lazy_demo(|| Box::pin(carousel_part("carousel-03")))
}

fn carousel_04() -> AnyView {
    lazy_demo(|| Box::pin(carousel_part("carousel-04")))
}

#[wasm_split(carousel, fallible)]
fn carousel_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "carousel-01" => carousel_01_view,
        "carousel-02" => carousel_02_view,
        "carousel-03" => carousel_03_view,
        "carousel-04" => carousel_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn cascader_01() -> AnyView {
    lazy_demo(|| Box::pin(cascader_part("cascader-01")))
}

fn cascader_02() -> AnyView {
    lazy_demo(|| Box::pin(cascader_part("cascader-02")))
}

fn cascader_03() -> AnyView {
    lazy_demo(|| Box::pin(cascader_part("cascader-03")))
}

fn cascader_04() -> AnyView {
    lazy_demo(|| Box::pin(cascader_part("cascader-04")))
}

#[wasm_split(cascader, fallible)]
fn cascader_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "cascader-01" => cascader_01_view,
        "cascader-02" => cascader_02_view,
        "cascader-03" => cascader_03_view,
        "cascader-04" => cascader_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn color_picker_01() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-01")))
}

fn color_picker_02() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-02")))
}

fn color_picker_03() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-03")))
}

fn color_picker_04() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-04")))
}

fn color_picker_05() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-05")))
}

fn color_picker_06() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-06")))
}

fn color_picker_07() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-07")))
}

fn color_picker_08() -> AnyView {
    lazy_demo(|| Box::pin(color_picker_part("color-picker-08")))
}

#[wasm_split(color_picker, fallible)]
fn color_picker_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "color-picker-01" => color_picker_01_view,
        "color-picker-02" => color_picker_02_view,
        "color-picker-03" => color_picker_03_view,
        "color-picker-04" => color_picker_04_view,
        "color-picker-05" => color_picker_05_view,
        "color-picker-06" => color_picker_06_view,
        "color-picker-07" => color_picker_07_view,
        "color-picker-08" => color_picker_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn command_palette_01() -> AnyView {
    lazy_demo(|| Box::pin(command_palette_part("command-palette-01")))
}

fn command_palette_02() -> AnyView {
    lazy_demo(|| Box::pin(command_palette_part("command-palette-02")))
}

fn command_palette_03() -> AnyView {
    lazy_demo(|| Box::pin(command_palette_part("command-palette-03")))
}

fn command_palette_04() -> AnyView {
    lazy_demo(|| Box::pin(command_palette_part("command-palette-04")))
}

fn command_palette_05() -> AnyView {
    lazy_demo(|| Box::pin(command_palette_part("command-palette-05")))
}

fn command_palette_06() -> AnyView {
    lazy_demo(|| Box::pin(command_palette_part("command-palette-06")))
}

#[wasm_split(command_palette, fallible)]
fn command_palette_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "command-palette-01" => command_palette_01_view,
        "command-palette-02" => command_palette_02_view,
        "command-palette-03" => command_palette_03_view,
        "command-palette-04" => command_palette_04_view,
        "command-palette-05" => command_palette_05_view,
        "command-palette-06" => command_palette_06_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn context_menu_01() -> AnyView {
    lazy_demo(|| Box::pin(context_menu_part("context-menu-01")))
}

fn context_menu_02() -> AnyView {
    lazy_demo(|| Box::pin(context_menu_part("context-menu-02")))
}

fn context_menu_03() -> AnyView {
    lazy_demo(|| Box::pin(context_menu_part("context-menu-03")))
}

fn context_menu_04() -> AnyView {
    lazy_demo(|| Box::pin(context_menu_part("context-menu-04")))
}

#[wasm_split(context_menu, fallible)]
fn context_menu_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "context-menu-01" => context_menu_01_view,
        "context-menu-02" => context_menu_02_view,
        "context-menu-03" => context_menu_03_view,
        "context-menu-04" => context_menu_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn crypto_01() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-01")))
}

fn crypto_02() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-02")))
}

fn crypto_03() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-03")))
}

fn crypto_04() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-04")))
}

fn crypto_05() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-05")))
}

fn crypto_06() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-06")))
}

fn crypto_07() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-07")))
}

fn crypto_08() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-08")))
}

fn crypto_09() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-09")))
}

fn crypto_10() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-10")))
}

fn crypto_11() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-11")))
}

fn crypto_12() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-12")))
}

fn crypto_13() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-13")))
}

fn crypto_14() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-14")))
}

fn crypto_15() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-15")))
}

fn crypto_16() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-16")))
}

fn crypto_17() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-17")))
}

fn crypto_18() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-18")))
}

fn crypto_19() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-19")))
}

fn crypto_20() -> AnyView {
    lazy_demo(|| Box::pin(crypto_part("crypto-20")))
}

#[wasm_split(crypto, fallible)]
fn crypto_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "crypto-01" => crypto_01_view,
        "crypto-02" => crypto_02_view,
        "crypto-03" => crypto_03_view,
        "crypto-04" => crypto_04_view,
        "crypto-05" => crypto_05_view,
        "crypto-06" => crypto_06_view,
        "crypto-07" => crypto_07_view,
        "crypto-08" => crypto_08_view,
        "crypto-09" => crypto_09_view,
        "crypto-10" => crypto_10_view,
        "crypto-11" => crypto_11_view,
        "crypto-12" => crypto_12_view,
        "crypto-13" => crypto_13_view,
        "crypto-14" => crypto_14_view,
        "crypto-15" => crypto_15_view,
        "crypto-16" => crypto_16_view,
        "crypto-17" => crypto_17_view,
        "crypto-18" => crypto_18_view,
        "crypto-19" => crypto_19_view,
        "crypto-20" => crypto_20_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn data_grid_01() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-01")))
}

fn data_grid_02() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-02")))
}

fn data_grid_03() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-03")))
}

fn data_grid_04() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-04")))
}

fn data_grid_05() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-05")))
}

fn data_grid_06() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-06")))
}

fn data_grid_07() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-07")))
}

fn data_grid_08() -> AnyView {
    lazy_demo(|| Box::pin(data_grid_part("data-grid-08")))
}

#[wasm_split(data_grid, fallible)]
fn data_grid_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "data-grid-01" => data_grid_01_view,
        "data-grid-02" => data_grid_02_view,
        "data-grid-03" => data_grid_03_view,
        "data-grid-04" => data_grid_04_view,
        "data-grid-05" => data_grid_05_view,
        "data-grid-06" => data_grid_06_view,
        "data-grid-07" => data_grid_07_view,
        "data-grid-08" => data_grid_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn diff_viewer_01() -> AnyView {
    lazy_demo(|| Box::pin(diff_viewer_part("diff-viewer-01")))
}

fn diff_viewer_02() -> AnyView {
    lazy_demo(|| Box::pin(diff_viewer_part("diff-viewer-02")))
}

fn diff_viewer_03() -> AnyView {
    lazy_demo(|| Box::pin(diff_viewer_part("diff-viewer-03")))
}

fn diff_viewer_04() -> AnyView {
    lazy_demo(|| Box::pin(diff_viewer_part("diff-viewer-04")))
}

#[wasm_split(diff_viewer, fallible)]
fn diff_viewer_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "diff-viewer-01" => diff_viewer_01_view,
        "diff-viewer-02" => diff_viewer_02_view,
        "diff-viewer-03" => diff_viewer_03_view,
        "diff-viewer-04" => diff_viewer_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn dock_01() -> AnyView {
    lazy_demo(|| Box::pin(dock_part("dock-01")))
}

fn dock_02() -> AnyView {
    lazy_demo(|| Box::pin(dock_part("dock-02")))
}

fn dock_03() -> AnyView {
    lazy_demo(|| Box::pin(dock_part("dock-03")))
}

fn dock_04() -> AnyView {
    lazy_demo(|| Box::pin(dock_part("dock-04")))
}

#[wasm_split(dock, fallible)]
fn dock_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "dock-01" => dock_01_view,
        "dock-02" => dock_02_view,
        "dock-03" => dock_03_view,
        "dock-04" => dock_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn drawer_01() -> AnyView {
    lazy_demo(|| Box::pin(drawer_part("drawer-01")))
}

fn drawer_02() -> AnyView {
    lazy_demo(|| Box::pin(drawer_part("drawer-02")))
}

fn drawer_03() -> AnyView {
    lazy_demo(|| Box::pin(drawer_part("drawer-03")))
}

fn drawer_04() -> AnyView {
    lazy_demo(|| Box::pin(drawer_part("drawer-04")))
}

#[wasm_split(drawer, fallible)]
fn drawer_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "drawer-01" => drawer_01_view,
        "drawer-02" => drawer_02_view,
        "drawer-03" => drawer_03_view,
        "drawer-04" => drawer_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn editor_01() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-01")))
}

fn editor_02() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-02")))
}

fn editor_03() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-03")))
}

fn editor_04() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-04")))
}

fn editor_05() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-05")))
}

fn editor_06() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-06")))
}

fn editor_07() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-07")))
}

fn editor_08() -> AnyView {
    lazy_demo(|| Box::pin(editor_part("editor-08")))
}

#[wasm_split(editor, fallible)]
fn editor_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "editor-01" => editor_01_view,
        "editor-02" => editor_02_view,
        "editor-03" => editor_03_view,
        "editor-04" => editor_04_view,
        "editor-05" => editor_05_view,
        "editor-06" => editor_06_view,
        "editor-07" => editor_07_view,
        "editor-08" => editor_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn emoji_picker_01() -> AnyView {
    lazy_demo(|| Box::pin(emoji_picker_part("emoji-picker-01")))
}

fn emoji_picker_02() -> AnyView {
    lazy_demo(|| Box::pin(emoji_picker_part("emoji-picker-02")))
}

fn emoji_picker_03() -> AnyView {
    lazy_demo(|| Box::pin(emoji_picker_part("emoji-picker-03")))
}

fn emoji_picker_04() -> AnyView {
    lazy_demo(|| Box::pin(emoji_picker_part("emoji-picker-04")))
}

#[wasm_split(emoji_picker, fallible)]
fn emoji_picker_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "emoji-picker-01" => emoji_picker_01_view,
        "emoji-picker-02" => emoji_picker_02_view,
        "emoji-picker-03" => emoji_picker_03_view,
        "emoji-picker-04" => emoji_picker_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn gantt_01() -> AnyView {
    lazy_demo(|| Box::pin(gantt_part("gantt-01")))
}

fn gantt_02() -> AnyView {
    lazy_demo(|| Box::pin(gantt_part("gantt-02")))
}

fn gantt_03() -> AnyView {
    lazy_demo(|| Box::pin(gantt_part("gantt-03")))
}

fn gantt_04() -> AnyView {
    lazy_demo(|| Box::pin(gantt_part("gantt-04")))
}

#[wasm_split(gantt, fallible)]
fn gantt_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "gantt-01" => gantt_01_view,
        "gantt-02" => gantt_02_view,
        "gantt-03" => gantt_03_view,
        "gantt-04" => gantt_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn kanban_01() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-01")))
}

fn kanban_02() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-02")))
}

fn kanban_03() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-03")))
}

fn kanban_04() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-04")))
}

fn kanban_05() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-05")))
}

fn kanban_06() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-06")))
}

fn kanban_07() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-07")))
}

fn kanban_08() -> AnyView {
    lazy_demo(|| Box::pin(kanban_part("kanban-08")))
}

#[wasm_split(kanban, fallible)]
fn kanban_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "kanban-01" => kanban_01_view,
        "kanban-02" => kanban_02_view,
        "kanban-03" => kanban_03_view,
        "kanban-04" => kanban_04_view,
        "kanban-05" => kanban_05_view,
        "kanban-06" => kanban_06_view,
        "kanban-07" => kanban_07_view,
        "kanban-08" => kanban_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn menubar_01() -> AnyView {
    lazy_demo(|| Box::pin(menubar_part("menubar-01")))
}

fn menubar_02() -> AnyView {
    lazy_demo(|| Box::pin(menubar_part("menubar-02")))
}

fn menubar_03() -> AnyView {
    lazy_demo(|| Box::pin(menubar_part("menubar-03")))
}

fn menubar_04() -> AnyView {
    lazy_demo(|| Box::pin(menubar_part("menubar-04")))
}

#[wasm_split(menubar, fallible)]
fn menubar_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "menubar-01" => menubar_01_view,
        "menubar-02" => menubar_02_view,
        "menubar-03" => menubar_03_view,
        "menubar-04" => menubar_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn notes_01() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-01")))
}

fn notes_02() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-02")))
}

fn notes_03() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-03")))
}

fn notes_04() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-04")))
}

fn notes_05() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-05")))
}

fn notes_06() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-06")))
}

fn notes_07() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-07")))
}

fn notes_08() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-08")))
}

fn notes_09() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-09")))
}

fn notes_10() -> AnyView {
    lazy_demo(|| Box::pin(notes_part("notes-10")))
}

#[wasm_split(notes, fallible)]
fn notes_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "notes-01" => notes_01_view,
        "notes-02" => notes_02_view,
        "notes-03" => notes_03_view,
        "notes-04" => notes_04_view,
        "notes-05" => notes_05_view,
        "notes-06" => notes_06_view,
        "notes-07" => notes_07_view,
        "notes-08" => notes_08_view,
        "notes-09" => notes_09_view,
        "notes-10" => notes_10_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn number_field_01() -> AnyView {
    lazy_demo(|| Box::pin(number_field_part("number-field-01")))
}

fn number_field_02() -> AnyView {
    lazy_demo(|| Box::pin(number_field_part("number-field-02")))
}

fn number_field_03() -> AnyView {
    lazy_demo(|| Box::pin(number_field_part("number-field-03")))
}

fn number_field_04() -> AnyView {
    lazy_demo(|| Box::pin(number_field_part("number-field-04")))
}

#[wasm_split(number_field, fallible)]
fn number_field_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "number-field-01" => number_field_01_view,
        "number-field-02" => number_field_02_view,
        "number-field-03" => number_field_03_view,
        "number-field-04" => number_field_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn payment_01() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-01")))
}

fn payment_02() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-02")))
}

fn payment_03() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-03")))
}

fn payment_04() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-04")))
}

fn payment_05() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-05")))
}

fn payment_06() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-06")))
}

fn payment_07() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-07")))
}

fn payment_08() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-08")))
}

fn payment_09() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-09")))
}

fn payment_10() -> AnyView {
    lazy_demo(|| Box::pin(payment_part("payment-10")))
}

#[wasm_split(payment, fallible)]
fn payment_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "payment-01" => payment_01_view,
        "payment-02" => payment_02_view,
        "payment-03" => payment_03_view,
        "payment-04" => payment_04_view,
        "payment-05" => payment_05_view,
        "payment-06" => payment_06_view,
        "payment-07" => payment_07_view,
        "payment-08" => payment_08_view,
        "payment-09" => payment_09_view,
        "payment-10" => payment_10_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn phone_input_01() -> AnyView {
    lazy_demo(|| Box::pin(phone_input_part("phone-input-01")))
}

fn phone_input_02() -> AnyView {
    lazy_demo(|| Box::pin(phone_input_part("phone-input-02")))
}

fn phone_input_03() -> AnyView {
    lazy_demo(|| Box::pin(phone_input_part("phone-input-03")))
}

fn phone_input_04() -> AnyView {
    lazy_demo(|| Box::pin(phone_input_part("phone-input-04")))
}

#[wasm_split(phone_input, fallible)]
fn phone_input_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "phone-input-01" => phone_input_01_view,
        "phone-input-02" => phone_input_02_view,
        "phone-input-03" => phone_input_03_view,
        "phone-input-04" => phone_input_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn query_builder_01() -> AnyView {
    lazy_demo(|| Box::pin(query_builder_part("query-builder-01")))
}

fn query_builder_02() -> AnyView {
    lazy_demo(|| Box::pin(query_builder_part("query-builder-02")))
}

fn query_builder_03() -> AnyView {
    lazy_demo(|| Box::pin(query_builder_part("query-builder-03")))
}

fn query_builder_04() -> AnyView {
    lazy_demo(|| Box::pin(query_builder_part("query-builder-04")))
}

#[wasm_split(query_builder, fallible)]
fn query_builder_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "query-builder-01" => query_builder_01_view,
        "query-builder-02" => query_builder_02_view,
        "query-builder-03" => query_builder_03_view,
        "query-builder-04" => query_builder_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn questionnaire_01() -> AnyView {
    lazy_demo(|| Box::pin(questionnaire_part("questionnaire-01")))
}

fn questionnaire_02() -> AnyView {
    lazy_demo(|| Box::pin(questionnaire_part("questionnaire-02")))
}

fn questionnaire_03() -> AnyView {
    lazy_demo(|| Box::pin(questionnaire_part("questionnaire-03")))
}

fn questionnaire_04() -> AnyView {
    lazy_demo(|| Box::pin(questionnaire_part("questionnaire-04")))
}

fn questionnaire_05() -> AnyView {
    lazy_demo(|| Box::pin(questionnaire_part("questionnaire-05")))
}

fn questionnaire_06() -> AnyView {
    lazy_demo(|| Box::pin(questionnaire_part("questionnaire-06")))
}

#[wasm_split(questionnaire, fallible)]
fn questionnaire_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "questionnaire-01" => questionnaire_01_view,
        "questionnaire-02" => questionnaire_02_view,
        "questionnaire-03" => questionnaire_03_view,
        "questionnaire-04" => questionnaire_04_view,
        "questionnaire-05" => questionnaire_05_view,
        "questionnaire-06" => questionnaire_06_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn rating_01() -> AnyView {
    lazy_demo(|| Box::pin(rating_part("rating-01")))
}

fn rating_02() -> AnyView {
    lazy_demo(|| Box::pin(rating_part("rating-02")))
}

fn rating_03() -> AnyView {
    lazy_demo(|| Box::pin(rating_part("rating-03")))
}

fn rating_04() -> AnyView {
    lazy_demo(|| Box::pin(rating_part("rating-04")))
}

#[wasm_split(rating, fallible)]
fn rating_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "rating-01" => rating_01_view,
        "rating-02" => rating_02_view,
        "rating-03" => rating_03_view,
        "rating-04" => rating_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn resizable_01() -> AnyView {
    lazy_demo(|| Box::pin(resizable_part("resizable-01")))
}

fn resizable_02() -> AnyView {
    lazy_demo(|| Box::pin(resizable_part("resizable-02")))
}

fn resizable_03() -> AnyView {
    lazy_demo(|| Box::pin(resizable_part("resizable-03")))
}

fn resizable_04() -> AnyView {
    lazy_demo(|| Box::pin(resizable_part("resizable-04")))
}

#[wasm_split(resizable, fallible)]
fn resizable_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "resizable-01" => resizable_01_view,
        "resizable-02" => resizable_02_view,
        "resizable-03" => resizable_03_view,
        "resizable-04" => resizable_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn scrollspy_01() -> AnyView {
    lazy_demo(|| Box::pin(scrollspy_part("scrollspy-01")))
}

fn scrollspy_02() -> AnyView {
    lazy_demo(|| Box::pin(scrollspy_part("scrollspy-02")))
}

fn scrollspy_03() -> AnyView {
    lazy_demo(|| Box::pin(scrollspy_part("scrollspy-03")))
}

fn scrollspy_04() -> AnyView {
    lazy_demo(|| Box::pin(scrollspy_part("scrollspy-04")))
}

#[wasm_split(scrollspy, fallible)]
fn scrollspy_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "scrollspy-01" => scrollspy_01_view,
        "scrollspy-02" => scrollspy_02_view,
        "scrollspy-03" => scrollspy_03_view,
        "scrollspy-04" => scrollspy_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn sidebar_01() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-01")))
}

fn sidebar_02() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-02")))
}

fn sidebar_03() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-03")))
}

fn sidebar_04() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-04")))
}

fn sidebar_05() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-05")))
}

fn sidebar_06() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-06")))
}

fn sidebar_07() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-07")))
}

fn sidebar_08() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-08")))
}

fn sidebar_09() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-09")))
}

fn sidebar_10() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-10")))
}

fn sidebar_11() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-11")))
}

fn sidebar_12() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-12")))
}

fn sidebar_13() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-13")))
}

fn sidebar_14() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-14")))
}

fn sidebar_15() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-15")))
}

fn sidebar_16() -> AnyView {
    lazy_demo(|| Box::pin(sidebar_part("sidebar-16")))
}

#[wasm_split(sidebar, fallible)]
fn sidebar_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "sidebar-01" => sidebar_01_view,
        "sidebar-02" => sidebar_02_view,
        "sidebar-03" => sidebar_03_view,
        "sidebar-04" => sidebar_04_view,
        "sidebar-05" => sidebar_05_view,
        "sidebar-06" => sidebar_06_view,
        "sidebar-07" => sidebar_07_view,
        "sidebar-08" => sidebar_08_view,
        "sidebar-09" => sidebar_09_view,
        "sidebar-10" => sidebar_10_view,
        "sidebar-11" => sidebar_11_view,
        "sidebar-12" => sidebar_12_view,
        "sidebar-13" => sidebar_13_view,
        "sidebar-14" => sidebar_14_view,
        "sidebar-15" => sidebar_15_view,
        "sidebar-16" => sidebar_16_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn signature_01() -> AnyView {
    lazy_demo(|| Box::pin(signature_part("signature-01")))
}

fn signature_02() -> AnyView {
    lazy_demo(|| Box::pin(signature_part("signature-02")))
}

fn signature_03() -> AnyView {
    lazy_demo(|| Box::pin(signature_part("signature-03")))
}

fn signature_04() -> AnyView {
    lazy_demo(|| Box::pin(signature_part("signature-04")))
}

#[wasm_split(signature, fallible)]
fn signature_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "signature-01" => signature_01_view,
        "signature-02" => signature_02_view,
        "signature-03" => signature_03_view,
        "signature-04" => signature_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn sortable_01() -> AnyView {
    lazy_demo(|| Box::pin(sortable_part("sortable-01")))
}

fn sortable_02() -> AnyView {
    lazy_demo(|| Box::pin(sortable_part("sortable-02")))
}

fn sortable_03() -> AnyView {
    lazy_demo(|| Box::pin(sortable_part("sortable-03")))
}

fn sortable_04() -> AnyView {
    lazy_demo(|| Box::pin(sortable_part("sortable-04")))
}

#[wasm_split(sortable, fallible)]
fn sortable_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "sortable-01" => sortable_01_view,
        "sortable-02" => sortable_02_view,
        "sortable-03" => sortable_03_view,
        "sortable-04" => sortable_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn tags_input_01() -> AnyView {
    lazy_demo(|| Box::pin(tags_input_part("tags-input-01")))
}

fn tags_input_02() -> AnyView {
    lazy_demo(|| Box::pin(tags_input_part("tags-input-02")))
}

fn tags_input_03() -> AnyView {
    lazy_demo(|| Box::pin(tags_input_part("tags-input-03")))
}

fn tags_input_04() -> AnyView {
    lazy_demo(|| Box::pin(tags_input_part("tags-input-04")))
}

#[wasm_split(tags_input, fallible)]
fn tags_input_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "tags-input-01" => tags_input_01_view,
        "tags-input-02" => tags_input_02_view,
        "tags-input-03" => tags_input_03_view,
        "tags-input-04" => tags_input_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn time_picker_01() -> AnyView {
    lazy_demo(|| Box::pin(time_picker_part("time-picker-01")))
}

fn time_picker_02() -> AnyView {
    lazy_demo(|| Box::pin(time_picker_part("time-picker-02")))
}

fn time_picker_03() -> AnyView {
    lazy_demo(|| Box::pin(time_picker_part("time-picker-03")))
}

fn time_picker_04() -> AnyView {
    lazy_demo(|| Box::pin(time_picker_part("time-picker-04")))
}

#[wasm_split(time_picker, fallible)]
fn time_picker_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "time-picker-01" => time_picker_01_view,
        "time-picker-02" => time_picker_02_view,
        "time-picker-03" => time_picker_03_view,
        "time-picker-04" => time_picker_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn tour_01() -> AnyView {
    lazy_demo(|| Box::pin(tour_part("tour-01")))
}

fn tour_02() -> AnyView {
    lazy_demo(|| Box::pin(tour_part("tour-02")))
}

fn tour_03() -> AnyView {
    lazy_demo(|| Box::pin(tour_part("tour-03")))
}

fn tour_04() -> AnyView {
    lazy_demo(|| Box::pin(tour_part("tour-04")))
}

#[wasm_split(tour, fallible)]
fn tour_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "tour-01" => tour_01_view,
        "tour-02" => tour_02_view,
        "tour-03" => tour_03_view,
        "tour-04" => tour_04_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn trace_01() -> AnyView {
    lazy_demo(|| Box::pin(trace_part("trace-01")))
}

fn trace_02() -> AnyView {
    lazy_demo(|| Box::pin(trace_part("trace-02")))
}

fn trace_03() -> AnyView {
    lazy_demo(|| Box::pin(trace_part("trace-03")))
}

fn trace_04() -> AnyView {
    lazy_demo(|| Box::pin(trace_part("trace-04")))
}

fn trace_05() -> AnyView {
    lazy_demo(|| Box::pin(trace_part("trace-05")))
}

fn trace_06() -> AnyView {
    lazy_demo(|| Box::pin(trace_part("trace-06")))
}

#[wasm_split(trace, fallible)]
fn trace_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "trace-01" => trace_01_view,
        "trace-02" => trace_02_view,
        "trace-03" => trace_03_view,
        "trace-04" => trace_04_view,
        "trace-05" => trace_05_view,
        "trace-06" => trace_06_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn trading_01() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-01")))
}

fn trading_02() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-02")))
}

fn trading_03() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-03")))
}

fn trading_04() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-04")))
}

fn trading_05() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-05")))
}

fn trading_06() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-06")))
}

fn trading_07() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-07")))
}

fn trading_08() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-08")))
}

fn trading_09() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-09")))
}

fn trading_10() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-10")))
}

fn trading_11() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-11")))
}

fn trading_12() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-12")))
}

fn trading_13() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-13")))
}

fn trading_14() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-14")))
}

fn trading_15() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-15")))
}

fn trading_16() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-16")))
}

fn trading_17() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-17")))
}

fn trading_18() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-18")))
}

fn trading_19() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-19")))
}

fn trading_20() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-20")))
}

fn trading_21() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-21")))
}

fn trading_22() -> AnyView {
    lazy_demo(|| Box::pin(trading_part("trading-22")))
}

#[wasm_split(trading, fallible)]
fn trading_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "trading-01" => trading_01_view,
        "trading-02" => trading_02_view,
        "trading-03" => trading_03_view,
        "trading-04" => trading_04_view,
        "trading-05" => trading_05_view,
        "trading-06" => trading_06_view,
        "trading-07" => trading_07_view,
        "trading-08" => trading_08_view,
        "trading-09" => trading_09_view,
        "trading-10" => trading_10_view,
        "trading-11" => trading_11_view,
        "trading-12" => trading_12_view,
        "trading-13" => trading_13_view,
        "trading-14" => trading_14_view,
        "trading-15" => trading_15_view,
        "trading-16" => trading_16_view,
        "trading-17" => trading_17_view,
        "trading-18" => trading_18_view,
        "trading-19" => trading_19_view,
        "trading-20" => trading_20_view,
        "trading-21" => trading_21_view,
        "trading-22" => trading_22_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn user_menu_01() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-01")))
}

fn user_menu_02() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-02")))
}

fn user_menu_03() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-03")))
}

fn user_menu_04() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-04")))
}

fn user_menu_05() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-05")))
}

fn user_menu_06() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-06")))
}

fn user_menu_07() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-07")))
}

fn user_menu_08() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-08")))
}

fn user_menu_09() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-09")))
}

fn user_menu_10() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-10")))
}

fn user_menu_11() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-11")))
}

fn user_menu_12() -> AnyView {
    lazy_demo(|| Box::pin(user_menu_part("user-menu-12")))
}

#[wasm_split(user_menu, fallible)]
fn user_menu_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "user-menu-01" => user_menu_01_view,
        "user-menu-02" => user_menu_02_view,
        "user-menu-03" => user_menu_03_view,
        "user-menu-04" => user_menu_04_view,
        "user-menu-05" => user_menu_05_view,
        "user-menu-06" => user_menu_06_view,
        "user-menu-07" => user_menu_07_view,
        "user-menu-08" => user_menu_08_view,
        "user-menu-09" => user_menu_09_view,
        "user-menu-10" => user_menu_10_view,
        "user-menu-11" => user_menu_11_view,
        "user-menu-12" => user_menu_12_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn video_player_01() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-01")))
}

fn video_player_02() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-02")))
}

fn video_player_03() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-03")))
}

fn video_player_04() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-04")))
}

fn video_player_05() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-05")))
}

fn video_player_06() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-06")))
}

fn video_player_07() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-07")))
}

fn video_player_08() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-08")))
}

fn video_player_09() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-09")))
}

fn video_player_10() -> AnyView {
    lazy_demo(|| Box::pin(video_player_part("video-player-10")))
}

#[wasm_split(video_player, fallible)]
fn video_player_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "video-player-01" => video_player_01_view,
        "video-player-02" => video_player_02_view,
        "video-player-03" => video_player_03_view,
        "video-player-04" => video_player_04_view,
        "video-player-05" => video_player_05_view,
        "video-player-06" => video_player_06_view,
        "video-player-07" => video_player_07_view,
        "video-player-08" => video_player_08_view,
        "video-player-09" => video_player_09_view,
        "video-player-10" => video_player_10_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}

fn workspace_switcher_01() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-01")))
}

fn workspace_switcher_02() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-02")))
}

fn workspace_switcher_03() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-03")))
}

fn workspace_switcher_04() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-04")))
}

fn workspace_switcher_05() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-05")))
}

fn workspace_switcher_06() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-06")))
}

fn workspace_switcher_07() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-07")))
}

fn workspace_switcher_08() -> AnyView {
    lazy_demo(|| Box::pin(workspace_switcher_part("workspace-switcher-08")))
}

#[wasm_split(workspace_switcher, fallible)]
fn workspace_switcher_part(name: &str) -> Result<Demo, SplitLoaderError> {
    let demo: Demo = match name {
        "workspace-switcher-01" => workspace_switcher_01_view,
        "workspace-switcher-02" => workspace_switcher_02_view,
        "workspace-switcher-03" => workspace_switcher_03_view,
        "workspace-switcher-04" => workspace_switcher_04_view,
        "workspace-switcher-05" => workspace_switcher_05_view,
        "workspace-switcher-06" => workspace_switcher_06_view,
        "workspace-switcher-07" => workspace_switcher_07_view,
        "workspace-switcher-08" => workspace_switcher_08_view,
        _ => unreachable!("the table names each item of its part"),
    };
    Ok(demo)
}
