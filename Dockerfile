# Multi-stage build for Raziqon Blockchain
# Stage 1: Build environment
FROM rust:1.75-slim-bullseye as builder

# Install system dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libsqlite3-dev \
    build-essential \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /usr/src/raziqon

# Copy dependency manifests
COPY Cargo.toml Cargo.lock ./
COPY fuzz/Cargo.toml fuzz/

# Create dummy source files to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    echo "// dummy lib" > src/lib.rs && \
    mkdir -p fuzz/fuzz_targets && \
    echo "// dummy" > fuzz/fuzz_targets/dummy.rs

# Build dependencies (this layer will be cached)
RUN cargo build --release && \
    rm -rf src fuzz/fuzz_targets

# Copy actual source code
COPY src ./src
COPY fuzz ./fuzz
COPY tests ./tests
COPY security ./security

# Build the actual application
RUN cargo build --release --bin raziqon-blockchain

# Verify the binary was built
RUN ls -la target/release/ && \
    file target/release/raziqon-blockchain && \
    ldd target/release/raziqon-blockchain

# Stage 2: Runtime environment
FROM debian:bullseye-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl1.1 \
    libsqlite3-0 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create raziqon user for security
RUN groupadd -r raziqon && \
    useradd -r -g raziqon -d /opt/raziqon -s /sbin/nologin raziqon

# Create directories
RUN mkdir -p /opt/raziqon/{bin,data,config,logs} && \
    chown -R raziqon:raziqon /opt/raziqon

# Copy binary from builder stage
COPY --from=builder /usr/src/raziqon/target/release/raziqon-blockchain /opt/raziqon/bin/

# Copy configuration templates
COPY env.example /opt/raziqon/config/env.example
COPY security/SECURITY_CHECKLIST.md /opt/raziqon/config/
COPY README.md /opt/raziqon/

# Set binary permissions
RUN chmod +x /opt/raziqon/bin/raziqon-blockchain

# Create symlink for easier access
RUN ln -s /opt/raziqon/bin/raziqon-blockchain /usr/local/bin/raziqon

# Switch to non-root user
USER raziqon
WORKDIR /opt/raziqon

# Create data volume
VOLUME ["/opt/raziqon/data"]

# Expose ports
EXPOSE 8080 8545 8546 30303

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD raziqon --help > /dev/null || exit 1

# Default command
CMD ["raziqon", "--help"]

# Metadata
LABEL maintainer="Raziqon Team <team@raziqon.com>" \
      version="1.0.0" \
      description="Raziqon Blockchain Node" \
      org.opencontainers.image.title="Raziqon Blockchain" \
      org.opencontainers.image.description="Production-ready blockchain platform built in Rust" \
      org.opencontainers.image.version="1.0.0" \
      org.opencontainers.image.vendor="Raziqon" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.source="https://github.com/raziqon/raziqon-blockchain"
