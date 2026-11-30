use dioxus::prelude::*;
use dioxus_icons::IconProps;

use crate::components::{ button::{ Button, ButtonSize, ButtonVariant }, navbar::Pages };

#[css_module("/src/components/navbar/style.css")]
struct Styles;

#[derive(Clone, Props)]
pub struct NavButtonProps {
    icon: Component<IconProps>,
    active_page: Signal<Pages>,
    linked_page: Pages,
}

// effectively ignore the icon variable for comparisons for now
impl PartialEq for NavButtonProps {
    fn eq(&self, other: &Self) -> bool {
        self.active_page == other.active_page && self.linked_page == other.linked_page
    }
}

#[component]
pub fn NavButton(mut props: NavButtonProps) -> Element {
    let Icon = props.icon;
    let selected = props.active_page.clone()() == props.linked_page.clone();

    rsx! {
        Button {
            onclick: move |_| {
                props.active_page.set(props.linked_page);
            },
            variant: if selected { ButtonVariant::Primary } else { ButtonVariant::Ghost },
            size: ButtonSize::Icon,
            Icon { size: "16px" }
        }
    }
}
