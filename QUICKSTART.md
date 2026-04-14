# Quick Start - Local Development

## Prerequisites

- Rust 1.70+ ([install](https://rustup.rs/))
- Docker & Docker Compose (optional, for containerized testing)

## Option 1: Direct Rust Build

```bash
# Clone/navigate to repo
cd chaos-relay

# Build
cargo build

# Run
cargo run

# Server is live at: ws://localhost:3000/party
```

## Option 2: Docker Compose

```bash
# Build and run both relay and nginx
docker-compose up --build

# Server is live at: ws://localhost:3000/party (or wss:// for nginx proxy)
```

## Testing the Relay

### Test WebSocket Connection

Using `websocat` or similar:

```bash
# Install websocat (if needed)
cargo install websocat

# Connect
websocat ws://localhost:3000/party/TEST1234

# In another terminal, connect second client
websocat ws://localhost:3000/party/TEST1234

# Type a test message (JSON)
{"type": "test", "from": "client1", "to": "client2"}

# Should see message appear in both terminals
```

### Health Check

```bash
curl http://localhost:3000/health
# Response: { "status": "ok" }
```

### Test with Chaos App

1. Build Chaos locally: `pnpm tauri dev`
2. Update relay config in `src/lib/webrtc/cloud-relay-config.ts`:
   ```typescript
   export const CLOUD_RELAYS: CloudRelayServer[] = [
     {
       name: "Local Dev",
       region: "local",
       wsUrl: "ws://localhost:3000/party",  // Note: ws:// not wss:// for local
       healthCheckUrl: "http://localhost:3000/health",
       priority: 1,
     },
   ];
   ```
3. Create party room in Chaos
4. Join same room from another Chaos instance
5. Should see "Connected" status

---

## Development Commands

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run tests (if implemented)
cargo test

# Build release binary
cargo build --release
# Binary location: target/release/party_relay

# Check code
cargo clippy

# Format code
cargo fmt
```

---

## Project Structure

```
chaos-relay/
├── src/
│   ├── main.rs          # Server setup, listener
│   ├── relay.rs         # Relay logic
│   ├── handlers.rs      # WebSocket handlers  
│   ├── types.rs         # Message types
│   └── lib.rs           # Library exports
├── Cargo.toml           # Dependencies
├── Dockerfile           # Container build
├── docker-compose.yml   # Local stack
├── render.yaml          # Render.com config
├── railway.json         # Railway.app config
├── README.md            # Documentation
├── DEPLOYMENT.md        # Deploy guides
└── QUICKSTART.md        # This file
```

---

## Stopping the Server

```bash
# Cargo/direct: Ctrl+C

# Docker: 
docker-compose down

# Or kill container:
docker kill <container-id>
```

---

## Common Issues

### Port 3000 Already in Use

```bash
# Use different port
RELAY_PORT=3001 cargo run

# Or kill existing process (Windows):
netstat -ano | findstr :3000
taskkill /PID <PID> /F
```

### Build Fails

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build
```

### WebSocket Connection Fails

- Check server is running: `curl http://localhost:3000/health`
- Check port 3000 is open
- Check firewall isn't blocking
- For WSS: Make sure Nginx is configured and SSL certs present

---

## Next Steps

1. **Test locally** with above commands
2. **Deploy** using guides in DEPLOYMENT.md
3. **Configure Chaos** client with relay URL
4. **Push** this repo separately as standalone project

Done! 🚀
