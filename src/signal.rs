use serde::{Deserialize, Serialize};

/// All signaling messages exchanged over WebSocket.
/// The relay never touches skin data — it only forwards SDP/ICE blobs
/// so that peers can establish direct WebRTC connections.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Signal {
    /// First message a client sends to join a room
    Join {
        room_id: String,
        peer_id: String,
        display_name: String,
    },
    /// Room successfully joined — server tells the client who's already there
    RoomState {
        peers: Vec<PeerInfo>,
    },
    /// Server broadcasts that a new peer entered
    PeerJoined {
        peer_id: String,
        display_name: String,
    },
    /// Server broadcasts that a peer left
    PeerLeft {
        peer_id: String,
    },
    /// SDP offer forwarded between two peers
    Offer {
        from: String,
        to: String,
        sdp: String,
    },
    /// SDP answer forwarded between two peers
    Answer {
        from: String,
        to: String,
        sdp: String,
    },
    /// ICE candidate forwarded between two peers
    Ice {
        from: String,
        to: String,
        candidate: String,
    },
    /// Room is full
    RoomFull,
    /// Generic error from server
    Error {
        message: String,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PeerInfo {
    pub peer_id: String,
    pub display_name: String,
}
