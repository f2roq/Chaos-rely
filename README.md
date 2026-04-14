# Chaos P2P Relay Server

Lightweight WebRTC signaling relay server for Chaos League of Legends skin manager. Enables cross-country peer-to-peer connections for party mode by providing:

- **WebRTC Signaling**: SDP offer/answer exchange for P2P connections
- **Fallback Relay**: Data relay when direct P2P fails (behind restrictive NAT)
- **Health Checks**: `/health` endpoint for monitoring
- **CORS Support**: Cross-origin requests from any Chaos client

## Quick Start

### Local Development

```bash
# Build
cargo build --dev

# Run
cargo run

# Server listens on: ws://localhost:3000/party
```

### Docker

```bash
# Build image
docker build -t chaos-relay:latest .

# Run container
docker run -p 3000:3000 \
  -e RELAY_PORT=3000 \
  -e RELAY_HOST=0.0.0.0 \
  -e RUST_LOG=info \
  chaos-relay:latest
```

## Deployment

### Render.com (Recommended - Free tier available)

1. Fork this repo to GitHub
2. Go to https://render.com → New Web Service
3. Connect GitHub repo
4. Build command: `cargo build --release`
5. Start command: `./target/release/party_relay`
6. Port: `3000`
7. Environment: 
   - `RELAY_PORT=3000`
   - `RELAY_HOST=0.0.0.0`
   - `RUST_LOG=info`

### Railway.app

```bash
# railway.json configured for one-click deploy
# Or: railway up
```

### Self-Hosted VPS

```bash
# On Ubuntu/Debian
sudo apt update && sudo apt install -y rustc cargo

# Clone, build, deploy
git clone <your-repo>
cd chaos-relay
cargo build --release
./target/release/party_relay
```

## API Endpoints

### WebSocket: `/party/{roomCode}`

Connect WebSocket to exchange P2P signaling messages:

```
ws://relay-server:3000/party/ROOM1234
```

**Message Format (JSON):**
```json
{
  "type": "offer|answer|ice",
  "from": "peer-id",
  "to": "peer-id",
  "data": { "sdp": "..." } or { "candidate": "..." }
}
```

### GET: `/health`

Health check endpoint:
```
GET http://relay-server:3000/health
Response: 200 OK (JSON): { "status": "ok" }
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `RELAY_PORT` | `3000` | Port to listen on |
| `RELAY_HOST` | `127.0.0.1` | Bind address (use `0.0.0.0` for public) |
| `RUST_LOG` | `info` | Log level: `debug`, `info`, `warn`, `error` |
| `CORS_ORIGIN` | `*` | CORS origin (default: allow all) |

## Architecture

```
┌─────────────┐         ┌─────────────┐
│   Player 1  │         │   Player 2  │
│  (Chaos)    │         │  (Chaos)    │
└──────┬──────┘         └──────┬──────┘
       │ WebSocket              │ WebSocket
       │                        │
       └────────────┬───────────┘
                    │
            ┌───────▼────────┐
            │ Chaos Relay    │
            │  Port 3000     │
            │ (This server)  │
            └────────────────┘
```

### Connection Flow

1. **Player 1** connects: `ws://relay:3000/party/ROOM1234`
2. **Player 2** connects: `ws://relay:3000/party/ROOM1234`
3. Relay receives **Offer** from Player 1, forwards to Player 2
4. Relay receives **Answer** from Player 2, forwards to Player 1
5. Relay forwards ICE candidates between peers
6. **Direct P2P established** → Relay can drop out (or stay for relay fallback)

## Performance

- **Concurrent Rooms**: Thousands (limited by system resources)
- **Peers per Room**: Typically 2 (designed for 1v1 party)
- **Message Latency**: < 100ms for signaling
- **Bandwidth**: ~1 KB per signaling message
- **Memory**: ~1 MB per active room

## Monitoring

### Docker Logs

```bash
docker logs <container-id> -f
```

### Check Health

```bash
curl http://relay-server:3000/health
# Status: { "status": "ok" }
```

## Configuration for Chaos Client

Update `src/lib/webrtc/cloud-relay-config.ts` in Chaos repo:

```typescript
export const CLOUD_RELAYS: CloudRelayServer[] = [
  {
    name: "Primary Relay",
    region: "us-east",
    wsUrl: "wss://your-relay-url.onrender.com/party",
    healthCheckUrl: "https://your-relay-url.onrender.com/health",
    priority: 1,
  },
];
```

## Troubleshooting

### Port Already in Use
```bash
# Change port
RELAY_PORT=3001 cargo run
```

### Connection Refused
- Check firewall allows port 3000
- Verify `RELAY_HOST=0.0.0.0` for external access
- Use HTTPS/WSS for production (add reverse proxy like Nginx)

### High Latency
- Check network connection
- Deploy relay server closer to users (different region)
- Monitor CPU/memory on server

## Development

### Code Structure
```
src/
├── main.rs           # Entry point, server setup
├── relay.rs          # Relay logic, message routing
├── handlers.rs       # WebSocket handlers
└── types.rs          # Message types, data structures
```

### Building Release Binary

```bash
cargo build --release
# Binary at: target/release/party_relay
```

## LICENSE

Same as Chaos project

## Support

Deploy multiple relay instances for redundancy:
- Primary: `relay-1.onrender.com`
- Secondary: `relay-2.onrender.com`
- Fallback: `relay-fallback.railway.app`

Chaos client automatically tries each in priority order.
