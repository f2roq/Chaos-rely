use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

use crate::signal::PeerInfo;

/// Channel type used to push outbound messages to a peer's WebSocket sender task.
pub type Tx = UnboundedSender<String>;

/// A single room that holds up to `MAX_PEERS` participants.
#[derive(Default)]
pub struct Room {
    pub peers: DashMap<String, PeerEntry>,
}

pub struct PeerEntry {
    pub display_name: String,
    pub tx: Tx,
}

impl Room {
    /// Maximum peers allowed — matches a League of Legends team size.
    pub const MAX_PEERS: usize = 5;

    /// Send a serialised message to every peer except `exclude`.
    pub fn broadcast_except(&self, exclude: &str, msg: &str) {
        for entry in self.peers.iter() {
            if entry.key() != exclude {
                let _ = entry.value().tx.send(msg.to_owned());
            }
        }
    }

    /// Send a serialised message to a specific peer.
    pub fn send_to(&self, peer_id: &str, msg: &str) {
        if let Some(entry) = self.peers.get(peer_id) {
            let _ = entry.tx.send(msg.to_owned());
        }
    }

    /// Collect info about every peer currently in the room.
    pub fn peer_list(&self) -> Vec<PeerInfo> {
        self.peers
            .iter()
            .map(|e| PeerInfo {
                peer_id: e.key().clone(),
                display_name: e.value().display_name.clone(),
            })
            .collect()
    }
}

/// Thread-safe map of room_id → Room, shared across all handler tasks.
pub type Rooms = Arc<DashMap<String, Arc<Room>>>;
