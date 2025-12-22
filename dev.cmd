@echo off
start /b cmd /c "cd packages/server && cargo watch -x run"
start /b cmd /c "cd apps/web && bun run dev"