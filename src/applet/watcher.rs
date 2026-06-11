use cosmic::iced::Subscription;
use cosmic::iced::futures::{self, SinkExt, StreamExt};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum WatcherEvent {
    ConfigChanged,
    Error(String),
}

pub fn watch_config(config_path: PathBuf) -> Subscription<WatcherEvent> {
    Subscription::run_with(config_path, watcher_stream)
}

#[allow(clippy::ptr_arg)]
fn watcher_stream(config_path: &PathBuf) -> futures::stream::BoxStream<'static, WatcherEvent> {
    let mut watcher_events = spawn_watcher(config_path.clone());

    Box::pin(cosmic::iced::stream::channel(
        16,
        move |mut output: futures::channel::mpsc::Sender<WatcherEvent>| async move {
            while let Some(event) = watcher_events.next().await {
                _ = output.send(event).await;
            }

            futures::future::pending().await
        },
    ))
}

fn spawn_watcher(config_path: PathBuf) -> futures::channel::mpsc::UnboundedReceiver<WatcherEvent> {
    let (event_tx, event_rx) = futures::channel::mpsc::unbounded();

    std::thread::spawn(move || {
        let (notify_tx, notify_rx) = std::sync::mpsc::channel();

        let mut fs_watcher = match notify::recommended_watcher(move |result| {
            let _ = notify_tx.send(result);
        }) {
            Ok(watcher) => watcher,
            Err(error) => {
                let _ = event_tx.unbounded_send(WatcherEvent::Error(format!(
                    "Failed to initialize config watcher: {error}"
                )));
                return;
            }
        };

        let watch_target = watch_target(&config_path);
        if let Err(error) = fs_watcher.watch(&watch_target, RecursiveMode::NonRecursive) {
            let _ = event_tx.unbounded_send(WatcherEvent::Error(format!(
                "Failed to watch {}: {error}",
                watch_target.display()
            )));
            return;
        }

        while let Ok(result) = notify_rx.recv() {
            match result {
                Ok(event) => {
                    if is_config_change_event(&event, &config_path) {
                        let _ = event_tx.unbounded_send(WatcherEvent::ConfigChanged);
                    }
                }
                Err(error) => {
                    let _ = event_tx.unbounded_send(WatcherEvent::Error(format!(
                        "Config watcher error: {error}"
                    )));
                }
            }
        }
    });

    event_rx
}

fn watch_target(config_path: &Path) -> PathBuf {
    if config_path.exists() {
        config_path.to_path_buf()
    } else {
        config_path
            .parent()
            .map_or_else(|| config_path.to_path_buf(), Path::to_path_buf)
    }
}

fn is_config_change_event(event: &Event, config_path: &Path) -> bool {
    let relevant_kind = matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    );

    if !relevant_kind {
        return false;
    }

    if event.paths.is_empty() {
        return true;
    }

    event
        .paths
        .iter()
        .any(|path| same_target(path, config_path))
}

fn same_target(changed_path: &Path, config_path: &Path) -> bool {
    if changed_path == config_path {
        return true;
    }

    match (changed_path.file_name(), config_path.file_name()) {
        (Some(changed), Some(target)) => changed == target,
        _ => false,
    }
}
