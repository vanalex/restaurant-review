# Restaurant Review Analyzer 🍕

A Rust-based CLI application that searches for restaurants, fetches reviews, and uses OpenAI to provide comprehensive analysis of customer feedback.

## Features

- 🔍 **Restaurant Search** - Find restaurants using SerpAPI Google Maps integration
- 📝 **Review Fetching** - Automatically retrieve customer reviews
- 🤖 **AI Analysis** - Analyze reviews with OpenAI (GPT-4o-mini)
- 🌍 **Auto-location** - Automatically detects your location
- ✅ **Fully Tested** - Comprehensive test coverage with mocked APIs
- 🐳 **Docker Support** - Easy deployment with Docker and Docker Compose

## Quick Start

### Prerequisites

- Rust 1.75+ (or use Docker)
- [SerpAPI](https://serpapi.com/) API key
- [OpenAI](https://platform.openai.com/) API key

### Installation

#### Option 1: Using Docker (Recommended)

```bash
# Clone the repository
git clone <repository-url>
cd restaurant-review

# Copy and configure environment variables
cp .env.example .env
# Edit .env with your API keys

# Run with Docker Compose
docker-compose run --rm restaurant-review
```

See [DOCKER.md](DOCKER.md) for detailed Docker instructions.

#### Option 2: Using Makefile (Easy)

```bash
# Clone the repository
git clone <repository-url>
cd restaurant-review

# Setup environment
make env-example
# Edit .env with your API keys

# Build and run
make run

# Or with debug logging
make dev
```

#### Option 3: Local Installation (Manual)

```bash
# Clone the repository
git clone <repository-url>
cd restaurant-review

# Copy and configure environment variables
cp .env.example .env
# Edit .env with your API keys

# Build and run
cargo build --release
cargo run
```

### Configuration

Create a `.env` file with your API keys:

```env
SERPAPI_API_KEY=your_serpapi_key_here
OPENAI_API_KEY=your_openai_key_here
```

## Usage

### Using Makefile (Recommended)

```bash
# Run the application
make run

# Run with debug logging
make dev

# Run tests
make test

# Format and lint
make quick

# Build for release
make build-release

# See all available commands
make help
```

### Using Cargo Directly

```bash
# Run the application
cargo run

# Run with logging
RUST_LOG=info cargo run
```

### Using Docker

```bash
# Using docker-compose
make docker-compose-run

# Or directly
docker-compose run --rm restaurant-review
```

### Interactive Flow

Follow the interactive prompts:
1. Enter your search query (e.g., "pizza", "sushi restaurant")
2. The app will automatically detect your location
3. Search results will be displayed with ratings
4. Reviews will be fetched and analyzed by AI
5. Get a comprehensive analysis with sentiment, key points, and summary

## Makefile Commands

Run `make help` to see all available commands. Key commands:

| Command | Description |
|---------|-------------|
| `make run` | Run the application |
| `make dev` | Run with debug logging |
| `make test` | Run all tests |
| `make build` | Build in debug mode |
| `make build-release` | Build in release mode |
| `make fmt` | Format code |
| `make lint` | Run clippy linter |
| `make check-all` | Run all quality checks |
| `make docker-build` | Build Docker image |
| `make docker-run` | Run in Docker |
| `make clean` | Clean build artifacts |
| `make ci` | Run CI checks |
| `make help` | Show all commands |

## Architecture

### Project Structure

```
restaurant-review/
├── src/
│   ├── main.rs                    # CLI entry point
│   ├── lib.rs                     # Core library functions
│   ├── models.rs                  # Data models
│   ├── prompts.rs                 # AI prompt templates
│   ├── config.rs                  # Configuration
│   └── service/
│       ├── search/                # Restaurant search
│       │   ├── restaurant_search.rs  # Search trait
│       │   └── serpapi_search.rs     # SerpAPI implementation
│       ├── reviews/               # Review fetching
│       │   ├── review_search.rs      # Review trait
│       │   └── serpapi_review_search.rs
│       └── http_client.rs         # HTTP abstraction
├── tests/                         # Integration tests
│   ├── restaurant_search_tests.rs
│   ├── review_search_tests.rs
│   └── prompt_tests.rs
├── Dockerfile                     # Docker build
├── docker-compose.yml            # Docker Compose config
└── DOCKER.md                     # Docker documentation
```

### Design Patterns

- **Trait-based Architecture** - Abstracts external APIs for testability
- **Dependency Injection** - HTTP client injected for easy mocking
- **Builder Pattern** - Used for complex object construction
- **Repository Pattern** - Separates data access logic

## Testing

### Run All Tests

```bash
# Unit and integration tests
cargo test --features test-helpers

# Specific test suite
cargo test --test restaurant_search_tests --features test-helpers

# With logging
RUST_LOG=debug cargo test --features test-helpers
```

### Test Coverage

- **18 tests** covering restaurant search, review fetching, and prompts
- **Mocked HTTP client** - No external API calls during tests
- **Integration tests** - Located in `tests/` directory

### Test Structure

```
tests/
├── restaurant_search_tests.rs  (5 tests)
├── review_search_tests.rs      (6 tests)
└── prompt_tests.rs             (7 tests)
```

## Development

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# With features
cargo build --features test-helpers
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint
cargo clippy

# Check without building
cargo check
```

### Adding New Features

1. Define trait in `src/service/`
2. Implement trait with concrete type
3. Add tests in `tests/`
4. Update documentation

## API Configuration

### SerpAPI

Get your API key at [serpapi.com](https://serpapi.com/)

Features used:
- Google Maps search
- Google Maps reviews

### OpenAI

Get your API key at [platform.openai.com](https://platform.openai.com/)

Model used: `gpt-4o-mini`

## Dependencies

Major dependencies:
- `tokio` - Async runtime
- `reqwest` - HTTP client
- `serde` - Serialization
- `async-openai` - OpenAI API client
- `anyhow` - Error handling
- `log` / `env_logger` - Logging
- `async-trait` - Async traits

## Docker

See [DOCKER.md](DOCKER.md) for comprehensive Docker documentation.

Quick commands:
```bash
# Build
docker build -t restaurant-review .

# Run interactively
docker run -it --rm --env-file .env restaurant-review

# Using Docker Compose
docker-compose run --rm restaurant-review
```

## Troubleshooting

### API Errors

- Verify API keys in `.env`
- Check API rate limits
- Ensure network connectivity

### Build Errors

```bash
# Clean and rebuild
cargo clean
cargo build
```

### Location Detection Fails

The app will continue with a default location if auto-detection fails.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Add tests for new features
4. Ensure all tests pass
5. Submit a pull request

## License

[Your License Here]

## Acknowledgments

- SerpAPI for Google Maps data
- OpenAI for review analysis
- Rust community for excellent crates
