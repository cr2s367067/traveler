# Quickstart: Plan Viewer Site

1. `make up` → site and API at http://127.0.0.1:5173 (`curl http://127.0.0.1:5173/api/health`).
2. Save a plan with the assistant (or `scripts/smoke-http.sh`), open the returned link: header, cards, map, timeline.
3. Open http://127.0.0.1:5173/ → My plans, newest first.
4. Dev loop: `make api-dev` (API on 8091) and `make web-dev` (Vite on 5173 with `/api` proxy).
