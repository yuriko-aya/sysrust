# API Documentation

## Authentication

All endpoints (except `/health`) require Bearer token authentication.

**Header:**
```
Authorization: Bearer your-secret-token-here
```

## Endpoints

### Health Check
**GET** `/health`

No authentication required.

**Response:**
```
OK
```

---

### System Information

#### Get System Summary
**GET** `/api/system/info`

**Response:**
```json
{
  "os_name": "Linux",
  "kernel_version": "6.8.0-51-generic",
  "os_version": "Ubuntu 24.04.1 LTS",
  "hostname": "workspace",
  "uptime": 123456
}
```

#### Get Disk Usage
**GET** `/api/system/disk`

**Response:**
```json
[
  {
    "name": "/dev/sda1",
    "mount_point": "/",
    "total_space": 107374182400,
    "available_space": 53687091200,
    "used_space": 53687091200,
    "file_system": "ext4"
  }
]
```

#### Get CPU Usage
**GET** `/api/system/cpu`

**Response:**
```json
{
  "cpu_count": 8,
  "global_usage": 15.5,
  "per_cpu_usage": [
    {
      "name": "cpu0",
      "usage": 12.3
    }
  ]
}
```

#### Get Memory Usage
**GET** `/api/system/memory`

**Response:**
```json
{
  "total_memory": 16777216000,
  "used_memory": 8388608000,
  "available_memory": 8388608000,
  "total_swap": 4294967296,
  "used_swap": 0
}
```

---

### Systemd Service Control

#### Start Service
**POST** `/api/systemd/:service/start`

**Example:**
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/systemd/nginx/start
```

**Response:**
```json
{
  "service": "nginx",
  "success": true,
  "message": "Successfully started service: nginx"
}
```

#### Stop Service
**POST** `/api/systemd/:service/stop`

**Response:**
```json
{
  "service": "nginx",
  "success": true,
  "message": "Successfully stopped service: nginx"
}
```

#### Restart Service
**POST** `/api/systemd/:service/restart`

**Response:**
```json
{
  "service": "nginx",
  "success": true,
  "message": "Successfully restarted service: nginx"
}
```

#### Get Service Status
**GET** `/api/systemd/:service/status`

**Response:**
```json
{
  "service": "nginx",
  "status": "● nginx.service - A high performance web server...",
  "error": "",
  "success": true
}
```

---

### Package Management

#### Install Package
**POST** `/api/package/install`

**Request Body:**
```json
{
  "package": "htop",
  "manager": "apt"  // Optional: "apt" or "dnf", auto-detected if omitted
}
```

**Example:**
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer your-secret-token-here" \
  -H "Content-Type: application/json" \
  -d '{"package":"htop"}' \
  http://localhost/api/package/install
```

**Response:**
```json
{
  "package": "htop",
  "success": true,
  "message": "Successfully installed package: htop"
}
```

---

### Process Management

#### Kill Process
**POST** `/api/process/:pid/kill`

Sends SIGKILL (-9) to the specified process.

**Example:**
```bash
curl --unix-socket /tmp/sysrust.sock \
  -X POST \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/process/1234/kill
```

**Response:**
```json
{
  "pid": 1234,
  "success": true,
  "message": "Successfully killed process with PID: 1234"
}
```

---

### Log Files

#### Get Log File Content
**GET** `/api/logs?file=/path/to/log&lines=100`

**Query Parameters:**
- `file` (required): Path to the log file
- `lines` (optional): Number of lines to return (default: 100)

**Example:**
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer your-secret-token-here" \
  "http://localhost/api/logs?file=/var/log/syslog&lines=50"
```

**Response:**
```json
{
  "file": "/var/log/syslog",
  "content": "Dec 23 10:00:00 hostname systemd[1]: Started Session...",
  "success": true
}
```

---

## Error Responses

### Unauthorized (401)
```
Missing or invalid Authorization header
```
or
```
Invalid token
```

### Internal Server Error (500)
```json
{
  "service": "nginx",
  "success": false,
  "message": "Error message here"
}
```

---

## Security Notes

1. **Unix Socket Only**: The API only listens on a Unix socket (`/tmp/sysrust.sock`), not on any network interface.
2. **Root Required**: Most operations require root privileges. Run the service as root or with appropriate sudo permissions.
3. **Bearer Token**: Change the default token in `src/auth.rs` before deploying to production.
4. **File Permissions**: Ensure the Unix socket has appropriate permissions for your use case.

---

## Testing with curl

All examples use curl with the `--unix-socket` option:

```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer your-secret-token-here" \
  http://localhost/api/system/info
```

The hostname in the URL (`localhost`) is ignored when using Unix sockets but required by curl.
