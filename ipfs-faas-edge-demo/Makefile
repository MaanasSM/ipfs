# IPFS FaaS Edge Demo Makefile

.PHONY: all build clean start stop test deploy-contracts build-cli build-functions

# Default target
all: build

# Build all components
build: build-cli build-functions build-docker

# Build CLI tool
build-cli:
	@echo "Building CLI tool..."
	cd cli && cargo build --release

# Build example functions
build-functions: build-function-json

build-function-json:
	@echo "Building JSON transform function..."
	cd examples/json_transform && cargo build --target wasm32-wasip1 --release

# Build Docker images
build-docker:
	@echo "Building Docker images..."
	docker-compose build

# Start the demo environment
start:
	@echo "Starting IPFS FaaS demo..."
	docker-compose up -d
	@echo "Waiting for services to start..."
	sleep 10
	@echo "Demo environment is ready!"

# Stop the demo environment  
stop:
	@echo "Stopping IPFS FaaS demo..."
	docker-compose down

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cd cli && cargo clean
	cd examples/json_transform && cargo clean
	docker-compose down -v
	docker system prune -f

# Run tests
test: test-cli test-contracts

test-cli:
	@echo "Testing CLI..."
	cd cli && cargo test

test-contracts:
	@echo "Testing smart contracts..."
	cd infra/contract && npm test

# Deploy smart contracts
deploy-contracts:
	@echo "Deploying smart contracts..."
	cd infra/contract && npm run deploy

# Setup development environment
setup:
	@echo "Setting up development environment..."
	# Install Rust targets
	rustup target add wasm32-wasi
	# Install Node.js dependencies
	cd infra/contract && npm install
	@echo "Development environment ready!"

# Run integration test
integration-test: start
	@echo "Running integration test..."
	sleep 15  # Wait for all services to be ready
	./scripts/integration-test.sh || true
	$(MAKE) stop

# Show status of all services
status:
	@echo "Service Status:"
	@docker-compose ps

# View logs
logs:
	docker-compose logs -f

# Quick demo run
demo: build start
	@echo "Demo is ready! Try these commands:"
	@echo "1. Deploy function: ./target/release/deff deploy examples/json_transform/target/wasm32-wasi/release/json_transform.wasm"
	@echo "2. Check status: ./target/release/deff status"
	@echo "3. Create input: echo '{\"name\": \"Alice\", \"age\": 25, \"email\": \"alice@example.com\"}' > input.json"
	@echo "4. Add to IPFS: curl -X POST -F file=@input.json http://localhost:5001/api/v0/add"
	@echo "5. Invoke function: ./target/release/deff invoke <func-cid> <input-cid>"

# Help target
help:
	@echo "Available targets:"
	@echo "  all              - Build all components"
	@echo "  build            - Build CLI, functions, and Docker images"
	@echo "  build-cli        - Build CLI tool only"
	@echo "  build-functions  - Build example functions"
	@echo "  build-docker     - Build Docker images"
	@echo "  start            - Start the demo environment"
	@echo "  stop             - Stop the demo environment"
	@echo "  clean            - Clean build artifacts"
	@echo "  test             - Run all tests"
	@echo "  deploy-contracts - Deploy smart contracts"
	@echo "  setup            - Setup development environment"
	@echo "  integration-test - Run full integration test"
	@echo "  status           - Show service status"
	@echo "  logs             - View service logs"
	@echo "  demo             - Quick demo setup"
	@echo "  help             - Show this help message"