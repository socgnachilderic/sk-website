SHELL := /bin/bash

# Local PostgreSQL: a container kept between sessions. Every value can be
# overridden: `make dev DB_PORT=5433`.
DB_CONTAINER ?= sk-dev-db
DB_IMAGE ?= postgres:14-alpine
DB_VOLUME ?= sk_dev_db
DB_PORT ?= 55432
DB_PASSWORD ?= test
DB_NAME ?= sk_setup
DATABASE_URL ?= postgres://postgres:$(DB_PASSWORD)@127.0.0.1:$(DB_PORT)/$(DB_NAME)
# `#[sqlx::test]` creates a fresh database per test on this server.
TEST_DATABASE_URL ?= postgres://postgres:$(DB_PASSWORD)@127.0.0.1:$(DB_PORT)/postgres

# Local mailbox: maildev catches every email the site sends in development
# (nothing leaves the machine) and shows them at http://localhost:$(MAIL_WEB_PORT).
MAIL_CONTAINER ?= sk-dev-mail
MAIL_IMAGE ?= maildev/maildev:latest
MAIL_SMTP_PORT ?= 51025
MAIL_WEB_PORT ?= 51080

# Local media store: RustFS (S3) keeps the images of the documents; its
# console is at http://localhost:$(MEDIA_CONSOLE_PORT) (user and password below).
MEDIA_CONTAINER ?= sk-dev-media
MEDIA_IMAGE ?= rustfs/rustfs:1.0.3
MEDIA_VOLUME ?= sk_dev_media
MEDIA_PORT ?= 59000
MEDIA_CONSOLE_PORT ?= 59001
MEDIA_KEY ?= sk-dev-media
MEDIA_SECRET ?= sk-dev-media-secret
MEDIA_BUCKET ?= sk-media

# Low memory: two compiler jobs (cargo-leptos refuses `-j`).
JOBS ?= 2
CARGO := cargo
CLI := DATABASE_URL=$(DATABASE_URL) $(CARGO) run -q -j $(JOBS) -p sk-cli --

CONTENT ?= content
DEV_ENV := CARGO_BUILD_JOBS=$(JOBS) DATABASE_URL=$(DATABASE_URL) LEPTOS_HASH_FILES=false LOG_SIGN_IN_CODES=true \
	SMTP_URL=smtp://127.0.0.1:$(MAIL_SMTP_PORT) MAIL_FROM="SKC <no-reply@localhost>" \
	S3_ENDPOINT_URL=http://127.0.0.1:$(MEDIA_PORT) S3_BUCKET=$(MEDIA_BUCKET) \
	AWS_ACCESS_KEY_ID=$(MEDIA_KEY) AWS_SECRET_ACCESS_KEY=$(MEDIA_SECRET)
# An address nothing answers on: the site checks passwords itself.
OFFLINE_IDP := IDP_ISSUER=http://127.0.0.1:9

INTEGRATION := -p identity_infrastructure -p site_infrastructure -p resume_infrastructure \
	-p geography_infrastructure -p portfolio_infrastructure -p audience_infrastructure \
	-p blog_infrastructure -p client_infrastructure -p discussion_infrastructure -p sk_search -p sk_audit

.DEFAULT_GOAL := help


#
# Help
#

