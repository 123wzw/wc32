@echo off
echo ========================================
echo   Game Config Sync - Quick Start
echo ========================================
echo.

echo [1/3] Starting Go server...
start "Game Config Server" cmd /k "cd /d %~dp0server && go run ."

timeout /t 2 /nobreak >nul

echo.
echo [2/3] Installing npm dependencies...
call npm install

echo.
echo [3/3] Starting Tauri app...
echo.
echo The application will start shortly.
echo Close this window to stop all processes.
echo.
echo Server URL: http://localhost:8080
echo.

npm run tauri dev

pause
