use leptos::prelude::*;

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

fn accordion_01() -> AnyView {
    view! { <Accordion01 /> }.into_any()
}

fn accordion_02() -> AnyView {
    view! { <Accordion02 /> }.into_any()
}

fn accordion_03() -> AnyView {
    view! { <Accordion03 /> }.into_any()
}

fn accordion_04() -> AnyView {
    view! { <Accordion04 /> }.into_any()
}

fn accordion_05() -> AnyView {
    view! { <Accordion05 /> }.into_any()
}

fn accordion_06() -> AnyView {
    view! { <Accordion06 /> }.into_any()
}

fn accordion_07() -> AnyView {
    view! { <Accordion07 /> }.into_any()
}

fn accordion_08() -> AnyView {
    view! { <Accordion08 /> }.into_any()
}

fn accordion_09() -> AnyView {
    view! { <Accordion09 /> }.into_any()
}

fn accordion_10() -> AnyView {
    view! { <Accordion10 /> }.into_any()
}

fn accordion_11() -> AnyView {
    view! { <Accordion11 /> }.into_any()
}

fn accordion_12() -> AnyView {
    view! { <Accordion12 /> }.into_any()
}

fn accordion_13() -> AnyView {
    view! { <Accordion13 /> }.into_any()
}

fn accordion_14() -> AnyView {
    view! { <Accordion14 /> }.into_any()
}

fn accordion_15() -> AnyView {
    view! { <Accordion15 /> }.into_any()
}

fn accordion_16() -> AnyView {
    view! { <Accordion16 /> }.into_any()
}

fn accordion_17() -> AnyView {
    view! { <Accordion17 /> }.into_any()
}

fn accordion_18() -> AnyView {
    view! { <Accordion18 /> }.into_any()
}

fn accordion_19() -> AnyView {
    view! { <Accordion19 /> }.into_any()
}

fn accordion_20() -> AnyView {
    view! { <Accordion20 /> }.into_any()
}

fn activity_01() -> AnyView {
    view! { <Activity01 /> }.into_any()
}

fn activity_02() -> AnyView {
    view! { <Activity02 /> }.into_any()
}

fn activity_03() -> AnyView {
    view! { <Activity03 /> }.into_any()
}

fn activity_04() -> AnyView {
    view! { <Activity04 /> }.into_any()
}

fn activity_05() -> AnyView {
    view! { <Activity05 /> }.into_any()
}

fn activity_06() -> AnyView {
    view! { <Activity06 /> }.into_any()
}

fn activity_07() -> AnyView {
    view! { <Activity07 /> }.into_any()
}

fn agent_01() -> AnyView {
    view! { <Agent01 /> }.into_any()
}

fn agent_02() -> AnyView {
    view! { <Agent02 /> }.into_any()
}

fn agent_03() -> AnyView {
    view! { <Agent03 /> }.into_any()
}

fn agent_04() -> AnyView {
    view! { <Agent04 /> }.into_any()
}

fn agent_05() -> AnyView {
    view! { <Agent05 /> }.into_any()
}

fn agent_06() -> AnyView {
    view! { <Agent06 /> }.into_any()
}

fn agent_07() -> AnyView {
    view! { <Agent07 /> }.into_any()
}

fn agent_08() -> AnyView {
    view! { <Agent08 /> }.into_any()
}

fn agent_09() -> AnyView {
    view! { <Agent09 /> }.into_any()
}

fn agent_10() -> AnyView {
    view! { <Agent10 /> }.into_any()
}

fn agent_11() -> AnyView {
    view! { <Agent11 /> }.into_any()
}

fn agent_12() -> AnyView {
    view! { <Agent12 /> }.into_any()
}

fn agent_13() -> AnyView {
    view! { <Agent13 /> }.into_any()
}

fn alert_01() -> AnyView {
    view! { <Alert01 /> }.into_any()
}

fn alert_02() -> AnyView {
    view! { <Alert02 /> }.into_any()
}

fn alert_03() -> AnyView {
    view! { <Alert03 /> }.into_any()
}

fn alert_04() -> AnyView {
    view! { <Alert04 /> }.into_any()
}

fn alert_05() -> AnyView {
    view! { <Alert05 /> }.into_any()
}

fn alert_06() -> AnyView {
    view! { <Alert06 /> }.into_any()
}

fn alert_07() -> AnyView {
    view! { <Alert07 /> }.into_any()
}

fn alert_08() -> AnyView {
    view! { <Alert08 /> }.into_any()
}

fn alert_09() -> AnyView {
    view! { <Alert09 /> }.into_any()
}

fn alert_10() -> AnyView {
    view! { <Alert10 /> }.into_any()
}

fn alert_11() -> AnyView {
    view! { <Alert11 /> }.into_any()
}

fn alert_12() -> AnyView {
    view! { <Alert12 /> }.into_any()
}

fn answer_01() -> AnyView {
    view! { <Answer01 /> }.into_any()
}

fn answer_02() -> AnyView {
    view! { <Answer02 /> }.into_any()
}

fn answer_03() -> AnyView {
    view! { <Answer03 /> }.into_any()
}

fn answer_04() -> AnyView {
    view! { <Answer04 /> }.into_any()
}

fn answer_05() -> AnyView {
    view! { <Answer05 /> }.into_any()
}

fn answer_06() -> AnyView {
    view! { <Answer06 /> }.into_any()
}

fn answer_07() -> AnyView {
    view! { <Answer07 /> }.into_any()
}

fn answer_08() -> AnyView {
    view! { <Answer08 /> }.into_any()
}

fn aside_01() -> AnyView {
    view! { <Aside01 /> }.into_any()
}

fn aside_02() -> AnyView {
    view! { <Aside02 /> }.into_any()
}

fn aside_03() -> AnyView {
    view! { <Aside03 /> }.into_any()
}

fn aside_04() -> AnyView {
    view! { <Aside04 /> }.into_any()
}

fn aside_05() -> AnyView {
    view! { <Aside05 /> }.into_any()
}

fn aside_06() -> AnyView {
    view! { <Aside06 /> }.into_any()
}

fn aside_07() -> AnyView {
    view! { <Aside07 /> }.into_any()
}

fn avatar_01() -> AnyView {
    view! { <Avatar01 /> }.into_any()
}

fn avatar_02() -> AnyView {
    view! { <Avatar02 /> }.into_any()
}

fn avatar_03() -> AnyView {
    view! { <Avatar03 /> }.into_any()
}

fn avatar_04() -> AnyView {
    view! { <Avatar04 /> }.into_any()
}

fn avatar_05() -> AnyView {
    view! { <Avatar05 /> }.into_any()
}

fn avatar_06() -> AnyView {
    view! { <Avatar06 /> }.into_any()
}

fn avatar_07() -> AnyView {
    view! { <Avatar07 /> }.into_any()
}

fn avatar_08() -> AnyView {
    view! { <Avatar08 /> }.into_any()
}

fn avatar_09() -> AnyView {
    view! { <Avatar09 /> }.into_any()
}

fn avatar_10() -> AnyView {
    view! { <Avatar10 /> }.into_any()
}

fn avatar_11() -> AnyView {
    view! { <Avatar11 /> }.into_any()
}

fn avatar_12() -> AnyView {
    view! { <Avatar12 /> }.into_any()
}

fn avatar_13() -> AnyView {
    view! { <Avatar13 /> }.into_any()
}

fn avatar_14() -> AnyView {
    view! { <Avatar14 /> }.into_any()
}

fn avatar_15() -> AnyView {
    view! { <Avatar15 /> }.into_any()
}

fn avatar_16() -> AnyView {
    view! { <Avatar16 /> }.into_any()
}

fn avatar_17() -> AnyView {
    view! { <Avatar17 /> }.into_any()
}

fn avatar_18() -> AnyView {
    view! { <Avatar18 /> }.into_any()
}

fn avatar_19() -> AnyView {
    view! { <Avatar19 /> }.into_any()
}

fn avatar_20() -> AnyView {
    view! { <Avatar20 /> }.into_any()
}

fn avatar_21() -> AnyView {
    view! { <Avatar21 /> }.into_any()
}

fn avatar_22() -> AnyView {
    view! { <Avatar22 /> }.into_any()
}

fn avatar_23() -> AnyView {
    view! { <Avatar23 /> }.into_any()
}

fn background_01() -> AnyView {
    view! { <Background01 /> }.into_any()
}

fn background_02() -> AnyView {
    view! { <Background02 /> }.into_any()
}

fn background_03() -> AnyView {
    view! { <Background03 /> }.into_any()
}

fn background_04() -> AnyView {
    view! { <Background04 /> }.into_any()
}

fn background_05() -> AnyView {
    view! { <Background05 /> }.into_any()
}

fn background_06() -> AnyView {
    view! { <Background06 /> }.into_any()
}

fn background_07() -> AnyView {
    view! { <Background07 /> }.into_any()
}

fn background_08() -> AnyView {
    view! { <Background08 /> }.into_any()
}

fn background_09() -> AnyView {
    view! { <Background09 /> }.into_any()
}

fn background_10() -> AnyView {
    view! { <Background10 /> }.into_any()
}

fn background_11() -> AnyView {
    view! { <Background11 /> }.into_any()
}

fn background_12() -> AnyView {
    view! { <Background12 /> }.into_any()
}

fn badge_01() -> AnyView {
    view! { <Badge01 /> }.into_any()
}

fn badge_02() -> AnyView {
    view! { <Badge02 /> }.into_any()
}

fn badge_03() -> AnyView {
    view! { <Badge03 /> }.into_any()
}

fn badge_04() -> AnyView {
    view! { <Badge04 /> }.into_any()
}

fn badge_05() -> AnyView {
    view! { <Badge05 /> }.into_any()
}

fn badge_06() -> AnyView {
    view! { <Badge06 /> }.into_any()
}

fn badge_07() -> AnyView {
    view! { <Badge07 /> }.into_any()
}

fn badge_08() -> AnyView {
    view! { <Badge08 /> }.into_any()
}

fn badge_09() -> AnyView {
    view! { <Badge09 /> }.into_any()
}

fn badge_10() -> AnyView {
    view! { <Badge10 /> }.into_any()
}

fn badge_11() -> AnyView {
    view! { <Badge11 /> }.into_any()
}

fn badge_12() -> AnyView {
    view! { <Badge12 /> }.into_any()
}

fn badge_13() -> AnyView {
    view! { <Badge13 /> }.into_any()
}

fn badge_14() -> AnyView {
    view! { <Badge14 /> }.into_any()
}

fn badge_15() -> AnyView {
    view! { <Badge15 /> }.into_any()
}

fn badge_16() -> AnyView {
    view! { <Badge16 /> }.into_any()
}

fn banner_01() -> AnyView {
    view! { <Banner01 /> }.into_any()
}

fn banner_02() -> AnyView {
    view! { <Banner02 /> }.into_any()
}

fn banner_03() -> AnyView {
    view! { <Banner03 /> }.into_any()
}

fn banner_04() -> AnyView {
    view! { <Banner04 /> }.into_any()
}

fn banner_05() -> AnyView {
    view! { <Banner05 /> }.into_any()
}

fn banner_06() -> AnyView {
    view! { <Banner06 /> }.into_any()
}

fn banner_07() -> AnyView {
    view! { <Banner07 /> }.into_any()
}

fn banner_08() -> AnyView {
    view! { <Banner08 /> }.into_any()
}

fn banner_09() -> AnyView {
    view! { <Banner09 /> }.into_any()
}

fn banner_10() -> AnyView {
    view! { <Banner10 /> }.into_any()
}

fn banner_11() -> AnyView {
    view! { <Banner11 /> }.into_any()
}

fn banner_12() -> AnyView {
    view! { <Banner12 /> }.into_any()
}

fn breadcrumb_01() -> AnyView {
    view! { <Breadcrumb01 /> }.into_any()
}

fn breadcrumb_02() -> AnyView {
    view! { <Breadcrumb02 /> }.into_any()
}

fn breadcrumb_03() -> AnyView {
    view! { <Breadcrumb03 /> }.into_any()
}

fn breadcrumb_04() -> AnyView {
    view! { <Breadcrumb04 /> }.into_any()
}

fn breadcrumb_05() -> AnyView {
    view! { <Breadcrumb05 /> }.into_any()
}

fn breadcrumb_06() -> AnyView {
    view! { <Breadcrumb06 /> }.into_any()
}

fn breadcrumb_07() -> AnyView {
    view! { <Breadcrumb07 /> }.into_any()
}

fn breadcrumb_08() -> AnyView {
    view! { <Breadcrumb08 /> }.into_any()
}

fn button_01() -> AnyView {
    view! { <Button01 /> }.into_any()
}

fn button_02() -> AnyView {
    view! { <Button02 /> }.into_any()
}

fn button_03() -> AnyView {
    view! { <Button03 /> }.into_any()
}

fn button_04() -> AnyView {
    view! { <Button04 /> }.into_any()
}

fn button_05() -> AnyView {
    view! { <Button05 /> }.into_any()
}

fn button_06() -> AnyView {
    view! { <Button06 /> }.into_any()
}

fn button_07() -> AnyView {
    view! { <Button07 /> }.into_any()
}

fn button_08() -> AnyView {
    view! { <Button08 /> }.into_any()
}

fn button_09() -> AnyView {
    view! { <Button09 /> }.into_any()
}

fn button_10() -> AnyView {
    view! { <Button10 /> }.into_any()
}

fn button_11() -> AnyView {
    view! { <Button11 /> }.into_any()
}

fn button_12() -> AnyView {
    view! { <Button12 /> }.into_any()
}

