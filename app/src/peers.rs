use crate::{
    Pour,
    brand::*,
    library, snapshots,
    view::{link, radio},
};
use rune::{El, Tx, col, row};
use serde::Deserialize;

pub const HEIGHT: f32 = 108.;
const BAR: f32 = 48.;

#[derive(Default, Deserialize)]
pub struct Peer {
    handle: String,
    node_url: String,
    synced_at: u64,
    items: u64,
    mirror: bool,
    mirrored_blobs: u64,
    mirrored_bytes: u64,
    last_error: String,
}

impl Peer {
    fn status(&self) -> String {
        if !self.last_error.is_empty() {
            "Offline cached".into()
        } else if self.mirror {
            let n = self.mirrored_blobs;
            format!("Mirrored · {n} {} · {:.1} MB", if n == 1 { "save" } else { "saves" }, self.mirrored_bytes as f64 / 1_000_000.)
        } else {
            "Synced · thumbs only".into()
        }
    }
}

impl Pour {
    pub fn refresh_peers(&mut self) {
        if self.page != 3 || !self.following {
            return;
        }
        if self.scene {
            for b in self.network.iter().filter(|b| b.following) {
                if self.peers.iter().any(|peer| peer.handle == b.owner) {
                    continue;
                }
                let mut peer = Peer {
                    handle: b.owner.clone(),
                    items: b.items.len() as u64,
                    synced_at: 1798211100000 - self.peers.len() as u64 * 3_600_000,
                    ..Default::default()
                };
                match b.owner.as_str() {
                    "mira" => {
                        peer.mirror = true;
                        peer.mirrored_blobs = peer.items;
                        peer.mirrored_bytes = 6_200_000;
                    }
                    "noa" => peer.last_error = "Offline".into(),
                    _ => {}
                }
                self.peers.push(peer);
            }
        } else if !self.demo {
            if self.pictures.recent {
                self.load_recent();
            }
            let (handle, socket, id) = (self.handle.clone(), self.socket.clone(), self.request_id);
            std::thread::spawn(move || {
                let peers = library::request(&socket, &["following", "--status"])
                    .and_then(|mut v| serde_json::from_value(v["peers"].take()).ok())
                    .unwrap_or_default();
                handle.update(move |s, tx| {
                    if s.page == 3 && s.following && s.request_id == id {
                        s.peers = peers;
                        tx.instant();
                    }
                });
            });
        }
    }

    pub fn following_height(&self) -> f32 {
        let bar = if self.demo { 0. } else { BAR };
        if self.pictures.recent || self.peers.is_empty() { bar } else { bar + HEIGHT }
    }

    fn sync_peer(&mut self, mirror: Option<&str>, tx: &mut Tx) {
        if self.busy || self.transfer.is_some() {
            return;
        }
        if self.scene {
            for p in self.peers.iter_mut().filter(|p| mirror.is_none_or(|handle| p.handle == handle)) {
                p.last_error.clear();
                p.synced_at = tx.unix_ms() as u64;
                if mirror.is_some() {
                    p.mirror = true;
                    p.mirrored_blobs = p.items;
                    p.mirrored_bytes = p.items * 1_450_000;
                }
            }
        } else if !self.demo {
            let args = if let Some(handle) = mirror {
                let Some(peer) = self.peers.iter().find(|p| p.handle == handle) else { return };
                let node = if peer.node_url.is_empty() { format!("@{handle}") } else { peer.node_url.clone() };
                vec!["follow".into(), node, "--mirror".into()]
            } else {
                vec!["sync".into()]
            };
            self.background(
                "Syncing followed creators…",
                move |socket| {
                    let args: Vec<&str> = args.iter().map(String::as_str).collect();
                    library::remote_command(socket, &args).map(|_| ())
                },
                |s, _, (), fresh| {
                    if fresh {
                        s.message = "Following updated".into();
                    }
                },
            );
        }
    }
}

pub fn toolbar(s: &Pour, k: Theme, width: f32, margin: f32) -> El {
    let latest = s.pictures.recent;
    let mut bar = row().w(width).px(margin).h(BAR).gap(16.).center_y().child(
        row()
            .gap(4.)
            .center_y()
            .child(radio(k, "following-latest", "Latest", latest, |s, tx| {
                if !s.pictures.recent {
                    s.show_following(tx);
                }
            }))
            .child(radio(k, "following-boards", "Boards", !latest, |s, tx| {
                if s.pictures.recent {
                    s.filter_feed(None, tx);
                }
            })),
    );
    if latest {
        let failed = s.peers.iter().any(|peer| !peer.last_error.is_empty());
        let status = if let Some(error) = s.pictures.error {
            if s.pictures.status().is_some() { String::new() } else { error.into() }
        } else if failed {
            "Some creators couldn’t sync. Showing cached pictures.".into()
        } else {
            s.pictures.cache_summary()
        };
        bar = bar.child(label(status, "caption", k.soft).key("following-count").role("status").grow(1.).min_w(0.).truncate());
        if s.pictures.error.is_some() {
            bar = bar.child(link(k, "following-retry", "Try again", true, |s, _| s.refresh_peers()));
        }
        bar = bar.child(
            link(k, "following-sync", if failed { "Retry sync" } else { "Sync" }, false, |s, tx| s.sync_peer(None, tx))
                .disabled(s.busy || s.transfer.is_some() || (s.peers.is_empty() && !s.network.iter().any(|b| b.following))),
        );
    } else {
        bar = bar.child(crate::view::colors(s, k));
    }
    bar
}

pub fn view(s: &Pour, k: Theme, width: f32, margin: f32) -> El {
    let gap = ((width - 2. * margin - 900.) / 2.).clamp(24., 48.);
    let cell = ((width - 2. * margin + gap) / 3. - gap).max(300.);
    let mut strip = row().key("following-status").label("Following status").w(width).h(HEIGHT).px(margin).gap(gap).scroll_x().scroll_x_wheel(true);
    for peer in &s.peers {
        let handle = &peer.handle;
        let mut head = row().w_full().center_y().justify_between().gap(12.).child(label(format!("@{handle}"), "heading", k.ink).min_w(0.).truncate());
        if peer.synced_at > 0 {
            head = head.child(label(snapshots::timestamp(peer.synced_at), "caption", k.soft));
        }
        let mut buttons = row().h(36.).center_y().gap(24.).child(
            link(k, format!("sync-{handle}"), "Sync", false, |s, tx| s.sync_peer(None, tx))
                .label(format!("Sync all followed creators, including @{handle}"))
                .disabled(s.busy || s.transfer.is_some()),
        );
        if !peer.mirror {
            let who = handle.clone();
            buttons = buttons.child(
                link(k, format!("mirror-{handle}"), "Mirror offline", false, move |s, tx| s.sync_peer(Some(&who), tx))
                    .label(format!("Mirror @{handle} offline"))
                    .disabled(s.busy || s.transfer.is_some()),
            );
        }
        strip = strip.child(
            col().key(format!("peer-{handle}")).w(cell).gap(4.).child(head).child(label(peer.status(), "body", k.soft).role("status")).child(buttons),
        );
    }
    strip
}
