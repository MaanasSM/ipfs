#!/bin/bash

set -e

echo "=== IPFS FaaS Integration Test ==="

# Configuration
IPFS_API="http://localhost:5001"
SCHEDULER_API="http://localhost:8080"
CLI_PATH="./target/release/deff"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Helper functions
log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Test functions
test_ipfs_connectivity() {
    log_info "Testing IPFS connectivity..."
    
    if curl -s "$IPFS_API/api/v0/version" > /dev/null; then
        log_info "✓ IPFS node is accessible"
    else
        log_error "✗ IPFS node is not accessible"
        return 1
    fi
}

test_scheduler_connectivity() {
    log_info "Testing scheduler connectivity..."
    
    if curl -s "$SCHEDULER_API/status" > /dev/null; then
        log_info "✓ Scheduler is accessible"
    else
        log_error "✗ Scheduler is not accessible"
        return 1
    fi
}

test_cli_build() {
    log_info "Testing CLI build..."
    
    if [ -f "$CLI_PATH" ]; then
        log_info "✓ CLI binary exists"
    else
        log_warn "CLI binary not found, building..."
        cd cli && cargo build --release && cd ..
        if [ -f "$CLI_PATH" ]; then
            log_info "✓ CLI built successfully"
        else
            log_error "✗ CLI build failed"
            return 1
        fi
    fi
}

test_function_build() {
    log_info "Testing function build..."
    
    WASM_PATH="examples/json_transform/target/wasm32-wasi/release/json_transform.wasm"
    
    if [ -f "$WASM_PATH" ]; then
        log_info "✓ WASM function exists"
    else
        log_warn "WASM function not found, building..."
        cd examples/json_transform && cargo build --target wasm32-wasi --release && cd ../..
        if [ -f "$WASM_PATH" ]; then
            log_info "✓ Function built successfully"
        else
            log_error "✗ Function build failed"
            return 1
        fi
    fi
}

test_function_deployment() {
    log_info "Testing function deployment..."
    
    WASM_PATH="examples/json_transform/target/wasm32-wasi/release/json_transform.wasm"
    
    # Deploy function using CLI
    if FUNC_CID=$($CLI_PATH deploy "$WASM_PATH" 2>&1 | grep "Function CID:" | cut -d' ' -f3); then
        if [ -n "$FUNC_CID" ]; then
            log_info "✓ Function deployed with CID: $FUNC_CID"
            echo "$FUNC_CID" > /tmp/func_cid
        else
            log_error "✗ Function deployment failed - no CID returned"
            return 1
        fi
    else
        log_error "✗ Function deployment failed"
        return 1
    fi
}

test_input_upload() {
    log_info "Testing input data upload..."
    
    # Create test input
    echo '{"name": "Integration Test", "age": 30, "email": "test@example.com"}' > /tmp/test_input.json
    
    # Upload to IPFS
    if INPUT_CID=$(curl -s -X POST -F file=@/tmp/test_input.json "$IPFS_API/api/v0/add" | grep -o '"Hash":"[^"]*"' | cut -d'"' -f4); then
        if [ -n "$INPUT_CID" ]; then
            log_info "✓ Input uploaded with CID: $INPUT_CID"
            echo "$INPUT_CID" > /tmp/input_cid
        else
            log_error "✗ Input upload failed - no CID returned"
            return 1
        fi
    else
        log_error "✗ Input upload failed"
        return 1
    fi
}

test_function_invocation() {
    log_info "Testing function invocation..."
    
    if [ ! -f /tmp/func_cid ] || [ ! -f /tmp/input_cid ]; then
        log_error "✗ Missing CIDs for invocation test"
        return 1
    fi
    
    FUNC_CID=$(cat /tmp/func_cid)
    INPUT_CID=$(cat /tmp/input_cid)
    
    # Invoke function
    if RESULT=$($CLI_PATH invoke "$FUNC_CID" "$INPUT_CID" 2>&1); then
        if echo "$RESULT" | grep -q "Call ID:"; then
            CALL_ID=$(echo "$RESULT" | grep "Call ID:" | cut -d' ' -f3)
            log_info "✓ Function invoked successfully with Call ID: $CALL_ID"
        else
            log_warn "Function invocation completed but no Call ID found"
        fi
    else
        log_error "✗ Function invocation failed"
        return 1
    fi
}

test_system_status() {
    log_info "Testing system status..."
    
    if STATUS=$($CLI_PATH status 2>&1); then
        log_info "✓ System status retrieved"
        echo "$STATUS" | head -10  # Show first 10 lines
    else
        log_error "✗ Failed to retrieve system status"
        return 1
    fi
}

cleanup() {
    log_info "Cleaning up test artifacts..."
    rm -f /tmp/test_input.json /tmp/func_cid /tmp/input_cid
}

# Main test execution
main() {
    log_info "Starting integration test suite..."
    
    # Basic connectivity tests
    test_ipfs_connectivity || exit 1
    test_scheduler_connectivity || exit 1
    
    # Build tests
    test_cli_build || exit 1
    test_function_build || exit 1
    
    # Deployment tests
    test_function_deployment || exit 1
    test_input_upload || exit 1
    
    # Execution tests
    test_function_invocation || exit 1
    test_system_status || exit 1
    
    # Cleanup
    cleanup
    
    log_info "=== All tests passed! ==="
    log_info "The IPFS FaaS demo is working correctly."
}

# Run main function
main "$@"