fn button_13() -> AnyView {
    view! { <Button13 /> }.into_any()
}

fn button_14() -> AnyView {
    view! { <Button14 /> }.into_any()
}

fn button_15() -> AnyView {
    view! { <Button15 /> }.into_any()
}

fn button_16() -> AnyView {
    view! { <Button16 /> }.into_any()
}

fn button_17() -> AnyView {
    view! { <Button17 /> }.into_any()
}

fn button_18() -> AnyView {
    view! { <Button18 /> }.into_any()
}

fn button_19() -> AnyView {
    view! { <Button19 /> }.into_any()
}

fn button_20() -> AnyView {
    view! { <Button20 /> }.into_any()
}

fn button_21() -> AnyView {
    view! { <Button21 /> }.into_any()
}

fn button_22() -> AnyView {
    view! { <Button22 /> }.into_any()
}

fn button_23() -> AnyView {
    view! { <Button23 /> }.into_any()
}

fn button_24() -> AnyView {
    view! { <Button24 /> }.into_any()
}

fn button_25() -> AnyView {
    view! { <Button25 /> }.into_any()
}

fn button_26() -> AnyView {
    view! { <Button26 /> }.into_any()
}

fn button_27() -> AnyView {
    view! { <Button27 /> }.into_any()
}

fn button_28() -> AnyView {
    view! { <Button28 /> }.into_any()
}

fn button_29() -> AnyView {
    view! { <Button29 /> }.into_any()
}

fn button_30() -> AnyView {
    view! { <Button30 /> }.into_any()
}

fn button_31() -> AnyView {
    view! { <Button31 /> }.into_any()
}

fn button_32() -> AnyView {
    view! { <Button32 /> }.into_any()
}

fn button_33() -> AnyView {
    view! { <Button33 /> }.into_any()
}

fn button_34() -> AnyView {
    view! { <Button34 /> }.into_any()
}

fn button_35() -> AnyView {
    view! { <Button35 /> }.into_any()
}

fn button_36() -> AnyView {
    view! { <Button36 /> }.into_any()
}

fn button_37() -> AnyView {
    view! { <Button37 /> }.into_any()
}

fn button_38() -> AnyView {
    view! { <Button38 /> }.into_any()
}

fn button_39() -> AnyView {
    view! { <Button39 /> }.into_any()
}

fn button_40() -> AnyView {
    view! { <Button40 /> }.into_any()
}

fn button_41() -> AnyView {
    view! { <Button41 /> }.into_any()
}

fn button_42() -> AnyView {
    view! { <Button42 /> }.into_any()
}

fn button_43() -> AnyView {
    view! { <Button43 /> }.into_any()
}

fn button_44() -> AnyView {
    view! { <Button44 /> }.into_any()
}

fn button_45() -> AnyView {
    view! { <Button45 /> }.into_any()
}

fn button_46() -> AnyView {
    view! { <Button46 /> }.into_any()
}

fn button_47() -> AnyView {
    view! { <Button47 /> }.into_any()
}

fn button_48() -> AnyView {
    view! { <Button48 /> }.into_any()
}

fn button_49() -> AnyView {
    view! { <Button49 /> }.into_any()
}

fn button_50() -> AnyView {
    view! { <Button50 /> }.into_any()
}

fn button_51() -> AnyView {
    view! { <Button51 /> }.into_any()
}

fn button_52() -> AnyView {
    view! { <Button52 /> }.into_any()
}

fn button_53() -> AnyView {
    view! { <Button53 /> }.into_any()
}

fn button_54() -> AnyView {
    view! { <Button54 /> }.into_any()
}

fn button_55() -> AnyView {
    view! { <Button55 /> }.into_any()
}

fn button_56() -> AnyView {
    view! { <Button56 /> }.into_any()
}

fn button_57() -> AnyView {
    view! { <Button57 /> }.into_any()
}

fn button_58() -> AnyView {
    view! { <Button58 /> }.into_any()
}

fn button_59() -> AnyView {
    view! { <Button59 /> }.into_any()
}

fn button_60() -> AnyView {
    view! { <Button60 /> }.into_any()
}

fn button_61() -> AnyView {
    view! { <Button61 /> }.into_any()
}

fn button_62() -> AnyView {
    view! { <Button62 /> }.into_any()
}

fn button_63() -> AnyView {
    view! { <Button63 /> }.into_any()
}

fn button_64() -> AnyView {
    view! { <Button64 /> }.into_any()
}

fn button_65() -> AnyView {
    view! { <Button65 /> }.into_any()
}

fn button_66() -> AnyView {
    view! { <Button66 /> }.into_any()
}

fn calendar_date_picker_01() -> AnyView {
    view! { <CalendarDatePicker01 /> }.into_any()
}

fn calendar_date_picker_02() -> AnyView {
    view! { <CalendarDatePicker02 /> }.into_any()
}

fn calendar_date_picker_03() -> AnyView {
    view! { <CalendarDatePicker03 /> }.into_any()
}

fn calendar_date_picker_04() -> AnyView {
    view! { <CalendarDatePicker04 /> }.into_any()
}

fn calendar_date_picker_05() -> AnyView {
    view! { <CalendarDatePicker05 /> }.into_any()
}

fn calendar_date_picker_06() -> AnyView {
    view! { <CalendarDatePicker06 /> }.into_any()
}

fn calendar_date_picker_07() -> AnyView {
    view! { <CalendarDatePicker07 /> }.into_any()
}

fn calendar_date_picker_08() -> AnyView {
    view! { <CalendarDatePicker08 /> }.into_any()
}

fn calendar_date_picker_09() -> AnyView {
    view! { <CalendarDatePicker09 /> }.into_any()
}

fn calendar_date_picker_10() -> AnyView {
    view! { <CalendarDatePicker10 /> }.into_any()
}

fn calendar_date_picker_11() -> AnyView {
    view! { <CalendarDatePicker11 /> }.into_any()
}

fn calendar_date_picker_12() -> AnyView {
    view! { <CalendarDatePicker12 /> }.into_any()
}

fn calendar_date_picker_13() -> AnyView {
    view! { <CalendarDatePicker13 /> }.into_any()
}

fn calendar_date_picker_14() -> AnyView {
    view! { <CalendarDatePicker14 /> }.into_any()
}

fn calendar_date_picker_15() -> AnyView {
    view! { <CalendarDatePicker15 /> }.into_any()
}

fn calendar_date_picker_16() -> AnyView {
    view! { <CalendarDatePicker16 /> }.into_any()
}

fn calendar_date_picker_17() -> AnyView {
    view! { <CalendarDatePicker17 /> }.into_any()
}

fn calendar_date_picker_18() -> AnyView {
    view! { <CalendarDatePicker18 /> }.into_any()
}

fn calendar_date_picker_19() -> AnyView {
    view! { <CalendarDatePicker19 /> }.into_any()
}

fn calendar_date_picker_20() -> AnyView {
    view! { <CalendarDatePicker20 /> }.into_any()
}

fn calendar_date_picker_21() -> AnyView {
    view! { <CalendarDatePicker21 /> }.into_any()
}

fn calendar_date_picker_22() -> AnyView {
    view! { <CalendarDatePicker22 /> }.into_any()
}

fn calendar_date_picker_23() -> AnyView {
    view! { <CalendarDatePicker23 /> }.into_any()
}

fn calendar_date_picker_24() -> AnyView {
    view! { <CalendarDatePicker24 /> }.into_any()
}

fn calendar_date_picker_25() -> AnyView {
    view! { <CalendarDatePicker25 /> }.into_any()
}

fn calendar_date_picker_26() -> AnyView {
    view! { <CalendarDatePicker26 /> }.into_any()
}

fn calendar_date_picker_27() -> AnyView {
    view! { <CalendarDatePicker27 /> }.into_any()
}

fn calendar_date_picker_28() -> AnyView {
    view! { <CalendarDatePicker28 /> }.into_any()
}

fn calendar_date_picker_29() -> AnyView {
    view! { <CalendarDatePicker29 /> }.into_any()
}

fn calendar_date_picker_30() -> AnyView {
    view! { <CalendarDatePicker30 /> }.into_any()
}

fn card_01() -> AnyView {
    view! { <Card01 /> }.into_any()
}

fn card_02() -> AnyView {
    view! { <Card02 /> }.into_any()
}

fn card_03() -> AnyView {
    view! { <Card03 /> }.into_any()
}

fn card_04() -> AnyView {
    view! { <Card04 /> }.into_any()
}

fn card_05() -> AnyView {
    view! { <Card05 /> }.into_any()
}

fn card_06() -> AnyView {
    view! { <Card06 /> }.into_any()
}

fn card_07() -> AnyView {
    view! { <Card07 /> }.into_any()
}

fn card_08() -> AnyView {
    view! { <Card08 /> }.into_any()
}

fn card_09() -> AnyView {
    view! { <Card09 /> }.into_any()
}

fn card_10() -> AnyView {
    view! { <Card10 /> }.into_any()
}

fn card_11() -> AnyView {
    view! { <Card11 /> }.into_any()
}

fn card_12() -> AnyView {
    view! { <Card12 /> }.into_any()
}

fn card_13() -> AnyView {
    view! { <Card13 /> }.into_any()
}

fn card_14() -> AnyView {
    view! { <Card14 /> }.into_any()
}

fn chart_01() -> AnyView {
    view! { <Chart01 /> }.into_any()
}

fn chart_02() -> AnyView {
    view! { <Chart02 /> }.into_any()
}

fn chart_03() -> AnyView {
    view! { <Chart03 /> }.into_any()
}

fn chart_04() -> AnyView {
    view! { <Chart04 /> }.into_any()
}

fn chart_05() -> AnyView {
    view! { <Chart05 /> }.into_any()
}

fn chart_06() -> AnyView {
    view! { <Chart06 /> }.into_any()
}

fn chart_07() -> AnyView {
    view! { <Chart07 /> }.into_any()
}

fn chart_08() -> AnyView {
    view! { <Chart08 /> }.into_any()
}

fn chart_09() -> AnyView {
    view! { <Chart09 /> }.into_any()
}

fn chart_10() -> AnyView {
    view! { <Chart10 /> }.into_any()
}

fn chart_11() -> AnyView {
    view! { <Chart11 /> }.into_any()
}

fn chart_12() -> AnyView {
    view! { <Chart12 /> }.into_any()
}

fn chart_13() -> AnyView {
    view! { <Chart13 /> }.into_any()
}

fn chart_14() -> AnyView {
    view! { <Chart14 /> }.into_any()
}

fn chart_15() -> AnyView {
    view! { <Chart15 /> }.into_any()
}

fn chart_16() -> AnyView {
    view! { <Chart16 /> }.into_any()
}

fn checkbox_01() -> AnyView {
    view! { <Checkbox01 /> }.into_any()
}

fn checkbox_02() -> AnyView {
    view! { <Checkbox02 /> }.into_any()
}

fn checkbox_03() -> AnyView {
    view! { <Checkbox03 /> }.into_any()
}

fn checkbox_04() -> AnyView {
    view! { <Checkbox04 /> }.into_any()
}

fn checkbox_05() -> AnyView {
    view! { <Checkbox05 /> }.into_any()
}

fn checkbox_06() -> AnyView {
    view! { <Checkbox06 /> }.into_any()
}

fn checkbox_07() -> AnyView {
    view! { <Checkbox07 /> }.into_any()
}

fn checkbox_08() -> AnyView {
    view! { <Checkbox08 /> }.into_any()
}

fn checkbox_09() -> AnyView {
    view! { <Checkbox09 /> }.into_any()
}

fn checkbox_10() -> AnyView {
    view! { <Checkbox10 /> }.into_any()
}

fn checkbox_11() -> AnyView {
    view! { <Checkbox11 /> }.into_any()
}

fn checkbox_12() -> AnyView {
    view! { <Checkbox12 /> }.into_any()
}

fn checkbox_13() -> AnyView {
    view! { <Checkbox13 /> }.into_any()
}

fn checkbox_14() -> AnyView {
    view! { <Checkbox14 /> }.into_any()
}

fn checkbox_15() -> AnyView {
    view! { <Checkbox15 /> }.into_any()
}

fn checkbox_16() -> AnyView {
    view! { <Checkbox16 /> }.into_any()
}

fn checkbox_17() -> AnyView {
    view! { <Checkbox17 /> }.into_any()
}

fn checkbox_18() -> AnyView {
    view! { <Checkbox18 /> }.into_any()
}

fn checkbox_19() -> AnyView {
    view! { <Checkbox19 /> }.into_any()
}

fn checkbox_20() -> AnyView {
    view! { <Checkbox20 /> }.into_any()
}

fn comment_01() -> AnyView {
    view! { <Comment01 /> }.into_any()
}

fn comment_02() -> AnyView {
    view! { <Comment02 /> }.into_any()
}

fn comment_03() -> AnyView {
    view! { <Comment03 /> }.into_any()
}

fn comment_04() -> AnyView {
    view! { <Comment04 /> }.into_any()
}

fn comment_05() -> AnyView {
    view! { <Comment05 /> }.into_any()
}

fn comment_06() -> AnyView {
    view! { <Comment06 /> }.into_any()
}

fn comment_07() -> AnyView {
    view! { <Comment07 /> }.into_any()
}

fn comment_08() -> AnyView {
    view! { <Comment08 /> }.into_any()
}

fn dialog_01() -> AnyView {
    view! { <Dialog01 /> }.into_any()
}

fn dialog_02() -> AnyView {
    view! { <Dialog02 /> }.into_any()
}

fn dialog_03() -> AnyView {
    view! { <Dialog03 /> }.into_any()
}

