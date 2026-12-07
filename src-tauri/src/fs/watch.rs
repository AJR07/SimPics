use futures::{ channel::mpsc::{ channel, Receiver }, SinkExt, StreamExt };
use notify::{
    Config,
    Event,
    EventKind,
    RecommendedWatcher,
    RecursiveMode,
    Watcher,
    event::{ ModifyKind, RenameMode },
};
use tauri::{AppHandle, Manager};
use std::path::{ Path, PathBuf };
use std::sync::Mutex;

use crate::{
    db::{ self, schema::screenshot::OptionalModel },
    fs::utils::{ file_name_string, get_file_details, is_image_file },
};

fn async_watcher() -> notify::Result<(RecommendedWatcher, Receiver<notify::Result<Event>>)> {
    let (mut tx, rx) = channel(1);

    // Automatically select the best implementation for your platform.
    // You can also access each implementation directly e.g. INotifyWatcher.
    let watcher = RecommendedWatcher::new(move |res| {
        futures::executor::block_on(async {
            if let Err(e) = tx.send(res).await {
                tracing::error!("WATCH ERROR: could not forward event, receiver closed: {e}");
            }
        })
    }, Config::default())?;

    Ok((watcher, rx))
}

// ^ Tracking the rename events
#[derive(Default)]
struct RenameTracker {
    pending_from: Option<PathBuf>,
}

impl RenameTracker {
    fn on_from(&mut self, paths: &[PathBuf]) {
        match paths {
            [] => {}
            [p] => {
                if let Some(stale) = self.pending_from.replace(p.clone()) {
                    tracing::warn!("Name(From) {p:?} replaced an unpaired pending From: {stale:?}");
                }
            }
            many => {
                tracing::error!("Modify(Name(From)) with more than 1 path: {many:?}");
                self.pending_from = None; // don't leave stale state behind
            }
        }
    }

    /// Returns (old, new) when this `To` completes a pair.
    fn on_to(&mut self, paths: &[PathBuf]) -> Option<(PathBuf, PathBuf)> {
        match paths {
            [] => None,
            [new] =>
                match self.pending_from.take() {
                    Some(old) => Some((old, new.clone())),
                    None => {
                        tracing::error!(
                            "Received Modify(Name(To)) Event but no Name(From) event found."
                        );
                        None
                    }
                }
            many => {
                self.pending_from = None;
                tracing::error!("Modify(Name(To)) with more than 1 path: {many:?}");
                None
            }
        }
    }
}

