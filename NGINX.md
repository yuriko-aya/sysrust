# Nginx Configuration Guide for SysRust

This directory contains nginx configuration files to expose the SysRust API over HTTP/HTTPS.

## Files

- `nginx.conf` - Main nginx server configuration
- `nginx-location.conf` - Shared location block configuration

## Installation

### 1. Copy Configuration Files

```bash
# Copy main config
sudo cp nginx.conf /etc/nginx/sites-available/sysrust

# Copy location snippet
sudo mkdir -p /etc/nginx/snippets
sudo cp nginx-location.conf /etc/nginx/snippets/sysrust-location.conf
```

### 2. Configure Your Domain

Edit `/etc/nginx/sites-available/sysrust`:

```bash
sudo nano /etc/nginx/sites-available/sysrust
```

Change `api.example.com` to your actual domain or IP address.

### 3. SSL Certificates (for HTTPS)

**Option A: Let's Encrypt (Recommended)**

```bash
sudo apt install certbot python3-certbot-nginx
sudo certbot --nginx -d api.example.com
```

**Option B: Self-Signed Certificate (Development)**

```bash
sudo openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
  -keyout /etc/ssl/private/sysrust.key \
  -out /etc/ssl/certs/sysrust.crt
```

**Option C: Existing Certificates**

Update the paths in the nginx config:
```nginx
ssl_certificate /path/to/your/certificate.crt;
ssl_certificate_key /path/to/your/private.key;
```

### 4. Enable the Site

```bash
# Create symbolic link
sudo ln -s /etc/nginx/sites-available/sysrust /etc/nginx/sites-enabled/

# Test configuration
sudo nginx -t

# Reload nginx
sudo systemctl reload nginx
```

## Usage

### Access the API

Once nginx is configured, you can access the API over HTTP/HTTPS:

```bash
# Via HTTP (if not redirecting to HTTPS)
curl -H "Authorization: Bearer YOUR_TOKEN" \
  http://api.example.com/api/system/info

# Via HTTPS
curl -H "Authorization: Bearer YOUR_TOKEN" \
  https://api.example.com/api/system/info
```

### Health Check

```bash
curl http://api.example.com/health
```

## Security Considerations

### 1. IP Whitelisting (Recommended)

Uncomment and configure IP restrictions in `nginx-location.conf`:

```nginx
location / {
    allow 192.168.1.0/24;  # Your local network
    allow 10.0.0.0/8;      # Internal network
    deny all;
    
    proxy_pass http://sysrust_backend;
    # ... rest of config
}
```

### 2. Rate Limiting

Default: 10 requests/second with burst of 20. Adjust in `nginx.conf`:

```nginx
limit_req_zone $binary_remote_addr zone=sysrust_limit:10m rate=10r/s;
```

### 3. HTTPS Only (Production)

Uncomment the redirect in the HTTP server block:

```nginx
server {
    listen 80;
    return 301 https://$server_name$request_uri;
}
```

### 4. Firewall

```bash
# Allow HTTP/HTTPS
sudo ufw allow 80/tcp
sudo ufw allow 443/tcp

# Ensure Unix socket is NOT exposed
# (It shouldn't be accessible from network anyway)
```

### 5. Additional Headers

The config includes security headers:
- `Strict-Transport-Security` - Forces HTTPS
- `X-Content-Type-Options` - Prevents MIME sniffing
- `X-Frame-Options` - Prevents clickjacking
- `X-XSS-Protection` - XSS protection

## Monitoring

### Access Logs

```bash
# Default nginx access log
sudo tail -f /var/log/nginx/access.log

# If you configure custom log
sudo tail -f /var/log/nginx/sysrust-access.log
```

### Error Logs

```bash
sudo tail -f /var/log/nginx/error.log
```

### Check Status

```bash
# Nginx status
sudo systemctl status nginx

# Test configuration
sudo nginx -t

# Reload without downtime
sudo systemctl reload nginx
```

## Troubleshooting

### 502 Bad Gateway / Permission Denied

**Error:** `connect() to unix:/tmp/sysrust.sock failed (13: Permission denied)`