fn dialog_04() -> AnyView {
    view! { <Dialog04 /> }.into_any()
}

fn dialog_05() -> AnyView {
    view! { <Dialog05 /> }.into_any()
}

fn dialog_06() -> AnyView {
    view! { <Dialog06 /> }.into_any()
}

fn dialog_07() -> AnyView {
    view! { <Dialog07 /> }.into_any()
}

fn dialog_08() -> AnyView {
    view! { <Dialog08 /> }.into_any()
}

fn dialog_09() -> AnyView {
    view! { <Dialog09 /> }.into_any()
}

fn dialog_10() -> AnyView {
    view! { <Dialog10 /> }.into_any()
}

fn dialog_11() -> AnyView {
    view! { <Dialog11 /> }.into_any()
}

fn dialog_12() -> AnyView {
    view! { <Dialog12 /> }.into_any()
}

fn dialog_13() -> AnyView {
    view! { <Dialog13 /> }.into_any()
}

fn dialog_14() -> AnyView {
    view! { <Dialog14 /> }.into_any()
}

fn dialog_15() -> AnyView {
    view! { <Dialog15 /> }.into_any()
}

fn dialog_16() -> AnyView {
    view! { <Dialog16 /> }.into_any()
}

fn dialog_17() -> AnyView {
    view! { <Dialog17 /> }.into_any()
}

fn dialog_18() -> AnyView {
    view! { <Dialog18 /> }.into_any()
}

fn dialog_19() -> AnyView {
    view! { <Dialog19 /> }.into_any()
}

fn dialog_20() -> AnyView {
    view! { <Dialog20 /> }.into_any()
}

fn dialog_21() -> AnyView {
    view! { <Dialog21 /> }.into_any()
}

fn dropdown_01() -> AnyView {
    view! { <Dropdown01 /> }.into_any()
}

fn dropdown_02() -> AnyView {
    view! { <Dropdown02 /> }.into_any()
}

fn dropdown_03() -> AnyView {
    view! { <Dropdown03 /> }.into_any()
}

fn dropdown_04() -> AnyView {
    view! { <Dropdown04 /> }.into_any()
}

fn dropdown_05() -> AnyView {
    view! { <Dropdown05 /> }.into_any()
}

fn dropdown_06() -> AnyView {
    view! { <Dropdown06 /> }.into_any()
}

fn dropdown_07() -> AnyView {
    view! { <Dropdown07 /> }.into_any()
}

fn dropdown_08() -> AnyView {
    view! { <Dropdown08 /> }.into_any()
}

fn dropdown_09() -> AnyView {
    view! { <Dropdown09 /> }.into_any()
}

fn dropdown_10() -> AnyView {
    view! { <Dropdown10 /> }.into_any()
}

fn dropdown_11() -> AnyView {
    view! { <Dropdown11 /> }.into_any()
}

fn dropdown_12() -> AnyView {
    view! { <Dropdown12 /> }.into_any()
}

fn dropdown_13() -> AnyView {
    view! { <Dropdown13 /> }.into_any()
}

fn dropdown_14() -> AnyView {
    view! { <Dropdown14 /> }.into_any()
}

fn dropdown_15() -> AnyView {
    view! { <Dropdown15 /> }.into_any()
}

fn effect_01() -> AnyView {
    view! { <Effect01 /> }.into_any()
}

fn effect_02() -> AnyView {
    view! { <Effect02 /> }.into_any()
}

fn effect_03() -> AnyView {
    view! { <Effect03 /> }.into_any()
}

fn effect_04() -> AnyView {
    view! { <Effect04 /> }.into_any()
}

fn effect_05() -> AnyView {
    view! { <Effect05 /> }.into_any()
}

fn event_calendar_01() -> AnyView {
    view! { <EventCalendar01 /> }.into_any()
}

fn event_calendar_02() -> AnyView {
    view! { <EventCalendar02 /> }.into_any()
}

fn event_calendar_03() -> AnyView {
    view! { <EventCalendar03 /> }.into_any()
}

fn event_calendar_04() -> AnyView {
    view! { <EventCalendar04 /> }.into_any()
}

fn event_calendar_05() -> AnyView {
    view! { <EventCalendar05 /> }.into_any()
}

fn event_calendar_06() -> AnyView {
    view! { <EventCalendar06 /> }.into_any()
}

fn event_calendar_07() -> AnyView {
    view! { <EventCalendar07 /> }.into_any()
}

fn file_upload_01() -> AnyView {
    view! { <FileUpload01 /> }.into_any()
}

fn file_upload_02() -> AnyView {
    view! { <FileUpload02 /> }.into_any()
}

fn file_upload_03() -> AnyView {
    view! { <FileUpload03 /> }.into_any()
}

fn file_upload_04() -> AnyView {
    view! { <FileUpload04 /> }.into_any()
}

fn file_upload_05() -> AnyView {
    view! { <FileUpload05 /> }.into_any()
}

fn file_upload_06() -> AnyView {
    view! { <FileUpload06 /> }.into_any()
}

fn file_upload_07() -> AnyView {
    view! { <FileUpload07 /> }.into_any()
}

fn file_upload_08() -> AnyView {
    view! { <FileUpload08 /> }.into_any()
}

fn file_upload_09() -> AnyView {
    view! { <FileUpload09 /> }.into_any()
}

fn file_upload_10() -> AnyView {
    view! { <FileUpload10 /> }.into_any()
}

fn file_upload_11() -> AnyView {
    view! { <FileUpload11 /> }.into_any()
}

fn file_upload_12() -> AnyView {
    view! { <FileUpload12 /> }.into_any()
}

fn file_upload_13() -> AnyView {
    view! { <FileUpload13 /> }.into_any()
}

fn file_upload_14() -> AnyView {
    view! { <FileUpload14 /> }.into_any()
}

fn file_upload_15() -> AnyView {
    view! { <FileUpload15 /> }.into_any()
}

fn illustration_01() -> AnyView {
    view! { <Illustration01 /> }.into_any()
}

fn illustration_02() -> AnyView {
    view! { <Illustration02 /> }.into_any()
}

fn illustration_03() -> AnyView {
    view! { <Illustration03 /> }.into_any()
}

fn illustration_04() -> AnyView {
    view! { <Illustration04 /> }.into_any()
}

fn illustration_05() -> AnyView {
    view! { <Illustration05 /> }.into_any()
}

fn illustration_06() -> AnyView {
    view! { <Illustration06 /> }.into_any()
}

fn illustration_07() -> AnyView {
    view! { <Illustration07 /> }.into_any()
}

fn illustration_08() -> AnyView {
    view! { <Illustration08 /> }.into_any()
}

fn illustration_09() -> AnyView {
    view! { <Illustration09 /> }.into_any()
}

fn illustration_10() -> AnyView {
    view! { <Illustration10 /> }.into_any()
}

fn illustration_11() -> AnyView {
    view! { <Illustration11 /> }.into_any()
}

fn illustration_12() -> AnyView {
    view! { <Illustration12 /> }.into_any()
}

fn image_cropper_01() -> AnyView {
    view! { <ImageCropper01 /> }.into_any()
}

fn image_cropper_02() -> AnyView {
    view! { <ImageCropper02 /> }.into_any()
}

fn image_cropper_03() -> AnyView {
    view! { <ImageCropper03 /> }.into_any()
}

fn image_cropper_04() -> AnyView {
    view! { <ImageCropper04 /> }.into_any()
}

fn image_cropper_05() -> AnyView {
    view! { <ImageCropper05 /> }.into_any()
}

fn image_cropper_06() -> AnyView {
    view! { <ImageCropper06 /> }.into_any()
}

fn image_cropper_07() -> AnyView {
    view! { <ImageCropper07 /> }.into_any()
}

fn image_cropper_08() -> AnyView {
    view! { <ImageCropper08 /> }.into_any()
}

fn image_cropper_09() -> AnyView {
    view! { <ImageCropper09 /> }.into_any()
}

fn image_cropper_10() -> AnyView {
    view! { <ImageCropper10 /> }.into_any()
}

fn image_cropper_11() -> AnyView {
    view! { <ImageCropper11 /> }.into_any()
}

fn input_01() -> AnyView {
    view! { <Input01 /> }.into_any()
}

fn input_02() -> AnyView {
    view! { <Input02 /> }.into_any()
}

fn input_03() -> AnyView {
    view! { <Input03 /> }.into_any()
}

fn input_04() -> AnyView {
    view! { <Input04 /> }.into_any()
}

fn input_05() -> AnyView {
    view! { <Input05 /> }.into_any()
}

fn input_06() -> AnyView {
    view! { <Input06 /> }.into_any()
}

fn input_07() -> AnyView {
    view! { <Input07 /> }.into_any()
}

fn input_08() -> AnyView {
    view! { <Input08 /> }.into_any()
}

fn input_09() -> AnyView {
    view! { <Input09 /> }.into_any()
}

fn input_10() -> AnyView {
    view! { <Input10 /> }.into_any()
}

fn input_11() -> AnyView {
    view! { <Input11 /> }.into_any()
}

fn input_12() -> AnyView {
    view! { <Input12 /> }.into_any()
}

fn input_13() -> AnyView {
    view! { <Input13 /> }.into_any()
}

fn input_14() -> AnyView {
    view! { <Input14 /> }.into_any()
}

fn input_15() -> AnyView {
    view! { <Input15 /> }.into_any()
}

fn input_16() -> AnyView {
    view! { <Input16 /> }.into_any()
}

fn input_17() -> AnyView {
    view! { <Input17 /> }.into_any()
}

fn input_18() -> AnyView {
    view! { <Input18 /> }.into_any()
}

fn input_19() -> AnyView {
    view! { <Input19 /> }.into_any()
}

fn input_20() -> AnyView {
    view! { <Input20 /> }.into_any()
}

fn input_21() -> AnyView {
    view! { <Input21 /> }.into_any()
}

fn input_22() -> AnyView {
    view! { <Input22 /> }.into_any()
}

fn input_23() -> AnyView {
    view! { <Input23 /> }.into_any()
}

fn input_24() -> AnyView {
    view! { <Input24 /> }.into_any()
}

fn input_25() -> AnyView {
    view! { <Input25 /> }.into_any()
}

fn input_26() -> AnyView {
    view! { <Input26 /> }.into_any()
}

fn input_27() -> AnyView {
    view! { <Input27 /> }.into_any()
}

fn input_28() -> AnyView {
    view! { <Input28 /> }.into_any()
}

fn input_29() -> AnyView {
    view! { <Input29 /> }.into_any()
}

fn input_30() -> AnyView {
    view! { <Input30 /> }.into_any()
}

fn input_31() -> AnyView {
    view! { <Input31 /> }.into_any()
}

fn input_32() -> AnyView {
    view! { <Input32 /> }.into_any()
}

fn input_33() -> AnyView {
    view! { <Input33 /> }.into_any()
}

fn input_34() -> AnyView {
    view! { <Input34 /> }.into_any()
}

fn input_35() -> AnyView {
    view! { <Input35 /> }.into_any()
}

fn input_36() -> AnyView {
    view! { <Input36 /> }.into_any()
}

fn input_37() -> AnyView {
    view! { <Input37 /> }.into_any()
}

fn input_38() -> AnyView {
    view! { <Input38 /> }.into_any()
}

fn input_39() -> AnyView {
    view! { <Input39 /> }.into_any()
}

fn input_40() -> AnyView {
    view! { <Input40 /> }.into_any()
}

fn input_41() -> AnyView {
    view! { <Input41 /> }.into_any()
}

fn input_42() -> AnyView {
    view! { <Input42 /> }.into_any()
}

fn input_43() -> AnyView {
    view! { <Input43 /> }.into_any()
}

fn input_44() -> AnyView {
    view! { <Input44 /> }.into_any()
}

fn input_45() -> AnyView {
    view! { <Input45 /> }.into_any()
}

fn input_46() -> AnyView {
    view! { <Input46 /> }.into_any()
}

fn input_47() -> AnyView {
    view! { <Input47 /> }.into_any()
}

fn input_48() -> AnyView {
    view! { <Input48 /> }.into_any()
}

fn input_49() -> AnyView {
    view! { <Input49 /> }.into_any()
}

fn input_50() -> AnyView {
    view! { <Input50 /> }.into_any()
}

fn input_51() -> AnyView {
    view! { <Input51 /> }.into_any()
}

fn input_52() -> AnyView {
    view! { <Input52 /> }.into_any()
}

fn input_53() -> AnyView {
    view! { <Input53 /> }.into_any()
}

fn input_54() -> AnyView {
    view! { <Input54 /> }.into_any()
}

fn input_55() -> AnyView {
    view! { <Input55 /> }.into_any()
}

fn input_56() -> AnyView {
    view! { <Input56 /> }.into_any()
}

fn input_57() -> AnyView {
    view! { <Input57 /> }.into_any()
}

fn input_58() -> AnyView {
    view! { <Input58 /> }.into_any()
}

fn input_59() -> AnyView {
    view! { <Input59 /> }.into_any()
}

fn input_60() -> AnyView {
    view! { <Input60 /> }.into_any()
}

fn input_61() -> AnyView {
    view! { <Input61 /> }.into_any()
}

fn input_62() -> AnyView {
    view! { <Input62 /> }.into_any()
}

fn input_63() -> AnyView {
    view! { <Input63 /> }.into_any()
}

fn input_64() -> AnyView {
    view! { <Input64 /> }.into_any()
}

fn input_65() -> AnyView {
    view! { <Input65 /> }.into_any()
}

fn input_66() -> AnyView {
    view! { <Input66 /> }.into_any()
}

