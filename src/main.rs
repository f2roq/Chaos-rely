use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use serde_json::{from_str, to_string};
use std::sync::Arc;
use tokio::sync::mpsc::unbounded_channel;

mod room;
mod signal;

use room::{PeerEntry, Room, Rooms};
use signal::Signal;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let rooms: Rooms = Arc::new(dashmap::DashMap::new());

    let app = Router::new()
        .route("/party", get(ws_handler))
        .route("/health", get(|| async { "ok" }))
        .with_state(rooms);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8765".into());
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Signaling server listening on {addr}");
    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(rooms): State<Rooms>) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, rooms))
}

async fn handle_socket(socket: WebSocket, rooms: Rooms) {
    let (mut ws_sender, mut ws_receiver) = socket.split();

    // ── 1. Wait for the Join message ────────────────────────────────────
    let (room_id, peer_id, display_name) = loop {
        match ws_receiver.next().await {
            Some(Ok(Message::Text(raw))) => match from_str::<Signal>(&raw) {
                Ok(Signal::Join {
                    room_id,
                    peer_id,
                    display_name,
                }) => break (room_id, peer_id, display_name),
                _ => {
                    let err = to_string(&Signal::Error {
                        message: "First message must be a join".into(),
                    })
                    .unwrap();
                    let _ = ws_sender.send(Message::Text(err)).await;
                    return;
                }
            },
            Some(Ok(Message::Close(_))) | None => return,
            _ => continue, // ignore pings etc.
        }
    };

    // ── 2. Get or create the room ───────────────────────────────────────
    let room = rooms
        .entry(room_id.clone())
        .or_insert_with(|| Arc::new(Room::default()))
        .clone();

    if room.peers.len() >= Room::MAX_PEERS {
        let msg = to_string(&Signal::RoomFull).unwrap();
        let _ = ws_sender.send(Message::Text(msg)).await;
        return;
    }

    // ── 3. Send current room state to the joining peer ──────────────────
    let state_msg = to_string(&Signal::RoomState {
        peers: room.peer_list(),
    })
    .unwrap();
    let _ = ws_sender.send(Message::Text(state_msg)).await;

    // ── 4. Register this peer in the room ───────────────────────────────
    let (tx, mut rx) = unbounded_channel::<String>();
    room.peers.insert(
        peer_id.clone(),
        PeerEntry {
            display_name: display_name.clone(),
            tx,
        },
    );

    // Notify existing peers about the newcomer
    let joined_msg = to_string(&Signal::PeerJoined {
        peer_id: peer_id.clone(),
        display_name: display_name.clone(),
    })
    .unwrap();
    room.broadcast_except(&peer_id, &joined_msg);

    tracing::info!(room = %room_id, peer = %peer_id, "peer joined ({} total)", room.peers.len());

    // ── 5. Spawn sender task: channel → WebSocket ───────────────────────
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    // ── 6. Receive loop: WebSocket → room routing ───────────────────────
    while let Some(Ok(msg)) = ws_receiver.next().await {
        let raw = match msg {
            Message::Text(t) => t,
            Message::Close(_) => break,
            _ => continue,
        };

        if let Ok(signal) = from_str::<Signal>(&raw) {
            match &signal {
                Signal::Offer { to, .. }
                | Signal::Answer { to, .. }
                | Signal::Ice { to, .. } => {
                    room.send_to(to, &raw);
                }
                _ => {} // ignore unknown inbound signals
            }
        }
    }

    // ── 7. Cleanup ──────────────────────────────────────────────────────
    send_task.abort();
    room.peers.remove(&peer_id);

    let left_msg = to_string(&Signal::PeerLeft {
        peer_id: peer_id.clone(),
    })
    .unwrap();
    room.broadcast_except(&peer_id, &left_msg);

    // If the room is empty, remove it
    if room.peers.is_empty() {
        rooms.remove(&room_id);
    }

    tracing::info!(room = %room_id, peer = %peer_id, "peer left ({} remaining)", room.peers.len());
}
