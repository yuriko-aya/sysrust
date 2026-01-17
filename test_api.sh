#!/bin/bash
# Test script for SysRust API

SOCKET="/tmp/sysrust.sock"
TOKEN="zxc741"

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}=== Testing SysRust API ===${NC}\n"

# Test health check (no auth required)
echo -e "${GREEN}1. Health Check:${NC}"
curl --unix-socket $SOCKET http://sysrust.sanusi.id/health
echo -e "\n"

# Test system info
echo -e "${GREEN}2. System Info:${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer $TOKEN" \
  http://sysrust.sanusi.id/api/system/info | jq
echo -e "\n"

# Test disk usage
echo -e "${GREEN}3. Disk Usage:${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer $TOKEN" \
  http://sysrust.sanusi.id/api/system/disk | jq
echo -e "\n"

# Test CPU usage
echo -e "${GREEN}4. CPU Usage:${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer $TOKEN" \
  http://sysrust.sanusi.id/api/system/cpu | jq
echo -e "\n"

# Test memory usage
echo -e "${GREEN}5. Memory Usage:${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer $TOKEN" \
  http://sysrust.sanusi.id/api/system/memory | jq
echo -e "\n"

# Test service status (example with sshd)
echo -e "${GREEN}6. Service Status (sshd):${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer $TOKEN" \
  http://sysrust.sanusi.id/api/systemd/sshd/status | jq
echo -e "\n"

# Test invalid auth
echo -e "${GREEN}7. Test Invalid Auth:${NC}"
curl --unix-socket $SOCKET \
  -H "Authorization: Bearer invalid-token" \
  http://sysrust.sanusi.id/api/system/info
echo -e "\n"

echo -e "${BLUE}=== Tests Complete ===${NC}"
