.PHONY: help build run test clean docker-build docker-run docker-test docker-clean fmt lint check install dev docs

# Default target
.DEFAULT_GOAL := help

# Colors for output
BLUE := \033[0;34m
GREEN := \033[0;32m
YELLOW := \033[0;33m
RED := \033[0;31m
NC := \033[0m # No Color

##@ General

help: ## Display this help message
	@echo "$(BLUE)Restaurant Review Analyzer - Makefile Commands$(NC)"
	@echo ""
	@awk 'BEGIN {FS = ":.*##"; printf "\nUsage:\n  make $(YELLOW)<target>$(NC)\n"} /^[a-zA-Z_-]+:.*?##/ { printf "  $(GREEN)%-20s$(NC) %s\n", $$1, $$2 } /^##@/ { printf "\n$(BLUE)%s$(NC)\n", substr($$0, 5) } ' $(MAKEFILE_LIST)

##@ Development

build: ## Build the project in debug mode
	@echo "$(BLUE)Building project...$(NC)"
	cargo build

build-release: ## Build the project in release mode
	@echo "$(BLUE)Building project (release)...$(NC)"
	cargo build --release

run: ## Run the application
	@echo "$(BLUE)Running application...$(NC)"
	cargo run

dev: ## Run with verbose logging
	@echo "$(BLUE)Running application with debug logging...$(NC)"
	RUST_LOG=debug cargo run

watch: ## Watch for changes and rebuild
	@echo "$(BLUE)Watching for changes...$(NC)"
	cargo watch -x run

##@ Testing

test: ## Run all tests
	@echo "$(BLUE)Running tests...$(NC)"
	cargo test --features test-helpers

test-unit: ## Run unit tests only
	@echo "$(BLUE)Running unit tests...$(NC)"
	cargo test --lib --features test-helpers

test-integration: ## Run integration tests only
	@echo "$(BLUE)Running integration tests...$(NC)"
	cargo test --test '*' --features test-helpers

test-verbose: ## Run tests with verbose output
	@echo "$(BLUE)Running tests (verbose)...$(NC)"
	RUST_LOG=debug cargo test --features test-helpers -- --nocapture

test-watch: ## Watch for changes and run tests
	@echo "$(BLUE)Watching tests...$(NC)"
	cargo watch -x "test --features test-helpers"

##@ Code Quality

fmt: ## Format code with rustfmt
	@echo "$(BLUE)Formatting code...$(NC)"
	cargo fmt

fmt-check: ## Check code formatting
	@echo "$(BLUE)Checking code formatting...$(NC)"
	cargo fmt -- --check

lint: ## Run clippy linter
	@echo "$(BLUE)Running clippy...$(NC)"
	cargo clippy -- -D warnings

check: ## Check code without building
	@echo "$(BLUE)Checking code...$(NC)"
	cargo check

check-all: fmt-check lint check ## Run all code quality checks
	@echo "$(GREEN)All checks passed!$(NC)"

##@ Docker

docker-build: ## Build Docker image
	@echo "$(BLUE)Building Docker image...$(NC)"
	docker build -t restaurant-review:latest .

docker-run: ## Run application in Docker
	@echo "$(BLUE)Running Docker container...$(NC)"
	docker run -it --rm --env-file .env restaurant-review:latest

docker-compose-up: ## Start with docker-compose
	@echo "$(BLUE)Starting with docker-compose...$(NC)"
	docker-compose up

docker-compose-run: ## Run interactively with docker-compose
	@echo "$(BLUE)Running interactively with docker-compose...$(NC)"
	docker-compose run --rm restaurant-review

docker-compose-down: ## Stop docker-compose services
	@echo "$(BLUE)Stopping docker-compose services...$(NC)"
	docker-compose down

docker-test: ## Run tests in Docker
	@echo "$(BLUE)Running tests in Docker...$(NC)"
	docker run --rm restaurant-review:latest cargo test --features test-helpers

docker-clean: ## Remove Docker images and containers
	@echo "$(RED)Cleaning Docker images...$(NC)"
	docker-compose down -v
	docker rmi restaurant-review:latest || true

docker-shell: ## Open shell in Docker container
	@echo "$(BLUE)Opening shell in container...$(NC)"
	docker run -it --rm --env-file .env --entrypoint /bin/bash restaurant-review:latest

##@ Maintenance

clean: ## Clean build artifacts
	@echo "$(RED)Cleaning build artifacts...$(NC)"
	cargo clean

clean-all: clean docker-clean ## Clean everything (Cargo + Docker)
	@echo "$(GREEN)All cleaned!$(NC)"

install: ## Install the binary locally
	@echo "$(BLUE)Installing binary...$(NC)"
	cargo install --path .

update: ## Update dependencies
	@echo "$(BLUE)Updating dependencies...$(NC)"
	cargo update

audit: ## Audit dependencies for security vulnerabilities
	@echo "$(BLUE)Auditing dependencies...$(NC)"
	cargo audit

##@ Documentation

docs: ## Generate and open documentation
	@echo "$(BLUE)Generating documentation...$(NC)"
	cargo doc --open --no-deps

docs-private: ## Generate documentation including private items
	@echo "$(BLUE)Generating documentation (with private items)...$(NC)"
	cargo doc --open --no-deps --document-private-items

##@ Environment

env-example: ## Create .env from .env.example
	@echo "$(BLUE)Creating .env from example...$(NC)"
	@if [ ! -f .env ]; then \
		cp .env.example .env; \
		echo "$(GREEN).env file created. Please edit it with your API keys.$(NC)"; \
	else \
		echo "$(YELLOW).env file already exists. Skipping.$(NC)"; \
	fi

env-check: ## Check if .env file exists and has required keys
	@echo "$(BLUE)Checking environment configuration...$(NC)"
	@if [ ! -f .env ]; then \
		echo "$(RED)ERROR: .env file not found. Run 'make env-example' first.$(NC)"; \
		exit 1; \
	fi
	@grep -q "SERPAPI_API_KEY" .env || (echo "$(RED)ERROR: SERPAPI_API_KEY not found in .env$(NC)" && exit 1)
	@grep -q "OPENAI_API_KEY" .env || (echo "$(RED)ERROR: OPENAI_API_KEY not found in .env$(NC)" && exit 1)
	@echo "$(GREEN)Environment configuration looks good!$(NC)"

##@ CI/CD

ci: check-all test ## Run CI checks (format, lint, test)
	@echo "$(GREEN)CI checks passed!$(NC)"

pre-commit: fmt lint test ## Run before committing
	@echo "$(GREEN)Pre-commit checks passed!$(NC)"

##@ Quick Shortcuts

all: build test ## Build and test
	@echo "$(GREEN)Build and test completed!$(NC)"

fresh: clean build ## Clean and build
	@echo "$(GREEN)Fresh build completed!$(NC)"

quick: fmt lint ## Quick format and lint
	@echo "$(GREEN)Quick checks completed!$(NC)"
