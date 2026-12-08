use std::fmt::Display;

use dioxus::prelude::*;
use dioxus_icons::lucide::{
    ArrowUp, ArrowUpDown, CalendarDays, ChevronDown, ChevronUp, Clock3, Heart, MapPin,
    NotebookPen, Plus, RotateCcw, Search, SlidersHorizontal, Tags, X,
};

use super::options::{ SortKey, Span, Tri, ViewOptions };

#[css_module("/src/components/gallery_controls/controls.css")]
struct Styles;

/// `base`, plus `extra` while `on`.
fn with(base: impl Display, extra: impl Display, on: bool) -> String {
    if on { format!("{base} {extra}") } else { base.to_string() }
}

/// Search box, a single "Sort & filter" button that opens a pop-up, and an always-visible
/// row of chips for the active sorts (click to reverse) and filters (click to remove).
#[component]
pub fn GalleryControls(
    mut options: Signal<ViewOptions>,
    // Every tag in the library, for the tag chips.
    tags: Vec<String>,
    shown: usize,
    total: usize,
) -> Element {
    let mut open = use_signal(|| false);

    let current = options();
    let active: Vec<_> = current
        .active_filters()
        .into_iter()
        .map(|filter| {
            let text = current.describe(&filter);
            (filter, text)
        })
        .collect();

    // Sort state
    let sorts = current.sorts.clone();
    let sort_count = sorts.len();
    let sort_active = !current.sort_is_default();
    let unused_sorts: Vec<SortKey> = SortKey::ALL
        .into_iter()
        .filter(|key| !current.has_sort(*key))
        .collect();

    // Which pop-up rows are currently doing something (they get the accent marker)
    let favorite_on = current.favorite != Tri::Any;
    let notes_on = current.has_notes != Tri::Any;
    let location_on = current.has_location != Tri::Any;
    let tags_on = !current.tags.is_empty();
    let captured_on = current.captured.is_active();
    let simulated_on = current.simulated.is_active();
    let altitude_on = current.altitude.is_active();
    let latitude_on = current.latitude.is_active();
    let longitude_on = current.longitude.is_active();

    // Badge on the trigger: every active filter, plus one if the sort was changed.
    let badge = active.len() + usize::from(sort_active);

    let count_text = match (shown, total) {
        (_, 0) => String::new(),
        (shown, total) if shown == total => {
            format!("{total} {}", if total == 1 { "screenshot" } else { "screenshots" })
        }
        (shown, total) => format!("{shown} of {total}"),
    };

    rsx! {
		div { class: Styles::controls,
			div { class: Styles::toolbar,
				div { class: Styles::search,
					span { class: Styles::search_icon,
						Search { size: "14px" }
					}
					input {
						class: Styles::search_input,
						r#type: "text",
						placeholder: "Search name, notes, tags",
						aria_label: "Search screenshots",
						value: "{current.query}",
						oninput: move |e| options.write().query = e.value(),
					}
					if !current.query.is_empty() {
						button {
							class: Styles::search_clear,
							r#type: "button",
							aria_label: "Clear search",
							onclick: move |_| options.write().query.clear(),
							X { size: "14px" }
						}
					}
				}

				span { class: Styles::count, "{count_text}" }

				div {
					class: Styles::anchor,
					onkeydown: move |e| {
					    if e.key().to_string() == "Escape" {
					        open.set(false);
					    }
					},
					button {
						class: with(Styles::trigger, Styles::trigger_open, open()),
						r#type: "button",
						title: "Sort & filter",
						"aria-expanded": if open() { "true" } else { "false" },
						onclick: move |_| open.set(!open()),
						SlidersHorizontal { size: "16px" }
						span { class: Styles::trigger_text, "Sort & filter" }
						if badge > 0 {
							span { class: Styles::badge, "{badge}" }
						}
					}

					if open() {
						div {
							class: Styles::scrim,
							onclick: move |_| open.set(false),
						}
						// `data-popup-open` lets gallery.css keep the page tall enough for this pop-up.
						div { class: Styles::panel, "data-popup-open": "true",
							div { class: Styles::panel_head,
								strong { "Sort & filter" }
								div { class: Styles::head_actions,
									if current != ViewOptions::default() {
										button {
											class: Styles::chip,
											r#type: "button",
											onclick: move |_| options.set(ViewOptions::default()),
											RotateCcw { size: "12px" }
											"Reset"
										}
									}
									button {
										class: Styles::round,
										r#type: "button",
										aria_label: "Close",
										onclick: move |_| open.set(false),
										X { size: "14px" }
									}
								}
							}

							div { class: Styles::panel_body,
								// ---------- ordered sort list ----------
								div { class: with(Styles::block, Styles::block_active, sort_active),
									div { class: Styles::block_head,
										span { class: Styles::label,
											if sort_active {
												span { class: Styles::dot }
											}
											ArrowUpDown { size: "14px" }
											"Sort order"
										}
										if sort_count > 1 {
											span { class: Styles::hint,
												"Top row first, the rest break ties"
											}
										}
									}
									div { class: Styles::sort_list,
										for (i , rule) in sorts.iter().enumerate() {
											div {
												key: "{rule.key.label()}",
												class: Styles::sort_row,
												span { class: Styles::ordinal, "{i + 1}" }
												span { class: Styles::sort_name, {rule.key.label()} }
												button {
													class: Styles::chip,
													r#type: "button",
													title: "Reverse this sort. Missing values always come last.",
													onclick: move |_| options.write().flip_sort(i),
													span { class: with(Styles::dir_icon, Styles::descending, !rule.ascending),
														ArrowUp { size: "12px" }
													}
													{rule.key.direction_label(rule.ascending)}
												}
												button {
													class: Styles::round,
													r#type: "button",
													aria_label: "Sort earlier",
													title: "Move up",
													disabled: i == 0,
													onclick: move |_| options.write().move_sort(i, true),
													ChevronUp { size: "14px" }
												}
												button {
													class: Styles::round,
													r#type: "button",
													aria_label: "Sort later",
													title: "Move down",
													disabled: i + 1 == sort_count,
													onclick: move |_| options.write().move_sort(i, false),
													ChevronDown { size: "14px" }
												}
												if sort_count > 1 {
													button {
														class: Styles::round,
														r#type: "button",
														aria_label: "Remove this sort",
														title: "Remove",
														onclick: move |_| options.write().remove_sort(i),
														X { size: "14px" }
													}
												}
											}
										}
									}
									if !unused_sorts.is_empty() {
										div { class: Styles::chips,
											span { class: Styles::hint, "Then by" }
											for key in unused_sorts {
												button {
													key: "{key.label()}",
													class: Styles::chip,
													r#type: "button",
													onclick: move |_| options.write().add_sort(key),
													Plus { size: "12px" }
													{key.label()}
												}
											}
										}
									}
								}

								// ---------- filters ----------
								Field {
									label: "Favorite",
									active: favorite_on,
									icon: rsx! {
										Heart { size: "14px" }
									},
									Segmented {
										labels: vec!["Any", "Yes", "No"],
										selected: current.favorite.index(),
										on_select: move |i| options.write().favorite = Tri::ALL[i],
									}
								}
								Field {
									label: "Has notes",
									active: notes_on,
									icon: rsx! {
										NotebookPen { size: "14px" }
									},
									Segmented {
										labels: vec!["Any", "Yes", "No"],
										selected: current.has_notes.index(),
										on_select: move |i| options.write().has_notes = Tri::ALL[i],
									}
								}
								Field {
									label: "Has location",
									active: location_on,
									icon: rsx! {
										MapPin { size: "14px" }
									},
									Segmented {
										labels: vec!["Any", "Yes", "No"],
										selected: current.has_location.index(),
										on_select: move |i| options.write().has_location = Tri::ALL[i],
									}
								}

								if !tags.is_empty() {
									div { class: with(Styles::block, Styles::block_active, tags_on),
										div { class: Styles::block_head,
											span { class: Styles::label,
												if tags_on {
													span { class: Styles::dot }
												}
												Tags { size: "14px" }
												"Tags"
											}
											if current.tags.len() > 1 {
												Segmented {
													labels: vec!["Any", "All"],
													selected: usize::from(current.match_all_tags),
													on_select: move |i| options.write().match_all_tags = i == 1,
												}
											}
										}
										div { class: Styles::tag_list,
											for tag in &tags {
												button {
													key: "{tag}",
													class: with(Styles::chip, Styles::chip_on, current.tags.contains(tag)),
													r#type: "button",
													onclick: {
													    let tag = tag.clone();
													    move |_| options.write().toggle_tag(&tag)
													},
													"{tag}"
												}
											}
										}
									}
								}

								Field {
									label: "Captured",
									active: captured_on,
									icon: rsx! {
										CalendarDays { size: "14px" }
									},
									RangeInputs {
										kind: "date",
										value: current.captured.clone(),
										on_change: move |s| options.write().captured = s,
									}
								}
								Field {
									label: "In-sim date",
									active: simulated_on,
									icon: rsx! {
										Clock3 { size: "14px" }
									},
									RangeInputs {
										kind: "date",
										value: current.simulated.clone(),
										on_change: move |s| options.write().simulated = s,
									}
								}
								Field {
									label: "Altitude (ft)",
									active: altitude_on,
									icon: rsx! {
										ArrowUp { size: "14px" }
									},
									RangeInputs {
										kind: "number",
										value: current.altitude.clone(),
										on_change: move |s| options.write().altitude = s,
									}
								}
								Field {
									label: "Latitude",
									active: latitude_on,
									icon: rsx! {
										MapPin { size: "14px" }
									},
									RangeInputs {
										kind: "number",
										value: current.latitude.clone(),
										on_change: move |s| options.write().latitude = s,
									}
								}
								Field {
									label: "Longitude",
									active: longitude_on,
									icon: rsx! {
										MapPin { size: "14px" }
									},
									RangeInputs {
										kind: "number",
										value: current.longitude.clone(),
										on_change: move |s| options.write().longitude = s,
									}
								}
							}
						}
					}
				}
			}

			// Always visible, popup open or not: what the grid is sorted by, then what is filtered.
			div { class: Styles::active,
				span { class: Styles::summary_label, "Sort" }
				for (i , rule) in sorts.iter().enumerate() {
					button {
						key: "sort-{rule.key.label()}",
						class: "{Styles::chip} {Styles::chip_sort}",
						r#type: "button",
						title: "Click to reverse this sort",
						aria_label: "Sort by {rule.key.label()}, {rule.key.direction_label(rule.ascending)}. Click to reverse.",
						onclick: move |_| options.write().flip_sort(i),
						if sort_count > 1 {
							span { class: Styles::ordinal, "{i + 1}" }
						}
						span { class: with(Styles::dir_icon, Styles::descending, !rule.ascending),
							ArrowUp { size: "12px" }
						}
						"{rule.key.label()} · {rule.key.direction_label(rule.ascending)}"
					}
				}
				if !active.is_empty() {
					span { class: Styles::summary_label, "Filter" }
					for (filter , text) in active {
						button {
							key: "{text}",
							class: Styles::chip,
							r#type: "button",
							aria_label: "Remove filter: {text}",
							title: "Click to remove",
							onclick: move |_| options.write().clear(&filter),
							"{text}"
							X { size: "12px" }
						}
					}
				}
			}
		}
	}
}

