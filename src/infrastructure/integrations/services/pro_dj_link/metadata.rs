use super::beat::MIXER;
use prodjlink_rs::{CdjDeviceInfo, ProDjLinkClient};
use std::{
    sync::{Arc, Mutex, Weak},
    thread,
    time::Duration,
};

#[derive(Clone, Default, PartialEq)]
pub(super) struct Track {
    pub player: usize,
    pub title: Arc<str>,
    pub artist: Arc<str>,
    pub status: Arc<str>,
}

#[derive(Default)]
pub(super) struct Library {
    players: [Option<Track>; MIXER],
    master: Option<usize>,
    status: Arc<str>,
}
impl Library {
    pub fn from_devices(devices: Vec<CdjDeviceInfo>, status: String) -> Self {
        let mut result = Self {
            status: status.into(),
            ..Default::default()
        };
        for device in devices {
            let player = usize::from(device.device_id);
            if !(1..MIXER).contains(&player) || device.ip.is_loopback() {
                continue;
            }
            if device.is_master {
                result.master = Some(player);
            }
            // A complete snapshot deliberately clears the previous title on unload
            // and while the next track's database lookup is still pending.
            let mut track = Track {
                player,
                ..Default::default()
            };
            if device.track_loaded {
                track.title = clean(device.track_title);
                track.artist = clean(device.track_artist);
            }
            track.status = if !device.track_loaded {
                "No track loaded"
            } else if track.title.is_empty() {
                "Waiting for track metadata"
            } else {
                "Ready"
            }
            .into();
            result.players[player] = Some(track);
        }
        result
    }

    pub fn select(&self, source: usize) -> Track {
        let player = match source {
            0 | MIXER => self.master,
            id => Some(id),
        };
        player
            .and_then(|p| self.players.get(p)?.clone())
            .unwrap_or_else(|| Track {
                status: if self.players.iter().all(Option::is_none) {
                    self.status.clone()
                } else if player.is_none() {
                    "Waiting for tempo master".into()
                } else {
                    "Waiting for selected player".into()
                },
                ..Default::default()
            })
    }
}

fn clean(value: Option<String>) -> Arc<str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|s| s.len() <= 16384)
        .unwrap_or_default()
        .into()
}

type SharedLibrary = Mutex<Arc<Library>>;
pub(super) type Feed = Arc<SharedLibrary>;

#[derive(Clone, Default)]
pub(super) struct Hub {
    active: Arc<Mutex<Weak<SharedLibrary>>>,
    // A quick off/on must not start another virtual player while the old one exits.
    lifetime: Arc<Mutex<()>>,
}
impl Hub {
    pub fn subscribe(&self) -> Feed {
        let mut active = self.active.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(feed) = active.upgrade() {
            return feed;
        }
        let feed = Arc::new(Mutex::new(Arc::new(Library {
            status: "Joining PRO DJ LINK".into(),
            ..Default::default()
        })));
        *active = Arc::downgrade(&feed);
        let weak = active.clone();
        let lifetime = self.lifetime.clone();
        if let Err(e) = thread::Builder::new()
            .name("dj-link-tracks".into())
            .spawn(move || {
                let _guard = lifetime.lock().unwrap_or_else(|e| e.into_inner());
                if weak.strong_count() == 0 {
                    return;
                }
                let client = ProDjLinkClient::new();
                while weak.strong_count() > 0 {
                    let snapshot =
                        Library::from_devices(client.cdj_devices(), client.get_status_message());
                    client.drain_track_history();
                    if let Some(feed) = weak.upgrade() {
                        let snapshot = Arc::new(snapshot);
                        *feed.lock().unwrap() = snapshot;
                    }
                    thread::sleep(Duration::from_millis(250));
                }
            })
        {
            *feed.lock().unwrap() = Arc::new(Library {
                status: e.to_string().into(),
                ..Default::default()
            });
        }
        feed
    }
}