1. Ensure SysRust is running:
   ```bash
   sudo systemctl status sysrust
   ```

2. Check Unix socket exists and permissions:
   ```bash
   ls -la /tmp/sysrust.sock
   # Should show: srw-rw-rw- (permissions 666)
   ```

3. Check nginx can access the socket:
   ```bash
   sudo -u www-data test -r /tmp/sysrust.sock && echo "OK" || echo "FAIL"
   sudo -u www-data test -w /tmp/sysrust.sock && echo "OK" || echo "FAIL"
   ```

4. **Solution A:** SysRust now automatically sets socket permissions to 666 (rebuild required):
   ```bash
   cargo build --release
   sudo systemctl restart sysrust
   ```

5. **Solution B:** Manual permission fix (temporary, resets on restart):
   ```bash
   sudo chmod 666 /tmp/sysrust.sock
   ```

6. **Solution C:** Add www-data to root group (if socket is 660):
   ```bash
   sudo usermod -aG root www-data
   sudo systemctl restart nginx
   ```

7. **Solution D:** Use a different socket location with proper ownership:
   ```bash
   # Create directory
   sudo mkdir -p /var/run/sysrust
   sudo chown root:www-data /var/run/sysrust
   sudo chmod 775 /var/run/sysrust
   
   # Update socket path in src/main.rs to: /var/run/sysrust/sysrust.sock
   # Update nginx.conf upstream to match
   ```

### Connection Timeout

Increase timeouts in the location block:

```nginx
proxy_connect_timeout 120s;
proxy_send_timeout 120s;
proxy_read_timeout 120s;
```

### Rate Limit Errors (429)

Adjust rate limiting or increase burst:

```nginx
limit_req_zone $binary_remote_addr zone=sysrust_limit:10m rate=20r/s;
# And/or
limit_req zone=sysrust_limit burst=50 nodelay;
```

### SSL Certificate Issues

```bash
# Check certificate validity
sudo openssl x509 -in /etc/ssl/certs/sysrust.crt -text -noout

# Verify certificate chain
sudo nginx -t
```

## Alternative Configurations

### Path-Based Deployment

If you want to serve SysRust under a path (e.g., `example.com/sysrust/`), uncomment the alternative server block in `nginx.conf`.

### Internal Network Only

```nginx
server {
    listen 8080;  # Non-standard port
    
    # Only listen on internal interface
    listen 10.0.0.5:8080;
    
    # ... rest of config
}
```

### Multiple Instances

```nginx
upstream sysrust_dev {
    server unix:/tmp/sysrust-dev.sock;
}

upstream sysrust_prod {
    server unix:/tmp/sysrust-prod.sock;
}

server {
    listen 80;
    server_name dev-api.example.com;
    # ... proxy to sysrust_dev
}

server {
    listen 443 ssl;
    server_name api.example.com;
    # ... proxy to sysrust_prod
}
```

## Performance Tuning

### Connection Pooling

```nginx
upstream sysrust_backend {
    server unix:/tmp/sysrust.sock;
    keepalive 32;  # Keep connections alive
}

location / {
    proxy_http_version 1.1;
    proxy_set_header Connection "";
    # ... rest
}
```

### Caching (Use with Caution)

```nginx
# Only cache GET requests that don't require real-time data
proxy_cache_path /var/cache/nginx/sysrust levels=1:2 keys_zone=sysrust_cache:10m;

location /api/system/info {
    proxy_cache sysrust_cache;
    proxy_cache_valid 200 10s;  # Cache for 10 seconds
    # ... rest of config
}
```

## Uninstall

```bash
# Remove configuration
sudo rm /etc/nginx/sites-enabled/sysrust
sudo rm /etc/nginx/sites-available/sysrust
sudo rm /etc/nginx/snippets/sysrust-location.conf

# Reload nginx
sudo systemctl reload nginx
```

## Resources

- [Nginx Documentation](https://nginx.org/en/docs/)
- [Nginx Unix Socket Proxying](https://nginx.org/en/docs/http/ngx_http_upstream_module.html#server)
- [Let's Encrypt](https://letsencrypt.org/)
- [SSL Configuration Generator](https://ssl-config.mozilla.org/)