fn loading_01() -> AnyView {
    view! { <Loading01 /> }.into_any()
}

fn loading_02() -> AnyView {
    view! { <Loading02 /> }.into_any()
}

fn loading_03() -> AnyView {
    view! { <Loading03 /> }.into_any()
}

fn loading_04() -> AnyView {
    view! { <Loading04 /> }.into_any()
}

fn loading_05() -> AnyView {
    view! { <Loading05 /> }.into_any()
}

fn loading_06() -> AnyView {
    view! { <Loading06 /> }.into_any()
}

fn loading_07() -> AnyView {
    view! { <Loading07 /> }.into_any()
}

fn modal_01() -> AnyView {
    view! { <Modal01 /> }.into_any()
}

fn modal_02() -> AnyView {
    view! { <Modal02 /> }.into_any()
}

fn modal_03() -> AnyView {
    view! { <Modal03 /> }.into_any()
}

fn modal_04() -> AnyView {
    view! { <Modal04 /> }.into_any()
}

fn modal_05() -> AnyView {
    view! { <Modal05 /> }.into_any()
}

fn modal_06() -> AnyView {
    view! { <Modal06 /> }.into_any()
}

fn modal_07() -> AnyView {
    view! { <Modal07 /> }.into_any()
}

fn modal_08() -> AnyView {
    view! { <Modal08 /> }.into_any()
}

fn modal_09() -> AnyView {
    view! { <Modal09 /> }.into_any()
}

fn modal_10() -> AnyView {
    view! { <Modal10 /> }.into_any()
}

fn modal_11() -> AnyView {
    view! { <Modal11 /> }.into_any()
}

fn modal_12() -> AnyView {
    view! { <Modal12 /> }.into_any()
}

fn modal_13() -> AnyView {
    view! { <Modal13 /> }.into_any()
}

fn modal_14() -> AnyView {
    view! { <Modal14 /> }.into_any()
}

fn navbar_01() -> AnyView {
    view! { <Navbar01 /> }.into_any()
}

fn navbar_02() -> AnyView {
    view! { <Navbar02 /> }.into_any()
}

fn navbar_03() -> AnyView {
    view! { <Navbar03 /> }.into_any()
}

fn navbar_04() -> AnyView {
    view! { <Navbar04 /> }.into_any()
}

fn navbar_05() -> AnyView {
    view! { <Navbar05 /> }.into_any()
}

fn navbar_06() -> AnyView {
    view! { <Navbar06 /> }.into_any()
}

fn navbar_07() -> AnyView {
    view! { <Navbar07 /> }.into_any()
}

fn navbar_08() -> AnyView {
    view! { <Navbar08 /> }.into_any()
}

fn navbar_09() -> AnyView {
    view! { <Navbar09 /> }.into_any()
}

fn navbar_10() -> AnyView {
    view! { <Navbar10 /> }.into_any()
}

fn navbar_11() -> AnyView {
    view! { <Navbar11 /> }.into_any()
}

fn navbar_12() -> AnyView {
    view! { <Navbar12 /> }.into_any()
}

fn navbar_13() -> AnyView {
    view! { <Navbar13 /> }.into_any()
}

fn navbar_14() -> AnyView {
    view! { <Navbar14 /> }.into_any()
}

fn navbar_15() -> AnyView {
    view! { <Navbar15 /> }.into_any()
}

fn navbar_16() -> AnyView {
    view! { <Navbar16 /> }.into_any()
}

fn navbar_17() -> AnyView {
    view! { <Navbar17 /> }.into_any()
}

fn navbar_18() -> AnyView {
    view! { <Navbar18 /> }.into_any()
}

fn navbar_19() -> AnyView {
    view! { <Navbar19 /> }.into_any()
}

fn navbar_20() -> AnyView {
    view! { <Navbar20 /> }.into_any()
}

fn notification_01() -> AnyView {
    view! { <Notification01 /> }.into_any()
}

fn notification_02() -> AnyView {
    view! { <Notification02 /> }.into_any()
}

fn notification_03() -> AnyView {
    view! { <Notification03 /> }.into_any()
}

fn notification_04() -> AnyView {
    view! { <Notification04 /> }.into_any()
}

fn notification_05() -> AnyView {
    view! { <Notification05 /> }.into_any()
}

fn notification_06() -> AnyView {
    view! { <Notification06 /> }.into_any()
}

fn notification_07() -> AnyView {
    view! { <Notification07 /> }.into_any()
}

fn notification_08() -> AnyView {
    view! { <Notification08 /> }.into_any()
}

fn notification_09() -> AnyView {
    view! { <Notification09 /> }.into_any()
}

fn notification_10() -> AnyView {
    view! { <Notification10 /> }.into_any()
}

fn notification_11() -> AnyView {
    view! { <Notification11 /> }.into_any()
}

fn notification_12() -> AnyView {
    view! { <Notification12 /> }.into_any()
}

fn notification_13() -> AnyView {
    view! { <Notification13 /> }.into_any()
}

fn notification_14() -> AnyView {
    view! { <Notification14 /> }.into_any()
}

fn notification_15() -> AnyView {
    view! { <Notification15 /> }.into_any()
}

fn notification_16() -> AnyView {
    view! { <Notification16 /> }.into_any()
}

fn notification_17() -> AnyView {
    view! { <Notification17 /> }.into_any()
}

fn notification_18() -> AnyView {
    view! { <Notification18 /> }.into_any()
}

fn notification_19() -> AnyView {
    view! { <Notification19 /> }.into_any()
}

fn notification_20() -> AnyView {
    view! { <Notification20 /> }.into_any()
}

fn notification_21() -> AnyView {
    view! { <Notification21 /> }.into_any()
}

fn notification_22() -> AnyView {
    view! { <Notification22 /> }.into_any()
}

fn notification_23() -> AnyView {
    view! { <Notification23 /> }.into_any()
}

fn notification_24() -> AnyView {
    view! { <Notification24 /> }.into_any()
}

fn notification_25() -> AnyView {
    view! { <Notification25 /> }.into_any()
}

fn notification_26() -> AnyView {
    view! { <Notification26 /> }.into_any()
}

fn notification_27() -> AnyView {
    view! { <Notification27 /> }.into_any()
}

fn notification_28() -> AnyView {
    view! { <Notification28 /> }.into_any()
}

fn notification_29() -> AnyView {
    view! { <Notification29 /> }.into_any()
}

fn notification_30() -> AnyView {
    view! { <Notification30 /> }.into_any()
}

fn pagination_01() -> AnyView {
    view! { <Pagination01 /> }.into_any()
}

fn pagination_02() -> AnyView {
    view! { <Pagination02 /> }.into_any()
}

fn pagination_03() -> AnyView {
    view! { <Pagination03 /> }.into_any()
}

fn pagination_04() -> AnyView {
    view! { <Pagination04 /> }.into_any()
}

fn pagination_05() -> AnyView {
    view! { <Pagination05 /> }.into_any()
}

fn pagination_06() -> AnyView {
    view! { <Pagination06 /> }.into_any()
}

fn pagination_07() -> AnyView {
    view! { <Pagination07 /> }.into_any()
}

fn pagination_08() -> AnyView {
    view! { <Pagination08 /> }.into_any()
}

fn pagination_09() -> AnyView {
    view! { <Pagination09 /> }.into_any()
}

fn pagination_10() -> AnyView {
    view! { <Pagination10 /> }.into_any()
}

fn pagination_11() -> AnyView {
    view! { <Pagination11 /> }.into_any()
}

fn pagination_12() -> AnyView {
    view! { <Pagination12 /> }.into_any()
}

fn popover_01() -> AnyView {
    view! { <Popover01 /> }.into_any()
}

fn popover_02() -> AnyView {
    view! { <Popover02 /> }.into_any()
}

fn popover_03() -> AnyView {
    view! { <Popover03 /> }.into_any()
}

fn popover_04() -> AnyView {
    view! { <Popover04 /> }.into_any()
}

fn popover_05() -> AnyView {
    view! { <Popover05 /> }.into_any()
}

fn popover_06() -> AnyView {
    view! { <Popover06 /> }.into_any()
}

fn popover_07() -> AnyView {
    view! { <Popover07 /> }.into_any()
}

fn popover_08() -> AnyView {
    view! { <Popover08 /> }.into_any()
}

fn popover_09() -> AnyView {
    view! { <Popover09 /> }.into_any()
}

fn popover_10() -> AnyView {
    view! { <Popover10 /> }.into_any()
}

fn prompt_01() -> AnyView {
    view! { <Prompt01 /> }.into_any()
}

fn prompt_02() -> AnyView {
    view! { <Prompt02 /> }.into_any()
}

fn prompt_03() -> AnyView {
    view! { <Prompt03 /> }.into_any()
}

fn prompt_04() -> AnyView {
    view! { <Prompt04 /> }.into_any()
}

fn prompt_05() -> AnyView {
    view! { <Prompt05 /> }.into_any()
}

fn prompt_06() -> AnyView {
    view! { <Prompt06 /> }.into_any()
}

fn prompt_07() -> AnyView {
    view! { <Prompt07 /> }.into_any()
}

fn prompt_08() -> AnyView {
    view! { <Prompt08 /> }.into_any()
}

fn prompt_09() -> AnyView {
    view! { <Prompt09 /> }.into_any()
}

fn prompt_10() -> AnyView {
    view! { <Prompt10 /> }.into_any()
}

fn prompt_11() -> AnyView {
    view! { <Prompt11 /> }.into_any()
}

fn prompt_12() -> AnyView {
    view! { <Prompt12 /> }.into_any()
}

fn prompt_13() -> AnyView {
    view! { <Prompt13 /> }.into_any()
}

fn radio_01() -> AnyView {
    view! { <Radio01 /> }.into_any()
}

fn radio_02() -> AnyView {
    view! { <Radio02 /> }.into_any()
}

fn radio_03() -> AnyView {
    view! { <Radio03 /> }.into_any()
}

fn radio_04() -> AnyView {
    view! { <Radio04 /> }.into_any()
}

fn radio_05() -> AnyView {
    view! { <Radio05 /> }.into_any()
}

fn radio_06() -> AnyView {
    view! { <Radio06 /> }.into_any()
}

fn radio_07() -> AnyView {
    view! { <Radio07 /> }.into_any()
}

fn radio_08() -> AnyView {
    view! { <Radio08 /> }.into_any()
}

fn radio_09() -> AnyView {
    view! { <Radio09 /> }.into_any()
}

fn radio_10() -> AnyView {
    view! { <Radio10 /> }.into_any()
}

fn radio_11() -> AnyView {
    view! { <Radio11 /> }.into_any()
}

fn radio_12() -> AnyView {
    view! { <Radio12 /> }.into_any()
}

fn radio_13() -> AnyView {
    view! { <Radio13 /> }.into_any()
}

fn radio_14() -> AnyView {
    view! { <Radio14 /> }.into_any()
}

fn radio_15() -> AnyView {
    view! { <Radio15 /> }.into_any()
}

fn radio_16() -> AnyView {
    view! { <Radio16 /> }.into_any()
}

fn radio_17() -> AnyView {
    view! { <Radio17 /> }.into_any()
}

fn radio_18() -> AnyView {
    view! { <Radio18 /> }.into_any()
}

fn radio_19() -> AnyView {
    view! { <Radio19 /> }.into_any()
}

fn radio_20() -> AnyView {
    view! { <Radio20 /> }.into_any()
}

fn review_01() -> AnyView {
    view! { <Review01 /> }.into_any()
}

fn review_02() -> AnyView {
    view! { <Review02 /> }.into_any()
}

fn review_03() -> AnyView {
    view! { <Review03 /> }.into_any()
}

fn review_04() -> AnyView {
    view! { <Review04 /> }.into_any()
}

fn review_05() -> AnyView {
    view! { <Review05 /> }.into_any()
}

fn review_06() -> AnyView {
    view! { <Review06 /> }.into_any()
}

fn review_07() -> AnyView {
    view! { <Review07 /> }.into_any()
}

fn review_08() -> AnyView {
    view! { <Review08 /> }.into_any()
}

fn review_09() -> AnyView {
    view! { <Review09 /> }.into_any()
}

fn review_10() -> AnyView {
    view! { <Review10 /> }.into_any()
}

fn review_11() -> AnyView {
    view! { <Review11 /> }.into_any()
}

fn review_12() -> AnyView {
    view! { <Review12 /> }.into_any()
}

fn review_13() -> AnyView {
    view! { <Review13 /> }.into_any()
}

fn review_14() -> AnyView {
    view! { <Review14 /> }.into_any()
}

fn review_15() -> AnyView {
    view! { <Review15 /> }.into_any()
}

fn review_16() -> AnyView {
    view! { <Review16 /> }.into_any()
}

fn review_17() -> AnyView {
    view! { <Review17 /> }.into_any()
}

fn run_01() -> AnyView {
    view! { <Run01 /> }.into_any()
}

fn run_03() -> AnyView {
    view! { <Run03 /> }.into_any()
}

fn run_02() -> AnyView {
    view! { <Run02 /> }.into_any()
}

fn run_05() -> AnyView {
    view! { <Run05 /> }.into_any()
}

fn run_06() -> AnyView {
    view! { <Run06 /> }.into_any()
}

fn run_04() -> AnyView {
    view! { <Run04 /> }.into_any()
}

fn run_07() -> AnyView {
    view! { <Run07 /> }.into_any()
}

fn run_08() -> AnyView {
    view! { <Run08 /> }.into_any()
}

fn run_09() -> AnyView {
    view! { <Run09 /> }.into_any()
}

fn run_10() -> AnyView {
    view! { <Run10 /> }.into_any()
}

