# SysRust - Linux System Control REST API

A Rust-based REST API for controlling Linux systems via a Unix socket with Bearer token authentication.

## Features

### System Information
- **GET** `/api/system/info` - Get system summary (OS, kernel, hostname, uptime)
- **GET** `/api/system/disk` - Get disk usage information
- **GET** `/api/system/cpu` - Get CPU usage and core details
- **GET** `/api/system/memory` - Get memory and swap usage

### Systemd Service Control
- **POST** `/api/systemd/:service/start` - Start a systemd service
- **POST** `/api/systemd/:service/stop` - Stop a systemd service
- **POST** `/api/systemd/:service/restart` - Restart a systemd service
- **GET** `/api/systemd/:service/status` - Get service status

### Package Management
- **POST** `/api/package/install` - Install a package via apt or dnf
  ```json
  {
    "package": "nginx",
    "manager": "apt"  // optional: "apt" or "dnf", auto-detected if omitted
  }
  ```

### Process Management
- **POST** `/api/process/:pid/kill` - Kill a process by PID

### Log Files
- **GET** `/api/logs?file=/path/to/log&lines=100` - Get log file content
  - `file`: Path to the log file (required)
  - `lines`: Number of lines to return (optional, default: 100)

## Security

### Bearer Token Authentication
All endpoints (except `/health`) require Bearer token authentication.

**Default token:** `your-secret-token-here` (change in `src/auth.rs`)

**Example request:**
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/system/info
```

### Unix Socket Only
The API listens **only** on a Unix socket at `/tmp/sysrust.sock` for security. No network exposure.

## Building and Running

### Build
```bash
cargo build --release
```

### Run
```bash
# May require sudo for systemd/package management operations
sudo ./target/release/sysrust
```

### Development Mode
```bash
cargo run
```

## Configuration

### Change Bearer Token
Edit `src/auth.rs`:
```rust
const BEARER_TOKEN: &str = "your-new-secret-token";
```

Or better yet, load from environment variable:
```rust
lazy_static::lazy_static! {
    static ref BEARER_TOKEN: String = std::env::var("SYSRUST_TOKEN")
        .unwrap_or_else(|_| "default-token".to_string());
}
```

### Change Socket Path
Edit `src/main.rs`:
```rust
let socket_path = PathBuf::from("/var/run/sysrust.sock");
```

## Example Usage

### Get System Info
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/system/info | jq
```

### Start a Service
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/systemd/nginx/start
```

### Install a Package
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer your-secret-token-here" \
  -H "Content-Type: application/json" \
  -d '{"package":"htop","manager":"apt"}' \
  http://localhost/api/package/install
```

### Get Logs
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer your-secret-token-here" \
  "http://localhost/api/logs?file=/var/log/syslog&lines=50"
```

### Kill Process
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/process/1234/kill
```

## Permissions

Most operations require elevated privileges:
- Systemd service control: requires root or appropriate sudo permissions
- Package installation: requires root
- Killing processes: depends on process owner
- Reading logs: depends on file permissions

## Dependencies

- **axum** - Web framework
- **tokio** - Async runtime
- **sysinfo** - System information gathering
- **serde** - JSON serialization
- **tower-http** - HTTP middleware
- **tracing** - Logging

## License

MIT
