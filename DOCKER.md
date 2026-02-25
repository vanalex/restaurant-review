# Docker Deployment Guide

This guide explains how to build and run the Restaurant Review Analyzer using Docker.

## Prerequisites

- Docker installed ([Get Docker](https://docs.docker.com/get-docker/))
- Docker Compose installed (usually comes with Docker Desktop)
- API keys for SerpAPI and OpenAI

## Quick Start

### 1. Set Up Environment Variables

Create a `.env` file in the project root with your API keys:

```bash
SERPAPI_API_KEY=your_serpapi_key_here
OPENAI_API_KEY=your_openai_key_here
```

You can copy from the example:
```bash
cp .env.example .env
# Then edit .env with your actual API keys
```

### 2. Build and Run with Docker Compose

```bash
# Build and run
docker-compose up

# Or run in detached mode
docker-compose up -d

# View logs
docker-compose logs -f

# Stop the container
docker-compose down
```

### 3. Interactive Mode

The application requires user input, so it must be run interactively:

```bash
docker-compose run --rm restaurant-review
```

## Manual Docker Commands

### Build the Image

```bash
docker build -t restaurant-review:latest .
```

### Run the Container

```bash
docker run -it --rm \
  --env-file .env \
  restaurant-review:latest
```

Or with individual environment variables:

```bash
docker run -it --rm \
  -e SERPAPI_API_KEY=your_key \
  -e OPENAI_API_KEY=your_key \
  -e RUST_LOG=info \
  restaurant-review:latest
```

## Docker Image Details

### Multi-Stage Build

The Dockerfile uses a multi-stage build to create a small, efficient image:

1. **Builder Stage**: Uses `rust:1.75` to compile the application
   - Caches dependencies separately for faster rebuilds
   - Builds the release binary

2. **Runtime Stage**: Uses `debian:bookworm-slim` for the final image
   - Only includes the compiled binary and runtime dependencies
   - Runs as non-root user for security
   - Minimal attack surface

### Image Size

- Builder image: ~2GB (not included in final image)
- Final image: ~150MB

## Configuration

### Environment Variables

| Variable | Description | Required |
|----------|-------------|----------|
| `SERPAPI_API_KEY` | API key for SerpAPI | Yes |
| `OPENAI_API_KEY` | API key for OpenAI | Yes |
| `RUST_LOG` | Log level (debug, info, warn, error) | No (default: info) |

### Logging

Set the log level using the `RUST_LOG` environment variable:

```bash
docker run -it --rm \
  --env-file .env \
  -e RUST_LOG=debug \
  restaurant-review:latest
```

## Development

### Building for Development

```bash
# Build the Docker image
docker build -t restaurant-review:dev .

# Run tests in Docker
docker run --rm restaurant-review:dev cargo test --features test-helpers
```

### Mounting Source Code (for development)

```bash
docker run -it --rm \
  -v $(pwd):/app \
  -w /app \
  rust:1.75 \
  cargo run
```

## Troubleshooting

### Container Exits Immediately

Make sure you're running with `-it` flags for interactive mode:
```bash
docker run -it --rm --env-file .env restaurant-review:latest
```

### API Keys Not Found

Verify your `.env` file exists and contains the keys:
```bash
cat .env
```

### Permission Denied

The container runs as a non-root user. If you encounter permission issues, check file ownership:
```bash
docker run --rm restaurant-review:latest ls -la /app
```

### Build Failures

Clear Docker cache and rebuild:
```bash
docker builder prune -a
docker build --no-cache -t restaurant-review:latest .
```

## Production Deployment

### Kubernetes

Example Kubernetes deployment:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: restaurant-review
spec:
  replicas: 1
  selector:
    matchLabels:
      app: restaurant-review
  template:
    metadata:
      labels:
        app: restaurant-review
    spec:
      containers:
      - name: restaurant-review
        image: restaurant-review:latest
        env:
        - name: SERPAPI_API_KEY
          valueFrom:
            secretKeyRef:
              name: api-keys
              key: serpapi-key
        - name: OPENAI_API_KEY
          valueFrom:
            secretKeyRef:
              name: api-keys
              key: openai-key
```

### Docker Swarm

```bash
docker stack deploy -c docker-compose.yml restaurant-review
```

## Security Best Practices

1. **Never commit `.env` files** - Use `.gitignore`
2. **Use secrets management** - For production, use Docker secrets or Kubernetes secrets
3. **Keep base images updated** - Regularly rebuild with latest base images
4. **Scan for vulnerabilities** - Use `docker scan restaurant-review:latest`
5. **Run as non-root** - The Dockerfile already configures this

## Support

For issues or questions:
- Check the main README.md
- Review application logs: `docker-compose logs`
- Open an issue on GitHub
