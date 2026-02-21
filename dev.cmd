@echo off
start /b cmd /c "cd app/packages/server && cargo watch -x run"
start /b cmd /c "cd app/web && pnpm run dev"