fn run_11() -> AnyView {
    view! { <Run11 /> }.into_any()
}

fn run_12() -> AnyView {
    view! { <Run12 /> }.into_any()
}

fn run_13() -> AnyView {
    view! { <Run13 /> }.into_any()
}

fn run_14() -> AnyView {
    view! { <Run14 /> }.into_any()
}

fn select_01() -> AnyView {
    view! { <Select01 /> }.into_any()
}

fn select_02() -> AnyView {
    view! { <Select02 /> }.into_any()
}

fn select_03() -> AnyView {
    view! { <Select03 /> }.into_any()
}

fn select_04() -> AnyView {
    view! { <Select04 /> }.into_any()
}

fn select_05() -> AnyView {
    view! { <Select05 /> }.into_any()
}

fn select_06() -> AnyView {
    view! { <Select06 /> }.into_any()
}

fn select_07() -> AnyView {
    view! { <Select07 /> }.into_any()
}

fn select_08() -> AnyView {
    view! { <Select08 /> }.into_any()
}

fn select_09() -> AnyView {
    view! { <Select09 /> }.into_any()
}

fn select_10() -> AnyView {
    view! { <Select10 /> }.into_any()
}

fn select_11() -> AnyView {
    view! { <Select11 /> }.into_any()
}

fn select_12() -> AnyView {
    view! { <Select12 /> }.into_any()
}

fn select_13() -> AnyView {
    view! { <Select13 /> }.into_any()
}

fn select_14() -> AnyView {
    view! { <Select14 /> }.into_any()
}

fn select_15() -> AnyView {
    view! { <Select15 /> }.into_any()
}

fn select_16() -> AnyView {
    view! { <Select16 /> }.into_any()
}

fn select_17() -> AnyView {
    view! { <Select17 /> }.into_any()
}

fn select_18() -> AnyView {
    view! { <Select18 /> }.into_any()
}

fn select_19() -> AnyView {
    view! { <Select19 /> }.into_any()
}

fn select_20() -> AnyView {
    view! { <Select20 /> }.into_any()
}

fn select_21() -> AnyView {
    view! { <Select21 /> }.into_any()
}

fn select_22() -> AnyView {
    view! { <Select22 /> }.into_any()
}

fn select_23() -> AnyView {
    view! { <Select23 /> }.into_any()
}

fn select_24() -> AnyView {
    view! { <Select24 /> }.into_any()
}

fn select_25() -> AnyView {
    view! { <Select25 /> }.into_any()
}

fn select_26() -> AnyView {
    view! { <Select26 /> }.into_any()
}

fn select_27() -> AnyView {
    view! { <Select27 /> }.into_any()
}

fn select_28() -> AnyView {
    view! { <Select28 /> }.into_any()
}

fn select_29() -> AnyView {
    view! { <Select29 /> }.into_any()
}

fn select_30() -> AnyView {
    view! { <Select30 /> }.into_any()
}

fn select_31() -> AnyView {
    view! { <Select31 /> }.into_any()
}

fn select_32() -> AnyView {
    view! { <Select32 /> }.into_any()
}

fn select_33() -> AnyView {
    view! { <Select33 /> }.into_any()
}

fn select_34() -> AnyView {
    view! { <Select34 /> }.into_any()
}

fn select_35() -> AnyView {
    view! { <Select35 /> }.into_any()
}

fn select_36() -> AnyView {
    view! { <Select36 /> }.into_any()
}

fn select_37() -> AnyView {
    view! { <Select37 /> }.into_any()
}

fn select_38() -> AnyView {
    view! { <Select38 /> }.into_any()
}

fn select_39() -> AnyView {
    view! { <Select39 /> }.into_any()
}

fn select_40() -> AnyView {
    view! { <Select40 /> }.into_any()
}

fn select_41() -> AnyView {
    view! { <Select41 /> }.into_any()
}

fn select_42() -> AnyView {
    view! { <Select42 /> }.into_any()
}

fn select_43() -> AnyView {
    view! { <Select43 /> }.into_any()
}

fn select_44() -> AnyView {
    view! { <Select44 /> }.into_any()
}

fn select_45() -> AnyView {
    view! { <Select45 /> }.into_any()
}

fn select_46() -> AnyView {
    view! { <Select46 /> }.into_any()
}

fn select_47() -> AnyView {
    view! { <Select47 /> }.into_any()
}

fn select_48() -> AnyView {
    view! { <Select48 /> }.into_any()
}

fn select_49() -> AnyView {
    view! { <Select49 /> }.into_any()
}

fn select_50() -> AnyView {
    view! { <Select50 /> }.into_any()
}

fn select_51() -> AnyView {
    view! { <Select51 /> }.into_any()
}

fn select_52() -> AnyView {
    view! { <Select52 /> }.into_any()
}

fn select_53() -> AnyView {
    view! { <Select53 /> }.into_any()
}

fn slider_01() -> AnyView {
    view! { <Slider01 /> }.into_any()
}

fn slider_02() -> AnyView {
    view! { <Slider02 /> }.into_any()
}

fn slider_03() -> AnyView {
    view! { <Slider03 /> }.into_any()
}

fn slider_04() -> AnyView {
    view! { <Slider04 /> }.into_any()
}

fn slider_05() -> AnyView {
    view! { <Slider05 /> }.into_any()
}

fn slider_06() -> AnyView {
    view! { <Slider06 /> }.into_any()
}

fn slider_07() -> AnyView {
    view! { <Slider07 /> }.into_any()
}

fn slider_08() -> AnyView {
    view! { <Slider08 /> }.into_any()
}

fn slider_09() -> AnyView {
    view! { <Slider09 /> }.into_any()
}

fn slider_10() -> AnyView {
    view! { <Slider10 /> }.into_any()
}

fn slider_11() -> AnyView {
    view! { <Slider11 /> }.into_any()
}

fn slider_12() -> AnyView {
    view! { <Slider12 /> }.into_any()
}

fn slider_13() -> AnyView {
    view! { <Slider13 /> }.into_any()
}

fn slider_14() -> AnyView {
    view! { <Slider14 /> }.into_any()
}

fn slider_15() -> AnyView {
    view! { <Slider15 /> }.into_any()
}

fn slider_16() -> AnyView {
    view! { <Slider16 /> }.into_any()
}

fn slider_17() -> AnyView {
    view! { <Slider17 /> }.into_any()
}

fn slider_18() -> AnyView {
    view! { <Slider18 /> }.into_any()
}

fn slider_19() -> AnyView {
    view! { <Slider19 /> }.into_any()
}

fn slider_20() -> AnyView {
    view! { <Slider20 /> }.into_any()
}

fn slider_21() -> AnyView {
    view! { <Slider21 /> }.into_any()
}

fn slider_22() -> AnyView {
    view! { <Slider22 /> }.into_any()
}

fn slider_23() -> AnyView {
    view! { <Slider23 /> }.into_any()
}

fn slider_24() -> AnyView {
    view! { <Slider24 /> }.into_any()
}

fn slider_25() -> AnyView {
    view! { <Slider25 /> }.into_any()
}

fn slider_26() -> AnyView {
    view! { <Slider26 /> }.into_any()
}

fn slider_27() -> AnyView {
    view! { <Slider27 /> }.into_any()
}

fn stepper_01() -> AnyView {
    view! { <Stepper01 /> }.into_any()
}

fn stepper_02() -> AnyView {
    view! { <Stepper02 /> }.into_any()
}

fn stepper_03() -> AnyView {
    view! { <Stepper03 /> }.into_any()
}

fn stepper_04() -> AnyView {
    view! { <Stepper04 /> }.into_any()
}

fn stepper_05() -> AnyView {
    view! { <Stepper05 /> }.into_any()
}

fn stepper_06() -> AnyView {
    view! { <Stepper06 /> }.into_any()
}

fn stepper_07() -> AnyView {
    view! { <Stepper07 /> }.into_any()
}

fn stepper_08() -> AnyView {
    view! { <Stepper08 /> }.into_any()
}

fn stepper_09() -> AnyView {
    view! { <Stepper09 /> }.into_any()
}

fn stepper_10() -> AnyView {
    view! { <Stepper10 /> }.into_any()
}

fn stepper_11() -> AnyView {
    view! { <Stepper11 /> }.into_any()
}

fn stepper_12() -> AnyView {
    view! { <Stepper12 /> }.into_any()
}

fn stepper_13() -> AnyView {
    view! { <Stepper13 /> }.into_any()
}

fn stepper_14() -> AnyView {
    view! { <Stepper14 /> }.into_any()
}

fn stepper_15() -> AnyView {
    view! { <Stepper15 /> }.into_any()
}

fn stepper_16() -> AnyView {
    view! { <Stepper16 /> }.into_any()
}

fn stepper_17() -> AnyView {
    view! { <Stepper17 /> }.into_any()
}

fn subtask_01() -> AnyView {
    view! { <Subtask01 /> }.into_any()
}

fn subtask_02() -> AnyView {
    view! { <Subtask02 /> }.into_any()
}

fn subtask_03() -> AnyView {
    view! { <Subtask03 /> }.into_any()
}

fn subtask_04() -> AnyView {
    view! { <Subtask04 /> }.into_any()
}

fn subtask_05() -> AnyView {
    view! { <Subtask05 /> }.into_any()
}

fn subtask_06() -> AnyView {
    view! { <Subtask06 /> }.into_any()
}

fn subtask_07() -> AnyView {
    view! { <Subtask07 /> }.into_any()
}

fn subtask_08() -> AnyView {
    view! { <Subtask08 /> }.into_any()
}

fn switch_01() -> AnyView {
    view! { <Switch01 /> }.into_any()
}

fn switch_02() -> AnyView {
    view! { <Switch02 /> }.into_any()
}

fn switch_03() -> AnyView {
    view! { <Switch03 /> }.into_any()
}

fn switch_04() -> AnyView {
    view! { <Switch04 /> }.into_any()
}

fn switch_05() -> AnyView {
    view! { <Switch05 /> }.into_any()
}

fn switch_06() -> AnyView {
    view! { <Switch06 /> }.into_any()
}

fn switch_07() -> AnyView {
    view! { <Switch07 /> }.into_any()
}

fn switch_08() -> AnyView {
    view! { <Switch08 /> }.into_any()
}

fn switch_09() -> AnyView {
    view! { <Switch09 /> }.into_any()
}

fn switch_10() -> AnyView {
    view! { <Switch10 /> }.into_any()
}

fn switch_11() -> AnyView {
    view! { <Switch11 /> }.into_any()
}

fn switch_12() -> AnyView {
    view! { <Switch12 /> }.into_any()
}

fn switch_13() -> AnyView {
    view! { <Switch13 /> }.into_any()
}

fn switch_14() -> AnyView {
    view! { <Switch14 /> }.into_any()
}

fn switch_15() -> AnyView {
    view! { <Switch15 /> }.into_any()
}

fn switch_16() -> AnyView {
    view! { <Switch16 /> }.into_any()
}

fn switch_17() -> AnyView {
    view! { <Switch17 /> }.into_any()
}

fn table_01() -> AnyView {
    view! { <Table01 /> }.into_any()
}

fn table_02() -> AnyView {
    view! { <Table02 /> }.into_any()
}

fn table_03() -> AnyView {
    view! { <Table03 /> }.into_any()
}

fn table_04() -> AnyView {
    view! { <Table04 /> }.into_any()
}

fn table_05() -> AnyView {
    view! { <Table05 /> }.into_any()
}

fn table_06() -> AnyView {
    view! { <Table06 /> }.into_any()
}

fn table_07() -> AnyView {
    view! { <Table07 /> }.into_any()
}

fn table_08() -> AnyView {
    view! { <Table08 /> }.into_any()
}

fn table_09() -> AnyView {
    view! { <Table09 /> }.into_any()
}

fn table_10() -> AnyView {
    view! { <Table10 /> }.into_any()
}

fn table_11() -> AnyView {
    view! { <Table11 /> }.into_any()
}

fn table_12() -> AnyView {
    view! { <Table12 /> }.into_any()
}

fn table_13() -> AnyView {
    view! { <Table13 /> }.into_any()
}

fn table_14() -> AnyView {
    view! { <Table14 /> }.into_any()
}

fn table_15() -> AnyView {
    view! { <Table15 /> }.into_any()
}

fn table_16() -> AnyView {
    view! { <Table16 /> }.into_any()
}

fn table_17() -> AnyView {
    view! { <Table17 /> }.into_any()
}

fn table_18() -> AnyView {
    view! { <Table18 /> }.into_any()
}

fn table_19() -> AnyView {
    view! { <Table19 /> }.into_any()
}

fn table_20() -> AnyView {
    view! { <Table20 /> }.into_any()
}

fn tabs_01() -> AnyView {
    view! { <Tabs01 /> }.into_any()
}

fn tabs_02() -> AnyView {
    view! { <Tabs02 /> }.into_any()
}

fn tabs_03() -> AnyView {
    view! { <Tabs03 /> }.into_any()
}

fn tabs_04() -> AnyView {
    view! { <Tabs04 /> }.into_any()
}

fn tabs_05() -> AnyView {
    view! { <Tabs05 /> }.into_any()
}

fn tabs_06() -> AnyView {
    view! { <Tabs06 /> }.into_any()
}

fn tabs_07() -> AnyView {
    view! { <Tabs07 /> }.into_any()
}

fn tabs_08() -> AnyView {
    view! { <Tabs08 /> }.into_any()
}

fn tabs_09() -> AnyView {
    view! { <Tabs09 /> }.into_any()
}

fn tabs_10() -> AnyView {
    view! { <Tabs10 /> }.into_any()
}

