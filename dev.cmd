@echo off
start cmd /c "cd lib/server && cargo watch -x run"
start /b cmd /c "cd client/web && pnpm run dev"