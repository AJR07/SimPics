use dioxus::prelude::*;
use simpics_shared::{ OptionalScreenshotEntry, ScreenshotEntry, ScreenshotEntryData };
use wasm_bindgen::{ JsValue, prelude::Closure };
use std::{ cell::{ Cell, RefCell }, collections::BTreeSet, rc::Rc };

use crate::{
    components::{
        gallery_controls::{ GalleryControls, ViewOptions },
        image_display::Blurred_Bg_Image,
    },
    services,
    utils::js_cmds,
};

#[css_module("/src/pages/gallery.css")]
struct Styles;

#[component]
pub fn Gallery() -> Element {
    // Reactive state: writing to a signal re-renders the component
    let mut status = use_signal(|| None::<String>);
    let mut screenshot_list = use_signal(|| None::<Vec<ScreenshotEntry>>);
    // Search text, sort order and filters, edited by <GalleryControls>
    let options = use_signal(ViewOptions::default);

    // use_hook runs once and persists across renders.
    // Rc = shared ownership between closures; Cell/RefCell = mutation through Rc.
    let disposed = use_hook(|| Rc::new(Cell::new(false))); // true once unmounted
    let unlisten = use_hook(|| Rc::new(RefCell::new(None::<JsValue>))); // JS "stop listening" fn, set after listen() resolves

    // Called by JS on each `new_full_db` event.
    // Must live in a hook: a dropped Closure becomes a dead function on the JS side.
    let handler = use_hook(|| {
        Rc::new(
            Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
                let payload = js_sys::Reflect
                    ::get(&event, &JsValue::from_str("payload"))
                    .unwrap_or(JsValue::NULL);

                match serde_wasm_bindgen::from_value::<Vec<ScreenshotEntry>>(payload) {
                    Ok(list) => screenshot_list.set(Some(list)),
                    Err(error) => status.set(Some(format!("bad new_full_db payload: {error}"))),
                }
            })
        )
    });

    // ^ Cleanup on unmount.
    // Clone first, because the future below moves the originals.
    use_drop({
        let (disposed, unlisten) = (disposed.clone(), unlisten.clone());
        move || {
            disposed.set(true);
            if let Some(listener) = unlisten.borrow_mut().take() {
                let _ = js_cmds::unlisten(listener);
            }
        }
    });

    // ^ Subscribe to backend events.
    // Outer closure returns a future; clone Rcs before `async move` so the future owns its handles.
    use_future(move || {
        let (disposed, unlisten, handler) = (disposed.clone(), unlisten.clone(), handler.clone());
        async move {
            match js_cmds::listen("new_full_db", &handler).await {
                // Unmounted while awaiting: use_drop found nothing to stop, so stop it now
                Ok(listener) if disposed.get() => {
                    if let Err(error) = js_cmds::unlisten(listener) {
                        status.set(Some(error));
                    }
                }
                // Normal case: store it so use_drop can stop it later
                Ok(listener) => {
                    *unlisten.borrow_mut() = Some(listener);
                }
                Err(error) => status.set(Some(format!("couldn't initiate listener: {error:?}"))),
            }
        }
    });

    // ^ Initial load, separate from the subscription so neither can block the other.
    // Only captures Copy signals, so no clones needed.
    use_future(move || async move {
        match services::screenshots::get_all().await {
            Ok(list) => screenshot_list.set(Some(list)),
            Err(error) => status.set(Some(error)),
        }
    });

    // Every tag in the library, for the filter chips.
    let all_tags = use_memo(move || {
        let list = screenshot_list.read();
        let tags: BTreeSet<&String> = list.iter().flatten().flat_map(|s| &s.tags).collect();
        tags.into_iter().cloned().collect::<Vec<String>>()
    });

    // Filter + sort, then resolve file paths. Only re-runs when the list or the options change,
    // not on every render. The id is the key, so cards keep their identity when the order changes.
    let visible = use_memo(move || {
        let list = screenshot_list.read();
        let entries: &[ScreenshotEntry] = match &*list {
            Some(entries) => entries,
            None => &[],
        };
        let matched = options.read().apply(entries);
        matched
            .into_iter()
            .map(|s| (s.id, s.with_data_path(js_cmds::convert_file_src(&s.path))))
            .collect::<Vec<(i64, ScreenshotEntryData)>>()
    });

    let shown = visible.read().len();
    let total = screenshot_list.read().iter().flatten().count();

    rsx! {
        div { class: Styles::page,
            GalleryControls {
                options,
                tags: all_tags(),
                shown,
                total,
            }

            if let Some(msg) = status() {
                p { "{msg}" }
            }

            div { class: Styles::grid,
                for (id , img) in visible() {
                    Blurred_Bg_Image {
                        key: "{id}",
                        img,
                        on_favorite_toggle: move |(id, is_favorite)| {
                            spawn(async move {
                                let updated = OptionalScreenshotEntry {
                                    id: None,
                                    name: None,
                                    date_file: None,
                                    path: None,
                                    is_favorite: Some(is_favorite),
                                    notes: None,
                                    tags: None,
                                    simulator: None,
                                    aircraft: None,
                                    date_sim: None,
                                    phase_of_flight: None,
                                    latitude: None,
                                    longitude: None,
                                    altitude: None,
                                };
                                match services::screenshots::update_entry(id, updated).await {
                                    Ok(true) => {}
                                    Ok(false) => status.set(Some("Screenshot no longer exists".to_string())),
                                    Err(error) => {
                                        status.set(Some(format!("Failed to update favorite: {error}")))
                                    }
                                }
                            });
                        },
                    }
                }
            }

            if shown == 0 && total > 0 {
                p { class: Styles::empty, "No screenshots match these filters." }
            }
        }
    }
}