fn tabs_11() -> AnyView {
    view! { <Tabs11 /> }.into_any()
}

fn tabs_12() -> AnyView {
    view! { <Tabs12 /> }.into_any()
}

fn tabs_13() -> AnyView {
    view! { <Tabs13 /> }.into_any()
}

fn tabs_14() -> AnyView {
    view! { <Tabs14 /> }.into_any()
}

fn tabs_15() -> AnyView {
    view! { <Tabs15 /> }.into_any()
}

fn tabs_16() -> AnyView {
    view! { <Tabs16 /> }.into_any()
}

fn tabs_17() -> AnyView {
    view! { <Tabs17 /> }.into_any()
}

fn tabs_18() -> AnyView {
    view! { <Tabs18 /> }.into_any()
}

fn tabs_19() -> AnyView {
    view! { <Tabs19 /> }.into_any()
}

fn tabs_20() -> AnyView {
    view! { <Tabs20 /> }.into_any()
}

fn teams_01() -> AnyView {
    view! { <Teams01 /> }.into_any()
}

fn teams_02() -> AnyView {
    view! { <Teams02 /> }.into_any()
}

fn teams_03() -> AnyView {
    view! { <Teams03 /> }.into_any()
}

fn teams_04() -> AnyView {
    view! { <Teams04 /> }.into_any()
}

fn teams_05() -> AnyView {
    view! { <Teams05 /> }.into_any()
}

fn teams_06() -> AnyView {
    view! { <Teams06 /> }.into_any()
}

fn teams_07() -> AnyView {
    view! { <Teams07 /> }.into_any()
}

fn teams_08() -> AnyView {
    view! { <Teams08 /> }.into_any()
}

fn teams_09() -> AnyView {
    view! { <Teams09 /> }.into_any()
}

fn text_effect_01() -> AnyView {
    view! { <TextEffect01 /> }.into_any()
}

fn text_effect_02() -> AnyView {
    view! { <TextEffect02 /> }.into_any()
}

fn text_effect_03() -> AnyView {
    view! { <TextEffect03 /> }.into_any()
}

fn text_effect_04() -> AnyView {
    view! { <TextEffect04 /> }.into_any()
}

fn text_effect_05() -> AnyView {
    view! { <TextEffect05 /> }.into_any()
}

fn text_effect_06() -> AnyView {
    view! { <TextEffect06 /> }.into_any()
}

fn textarea_01() -> AnyView {
    view! { <Textarea01 /> }.into_any()
}

fn textarea_02() -> AnyView {
    view! { <Textarea02 /> }.into_any()
}

fn textarea_03() -> AnyView {
    view! { <Textarea03 /> }.into_any()
}

fn textarea_04() -> AnyView {
    view! { <Textarea04 /> }.into_any()
}

fn textarea_05() -> AnyView {
    view! { <Textarea05 /> }.into_any()
}

fn textarea_06() -> AnyView {
    view! { <Textarea06 /> }.into_any()
}

fn textarea_07() -> AnyView {
    view! { <Textarea07 /> }.into_any()
}

fn textarea_08() -> AnyView {
    view! { <Textarea08 /> }.into_any()
}

fn textarea_09() -> AnyView {
    view! { <Textarea09 /> }.into_any()
}

fn textarea_10() -> AnyView {
    view! { <Textarea10 /> }.into_any()
}

fn textarea_11() -> AnyView {
    view! { <Textarea11 /> }.into_any()
}

fn textarea_12() -> AnyView {
    view! { <Textarea12 /> }.into_any()
}

fn textarea_13() -> AnyView {
    view! { <Textarea13 /> }.into_any()
}

fn textarea_14() -> AnyView {
    view! { <Textarea14 /> }.into_any()
}

fn textarea_15() -> AnyView {
    view! { <Textarea15 /> }.into_any()
}

fn textarea_16() -> AnyView {
    view! { <Textarea16 /> }.into_any()
}

fn textarea_17() -> AnyView {
    view! { <Textarea17 /> }.into_any()
}

fn textarea_18() -> AnyView {
    view! { <Textarea18 /> }.into_any()
}

fn textarea_19() -> AnyView {
    view! { <Textarea19 /> }.into_any()
}

fn textarea_20() -> AnyView {
    view! { <Textarea20 /> }.into_any()
}

fn timeline_01() -> AnyView {
    view! { <Timeline01 /> }.into_any()
}

fn timeline_02() -> AnyView {
    view! { <Timeline02 /> }.into_any()
}

fn timeline_03() -> AnyView {
    view! { <Timeline03 /> }.into_any()
}

fn timeline_04() -> AnyView {
    view! { <Timeline04 /> }.into_any()
}

fn timeline_05() -> AnyView {
    view! { <Timeline05 /> }.into_any()
}

fn timeline_06() -> AnyView {
    view! { <Timeline06 /> }.into_any()
}

fn timeline_07() -> AnyView {
    view! { <Timeline07 /> }.into_any()
}

fn timeline_08() -> AnyView {
    view! { <Timeline08 /> }.into_any()
}

fn timeline_09() -> AnyView {
    view! { <Timeline09 /> }.into_any()
}

fn timeline_10() -> AnyView {
    view! { <Timeline10 /> }.into_any()
}

fn timeline_11() -> AnyView {
    view! { <Timeline11 /> }.into_any()
}

fn timeline_12() -> AnyView {
    view! { <Timeline12 /> }.into_any()
}

fn tooltip_01() -> AnyView {
    view! { <Tooltip01 /> }.into_any()
}

fn tooltip_02() -> AnyView {
    view! { <Tooltip02 /> }.into_any()
}

fn tooltip_03() -> AnyView {
    view! { <Tooltip03 /> }.into_any()
}

fn tooltip_04() -> AnyView {
    view! { <Tooltip04 /> }.into_any()
}

fn tooltip_05() -> AnyView {
    view! { <Tooltip05 /> }.into_any()
}

fn tooltip_06() -> AnyView {
    view! { <Tooltip06 /> }.into_any()
}

fn tooltip_07() -> AnyView {
    view! { <Tooltip07 /> }.into_any()
}

fn tooltip_08() -> AnyView {
    view! { <Tooltip08 /> }.into_any()
}

fn tooltip_09() -> AnyView {
    view! { <Tooltip09 /> }.into_any()
}

fn tooltip_10() -> AnyView {
    view! { <Tooltip10 /> }.into_any()
}

fn tooltip_11() -> AnyView {
    view! { <Tooltip11 /> }.into_any()
}

fn tooltip_12() -> AnyView {
    view! { <Tooltip12 /> }.into_any()
}

fn tree_01() -> AnyView {
    view! { <Tree01 /> }.into_any()
}

fn tree_02() -> AnyView {
    view! { <Tree02 /> }.into_any()
}

fn tree_03() -> AnyView {
    view! { <Tree03 /> }.into_any()
}

fn tree_04() -> AnyView {
    view! { <Tree04 /> }.into_any()
}

fn tree_05() -> AnyView {
    view! { <Tree05 /> }.into_any()
}

fn tree_06() -> AnyView {
    view! { <Tree06 /> }.into_any()
}

fn tree_07() -> AnyView {
    view! { <Tree07 /> }.into_any()
}

fn tree_08() -> AnyView {
    view! { <Tree08 /> }.into_any()
}

fn tree_09() -> AnyView {
    view! { <Tree09 /> }.into_any()
}

fn tree_10() -> AnyView {
    view! { <Tree10 /> }.into_any()
}

fn tree_11() -> AnyView {
    view! { <Tree11 /> }.into_any()
}

fn tree_12() -> AnyView {
    view! { <Tree12 /> }.into_any()
}

fn tree_13() -> AnyView {
    view! { <Tree13 /> }.into_any()
}

fn tree_14() -> AnyView {
    view! { <Tree14 /> }.into_any()
}

fn tree_15() -> AnyView {
    view! { <Tree15 /> }.into_any()
}

fn voice_01() -> AnyView {
    view! { <Voice01 /> }.into_any()
}

fn voice_02() -> AnyView {
    view! { <Voice02 /> }.into_any()
}

fn voice_03() -> AnyView {
    view! { <Voice03 /> }.into_any()
}

fn voice_04() -> AnyView {
    view! { <Voice04 /> }.into_any()
}

fn voice_05() -> AnyView {
    view! { <Voice05 /> }.into_any()
}

fn ai_studio_01() -> AnyView {
    view! { <AiStudio01 /> }.into_any()
}

fn ai_studio_02() -> AnyView {
    view! { <AiStudio02 /> }.into_any()
}

fn ai_studio_03() -> AnyView {
    view! { <AiStudio03 /> }.into_any()
}

fn ai_studio_04() -> AnyView {
    view! { <AiStudio04 /> }.into_any()
}

fn ai_studio_05() -> AnyView {
    view! { <AiStudio05 /> }.into_any()
}

fn ai_studio_06() -> AnyView {
    view! { <AiStudio06 /> }.into_any()
}

fn ai_studio_07() -> AnyView {
    view! { <AiStudio07 /> }.into_any()
}

fn ai_studio_08() -> AnyView {
    view! { <AiStudio08 /> }.into_any()
}

fn ai_studio_09() -> AnyView {
    view! { <AiStudio09 /> }.into_any()
}

fn ai_studio_10() -> AnyView {
    view! { <AiStudio10 /> }.into_any()
}

fn ai_studio_11() -> AnyView {
    view! { <AiStudio11 /> }.into_any()
}

fn ai_studio_12() -> AnyView {
    view! { <AiStudio12 /> }.into_any()
}

fn ai_studio_13() -> AnyView {
    view! { <AiStudio13 /> }.into_any()
}

fn ai_studio_14() -> AnyView {
    view! { <AiStudio14 /> }.into_any()
}

fn ai_studio_15() -> AnyView {
    view! { <AiStudio15 /> }.into_any()
}

fn ai_studio_16() -> AnyView {
    view! { <AiStudio16 /> }.into_any()
}

fn ai_studio_17() -> AnyView {
    view! { <AiStudio17 /> }.into_any()
}

fn ai_studio_18() -> AnyView {
    view! { <AiStudio18 /> }.into_any()
}

fn assistant_01() -> AnyView {
    view! { <Assistant01 /> }.into_any()
}

fn assistant_02() -> AnyView {
    view! { <Assistant02 /> }.into_any()
}

fn assistant_03() -> AnyView {
    view! { <Assistant03 /> }.into_any()
}

fn assistant_04() -> AnyView {
    view! { <Assistant04 /> }.into_any()
}

fn assistant_05() -> AnyView {
    view! { <Assistant05 /> }.into_any()
}

fn assistant_06() -> AnyView {
    view! { <Assistant06 /> }.into_any()
}

fn assistant_07() -> AnyView {
    view! { <Assistant07 /> }.into_any()
}

fn assistant_08() -> AnyView {
    view! { <Assistant08 /> }.into_any()
}

fn assistant_09() -> AnyView {
    view! { <Assistant09 /> }.into_any()
}

fn assistant_10() -> AnyView {
    view! { <Assistant10 /> }.into_any()
}

fn assistant_11() -> AnyView {
    view! { <Assistant11 /> }.into_any()
}

fn assistant_12() -> AnyView {
    view! { <Assistant12 /> }.into_any()
}

fn audio_player_01() -> AnyView {
    view! { <AudioPlayer01 /> }.into_any()
}

fn audio_player_02() -> AnyView {
    view! { <AudioPlayer02 /> }.into_any()
}

fn audio_player_03() -> AnyView {
    view! { <AudioPlayer03 /> }.into_any()
}

fn audio_player_04() -> AnyView {
    view! { <AudioPlayer04 /> }.into_any()
}

fn audio_player_05() -> AnyView {
    view! { <AudioPlayer05 /> }.into_any()
}

fn audio_player_06() -> AnyView {
    view! { <AudioPlayer06 /> }.into_any()
}

fn audio_player_07() -> AnyView {
    view! { <AudioPlayer07 /> }.into_any()
}

fn audio_player_08() -> AnyView {
    view! { <AudioPlayer08 /> }.into_any()
}

fn audio_player_09() -> AnyView {
    view! { <AudioPlayer09 /> }.into_any()
}

fn audio_player_10() -> AnyView {
    view! { <AudioPlayer10 /> }.into_any()
}

fn audio_player_11() -> AnyView {
    view! { <AudioPlayer11 /> }.into_any()
}

fn audio_player_12() -> AnyView {
    view! { <AudioPlayer12 /> }.into_any()
}

fn auth_kit_01() -> AnyView {
    view! { <AuthKit01 /> }.into_any()
}

fn auth_kit_02() -> AnyView {
    view! { <AuthKit02 /> }.into_any()
}

fn auth_kit_03() -> AnyView {
    view! { <AuthKit03 /> }.into_any()
}

fn auth_kit_04() -> AnyView {
    view! { <AuthKit04 /> }.into_any()
}

fn auth_kit_05() -> AnyView {
    view! { <AuthKit05 /> }.into_any()
}

fn auth_kit_06() -> AnyView {
    view! { <AuthKit06 /> }.into_any()
}

fn auth_kit_07() -> AnyView {
    view! { <AuthKit07 /> }.into_any()
}

fn auth_kit_08() -> AnyView {
    view! { <AuthKit08 /> }.into_any()
}

fn auth_kit_09() -> AnyView {
    view! { <AuthKit09 /> }.into_any()
}

fn auth_kit_10() -> AnyView {
    view! { <AuthKit10 /> }.into_any()
}

fn auth_kit_11() -> AnyView {
    view! { <AuthKit11 /> }.into_any()
}

