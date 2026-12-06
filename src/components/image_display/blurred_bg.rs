use dioxus::prelude::*;
use dioxus_icons::{
    IconProps,
    lucide::{
        ArrowUp, CalendarDays, Clock3, FolderOpen, Heart, Info, MapPin, NotebookPen, Plane,
        PlaneTakeoff, Tags,
    },
};
use simpics_shared::ScreenshotEntryData;

#[css_module("/src/components/image_display/blurred_bg.css")]
struct Styles;

#[derive(Clone, Props)]
struct MetadataItemProps {
    icon: Component<IconProps>,
    label: String,
    value: String,
}

impl PartialEq for MetadataItemProps {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && self.value == other.value
    }
}

#[component]
fn MetadataItem(props: MetadataItemProps) -> Element {
    let Icon = props.icon;

    rsx! {
        div { class: Styles::metadata_item,
            Icon { size: "14px" }
            span { class: Styles::metadata_label, "{props.label}" }
            span { class: Styles::metadata_value, "{props.value}" }
        }
    }
}

#[component]
pub fn Blurred_Bg_Image(img: ScreenshotEntryData) -> Element {
    let entry = &img.entry;
    let created = entry
        .date_file
        .with_timezone(&chrono::Local)
        .format("%b %d, %Y at %I:%M %p")
        .to_string();
    let simulated = entry.date_sim.map(|date| {
        date.with_timezone(&chrono::Local)
            .format("%b %d, %Y at %I:%M %p")
            .to_string()
    });
    let coordinates = match (entry.latitude, entry.longitude) {
        (Some(latitude), Some(longitude)) => Some(format!(
            "{:.4}, {:.4}",
            f64::from(latitude) / 1_000_000.0,
            f64::from(longitude) / 1_000_000.0
        )),
        _ => None,
    };

    rsx! {
        div { class: Styles::blurred_container,
            div { class: Styles::overlay,
                div { class: Styles::details,
                    div { class: Styles::title_row,
                        strong { class: Styles::name, "{entry.name}" }
                        if entry.is_favorite {
                            span {
                                class: Styles::favorite,
                                title: "Favorited",
                                aria_label: "Favorited",
                                Heart { size: "17px" }
                            }
                        }
                    }
                    div { class: Styles::capture_date,
                        CalendarDays { size: "14px" }
                        span { "{created}" }
                    }
                    div { class: Styles::quick_facts,
                        if let Some(aircraft) = &entry.aircraft {
                            span { class: Styles::fact,
                                Plane { size: "14px" }
                                span { "{aircraft}" }
                            }
                        }
                        if let Some(phase) = &entry.phase_of_flight {
                            span { class: Styles::fact,
                                PlaneTakeoff { size: "14px" }
                                span { "{phase}" }
                            }
                        }
                        if let Some(altitude) = entry.altitude {
                            span { class: Styles::fact,
                                ArrowUp { size: "14px" }
                                span { "{altitude} ft" }
                            }
                        }
                        if let Some(coordinates) = &coordinates {
                            span { class: Styles::fact,
                                MapPin { size: "14px" }
                                span { "{coordinates}" }
                            }
                        }
                    }
                    if !entry.tags.is_empty() {
                        div { class: Styles::tags,
                            Tags { size: "14px" }
                            for tag in &entry.tags {
                                span { class: Styles::tag, "{tag}" }
                            }
                        }
                    }
                    details { class: Styles::metadata,
                        summary {
                            Info { size: "14px" }
                            span { "More details" }
                        }
                        div { class: Styles::metadata_content,
                            if let Some(simulator) = &entry.simulator {
                                MetadataItem {
                                    icon: Plane,
                                    label: "Simulator".to_string(),
                                    value: simulator.clone(),
                                }
                            }
                            if let Some(simulated) = simulated {
                                MetadataItem {
                                    icon: Clock3,
                                    label: "In-sim time".to_string(),
                                    value: simulated,
                                }
                            }
                            if !entry.notes.is_empty() {
                                MetadataItem {
                                    icon: NotebookPen,
                                    label: "Notes".to_string(),
                                    value: entry.notes.clone(),
                                }
                            }
                            if let Some(coordinates) = coordinates {
                                MetadataItem {
                                    icon: MapPin,
                                    label: "Coordinates".to_string(),
                                    value: coordinates,
                                }
                            }
                            MetadataItem {
                                icon: FolderOpen,
                                label: "File".to_string(),
                                value: entry.path.clone(),
                            }
                        }
                    }
                }
            }
            img {
                class: Styles::img_front,
                src: "{img.data_path}",
                alt: "{entry.name}",
            }
            img { class: Styles::img_back, src: "{img.data_path}" }
        }
    }
}
