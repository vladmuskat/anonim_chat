#!/bin/bash
cd "$(dirname "$0")"
echo "Starting frontend server on http://localhost:8000"
echo "Press Ctrl+C to stop"
while true; do
    echo -e "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n$(cat index.html)" | nc -l -p 8000 -q 1
done