/// An icon + label on the left, a control on the right. `active` adds the accent marker.
#[component]
fn Field(
    label: &'static str,
    icon: Element,
    #[props(default)] active: bool,
    children: Element,
) -> Element {
    rsx! {
		div { class: with(Styles::field, Styles::field_active, active),
			span { class: Styles::label,
				if active {
					span { class: Styles::dot }
				}
				{icon}
				"{label}"
			}
			{children}
		}
	}
}

/// A pill-shaped single choice, e.g. Any | Yes | No.
#[component]
fn Segmented(labels: Vec<&'static str>, selected: usize, on_select: EventHandler<usize>) -> Element {
    rsx! {
		div { class: Styles::segmented,
			for (i , label) in labels.into_iter().enumerate() {
				button {
					key: "{i}",
					class: with(Styles::segment, Styles::segment_on, i == selected),
					r#type: "button",
					"aria-pressed": if i == selected { "true" } else { "false" },
					onclick: move |_| on_select.call(i),
					"{label}"
				}
			}
		}
	}
}

/// Two inputs (from – to) editing one `Span`. `kind` is the HTML input type.
#[component]
fn RangeInputs(kind: &'static str, value: Span, on_change: EventHandler<Span>) -> Element {
    let (for_from, for_to) = (value.clone(), value.clone());
    let (lo, hi) = if kind == "date" { ("YYYY-MM-DD", "YYYY-MM-DD") } else { ("min", "max") };
    let from_on = !value.from.trim().is_empty();
    let to_on = !value.to.trim().is_empty();

    rsx! {
		div { class: Styles::range,
			input {
				class: with(Styles::field_input, Styles::field_input_on, from_on),
				r#type: kind,
				step: "any",
				placeholder: lo,
				aria_label: "From",
				value: "{value.from}",
				oninput: move |e| {
				    on_change
				        .call(Span {
				            from: e.value(),
				            to: for_from.to.clone(),
				        })
				},
			}
			span { class: Styles::range_dash, "–" }
			input {
				class: with(Styles::field_input, Styles::field_input_on, to_on),
				r#type: kind,
				step: "any",
				placeholder: hi,
				aria_label: "To",
				value: "{value.to}",
				oninput: move |e| {
				    on_change
				        .call(Span {
				            from: for_to.from.clone(),
				            to: e.value(),
				        })
				},
			}
		}
	}
}