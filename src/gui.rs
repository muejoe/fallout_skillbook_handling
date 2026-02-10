use dioxus::prelude::*;
use crate::skill_book::{SkillMap, get_read_count, get_max_skill_level, save_map, toggle_checked};
use crate::time::get_current_time;

#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    #[route("/")]
    OverviewScreen,
    #[route("/detail/:book")]
    DetailScreen { book : String },
}


#[component]
pub fn OverviewScreen() -> Element {
    let skill_map = use_context::<Signal<SkillMap>>();
    let save_result = use_signal(|| String::from(""));
    let mut popup_visible = use_signal(|| false);

    rsx! {
        div {
            Popup { visible: popup_visible }

            div { // Save button and result text
                style: "display: flex; gap: 1rem; align-items: center",
                button {
                    style: "width: 5rem",
                    onclick: move |_| handle_save_click(skill_map, save_result),
                    "Save list"
                }
                div { "{save_result}" }
                button {
                    style: "margin-left: auto; width: 2em; font-size: 15pt; padding: 0.1rem 0.1rem",
                    onclick: move |_| popup_visible.set(true),
                    "🛈"
                }
            }

            table { style: "width: 100%; border-collapse: collapse;",
                thead {
                    tr {
                        th { "Name" }
                        th { "Books" }
                        th { "Read" }
                        th { "<Skill" }
                    }
                }
                tbody {
                    for (i , (key , list)) in skill_map().iter().enumerate() {
                        tr { key: "{i}",
                            td {
                                Link {
                                    to: Route::DetailScreen {
                                        book: key.to_string(),
                                    },
                                    "{key}"
                                }
                            }
                            td { "{list.len()}" }
                            td { "{get_read_count(list)}" }
                            td { "{get_max_skill_level(list)}" }
                        }
                    }
                }
            }
        
        }
    }
}

#[component]
pub fn DetailScreen(book: String) -> Element {
    let skill_map = use_context::<Signal<SkillMap>>();
    let skill_map_value = skill_map.read();
    let skill_list = skill_map_value.get(&book);
    
    if skill_list.is_none() {
        rsx! {
            div { "Unexpected happends. No Skill list found for {book}" }
        }
    } else {
        let skill_list = skill_list.unwrap();
        rsx! {
            div {
                div { // Back button and title
                    style: "display: flex; gap: 1rem; align-items: center",
                    button {
                        style: "width: 2rem; font-size: 14pt; font-weight:bold;",
                        onclick: move |_| {
                            router().push(Route::OverviewScreen {});
                        },
                        " < "
                    }
                    label { style: "font-weight: bold", "Skill list for {book}" }
                }

                table { style: "width: 100%; border-collapse: collapse;",
                    thead {
                        tr {
                            th { "Read" }
                            th { "Location" }
                            th { "Details" }
                        }
                    }
                    tbody {
                        for (index , (book , skill)) in skill_list.iter().map(|s| (book.clone(), s)).enumerate() {
                            tr { key: "{index}",
                                td {
                                    input {
                                        r#type: "checkbox",
                                        checked: skill.has,
                                        oninput: move |_| toggle_checked(skill_map, &book, index),
                                    }
                                }
                                td { "{skill.loc}" }
                                td { "{skill.detail}" }
                            }
                        } // for
                    }
                } // table
            }
        }
    }
}

#[component]
fn Popup(visible: Signal<bool>) -> Element {
    if !visible() {
        rsx! {}
    } else {
        rsx! {
            div { class: "popup-overlay",
                div { class: "popup-content",

                    h3 { "Fallout Skill Book Manager" }
                    p {
                        "Data is managed via a yaml file. Example data is taken from"
                        br {}
                        "https://fallout.fandom.com/wiki/Fallout:_New_Vegas_skill_books."
                    }
                    button { onclick: move |_| visible.set(false), "Schließen" }
                }
            }
        }
    }
}


fn handle_save_click(skill_map: Signal<SkillMap>, mut save_result: Signal<String>) {
    let skill_map = skill_map.read();
    let is_saved = save_map(&skill_map);
    match is_saved {
        Ok(_) => {
            let time = get_current_time();
            let text = format!("saved on {time}");
            save_result.set(text);
        }
        Err(e) => {
            save_result.set(e.to_string());
        }
    }
}