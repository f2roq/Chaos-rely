# Chaos P2P Relay - Deployment Guides

## Quick Deploy Options

### Option 1: Render.com (Recommended)

**Free tier:** Auto-sleeps after 15 min inactivity, OK for testing
**Paid tier:** $7/month, always-on, recommended for production

**Steps:**
1. Push this repo to GitHub
2. Go to https://render.com/dashboard
3. Click "New +" → "Web Service"
4. Connect GitHub → Select this repo → Main branch
5. Settings:
   - **Name:** `chaos-relay`
   - **Environment:** `Docker`
   - **Build Command:** `cargo build --release`
   - **Start Command:** `./target/release/party_relay`
   - **Port:** `3000`
6. Add Environment Variables:
   ```
   RELAY_PORT=3000
   RELAY_HOST=0.0.0.0
   RUST_LOG=info
   ```
7. Click "Deploy"

**Your URL:** `https://chaos-relay-XXXX.onrender.com`

---

### Option 2: Railway.app

**Free credits:** $5/month, pay-as-you-go
**Good for:** Quick testing, multiple deploys

**Steps:**
1. Install Railway CLI: `npm install -g @railway/cli`
2. Login: `railway login`
3. Initialize: `railway init`
4. Deploy: `railway up`
5. Get URL: `railway open`

**Your URL:** `https://your-project-name.railway.app`

---

### Option 3: Docker (Any VPS)

**For:** Linode, DigitalOcean, Contabo, AWS, etc.

**On your server:**

```bash
# Install Docker
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh

# Clone repo
git clone <your-repo-url>
cd chaos-relay

# Build and run
docker build -t chaos-relay:latest .
docker run -d \
  --name chaos-relay \
  -p 3000:3000 \
  -e RELAY_PORT=3000 \
  -e RELAY_HOST=0.0.0.0 \
  -e RUST_LOG=info \
  chaos-relay:latest

# Check logs
docker logs chaos-relay -f
```

---

### Option 4: Heroku (Legacy - Paid)

**Cost:** $7/month minimum
**Setup:** `heroku create && git push heroku main`

---

## Production Setup

### Enable HTTPS (Required for WSS)

Use Nginx reverse proxy:

```nginx
# /etc/nginx/sites-available/chaos-relay

upstream relay {
    server localhost:3000;
}

server {
    listen 443 ssl http2;
    server_name relay.your-domain.com;
    
    ssl_certificate /etc/letsencrypt/live/relay.your-domain.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/relay.your-domain.com/privkey.pem;
    
    location / {
        proxy_pass http://relay;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_read_timeout 86400;
    }
}

server {
    listen 80;
    server_name relay.your-domain.com;
    return 301 https://$server_name$request_uri;
}
```

### Get Free SSL Certificate

```bash
# Install Certbot
sudo apt install certbot python3-certbot-nginx

# Obtain certificate
sudo certbot certonly --agree-tos -d relay.your-domain.com

# Auto-renew
sudo systemctl enable certbot.timer
```

---

## Multi-Region Deployment

For redundancy, deploy to multiple regions:

```typescript
// In Chaos: src/lib/webrtc/cloud-relay-config.ts

export const CLOUD_RELAYS: CloudRelayServer[] = [
  {
    name: "Primary - US East",
    region: "us-east",
    wsUrl: "wss://relay-us-east.onrender.com/party",
    healthCheckUrl: "https://relay-us-east.onrender.com/health",
    priority: 1,
  },
  {
    name: "Backup - EU West",
    region: "eu-west",
    wsUrl: "wss://relay-eu-west.onrender.com/party",
    healthCheckUrl: "https://relay-eu-west.onrender.com/health",
    priority: 2,
  },
  {
    name: "Fallback - Asia",
    region: "asia",
    wsUrl: "wss://relay-asia.railway.app/party",
    healthCheckUrl: "https://relay-asia.railway.app/health",
    priority: 3,
  },
];
```

---

## Monitoring

### Health Check URL

```bash
curl https://your-relay-url/health
# Response: { "status": "ok" }
```

### Server Logs

**Render:**
- Dashboard → Select service → Logs tab

**Railway:**
- `railway logs`

**Docker:**
- `docker logs chaos-relay -f`

---

## Troubleshooting

### Build Fails

Check logs for error, common causes:
- Rust version too old: `rustc --version` (need 1.70+)
- Missing dependencies: Try local `cargo build --release`
- Timeout: Increase build time or use different provider

### Connection Refused

- Server not running: Check `docker ps` or service status
- Firewall blocking port 3000
- WSS (SSL) required but not available

### High Latency

Deploy relay closer to users:
- Use Render region selector
- Deploy to multiple regions
- Use DNS load balancing

---

## Cost Comparison

| Provider | Cost | Uptime | SSL | Build Time |
|----------|------|--------|-----|-----------|
| Render Free | $0 | 70% | ✓ | 10 min |
| Render Paid | $7/mo | 99% | ✓ | 10 min |
| Railway | Pay/use | 99% | ✓ | 5 min |
| DigitalOcean | $4/mo | 99% | Manual | Instant |
| Linode | $5/mo | 99% | Manual | Instant |

---

## Next: Configure Chaos Client

After deployment, update Chaos repo with your relay URL:

```bash
cd ../Chaos
# Edit src/lib/webrtc/cloud-relay-config.ts
# Add your new relay URL to CLOUD_RELAYS
git add src/lib/webrtc/cloud-relay-config.ts
git commit -m "Update relay servers"
git push origin main
```

Done! Your relay is now live and Chaos players can connect cross-country. 🎉
