SHELL := /bin/bash
COMPOSE := docker compose
# sk-cli of the site's image, on the production database. The content and the
# accounts are read from this folder, as the user who owns them.
CLI := $(COMPOSE) run --rm --no-deps --user "$$(id -u):$$(id -g)"
CONTENT := /app/content

.DEFAULT_GOAL := help

.PHONY: help
help:
	@echo "sk-website in production"
	@echo
	@echo "  make init                  Create .env and draw its secrets"
	@echo "  make doctor                Check the server and the settings"
	@echo "  make start                 Start, or back up and update to the latest image"
	@echo "  make stop                  Stop everything (the data stays)"
	@echo "  make restart               Stop, then start"
	@echo
	@echo "  make version               Show the commit and the digest of the image in use"
	@echo "  make ps | logs | health    Containers, the site's journal, is it answering"
	@echo "  make config                Show the resolved Compose configuration (secrets included)"
	@echo
	@echo "  make seed                  Register the accounts of sk-config.yaml"
	@echo "  make import                Import content/ (quotes, reading, posts, résumé, portfolio, articles)"
	@echo
	@echo "  make backup                Send a backup off site now (one leaves every night and before each update)"
	@echo "  make backups               List the backups kept off site"
	@echo "  make restore [FILE=name]   Replace the data with a backup, the latest by default"

.PHONY: init doctor start stop restart
init:
	./scripts/init.sh

doctor:
	./scripts/doctor.sh

start:
	./run.sh

stop:
	$(COMPOSE) down

restart: stop start

.PHONY: version ps logs health config
version:
	@docker inspect "$$($(COMPOSE) ps --quiet web)" --format '{{index .Config.Labels "org.opencontainers.image.revision"}}'
	@docker image inspect "$$(docker inspect "$$($(COMPOSE) ps --quiet web)" --format '{{.Image}}')" --format '{{join .RepoDigests "\n"}}'

ps:
	$(COMPOSE) ps

logs:
	$(COMPOSE) logs --follow --tail=200 web

health:
	./scripts/health.sh

config:
	$(COMPOSE) config

.PHONY: seed import
seed:
	@test -f sk-config.yaml || { echo "sk-config.yaml is missing (see sk-config-example.yaml in the repository)" >&2; exit 1; }
	$(CLI) --volume ./sk-config.yaml:/app/sk-config.yaml:ro migrate sk-cli seed --config /app/sk-config.yaml

# The quotes come before the reading notebook, which refers to them.
import:
	@test -d content || { echo "content/ is missing (see content-example/ in the repository)" >&2; exit 1; }
	$(CLI) --volume ./content:$(CONTENT):ro migrate sh -ec '\
		sk-cli import-quotes --file $(CONTENT)/quotes.yaml; \
		sk-cli import-reading --file $(CONTENT)/reading.yaml; \
		sk-cli import-posts --file $(CONTENT)/posts.yaml; \
		sk-cli import-resume --file $(CONTENT)/resume.yaml; \
		sk-cli import-portfolio --folder $(CONTENT)/portfolio; \
		if [ -d $(CONTENT)/articles ]; then sk-cli import-articles --folder $(CONTENT)/articles; fi'

.PHONY: backup backups restore
backup:
	$(COMPOSE) exec backup backup.sh

backups:
	$(COMPOSE) exec backup sh -c 'rclone lsl "offsite:$$BACKUP_BUCKET/sk-website"'

restore:
	./scripts/restore.sh $(FILE)
