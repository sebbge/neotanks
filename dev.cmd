@echo off
start /b cmd /c "cd client && bun run dev"
start /b cmd /c "cd server && cargo watch -x run"