.PHONY: help
help:
	@echo ""
	@echo "sk-website"
	@echo "=========="
	@echo ""
	@echo "Development:"
	@echo "  make dev                 Start the database, apply migrations, then the dev server (http://localhost:3100)"
	@echo "  make dev-offline         Same, with passwords checked by the site instead of the identity provider"
	@echo "  make down                Stop the dev server, the database, the mailbox and the media store"
	@echo "  make mail                Start the local mailbox (maildev): emails at http://localhost:$(MAIL_WEB_PORT)"
	@echo "  make mail-stop           Stop the local mailbox"
	@echo "  make media               Start the local media store (RustFS, port $(MEDIA_PORT)): the documents' images"
	@echo "  make media-stop          Stop the local media store"
	@echo "  make db                  Start (or create) the local PostgreSQL ($(DB_CONTAINER), port $(DB_PORT), database $(DB_NAME))"
	@echo "  make db-stop             Stop the local PostgreSQL"
	@echo "  make psql                Open a SQL shell on the dev database"
	@echo ""
	@echo "Data (sk-cli):"
	@echo "  make migrate             Apply the migrations"
	@echo "  make seed                Register the accounts of sk-config.yaml"
	@echo "  make import              Import the quotes, reading notebook, posts, résumé and portfolio of $(CONTENT)/"
	@echo "  make import-quotes       Import $(CONTENT)/quotes.yaml"
	@echo "  make import-reading      Import $(CONTENT)/reading.yaml (books and the passage kept from each)"
	@echo "  make import-posts        Import $(CONTENT)/posts.yaml (posts put forward on the home page)"
	@echo "  make import-resume       Import $(CONTENT)/resume.yaml (profile and career catalogue)"
	@echo "  make import-portfolio    Import $(CONTENT)/portfolio/ (case studies and technologies)"
	@echo "  make import-articles     Import $(CONTENT)/articles/ (articles and their topics), when it exists"
	@echo "  make passkey-link        Print a link that registers a passkey on the owner's account"
	@echo ""
	@echo "Verification:"
	@echo "  make verify              Format check, the three clippy passes and the tests"
	@echo "  make fmt                 Format the code (rustfmt, then blank lines around if, for, match…)"
	@echo "  make lint                The three clippy passes (workspace, server, browser)"
	@echo "  make test                Workspace and server tests"
	@echo "  make test-db             PostgreSQL integration tests (starts the database)"
	@echo ""
	@echo "Build:"
	@echo "  make build               Build the site into target/site"
	@echo "  make release             Production build (hashed, precompressed files)"
	@echo "  make clean               Remove the build outputs"
	@echo ""
	@echo "Compatibility aliases:"
	@echo "  make up                  Alias for dev"
	@echo "  make dev-down            Alias for down"
	@echo ""


#
# Development
#

.PHONY: dev dev-offline down dev-down up db db-stop psql mail mail-stop media media-stop
dev: db mail media migrate
	$(DEV_ENV) $(CARGO) leptos watch --split

dev-offline: db mail media migrate
	$(DEV_ENV) $(OFFLINE_IDP) $(CARGO) leptos watch --split

down:
	-@pkill -f "[c]argo-leptos" || true
	-@pkill -f "[d]ebug/sk-web" || true
	@$(MAKE) --no-print-directory db-stop
	@$(MAKE) --no-print-directory mail-stop
	@$(MAKE) --no-print-directory media-stop

db:
	@if ! docker container inspect $(DB_CONTAINER) >/dev/null 2>&1; then \
		echo "Creating $(DB_CONTAINER)"; \
		docker run -d --name $(DB_CONTAINER) -p $(DB_PORT):5432 \
			-e POSTGRES_PASSWORD=$(DB_PASSWORD) \
			-v $(DB_VOLUME):/var/lib/postgresql/data $(DB_IMAGE) >/dev/null; \
	elif [ "$$(docker inspect -f '{{.State.Running}}' $(DB_CONTAINER))" != true ]; then \
		docker start $(DB_CONTAINER) >/dev/null; \
	fi
	@until docker exec $(DB_CONTAINER) psql -U postgres -tAc "select 1" >/dev/null 2>&1; do sleep 1; done
	@docker exec $(DB_CONTAINER) psql -U postgres -tAc \
		"select 1 from pg_database where datname = '$(DB_NAME)'" | grep -q 1 \
		|| docker exec $(DB_CONTAINER) createdb -U postgres $(DB_NAME)
	@echo "PostgreSQL ready: $(DB_CONTAINER), port $(DB_PORT), database $(DB_NAME)"

db-stop:
	-@docker stop $(DB_CONTAINER) >/dev/null 2>&1 && echo "$(DB_CONTAINER) stopped" || true

mail:
	@if ! docker container inspect $(MAIL_CONTAINER) >/dev/null 2>&1; then \
		echo "Creating $(MAIL_CONTAINER)"; \
		docker run -d --name $(MAIL_CONTAINER) -p 127.0.0.1:$(MAIL_SMTP_PORT):1025 \
			-p 127.0.0.1:$(MAIL_WEB_PORT):1080 $(MAIL_IMAGE) >/dev/null; \
	elif [ "$$(docker inspect -f '{{.State.Running}}' $(MAIL_CONTAINER))" != true ]; then \
		docker start $(MAIL_CONTAINER) >/dev/null; \
	fi
	@echo "Mailbox ready: http://localhost:$(MAIL_WEB_PORT)"

