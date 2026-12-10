.PHONY: setup dev up down test fixtures test-js lint fmt fresh

setup: up
	@test -f .env || cp .env.example .env
	@grep -q '^APP_KEY=.\+' .env || cargo run -- key:generate
	npm install
	cargo run -- migrate

dev: up
	npm run dev

up:
	docker compose up -d --wait postgres s3
	docker compose up -d s3-bucket

down:
	docker compose down

test:
	cargo test

# Page props for the React tests, exported by the Rust feature tests.
fixtures:
	rm -rf tests/js/fixtures
	EXPORT_PAGE_FIXTURES=1 cargo test --test feature

test-js: fixtures
	npm run types:check
	npm run test:coverage

lint:
	cargo clippy --all-targets -- -D warnings
	npm run check

fmt:
	cargo fmt
	npm run check:fix

# Drops every table and reloads the demo data.
fresh: up
	cargo run -- migrate:fresh --seed
