# NoetikSearch

NoetikSearch is a semantic search service that provides an intelligent layer over NoetikDB, adding query rewriting capabilities through local LLM integration. It acts as a proxy service that enhances search queries before sending them to NoetikDB for semantic retrieval.

## Architecture

```
Client → NoetikSearch (port 8081) → NoetikDB (port 8080)
                ↓
              Ollama LLM (port 11434)
```

- **NoetikSearch**: Query enhancement and API proxy service
- **NoetikDB**: Core semantic database with vector search capabilities  
- **Ollama**: Local LLM for intelligent query rewriting

## Features

- **Query Enhancement**: Uses local LLM (gemma3:1b) to rewrite and improve search queries
- **Semantic Proxy**: Provides a simplified API over NoetikDB's semantic search capabilities
- **Dual Interface**: Both CLI and REST API for flexible usage
- **Configurable**: TOML-based configuration for all components

## Prerequisites

1. **NoetikDB running** on port 8080
2. **Ollama** running on port 11434 with model `gemma3:1b`
3. **Rust** 1.70+ for compilation

## Installation

```bash
# Clone or navigate to project directory
cd noetik_search

# Build the project
cargo build --release

# Ensure Ollama model is available
ollama pull gemma3:1b
```

## Configuration

Create `noetik_search.toml` in the project root:

```toml
[noetik_api]
host = "127.0.0.1"
port = 8080

[llm]
enabled = true
ollama_url = "http://localhost:11434/api/generate"
model = "gemma3:1b"
max_tokens = 1000
temperature = 0.7

[server]
host = "127.0.0.1"
port = 8081
```

## Usage

### Starting Services

**1. Start NoetikDB:**
```bash
cd ../noetikdb
cargo run -- server
```

**2. Start Ollama:**
```bash
ollama serve
```

**3. Start NoetikSearch:**
```bash
cd ../noetik_search
cargo run -- server
```

### CLI Commands

**Add documents:**
```bash
cargo run -- add "Rust prevents memory errors and race conditions at compile time"
cargo run -- add "Deep learning models require GPUs for efficient training"
cargo run -- add "React hooks simplify state management in functional components"
```

**Search without query rewriting:**
```bash
cargo run -- search "memory safety" --limit 3
cargo run -- search "GPU training" --limit 5
```

**Search with LLM query enhancement:**
```bash
cargo run -- search "ML performance" --rewrite --limit 3
cargo run -- search "frontend state" --rewrite --limit 2
```

### REST API

**Add documents:**
```bash
curl -X POST http://localhost:8081/api/documents \
  -H "Content-Type: application/json" \
  -d '{"id": "uuid-here", "text": "Document content", "metadata": null, "created_at": "2025-08-31T15:20:00Z"}'
```

**Search without query rewriting:**
```bash
curl -X POST http://localhost:8081/api/search \
  -H "Content-Type: application/json" \
  -d '{"query": "memory safety", "limit": 5, "rewrite_query": false}' | jq '.results[].text'
```

**Search with LLM enhancement:**
```bash
curl -X POST http://localhost:8081/api/search \
  -H "Content-Type: application/json" \
  -d '{"query": "ML performance", "limit": 3, "rewrite_query": true}' | jq '.results[].text'
```

**Get statistics:**
```bash
curl http://localhost:8081/api/stats | jq .
```

## API Endpoints

- `POST /api/documents` - Add new document
- `POST /api/search` - Search documents with optional query rewriting
- `GET /api/stats` - Get database statistics

## Query Enhancement Examples

NoetikSearch improves queries before sending them to NoetikDB:

- "ML" → "machine learning algorithms"
- "DB performance" → "database optimization performance"
- "frontend state" → "frontend state management components"

This enhancement helps find more relevant results by expanding abbreviated terms and clarifying intent.

## Dependencies

Key dependencies include:

- `noetikdb`: Core semantic database (via HTTP API)
- `axum`: Web framework for REST API
- `reqwest`: HTTP client for NoetikDB communication
- `clap`: Command-line interface
- `serde`: JSON serialization
- `tokio`: Async runtime

## Development

```bash
# Build for development
cargo build

# Run tests
cargo test

# Check code formatting
cargo fmt

# Run linter
cargo clippy
```

## Troubleshooting

**Connection errors**: Ensure NoetikDB is running on port 8080
**LLM errors**: Verify Ollama is running with gemma3:1b model available
**404 errors**: Check that endpoints use `/fragment` for adding and `/search` for querying NoetikDB

## License

MIT License - see LICENSE file for details.

## Contact

Juan Carlos Lanas Ocampo - jc@lab-ai.org