mail-stop:
	-@docker stop $(MAIL_CONTAINER) >/dev/null 2>&1 && echo "$(MAIL_CONTAINER) stopped" || true

media:
	@if ! docker container inspect $(MEDIA_CONTAINER) >/dev/null 2>&1; then \
		echo "Creating $(MEDIA_CONTAINER)"; \
		docker run -d --name $(MEDIA_CONTAINER) -p 127.0.0.1:$(MEDIA_PORT):9000 \
			-p 127.0.0.1:$(MEDIA_CONSOLE_PORT):9001 -e RUSTFS_CONSOLE_ENABLE=true \
			-e RUSTFS_ACCESS_KEY=$(MEDIA_KEY) -e RUSTFS_SECRET_KEY=$(MEDIA_SECRET) \
			-v $(MEDIA_VOLUME):/data $(MEDIA_IMAGE) >/dev/null; \
	elif [ "$$(docker inspect -f '{{.State.Running}}' $(MEDIA_CONTAINER))" != true ]; then \
		docker start $(MEDIA_CONTAINER) >/dev/null; \
	fi
	@until curl -sf http://127.0.0.1:$(MEDIA_PORT)/health >/dev/null; do sleep 1; done
	@echo "Media store ready: http://127.0.0.1:$(MEDIA_PORT) (console http://localhost:$(MEDIA_CONSOLE_PORT))"

media-stop:
	-@docker stop $(MEDIA_CONTAINER) >/dev/null 2>&1 && echo "$(MEDIA_CONTAINER) stopped" || true

psql: db
	docker exec -it $(DB_CONTAINER) psql -U postgres -d $(DB_NAME)

up: dev
dev-down: down


#
# Data
#

.PHONY: migrate seed import import-quotes import-reading import-posts import-resume import-portfolio import-articles passkey-link
migrate: db
	$(CLI) migrate

seed: db
	$(CLI) seed --config sk-config.yaml

import: import-quotes import-reading import-posts import-resume import-portfolio import-articles

import-quotes: db
	$(CLI) import-quotes --file $(CONTENT)/quotes.yaml

import-reading: import-quotes
	$(CLI) import-reading --file $(CONTENT)/reading.yaml

import-posts: db
	$(CLI) import-posts --file $(CONTENT)/posts.yaml

import-resume: db
	$(CLI) import-resume --file $(CONTENT)/resume.yaml

import-portfolio: db
	$(CLI) import-portfolio --folder $(CONTENT)/portfolio

# Articles are written in the editor; a folder of them is optional.
import-articles: db
	@if [ -d $(CONTENT)/articles ]; then \
		$(CLI) import-articles --folder $(CONTENT)/articles; \
	else \
		echo "No $(CONTENT)/articles/: nothing to import"; \
	fi

passkey-link: db
	$(CLI) passkey-link


#
# Verification
#

.PHONY: verify fmt lint test test-db
verify:
	$(CARGO) fmt --all --check
	python3 tools/spacing/spacing.py --check
	@$(MAKE) --no-print-directory lint test

fmt:
	$(CARGO) fmt --all
	python3 tools/spacing/spacing.py

lint:
	$(CARGO) clippy -j $(JOBS) --workspace --all-targets -- -D warnings
	$(CARGO) clippy -j $(JOBS) -p sk-web --all-targets --features ssr -- -D warnings
	$(CARGO) clippy -j $(JOBS) -p sk-web --lib --features hydrate --target wasm32-unknown-unknown -- -D warnings

test:
	$(CARGO) test -j $(JOBS) --workspace
	$(CARGO) test -j $(JOBS) -p sk-web --features ssr

test-db: db
	DATABASE_URL=$(TEST_DATABASE_URL) $(CARGO) test -j $(JOBS) $(INTEGRATION) -- --ignored
	DATABASE_URL=$(TEST_DATABASE_URL) $(CARGO) test -j $(JOBS) -p sk-web --features ssr --lib -- --ignored


#
# Build
#

.PHONY: build release clean
build:
	CARGO_BUILD_JOBS=$(JOBS) $(CARGO) leptos build

release:
	CARGO_BUILD_JOBS=$(JOBS) $(CARGO) leptos build --release --precompress --split

clean:
	$(CARGO) clean
