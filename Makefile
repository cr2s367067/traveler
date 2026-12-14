test:
	docker compose up -d --wait postgres redis
	cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
	cd web && bun install --frozen-lockfile && bun run check && bun run test
	@if curl -s -o /dev/null http://127.0.0.1:8090/mcp; then scripts/smoke-http.sh; else echo "stack not up: skipping smoke-http (make up)"; fi

build:
	cargo build --release

up:
	docker compose up -d --build --wait

down:
	docker compose down

api-dev:
	cargo run -p traveler-api
web-dev:
	cd web && bun run dev
import:
	cargo run -q --release -p traveler-mcp --bin traveler-import -- --file data/travel.json
migrate:
	sqlx migrate run --database-url "$${DATABASE_URL:-postgres://traveler:traveler@127.0.0.1:5432/traveler}"

.PHONY: test build up down migrate import api-dev web-dev
