### Technology Stack

| Component | Technology | Purpose |
|-----------|------------|---------|
| Storage | Kubo IPFS | Decentralized function and data storage |
| Networking | libp2p GossipSub | Peer discovery and messaging |
| Runtime | WasmEdge | High-performance WebAssembly execution |
| Blockchain | Solidity/Hardhat | Execution receipt verification |
| CLI | Rust | Developer tooling and UX |

## Quick Start

### Prerequisites

- Docker and Docker Compose
- Rust toolchain (for CLI and examples)
- Node.js (for smart contract development)

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd ipfs-faas-edge-demo
```

2. Start the infrastructure:
```bash
docker-compose up -d
```

3. Build the CLI tool:
```bash
cd cli
cargo build --release
cd ..
```

4. Build the example function:
```bash
cd examples/json_transform
cargo build --target wasm32-wasi --release
cd ../..
```

### Basic Usage

1. **Deploy a function**:
```bash
./target/release/deff deploy examples/json_transform/target/wasm32-wasi/release/json_transform.wasm
```

2. **Create input data**:
```bash
echo '{"name": "Alice", "age": 25, "email": "alice@example.com"}' > input.json
```

3. **Add input to IPFS**:
```bash
curl -X POST -F file=@input.json http://localhost:5001/api/v0/add
```

4. **Invoke the function**:
```bash
./target/release/deff invoke <function-cid> <input-cid>
```

## Detailed Documentation

### Function Development

Functions are developed as WebAssembly modules using any WASI-compatible language. The example JSON transformer demonstrates a simple data processing function written in Rust.

#### Function Interface

Functions must:
- Read input from stdin
- Write output to stdout  
- Handle JSON serialization/deserialization
- Compile to `wasm32-wasi` target

#### Example Function Structure

```rust
#[no_mangle]
pub extern "C" fn _start() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    
    // Process input
    let result = process_data(&input);
    
    // Output result
    print!("{}", result);
}
```

### System Components

#### IPFS Node Configuration

The IPFS node is configured with:
- PubSub experimental features enabled
- CORS headers for API access
- Swarm listening on multiple addresses
- Gateway and API endpoints exposed

#### Scheduler Service

The scheduler implements:
- libp2p host for peer communication
- PubSub topics for function calls and worker bids
- HTTP API for client interactions
- Worker selection based on pricing and availability

#### Worker Nodes

Workers provide:
- Function execution using WasmEdge runtime
- IPFS integration for code and data retrieval
- Bidding mechanism for job selection
- Result publishing via PubSub

#### Smart Contract

The FunctionReceipt contract offers:
- Receipt storage with call and output CIDs
- Executor tracking and verification
- Event emission for monitoring
- Merkle-verifiable execution proofs

### Network Protocol

The system uses a multi-layered communication protocol:

1. **Function Deployment**: CLI uploads WASM to IPFS, publishes announcement
2. **Function Invocation**: Client sends request to scheduler via HTTP
3. **Job Distribution**: Scheduler broadcasts call via PubSub
4. **Worker Bidding**: Workers submit bids for execution
5. **Job Assignment**: Scheduler selects worker and sends assignment
6. **Execution**: Worker downloads code/data, executes function
7. **Result Publishing**: Worker uploads output, publishes receipt
8. **Blockchain Recording**: Receipt stored on smart contract

### Monitoring and Observability

The system includes monitoring capabilities:
- Prometheus metrics collection
- Grafana dashboards for visualization
- Console logging across all services
- PubSub message tracking

## Development Guide

### Adding New Functions

1. Create a new directory under `examples/`
2. Implement the function logic with WASI interface
3. Add Cargo.toml with `wasm32-wasi` target
4. Build and deploy using the CLI tool

### Extending Worker Capabilities

Workers can be enhanced with:
- GPU acceleration support
- Additional runtime environments
- Custom resource constraints
- Advanced scheduling policies

### Blockchain Integration

The smart contract can be extended with:
- Staking and slashing mechanisms
- Zero-knowledge proof verification
- Multi-chain deployment
- Governance features

## Testing

### Unit Tests

Run component tests:
```bash
# Rust components
cargo test

# Smart contracts
cd infra/contract
npm test
```

### Integration Tests

Test the full pipeline:
```bash
# Start services
docker-compose up -d

# Run integration test script
./scripts/integration-test.sh
```

### Performance Testing

Load testing can be performed using:
- Artillery for HTTP endpoint testing
- Custom scripts for PubSub message volume
- Blockchain transaction throughput measurement

## Deployment

### Local Development

Use Docker Compose for local development:
```bash
docker-compose up -d
```

### Production Deployment

For production deployment:
1. Configure proper IPFS bootstrap nodes
2. Set up monitoring and alerting
3. Deploy smart contracts to mainnet
4. Implement proper security measures

### Scaling

The system can be scaled by:
- Adding more worker nodes
- Implementing load balancing
- Using IPFS clusters for storage
- Deploying across multiple regions

## Security Considerations

### Sandboxing

- WebAssembly provides memory isolation
- Consider additional containerization for stronger isolation
- Implement resource limits and timeouts

### Network Security

- Use TLS for HTTP endpoints
- Implement proper authentication
- Monitor for malicious functions

### Smart Contract Security

- Audit contract code thoroughly
- Implement proper access controls
- Use established security patterns

## Troubleshooting

### Common Issues

1. **IPFS Connection Errors**: Check that IPFS daemon is running and accessible
2. **Function Execution Failures**: Verify WASM module compatibility with WasmEdge
3. **PubSub Message Loss**: Ensure proper topic subscription and network connectivity
4. **Smart Contract Deployment**: Verify Hardhat configuration and network settings

### Debugging

- Check Docker container logs: `docker-compose logs <service>`
- Monitor IPFS logs: `docker exec <ipfs-container> ipfs log tail`
- Use browser developer tools for API debugging
- Enable verbose logging in Go services

## Contributing

### Development Setup

1. Fork the repository
2. Set up development environment
3. Run tests to ensure everything works
4. Make changes and add tests
5. Submit pull request

### Code Style

- Follow Rust conventions for Rust code
- Use gofmt for Go code formatting  
- Follow Solidity style guide for contracts
- Add comprehensive documentation

## License

This project is licensed under the MIT License. See LICENSE file for details.

## Acknowledgments

This demo builds upon research and implementations from:
- IPFS and Protocol Labs ecosystem
- libp2p networking stack
- WasmEdge WebAssembly runtime
- Ethereum smart contract platform

## References

- [IPFS Documentation](https://docs.ipfs.tech/)
- [libp2p Specifications](https://docs.libp2p.io/)
- [WasmEdge Runtime](https://wasmedge.org/)
- [Hardhat Development Environment](https://hardhat.org/)
