# GitHub Copilot Instructions for SysRust

## Project Overview

SysRust is a security-focused REST API server for Linux system administration, written in Rust. It provides remote system control capabilities exclusively through Unix domain sockets with Bearer token authentication.

**Core Purpose:** Enable safe, authenticated system administration operations without network exposure.

**Key Technologies:**
- Axum web framework with Unix socket support
- Tokio async runtime
- Sysinfo crate for system metrics
- Hyper for low-level HTTP handling

## Architecture Principles

### Security-First Design
1. **Unix Socket Only** - Never expose network listeners. All communication via `/tmp/sysrust.sock`
2. **Bearer Token Auth** - All endpoints except `/health` require valid Bearer token
3. **Environment-based Config** - Secrets from `SYSRUST_TOKEN` environment variable, never hardcoded
4. **Minimal Privileges** - Though root is required for system operations, apply principle of least privilege where possible

### Module Structure

```
src/
├── main.rs      - Server initialization, Unix socket setup, routing
├── auth.rs      - Authentication middleware
├── config.rs    - Environment variable configuration
├── handlers.rs  - API endpoint implementations
└── system.rs    - System information gathering (sysinfo wrapper)
```

### Async Patterns
- Always use `async fn` for HTTP handlers
- Blocking operations (shell commands) run in sync context via `Command::output()`
- Main server loop accepts connections asynchronously via `tokio::spawn`

## Coding Conventions

### Error Handling
- Use `Result<Response, Response>` for middleware
- Return HTTP status codes with JSON responses for API errors
- Always include descriptive error messages in responses
- Use `match` for `Command::output()` results with both success and error paths

**Example:**
```rust
match Command::new("systemctl").args(["start", service]).output() {
    Ok(output) => {
        let success = output.status.success();
        let status = if success { StatusCode::OK } else { StatusCode::INTERNAL_SERVER_ERROR };
        (status, Json(ServiceResponse { success, message: ... }))
    }
    Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(ServiceResponse { 
        success: false, 
        message: e.to_string() 
    }))
}
```

### Response Types
- Use `impl IntoResponse` for handler return types
- Define structured response types with `#[derive(Serialize)]` for consistency
- Always include `success: bool` field in operation responses
- Provide descriptive messages in error responses

### Shell Command Execution
- Use `std::process::Command` for system operations
- Never use string interpolation for command arguments (prevents injection)
- Always use `.args()` with array literals: `Command::new("kill").args(["-9", &pid.to_string()])`
- Capture both stdout and stderr
- Check `output.status.success()` before processing output

**Anti-pattern (never do this):**
```rust
// DON'T: String interpolation creates injection risks
Command::new("sh").args(["-c", &format!("kill -9 {}", pid)])
```

**Correct pattern:**
```rust
// DO: Direct argument passing
Command::new("kill").args(["-9", &pid.to_string()])
```

### Naming Conventions
- Handlers: `verb_noun` format (e.g., `get_system_info`, `kill_process`)
- Response structs: `NounResponse` (e.g., `ServiceResponse`, `PackageResponse`)
- Info structs: `NounInfo` (e.g., `SystemInfo`, `CpuInfo`)
- Use descriptive names for clarity over brevity

### Serde Usage
- Always use `#[derive(Serialize, Deserialize)]` for API types
- Use `#[derive(Debug)]` on all structs for troubleshooting
- Request bodies: `Json<RequestType>` extractor
- Responses: `Json(response_struct)`

## API Design Patterns

### Route Structure
- RESTful paths: `/api/{category}/{resource}/{action}`
- Use path parameters for identifiers: `Path(service): Path<String>`
- Use query parameters for options: `Query(params): Query<LogsQuery>`
- POST for state-changing operations, GET for reads

### Authentication Middleware
- Applied via `.layer(axum::middleware::from_fn(auth::auth_middleware))`
- Health check endpoint always bypasses auth
- Check `Authorization: Bearer <token>` header
- Return 401 with clear message on auth failure

### Adding New Endpoints

**Template for new read endpoint:**
```rust
// In handlers.rs
pub async fn get_something() -> impl IntoResponse {
    // Gather data
    let data = system::get_something_info();
    Json(data)
}

// In main.rs routes
.route("/api/category/something", get(handlers::get_something))
```

**Template for new write endpoint:**
```rust
pub async fn do_something(
    Path(param): Path<String>
) -> impl IntoResponse {
    let output = Command::new("some-command")
        .args(["arg", &param])
        .output();
        
    match output {
        Ok(output) => {
            let success = output.status.success();
            let status = if success { StatusCode::OK } else { StatusCode::INTERNAL_SERVER_ERROR };
            (status, Json(OperationResponse { success, message: ... }))
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(...))
    }
}
```

## System Information Gathering

### Using sysinfo Crate
- Create `System::new_all()` for full system refresh
- Use specific constructors for targeted info: `Disks::new_with_refreshed_list()`
- Always refresh before reading: `sys.refresh_cpu_all()`, `sys.refresh_memory()`
- For CPU usage, sleep briefly between refreshes (200ms) for accurate readings

### Common Patterns
```rust
// Memory info
let mut sys = System::new_all();
sys.refresh_memory();
let total = sys.total_memory();

// CPU info with accurate readings
let mut sys = System::new_all();
sys.refresh_cpu_all();
std::thread::sleep(std::time::Duration::from_millis(200));
sys.refresh_cpu_all();
let usage = sys.global_cpu_usage();
```

## Testing Guidelines

### Manual Testing
- Use `test_api.sh` for quick endpoint verification
- Always test with correct and incorrect Bearer tokens
- Test edge cases: non-existent services, invalid PIDs, missing files