// ^ helper func for a rename event
async fn rename_entry(old_path: &Path, new_path: &Path) {
    // Windows can't tell us the kind on From, but the To path exists, so check it here
    if new_path.is_dir() {
        tracing::debug!("Ignoring rename of directory: {old_path:?} -> {new_path:?}");
        return;
    }

    if !is_image_file(new_path) {
        tracing::debug!("Ignoring rename of non-image: {old_path:?} -> {new_path:?}");
        return;
    }

    let Some(new_name) = file_name_string(new_path) else {
        tracing::error!("New path has no valid UTF-8 file name: {new_path:?}");
        return;
    };
    let Some(old_name) = file_name_string(old_path) else {
        tracing::error!("Old path has no valid UTF-8 file name: {old_path:?}");
        return;
    };

    let old_path_str = old_path.to_string_lossy().to_string();
    let new_path_str = new_path.to_string_lossy().to_string();

    let modify_obj = OptionalModel {
        id: None,
        path: Some(new_path_str.clone()),
        name: Some(new_name),
        date_file: None,
        is_favorite: None,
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

    let entry = match db::commands::get_entry_by_name(old_name.clone()).await {
        Ok(Some(entry)) => entry,
        Ok(None) => {
            tracing::error!(
                "WATCH x DB ERROR when applying update event: {old_path_str} does not exist"
            );
            return;
        }
        Err(e) => {
            tracing::error!("WATCH x DB ERROR when looking up {old_path_str}: {e}");
            return;
        }
    };

    match db::commands::update_entry_model(entry.id, modify_obj).await {
        Ok(true) => tracing::warn!("Updated {old_path_str} to {new_path_str}"),
        Ok(false) =>
            tracing::error!(
                "WATCH x DB ERROR when applying update event: {old_path_str} does not exist"
            ),
        Err(e) => tracing::error!("WATCH x DB ERROR when applying update event: {e}"),
    }
}

// ^ Watch/Unwatch Main Function

// mutex helper to store the current watcher
// this is managed by the tauri app builder in lib.rs
#[derive(Default)]
pub struct WatcherState(Mutex<Option<RecommendedWatcher>>);

pub async fn watch<P: AsRef<Path>>(app: AppHandle, path: P) -> notify::Result<()> {
    let (mut watcher, mut rx) = async_watcher()?;

    // watch directories
    watcher.watch(path.as_ref(), RecursiveMode::NonRecursive)?;

    // lock the watcher into the state
    let state = app.state::<WatcherState>();
    *state.0.lock().unwrap() = Some(watcher);

    // handler for From/To events
    let mut tracker = RenameTracker::default();

    while let Some(res) = rx.next().await {
        match res {
            Ok(event) => {
                // * handle each event
                match event.kind {
                    // ^ create arm
                    EventKind::Create(_) => {
                        for path in event.paths {
                            // ignore folders
                            if path.is_dir() {
                                tracing::debug!("Ignoring directory create: {path:?}");
                                continue;
                            }

                            // ignore anything that isn't an image
                            if !is_image_file(&path) {
                                tracing::debug!("Ignoring non-image create: {path:?}");
                                continue;
                            }

                            let new_entry = match get_file_details(&path.clone()) {
                                Ok(r) => r,
                                Err(e) => {
                                    tracing::error!(
                                        "WATCH x FS ERROR when getting file details: {e}"
                                    );
                                    continue;
                                }
                            };

                            let file_name = file_name_string(&path);

                            match db::commands::insert_entry(new_entry).await {
                                Ok(()) => tracing::warn!("Created {file_name:?}"),
                                Err(e) =>
                                    tracing::error!(
                                        "WATCH x DB ERROR when applying insert event: {e}"
                                    ),
                            };
                        }
                    }

                    // some metadata change, NFA (no further action)
                    EventKind::Modify(
                        ModifyKind::Any | ModifyKind::Data(_) | ModifyKind::Metadata(_),
                    ) => {}

                    // ^ renames arm
                    EventKind::Modify(ModifyKind::Name(RenameMode::From)) =>
                        tracker.on_from(&event.paths),
                    EventKind::Modify(ModifyKind::Name(RenameMode::To)) => {
                        if let Some((old, new)) = tracker.on_to(&event.paths) {
                            rename_entry(&old, &new).await;
                        }
                    }
                    EventKind::Modify(other) => {
                        tracing::debug!(
                            "WATCH: unhandled Modify kind: {other:?} with full event data: {event:?}"
                        );
                    }

                    // ^ remove arm
                    EventKind::Remove(_) => {
                        for path in event.paths {
                            let Some(file_name) = file_name_string(&path) else {
                                tracing::error!("WATCH ERROR File Name not found");
                                continue;
                            };
                            match db::commands::delete_entry_by_name(file_name.clone()).await {
                                Ok(true) => tracing::warn!("Deleted {file_name}"),
                                Ok(false) =>
                                    tracing::warn!(
                                        "WATCH x DB ERROR when applying delete event: {file_name} does not exist, could be a folder"
                                    ),
                                Err(e) =>
                                    tracing::error!(
                                        "WATCH x DB ERROR when applying delete event: {e}"
                                    ),
                            }
                        }
                    }
                    EventKind::Access(_) => {}
                    EventKind::Any | EventKind::Other => {
                        tracing::warn!("WATCH WARN - UNKNOWN EVENT: {event:?}");
                    }
                }
            }
            Err(e) => tracing::error!("WATCH ERROR: {e:?}"),
        }
    }

    Ok(())
}

pub fn unwatch(app: AppHandle) -> Result<(), String> {
    let watcher_state = app.state::<WatcherState>();
    let watcher_loc = watcher_state.0.lock();
    watcher_loc.map_err(|e| e.to_string())?.take();
    
    Ok(())
}
