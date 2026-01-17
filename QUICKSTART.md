# Quick Start Guide

## 1. Build the Project

```bash
cd /home/alice/lab/sysrust
cargo build --release
```

## 2. Configure Authentication

Set your Bearer token via environment variable:

```bash
export SYSRUST_TOKEN="my-super-secret-token-12345"
```

Or create a `.env` file (copy from `.env.example`):

```bash
cp .env.example .env
# Edit .env and set your token
```

## 3. Run the Server

**Development mode:**
```bash
cargo run
```

**Production mode (requires root for most operations):**
```bash
sudo ./target/release/sysrust
```

Or set the token and run:
```bash
sudo SYSRUST_TOKEN="my-secret-token" ./target/release/sysrust
```

## 4. Test the API

Run the test script:
```bash
# Make sure to update the TOKEN variable in test_api.sh first
./test_api.sh
```

Or test individual endpoints:

```bash
# Health check (no auth)
curl --unix-socket /tmp/sysrust.sock http://localhost/health

# System info (with auth)
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer my-secret-token" \
  http://localhost/api/system/info | jq
```

## 5. Install as a System Service (Optional)

```bash
# Copy the service file
sudo cp sysrust.service /etc/systemd/system/

# Edit the service file to set the correct paths and token
sudo nano /etc/systemd/system/sysrust.service

# Reload systemd
sudo systemctl daemon-reload

# Enable and start the service
sudo systemctl enable sysrust
sudo systemctl start sysrust

# Check status
sudo systemctl status sysrust
```

## Common Operations

### Get System Information
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer YOUR_TOKEN" \
  http://localhost/api/system/info
```

### Manage Services
```bash
# Start a service
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer YOUR_TOKEN" \
  http://localhost/api/systemd/nginx/start

# Check service status
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer YOUR_TOKEN" \
  http://localhost/api/systemd/nginx/status
```

### Install Package
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer YOUR_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"package":"htop"}' \
  http://localhost/api/package/install
```

### View Logs
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer YOUR_TOKEN" \
  "http://localhost/api/logs?file=/var/log/syslog&lines=20"
```

## Troubleshooting

### Permission Denied
Most operations require root privileges. Run with `sudo`.

### Socket Connection Refused
Make sure the server is running and the socket path matches (`/tmp/sysrust.sock`).

### Invalid Token
Ensure your `SYSRUST_TOKEN` environment variable matches the token used in your curl requests.

### Check Logs
```bash
# If running as systemd service
sudo journalctl -u sysrust -f

# If running in terminal, logs appear in stdout
```

## Security Recommendations

1. **Change the default token** - Set `SYSRUST_TOKEN` to a strong, random value
2. **Socket permissions** - Consider restricting socket file permissions if needed
3. **Run as service** - Use systemd to manage the process lifecycle
4. **Firewall** - No network firewall needed as it only uses Unix sockets
5. **Audit logs** - Monitor who is accessing the API via application logs

## Documentation

- [README.md](README.md) - Full project overview
- [API.md](API.md) - Complete API endpoint documentation
- [test_api.sh](test_api.sh) - Example API calls

## Project Structure

```
sysrust/
├── src/
│   ├── main.rs         # Server setup and routing
│   ├── auth.rs         # Bearer token authentication
│   ├── config.rs       # Configuration management
│   ├── handlers.rs     # API endpoint handlers
│   └── system.rs       # System information gathering
├── Cargo.toml          # Rust dependencies
├── README.md           # Project overview
├── API.md              # API documentation
├── QUICKSTART.md       # This file
├── test_api.sh         # Test script
├── sysrust.service     # Systemd service file
└── .env.example        # Environment variable template
```