### Adding Test Cases
When adding new endpoints, update `test_api.sh`:
```bash
echo -e "${GREEN}N. Endpoint Name:${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer $TOKEN" \
  http://localhost/api/your/endpoint | jq
```

## Common Tasks

### Adding a New System Information Endpoint
1. Define response struct in `src/system.rs` with `#[derive(Serialize)]`
2. Implement gathering function using sysinfo
3. Create handler in `src/handlers.rs`
4. Add route in `src/main.rs`
5. Document in `API.md`
6. Add test case to `test_api.sh`

### Adding a New System Command
1. Define request/response structs in `src/handlers.rs`
2. Implement handler with proper error handling
3. Use `Command::new()` with `.args()` for safety
4. Return structured JSON response
5. Add route (likely POST)
6. Document in `API.md`

### Modifying Authentication
- Edit `src/auth.rs` for auth logic changes
- Edit `src/config.rs` for token management
- Consider backward compatibility
- Update environment variable documentation

## Dependencies Management

### Core Dependencies
- **axum**: Web framework - use for routing and handlers
- **tokio**: Async runtime - use for main runtime and spawning
- **hyper/hyper-util**: HTTP layer - for Unix socket integration
- **tower/tower-http**: Middleware - for tracing and composition
- **serde/serde_json**: Serialization - for all JSON handling
- **sysinfo**: System info - for all metrics gathering
- **tracing**: Logging - structured logging throughout

### When to Add Dependencies
- Security-related: Audit thoroughly before adding
- Consider whether stdlib or existing deps can solve the problem
- Prefer well-maintained, widely-used crates
- Check for unnecessary feature flags

## Security Considerations

### Input Validation
- Never trust path parameters or query strings
- Validate file paths before reading logs (consider path traversal)
- Validate PIDs are numeric before passing to kill command
- Sanitize service names (alphanumeric + hyphens/underscores only)

### Command Injection Prevention
- **NEVER** use shell string interpolation
- **ALWAYS** use `Command::new(cmd).args([arg1, arg2])`
- Avoid `sh -c` or `bash -c` unless absolutely necessary
- If shell needed, validate all inputs rigorously

### Token Management
- Token loaded once at startup via `config::init_token()`
- Stored in static `OnceLock<String>` for thread-safe access
- Never log token values
- Encourage users to use strong random tokens

### File System Operations
- Verify paths before reading logs
- Check permissions before operations
- Consider restricting allowed log paths via allowlist

## Performance Considerations

### Async vs Sync
- Network I/O: Always async
- File I/O: Can be sync for small files (< 1MB)
- Shell commands: Blocking is acceptable (already subprocess)
- System info: sysinfo calls are synchronous, wrap if needed

### Resource Management
- Unix socket cleanup on shutdown (remove socket file)
- Consider connection limits for production
- CPU refresh requires 200ms delay - don't call frequently

## Common Pitfalls

### ❌ Don't Do This
```rust
// Command injection vulnerability
Command::new("sh").args(["-c", &format!("systemctl start {}", service)])

// Missing error handling
Command::new("kill").args(["-9", &pid]).output().unwrap()

// Hardcoded secrets
const TOKEN: &str = "my-secret";

// Network exposure
TcpListener::bind("0.0.0.0:8080")
```

### ✅ Do This Instead
```rust
// Safe command execution
Command::new("systemctl").args(["start", &service]).output()

// Proper error handling
match Command::new("kill").args(["-9", &pid]).output() {
    Ok(output) => { /* handle */ }
    Err(e) => { /* handle */ }
}

// Environment-based config
std::env::var("SYSRUST_TOKEN")

// Unix socket only
UnixListener::bind("/tmp/sysrust.sock")
```

## Documentation Standards

### Code Comments
- Document why, not what (code should be self-explanatory)
- Explain security decisions
- Note performance implications
- Document assumptions

### API Documentation
- All endpoints must be in `API.md`
- Include example curl commands with Unix socket
- Show request/response JSON examples
- Document all query parameters and path parameters
- Note required permissions (e.g., "requires root")

## Environment Variables

- `SYSRUST_TOKEN` - Bearer token for authentication (required for production)
- `RUST_LOG` - Log level configuration (e.g., `sysrust=debug`)
- `SOCKET_PATH` - Future: configurable socket path

## Deployment Considerations

### Production Checklist
- [ ] Set strong `SYSRUST_TOKEN`
- [ ] Run as systemd service
- [ ] Configure appropriate socket permissions
- [ ] Set up log rotation
- [ ] Monitor service health
- [ ] Review security audit logs

### Systemd Integration
- Service file: `sysrust.service`
- Runs as root (required for most operations)
- Auto-restart on failure
- Logs via journald

## Future Enhancement Guidelines

### When Adding Features
1. Maintain Unix socket-only paradigm
2. Preserve authentication requirement
3. Follow existing error handling patterns
4. Update all documentation
5. Add test cases
6. Consider security implications

### Potential Enhancements
- Rate limiting per token
- Audit logging of all operations
- Configurable socket path
- Multiple authentication tokens with different permissions
- Whitelist of allowed log files
- Process list endpoint
- Network statistics endpoint
- Container management (Docker/Podman)

## Quick Reference

### Run Development Server
```bash
SYSRUST_TOKEN="dev-token" cargo run
```

### Test API
```bash
curl --unix-socket /tmp/sysrust.sock \
  -H "Authorization: Bearer dev-token" \
  http://localhost/api/system/info
```

### Check Compilation
```bash
cargo check
cargo clippy  # Linting
```

### Build Release
```bash
cargo build --release
```

---

**Remember:** Security, simplicity, and safety are the core principles. When in doubt, choose the more secure option.
