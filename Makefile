
.PHONY: help start stop run-api run-worker run-admin test lint clippy db-start db-run db-health db-stop db-migrate db-migrate-deploy cornucopia-generate redis-start redis-run redis-health redis-stop health test-admin-e2e docs-api docs-api-check admin-build

COMPOSE := docker compose
DB_SERVICE := db
REDIS_SERVICE := redis
DB_USER := postgres
DB_NAME := ahlan_commerce

AHLAN_DB_PORT ?= 5433
AHLAN_REDIS_PORT ?= 6379
DATABASE_URL ?= postgres://postgres:postgres@localhost:$(AHLAN_DB_PORT)/$(DB_NAME)
REDIS_URL ?= redis://127.0.0.1:$(AHLAN_REDIS_PORT)
export DATABASE_URL
export REDIS_URL

CORNUCOPIA_SERVER_URL ?= postgres://postgres:postgres@localhost:$(AHLAN_DB_PORT)
CORNUCOPIA_QUERIES := db/queries
CORNUCOPIA_DESTINATION := packages/db/generated
MIGRATION_FILES := $(sort $(wildcard db/migrations/*.sql))
CORNUCOPIA_TMP := $(CURDIR)/packages/db

help:
	@echo "Available commands:"
	@echo "  make start"
	@echo "  make stop"
	@echo "  make run-api"
	@echo "  make run-worker"
	@echo "  make run-admin"
	@echo "  make test"
	@echo "  make test-admin-e2e"
	@echo "  make lint"
	@echo "  make clippy"
	@echo "  make admin-build"
	@echo "  make db-start"
	@echo "  make db-run"
	@echo "  make db-health"
	@echo "  make db-stop"
	@echo "  make db-migrate"
	@echo "  make db-migrate-deploy"
	@echo "  make cornucopia-generate"
	@echo "  make redis-start"
	@echo "  make redis-run"
	@echo "  make redis-health"
	@echo "  make redis-stop"
	@echo "  make health"
	@echo "  make docs-api"
	@echo "  make docs-api-check"

start:
	dekit up
	dekit attach

stop:
	dekit down

run-api:
	cargo run -p api --bin api

run-worker:
	cargo run -p worker

run-admin:
	npm --prefix apps/admin run dev

test:
	cargo test --workspace

test-admin-e2e:
	npm --prefix apps/admin run test:e2e

lint:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets

admin-build:
	npm --prefix apps/admin ci
	npm --prefix apps/admin run build

db-start:
	$(COMPOSE) up -d --wait

db-run:
	$(COMPOSE) up --detach $(DB_SERVICE)
	$(COMPOSE) logs --follow $(DB_SERVICE)

db-health:
	$(COMPOSE) exec -T $(DB_SERVICE) pg_isready --host=127.0.0.1 --username=$(DB_USER) --dbname=$(DB_NAME)

db-stop:
	$(COMPOSE) stop $(DB_SERVICE)

db-migrate:
	atlas migrate apply --env local

# Deploy-shaped execution via Refinery. Requires DATABASE_URL (Makefile may export a local default).
db-migrate-deploy:
	cargo run -p migrate --bin migrate

cornucopia-generate: export TMP := $(CORNUCOPIA_TMP)
cornucopia-generate: export TEMP := $(CORNUCOPIA_TMP)
cornucopia-generate: export TMPDIR := $(CORNUCOPIA_TMP)
cornucopia-generate:
	cornucopia fresh --url $(CORNUCOPIA_SERVER_URL) --queries-path $(CORNUCOPIA_QUERIES) --destination $(CORNUCOPIA_DESTINATION) --sync false --async true $(MIGRATION_FILES)

redis-start:
	$(COMPOSE) up -d --wait $(REDIS_SERVICE)

redis-run:
	$(COMPOSE) up --detach $(REDIS_SERVICE)
	$(COMPOSE) logs --follow $(REDIS_SERVICE)

redis-health:
	$(COMPOSE) exec -T $(REDIS_SERVICE) redis-cli ping

redis-stop:
	$(COMPOSE) stop $(REDIS_SERVICE)

health:
	curl --fail http://localhost:3000/health

docs-api:
	cargo run -p api --bin export_docs

docs-api-check:
	cargo run -p api --bin export_docs -- --check
