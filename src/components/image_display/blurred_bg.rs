use dioxus::prelude::*;

#[css_module("/src/components/image_display/blurred_bg.css")]
struct Styles;

#[component]
pub fn Blurred_Bg_Image(path: String) -> Element {
	rsx! {
		div { class: Styles::blurred_container,
			div { class: Styles::overlay }
			img { class: Styles::img_front, src: "{path}" }
			img { class: Styles::img_back, src: "{path}" }
		}
	}
}