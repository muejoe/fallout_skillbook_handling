#![windows_subsystem = "windows"]

mod skill_book;
mod gui;
mod time;

use skill_book::*;
use dioxus::prelude::*;
use gui::Route;

const CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(main_element);
}

fn main_element() -> Element {
    use_context_provider(|| Signal::new(init_skill_map()));

    rsx! {
        document::Stylesheet { href: CSS }
        Router::<Route> {}
    }
}

fn init_skill_map() -> SkillMap {
    if let Ok(skill_map) = skill_book::load_or_initialize_map() {
        return skill_map;
    } else {
        return skill_book::SkillMap::new();
    }
}
