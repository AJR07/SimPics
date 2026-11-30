use crate::components::navbar::NavButton;
use dioxus_icons::lucide::{House, Settings, Images};
use dioxus::prelude::*;

#[css_module("/src/components/navbar/style.css")]
struct Styles;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pages {
    Home,
    Settings,
    Gallery
}

#[derive(PartialEq, Clone, Props)]
pub struct NavbarProps {
    active_page: Signal<Pages>,
}

#[component]
pub fn Navbar(props: NavbarProps) -> Element {
    rsx! {
        nav { class: Styles::navbar,
            div {
                NavButton {
                    icon: House,
                    linked_page: Pages::Home,
                    active_page: props.active_page.clone(),
                }

                NavButton {
                    icon: Images,
                    linked_page: Pages::Gallery,
                    active_page: props.active_page.clone(),
                }

                NavButton {
                    icon: Settings,
                    linked_page: Pages::Settings,
                    active_page: props.active_page.clone(),
                }
            }

            h1 { "AEROLENS" }
        
        }
    }
}
