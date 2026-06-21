#!/bin/bash
echo "========================================"
echo "  Game Config Sync - Quick Start"
echo "========================================"
echo ""

echo "[1/3] Starting Go server..."
cd server && go run . &
SERVER_PID=$!

sleep 2

echo ""
echo "[2/3] Installing npm dependencies..."
cd ..
npm install

echo ""
echo "[3/3] Starting Tauri app..."
echo ""
echo "The application will start shortly."
echo "Server URL: http://localhost:8080"
echo ""

npm run tauri dev

kill $SERVER_PID 2>/dev/null