fn auth_kit_12() -> AnyView {
    view! { <AuthKit12 /> }.into_any()
}

fn auth_kit_13() -> AnyView {
    view! { <AuthKit13 /> }.into_any()
}

fn auth_kit_14() -> AnyView {
    view! { <AuthKit14 /> }.into_any()
}

fn auth_kit_15() -> AnyView {
    view! { <AuthKit15 /> }.into_any()
}

fn auth_kit_16() -> AnyView {
    view! { <AuthKit16 /> }.into_any()
}

fn auth_kit_17() -> AnyView {
    view! { <AuthKit17 /> }.into_any()
}

fn auth_kit_18() -> AnyView {
    view! { <AuthKit18 /> }.into_any()
}

fn auth_kit_19() -> AnyView {
    view! { <AuthKit19 /> }.into_any()
}

fn auth_kit_20() -> AnyView {
    view! { <AuthKit20 /> }.into_any()
}

fn auth_kit_21() -> AnyView {
    view! { <AuthKit21 /> }.into_any()
}

fn auth_kit_22() -> AnyView {
    view! { <AuthKit22 /> }.into_any()
}

fn auth_kit_23() -> AnyView {
    view! { <AuthKit23 /> }.into_any()
}

fn auth_kit_24() -> AnyView {
    view! { <AuthKit24 /> }.into_any()
}

fn auth_kit_25() -> AnyView {
    view! { <AuthKit25 /> }.into_any()
}

fn auth_kit_26() -> AnyView {
    view! { <AuthKit26 /> }.into_any()
}

fn auth_kit_27() -> AnyView {
    view! { <AuthKit27 /> }.into_any()
}

fn auth_kit_28() -> AnyView {
    view! { <AuthKit28 /> }.into_any()
}

fn auth_kit_29() -> AnyView {
    view! { <AuthKit29 /> }.into_any()
}

fn auth_kit_30() -> AnyView {
    view! { <AuthKit30 /> }.into_any()
}

fn auth_kit_31() -> AnyView {
    view! { <AuthKit31 /> }.into_any()
}

fn auth_kit_32() -> AnyView {
    view! { <AuthKit32 /> }.into_any()
}

fn auth_kit_33() -> AnyView {
    view! { <AuthKit33 /> }.into_any()
}

fn auth_kit_34() -> AnyView {
    view! { <AuthKit34 /> }.into_any()
}

fn auth_kit_35() -> AnyView {
    view! { <AuthKit35 /> }.into_any()
}

fn auth_kit_36() -> AnyView {
    view! { <AuthKit36 /> }.into_any()
}

fn auth_kit_37() -> AnyView {
    view! { <AuthKit37 /> }.into_any()
}

fn auth_kit_38() -> AnyView {
    view! { <AuthKit38 /> }.into_any()
}

fn auth_kit_39() -> AnyView {
    view! { <AuthKit39 /> }.into_any()
}

fn auth_kit_40() -> AnyView {
    view! { <AuthKit40 /> }.into_any()
}

fn auth_kit_41() -> AnyView {
    view! { <AuthKit41 /> }.into_any()
}

fn auth_kit_42() -> AnyView {
    view! { <AuthKit42 /> }.into_any()
}

fn auth_kit_43() -> AnyView {
    view! { <AuthKit43 /> }.into_any()
}

fn auth_kit_44() -> AnyView {
    view! { <AuthKit44 /> }.into_any()
}

fn auth_kit_45() -> AnyView {
    view! { <AuthKit45 /> }.into_any()
}

fn auth_kit_46() -> AnyView {
    view! { <AuthKit46 /> }.into_any()
}

fn auth_kit_47() -> AnyView {
    view! { <AuthKit47 /> }.into_any()
}

fn auth_kit_48() -> AnyView {
    view! { <AuthKit48 /> }.into_any()
}

fn avatar_generator_01() -> AnyView {
    view! { <AvatarGenerator01 /> }.into_any()
}

fn avatar_generator_02() -> AnyView {
    view! { <AvatarGenerator02 /> }.into_any()
}

fn avatar_generator_03() -> AnyView {
    view! { <AvatarGenerator03 /> }.into_any()
}

fn avatar_generator_04() -> AnyView {
    view! { <AvatarGenerator04 /> }.into_any()
}

fn avatar_generator_05() -> AnyView {
    view! { <AvatarGenerator05 /> }.into_any()
}

fn avatar_generator_06() -> AnyView {
    view! { <AvatarGenerator06 /> }.into_any()
}

fn carousel_01() -> AnyView {
    view! { <Carousel01 /> }.into_any()
}

fn carousel_02() -> AnyView {
    view! { <Carousel02 /> }.into_any()
}

fn carousel_03() -> AnyView {
    view! { <Carousel03 /> }.into_any()
}

fn carousel_04() -> AnyView {
    view! { <Carousel04 /> }.into_any()
}

fn cascader_01() -> AnyView {
    view! { <Cascader01 /> }.into_any()
}

fn cascader_02() -> AnyView {
    view! { <Cascader02 /> }.into_any()
}

fn cascader_03() -> AnyView {
    view! { <Cascader03 /> }.into_any()
}

fn cascader_04() -> AnyView {
    view! { <Cascader04 /> }.into_any()
}

fn color_picker_01() -> AnyView {
    view! { <ColorPicker01 /> }.into_any()
}

fn color_picker_02() -> AnyView {
    view! { <ColorPicker02 /> }.into_any()
}

fn color_picker_03() -> AnyView {
    view! { <ColorPicker03 /> }.into_any()
}

fn color_picker_04() -> AnyView {
    view! { <ColorPicker04 /> }.into_any()
}

fn color_picker_05() -> AnyView {
    view! { <ColorPicker05 /> }.into_any()
}

fn color_picker_06() -> AnyView {
    view! { <ColorPicker06 /> }.into_any()
}

fn color_picker_07() -> AnyView {
    view! { <ColorPicker07 /> }.into_any()
}

fn color_picker_08() -> AnyView {
    view! { <ColorPicker08 /> }.into_any()
}

fn command_palette_01() -> AnyView {
    view! { <CommandPalette01 /> }.into_any()
}

fn command_palette_02() -> AnyView {
    view! { <CommandPalette02 /> }.into_any()
}

fn command_palette_03() -> AnyView {
    view! { <CommandPalette03 /> }.into_any()
}

fn command_palette_04() -> AnyView {
    view! { <CommandPalette04 /> }.into_any()
}

fn command_palette_05() -> AnyView {
    view! { <CommandPalette05 /> }.into_any()
}

fn command_palette_06() -> AnyView {
    view! { <CommandPalette06 /> }.into_any()
}

fn context_menu_01() -> AnyView {
    view! { <ContextMenu01 /> }.into_any()
}

fn context_menu_02() -> AnyView {
    view! { <ContextMenu02 /> }.into_any()
}

fn context_menu_03() -> AnyView {
    view! { <ContextMenu03 /> }.into_any()
}

fn context_menu_04() -> AnyView {
    view! { <ContextMenu04 /> }.into_any()
}

fn crypto_01() -> AnyView {
    view! { <Crypto01 /> }.into_any()
}

fn crypto_02() -> AnyView {
    view! { <Crypto02 /> }.into_any()
}

fn crypto_03() -> AnyView {
    view! { <Crypto03 /> }.into_any()
}

fn crypto_04() -> AnyView {
    view! { <Crypto04 /> }.into_any()
}

fn crypto_05() -> AnyView {
    view! { <Crypto05 /> }.into_any()
}

fn crypto_06() -> AnyView {
    view! { <Crypto06 /> }.into_any()
}

fn crypto_07() -> AnyView {
    view! { <Crypto07 /> }.into_any()
}

fn crypto_08() -> AnyView {
    view! { <Crypto08 /> }.into_any()
}

fn crypto_09() -> AnyView {
    view! { <Crypto09 /> }.into_any()
}

fn crypto_10() -> AnyView {
    view! { <Crypto10 /> }.into_any()
}

fn crypto_11() -> AnyView {
    view! { <Crypto11 /> }.into_any()
}

fn crypto_12() -> AnyView {
    view! { <Crypto12 /> }.into_any()
}

fn crypto_13() -> AnyView {
    view! { <Crypto13 /> }.into_any()
}

fn crypto_14() -> AnyView {
    view! { <Crypto14 /> }.into_any()
}

fn crypto_15() -> AnyView {
    view! { <Crypto15 /> }.into_any()
}

fn crypto_16() -> AnyView {
    view! { <Crypto16 /> }.into_any()
}

fn crypto_17() -> AnyView {
    view! { <Crypto17 /> }.into_any()
}

fn crypto_18() -> AnyView {
    view! { <Crypto18 /> }.into_any()
}

fn crypto_19() -> AnyView {
    view! { <Crypto19 /> }.into_any()
}

fn crypto_20() -> AnyView {
    view! { <Crypto20 /> }.into_any()
}

fn data_grid_01() -> AnyView {
    view! { <DataGrid01 /> }.into_any()
}

fn data_grid_02() -> AnyView {
    view! { <DataGrid02 /> }.into_any()
}

fn data_grid_03() -> AnyView {
    view! { <DataGrid03 /> }.into_any()
}

fn data_grid_04() -> AnyView {
    view! { <DataGrid04 /> }.into_any()
}

fn data_grid_05() -> AnyView {
    view! { <DataGrid05 /> }.into_any()
}

fn data_grid_06() -> AnyView {
    view! { <DataGrid06 /> }.into_any()
}

fn data_grid_07() -> AnyView {
    view! { <DataGrid07 /> }.into_any()
}

fn data_grid_08() -> AnyView {
    view! { <DataGrid08 /> }.into_any()
}

fn diff_viewer_01() -> AnyView {
    view! { <DiffViewer01 /> }.into_any()
}

fn diff_viewer_02() -> AnyView {
    view! { <DiffViewer02 /> }.into_any()
}

fn diff_viewer_03() -> AnyView {
    view! { <DiffViewer03 /> }.into_any()
}

fn diff_viewer_04() -> AnyView {
    view! { <DiffViewer04 /> }.into_any()
}

fn dock_01() -> AnyView {
    view! { <Dock01 /> }.into_any()
}

fn dock_02() -> AnyView {
    view! { <Dock02 /> }.into_any()
}

fn dock_03() -> AnyView {
    view! { <Dock03 /> }.into_any()
}

fn dock_04() -> AnyView {
    view! { <Dock04 /> }.into_any()
}

fn drawer_01() -> AnyView {
    view! { <Drawer01 /> }.into_any()
}

fn drawer_02() -> AnyView {
    view! { <Drawer02 /> }.into_any()
}

fn drawer_03() -> AnyView {
    view! { <Drawer03 /> }.into_any()
}

fn drawer_04() -> AnyView {
    view! { <Drawer04 /> }.into_any()
}

fn editor_01() -> AnyView {
    view! { <Editor01 /> }.into_any()
}

fn editor_02() -> AnyView {
    view! { <Editor02 /> }.into_any()
}

fn editor_03() -> AnyView {
    view! { <Editor03 /> }.into_any()
}

fn editor_04() -> AnyView {
    view! { <Editor04 /> }.into_any()
}

fn editor_05() -> AnyView {
    view! { <Editor05 /> }.into_any()
}

fn editor_06() -> AnyView {
    view! { <Editor06 /> }.into_any()
}

fn editor_07() -> AnyView {
    view! { <Editor07 /> }.into_any()
}

fn editor_08() -> AnyView {
    view! { <Editor08 /> }.into_any()
}

fn emoji_picker_01() -> AnyView {
    view! { <EmojiPicker01 /> }.into_any()
}

fn emoji_picker_02() -> AnyView {
    view! { <EmojiPicker02 /> }.into_any()
}

fn emoji_picker_03() -> AnyView {
    view! { <EmojiPicker03 /> }.into_any()
}

fn emoji_picker_04() -> AnyView {
    view! { <EmojiPicker04 /> }.into_any()
}

fn gantt_01() -> AnyView {
    view! { <Gantt01 /> }.into_any()
}

fn gantt_02() -> AnyView {
    view! { <Gantt02 /> }.into_any()
}

fn gantt_03() -> AnyView {
    view! { <Gantt03 /> }.into_any()
}

fn gantt_04() -> AnyView {
    view! { <Gantt04 /> }.into_any()
}

fn kanban_01() -> AnyView {
    view! { <Kanban01 /> }.into_any()
}

fn kanban_02() -> AnyView {
    view! { <Kanban02 /> }.into_any()
}

fn kanban_03() -> AnyView {
    view! { <Kanban03 /> }.into_any()
}

fn kanban_04() -> AnyView {
    view! { <Kanban04 /> }.into_any()
}

fn kanban_05() -> AnyView {
    view! { <Kanban05 /> }.into_any()
}

fn kanban_06() -> AnyView {
    view! { <Kanban06 /> }.into_any()
}

fn kanban_07() -> AnyView {
    view! { <Kanban07 /> }.into_any()
}

fn kanban_08() -> AnyView {
    view! { <Kanban08 /> }.into_any()
}

fn menubar_01() -> AnyView {
    view! { <Menubar01 /> }.into_any()
}

fn menubar_02() -> AnyView {
    view! { <Menubar02 /> }.into_any()
}

fn menubar_03() -> AnyView {
    view! { <Menubar03 /> }.into_any()
}

fn menubar_04() -> AnyView {
    view! { <Menubar04 /> }.into_any()
}

fn notes_01() -> AnyView {
    view! { <Notes01 /> }.into_any()
}

fn notes_02() -> AnyView {
    view! { <Notes02 /> }.into_any()
}

