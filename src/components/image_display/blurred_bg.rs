use dioxus::prelude::*;
use simpics_shared::ScreenshotEntryData;

#[css_module("/src/components/image_display/blurred_bg.css")]
struct Styles;

#[component]
pub fn Blurred_Bg_Image(img: ScreenshotEntryData) -> Element {
	let created = img
		.date
		.with_timezone(&chrono::Local)
		.format("%b %d, %Y at %I:%M %p")
		.to_string();

	rsx! {
		div { class: Styles::blurred_container,
			div { class: Styles::overlay,
				div { class: Styles::details,
					strong { class: Styles::name, "{img.name}" }
					span { class: Styles::date, "{created}" }
					span { class: Styles::path, title: "{img.path}", "{img.path}" }
				}
			}
			img {
				class: Styles::img_front,
				src: "{img.data_path}",
				alt: "{img.name}",
			}
			img { class: Styles::img_back, src: "{img.data_path}" }
		}
	}
}