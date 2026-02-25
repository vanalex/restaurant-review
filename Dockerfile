# Multi-stage build for smaller final image
# Stage 1: Build the application
FROM rust:1.75 as builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Create a dummy main to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    echo "pub fn dummy() {}" > src/lib.rs

# Build dependencies (this layer will be cached)
RUN cargo build --release && \
    rm -rf src

# Copy the actual source code
COPY src ./src
COPY prompts ./prompts

# Build the actual application
RUN cargo build --release

# Stage 2: Create the runtime image
FROM debian:bookworm-slim

# Install required runtime dependencies
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/restaurant-review /app/restaurant-review

# Copy prompts if needed (though now they're in code as constants)
# COPY --from=builder /app/prompts ./prompts

# Create a non-root user
RUN useradd -m -u 1000 appuser && \
    chown -R appuser:appuser /app

USER appuser

# Set environment variables
ENV RUST_LOG=info

# Run the application
ENTRYPOINT ["/app/restaurant-review"]