fn notes_03() -> AnyView {
    view! { <Notes03 /> }.into_any()
}

fn notes_04() -> AnyView {
    view! { <Notes04 /> }.into_any()
}

fn notes_05() -> AnyView {
    view! { <Notes05 /> }.into_any()
}

fn notes_06() -> AnyView {
    view! { <Notes06 /> }.into_any()
}

fn notes_07() -> AnyView {
    view! { <Notes07 /> }.into_any()
}

fn notes_08() -> AnyView {
    view! { <Notes08 /> }.into_any()
}

fn notes_09() -> AnyView {
    view! { <Notes09 /> }.into_any()
}

fn notes_10() -> AnyView {
    view! { <Notes10 /> }.into_any()
}

fn number_field_01() -> AnyView {
    view! { <NumberField01 /> }.into_any()
}

fn number_field_02() -> AnyView {
    view! { <NumberField02 /> }.into_any()
}

fn number_field_03() -> AnyView {
    view! { <NumberField03 /> }.into_any()
}

fn number_field_04() -> AnyView {
    view! { <NumberField04 /> }.into_any()
}

fn payment_01() -> AnyView {
    view! { <Payment01 /> }.into_any()
}

fn payment_02() -> AnyView {
    view! { <Payment02 /> }.into_any()
}

fn payment_03() -> AnyView {
    view! { <Payment03 /> }.into_any()
}

fn payment_04() -> AnyView {
    view! { <Payment04 /> }.into_any()
}

fn payment_05() -> AnyView {
    view! { <Payment05 /> }.into_any()
}

fn payment_06() -> AnyView {
    view! { <Payment06 /> }.into_any()
}

fn payment_07() -> AnyView {
    view! { <Payment07 /> }.into_any()
}

fn payment_08() -> AnyView {
    view! { <Payment08 /> }.into_any()
}

fn payment_09() -> AnyView {
    view! { <Payment09 /> }.into_any()
}

fn payment_10() -> AnyView {
    view! { <Payment10 /> }.into_any()
}

fn phone_input_01() -> AnyView {
    view! { <PhoneInput01 /> }.into_any()
}

fn phone_input_02() -> AnyView {
    view! { <PhoneInput02 /> }.into_any()
}

fn phone_input_03() -> AnyView {
    view! { <PhoneInput03 /> }.into_any()
}

fn phone_input_04() -> AnyView {
    view! { <PhoneInput04 /> }.into_any()
}

fn query_builder_01() -> AnyView {
    view! { <QueryBuilder01 /> }.into_any()
}

fn query_builder_02() -> AnyView {
    view! { <QueryBuilder02 /> }.into_any()
}

fn query_builder_03() -> AnyView {
    view! { <QueryBuilder03 /> }.into_any()
}

fn query_builder_04() -> AnyView {
    view! { <QueryBuilder04 /> }.into_any()
}

fn questionnaire_01() -> AnyView {
    view! { <Questionnaire01 /> }.into_any()
}

fn questionnaire_02() -> AnyView {
    view! { <Questionnaire02 /> }.into_any()
}

fn questionnaire_03() -> AnyView {
    view! { <Questionnaire03 /> }.into_any()
}

fn questionnaire_04() -> AnyView {
    view! { <Questionnaire04 /> }.into_any()
}

fn questionnaire_05() -> AnyView {
    view! { <Questionnaire05 /> }.into_any()
}

fn questionnaire_06() -> AnyView {
    view! { <Questionnaire06 /> }.into_any()
}

fn rating_01() -> AnyView {
    view! { <Rating01 /> }.into_any()
}

fn rating_02() -> AnyView {
    view! { <Rating02 /> }.into_any()
}

fn rating_03() -> AnyView {
    view! { <Rating03 /> }.into_any()
}

fn rating_04() -> AnyView {
    view! { <Rating04 /> }.into_any()
}

fn resizable_01() -> AnyView {
    view! { <Resizable01 /> }.into_any()
}

fn resizable_02() -> AnyView {
    view! { <Resizable02 /> }.into_any()
}

fn resizable_03() -> AnyView {
    view! { <Resizable03 /> }.into_any()
}

fn resizable_04() -> AnyView {
    view! { <Resizable04 /> }.into_any()
}

fn scrollspy_01() -> AnyView {
    view! { <Scrollspy01 /> }.into_any()
}

fn scrollspy_02() -> AnyView {
    view! { <Scrollspy02 /> }.into_any()
}

fn scrollspy_03() -> AnyView {
    view! { <Scrollspy03 /> }.into_any()
}

fn scrollspy_04() -> AnyView {
    view! { <Scrollspy04 /> }.into_any()
}

fn sidebar_01() -> AnyView {
    view! { <Sidebar01 /> }.into_any()
}

fn sidebar_02() -> AnyView {
    view! { <Sidebar02 /> }.into_any()
}

fn sidebar_03() -> AnyView {
    view! { <Sidebar03 /> }.into_any()
}

fn sidebar_04() -> AnyView {
    view! { <Sidebar04 /> }.into_any()
}

fn sidebar_05() -> AnyView {
    view! { <Sidebar05 /> }.into_any()
}

fn sidebar_06() -> AnyView {
    view! { <Sidebar06 /> }.into_any()
}

fn sidebar_07() -> AnyView {
    view! { <Sidebar07 /> }.into_any()
}

fn sidebar_08() -> AnyView {
    view! { <Sidebar08 /> }.into_any()
}

fn sidebar_09() -> AnyView {
    view! { <Sidebar09 /> }.into_any()
}

fn sidebar_10() -> AnyView {
    view! { <Sidebar10 /> }.into_any()
}

fn sidebar_11() -> AnyView {
    view! { <Sidebar11 /> }.into_any()
}

fn sidebar_12() -> AnyView {
    view! { <Sidebar12 /> }.into_any()
}

fn sidebar_13() -> AnyView {
    view! { <Sidebar13 /> }.into_any()
}

fn sidebar_14() -> AnyView {
    view! { <Sidebar14 /> }.into_any()
}

fn sidebar_15() -> AnyView {
    view! { <Sidebar15 /> }.into_any()
}

fn sidebar_16() -> AnyView {
    view! { <Sidebar16 /> }.into_any()
}

fn signature_01() -> AnyView {
    view! { <Signature01 /> }.into_any()
}

fn signature_02() -> AnyView {
    view! { <Signature02 /> }.into_any()
}

fn signature_03() -> AnyView {
    view! { <Signature03 /> }.into_any()
}

fn signature_04() -> AnyView {
    view! { <Signature04 /> }.into_any()
}

fn sortable_01() -> AnyView {
    view! { <Sortable01 /> }.into_any()
}

fn sortable_02() -> AnyView {
    view! { <Sortable02 /> }.into_any()
}

fn sortable_03() -> AnyView {
    view! { <Sortable03 /> }.into_any()
}

fn sortable_04() -> AnyView {
    view! { <Sortable04 /> }.into_any()
}

fn tags_input_01() -> AnyView {
    view! { <TagsInput01 /> }.into_any()
}

fn tags_input_02() -> AnyView {
    view! { <TagsInput02 /> }.into_any()
}

fn tags_input_03() -> AnyView {
    view! { <TagsInput03 /> }.into_any()
}

fn tags_input_04() -> AnyView {
    view! { <TagsInput04 /> }.into_any()
}

fn time_picker_01() -> AnyView {
    view! { <TimePicker01 /> }.into_any()
}

fn time_picker_02() -> AnyView {
    view! { <TimePicker02 /> }.into_any()
}

fn time_picker_03() -> AnyView {
    view! { <TimePicker03 /> }.into_any()
}

fn time_picker_04() -> AnyView {
    view! { <TimePicker04 /> }.into_any()
}

fn tour_01() -> AnyView {
    view! { <Tour01 /> }.into_any()
}

fn tour_02() -> AnyView {
    view! { <Tour02 /> }.into_any()
}

fn tour_03() -> AnyView {
    view! { <Tour03 /> }.into_any()
}

fn tour_04() -> AnyView {
    view! { <Tour04 /> }.into_any()
}

fn trace_01() -> AnyView {
    view! { <Trace01 /> }.into_any()
}

fn trace_02() -> AnyView {
    view! { <Trace02 /> }.into_any()
}

fn trace_03() -> AnyView {
    view! { <Trace03 /> }.into_any()
}

fn trace_04() -> AnyView {
    view! { <Trace04 /> }.into_any()
}

fn trace_05() -> AnyView {
    view! { <Trace05 /> }.into_any()
}

fn trace_06() -> AnyView {
    view! { <Trace06 /> }.into_any()
}

fn trading_01() -> AnyView {
    view! { <Trading01 /> }.into_any()
}

fn trading_02() -> AnyView {
    view! { <Trading02 /> }.into_any()
}

fn trading_03() -> AnyView {
    view! { <Trading03 /> }.into_any()
}

fn trading_04() -> AnyView {
    view! { <Trading04 /> }.into_any()
}

fn trading_05() -> AnyView {
    view! { <Trading05 /> }.into_any()
}

fn trading_06() -> AnyView {
    view! { <Trading06 /> }.into_any()
}

fn trading_07() -> AnyView {
    view! { <Trading07 /> }.into_any()
}

fn trading_08() -> AnyView {
    view! { <Trading08 /> }.into_any()
}

fn trading_09() -> AnyView {
    view! { <Trading09 /> }.into_any()
}

fn trading_10() -> AnyView {
    view! { <Trading10 /> }.into_any()
}

fn trading_11() -> AnyView {
    view! { <Trading11 /> }.into_any()
}

fn trading_12() -> AnyView {
    view! { <Trading12 /> }.into_any()
}

fn trading_13() -> AnyView {
    view! { <Trading13 /> }.into_any()
}

fn trading_14() -> AnyView {
    view! { <Trading14 /> }.into_any()
}

fn trading_15() -> AnyView {
    view! { <Trading15 /> }.into_any()
}

fn trading_16() -> AnyView {
    view! { <Trading16 /> }.into_any()
}

fn trading_17() -> AnyView {
    view! { <Trading17 /> }.into_any()
}

fn trading_18() -> AnyView {
    view! { <Trading18 /> }.into_any()
}

fn trading_19() -> AnyView {
    view! { <Trading19 /> }.into_any()
}

fn trading_20() -> AnyView {
    view! { <Trading20 /> }.into_any()
}

fn trading_21() -> AnyView {
    view! { <Trading21 /> }.into_any()
}

fn trading_22() -> AnyView {
    view! { <Trading22 /> }.into_any()
}

fn user_menu_01() -> AnyView {
    view! { <UserMenu01 /> }.into_any()
}

fn user_menu_02() -> AnyView {
    view! { <UserMenu02 /> }.into_any()
}

fn user_menu_03() -> AnyView {
    view! { <UserMenu03 /> }.into_any()
}

fn user_menu_04() -> AnyView {
    view! { <UserMenu04 /> }.into_any()
}

fn user_menu_05() -> AnyView {
    view! { <UserMenu05 /> }.into_any()
}

fn user_menu_06() -> AnyView {
    view! { <UserMenu06 /> }.into_any()
}

fn user_menu_07() -> AnyView {
    view! { <UserMenu07 /> }.into_any()
}

fn user_menu_08() -> AnyView {
    view! { <UserMenu08 /> }.into_any()
}

fn user_menu_09() -> AnyView {
    view! { <UserMenu09 /> }.into_any()
}

fn user_menu_10() -> AnyView {
    view! { <UserMenu10 /> }.into_any()
}

fn user_menu_11() -> AnyView {
    view! { <UserMenu11 /> }.into_any()
}

fn user_menu_12() -> AnyView {
    view! { <UserMenu12 /> }.into_any()
}

fn video_player_01() -> AnyView {
    view! { <VideoPlayer01 /> }.into_any()
}

fn video_player_02() -> AnyView {
    view! { <VideoPlayer02 /> }.into_any()
}

fn video_player_03() -> AnyView {
    view! { <VideoPlayer03 /> }.into_any()
}

fn video_player_04() -> AnyView {
    view! { <VideoPlayer04 /> }.into_any()
}

fn video_player_05() -> AnyView {
    view! { <VideoPlayer05 /> }.into_any()
}

fn video_player_06() -> AnyView {
    view! { <VideoPlayer06 /> }.into_any()
}

fn video_player_07() -> AnyView {
    view! { <VideoPlayer07 /> }.into_any()
}

fn video_player_08() -> AnyView {
    view! { <VideoPlayer08 /> }.into_any()
}

fn video_player_09() -> AnyView {
    view! { <VideoPlayer09 /> }.into_any()
}

fn video_player_10() -> AnyView {
    view! { <VideoPlayer10 /> }.into_any()
}

fn workspace_switcher_01() -> AnyView {
    view! { <WorkspaceSwitcher01 /> }.into_any()
}

fn workspace_switcher_02() -> AnyView {
    view! { <WorkspaceSwitcher02 /> }.into_any()
}

fn workspace_switcher_03() -> AnyView {
    view! { <WorkspaceSwitcher03 /> }.into_any()
}

fn workspace_switcher_04() -> AnyView {
    view! { <WorkspaceSwitcher04 /> }.into_any()
}

fn workspace_switcher_05() -> AnyView {
    view! { <WorkspaceSwitcher05 /> }.into_any()
}

fn workspace_switcher_06() -> AnyView {
    view! { <WorkspaceSwitcher06 /> }.into_any()
}

fn workspace_switcher_07() -> AnyView {
    view! { <WorkspaceSwitcher07 /> }.into_any()
}

fn workspace_switcher_08() -> AnyView {
    view! { <WorkspaceSwitcher08 /> }.into_any()
}
