# Build from the workspace root:
#   docker build -f epcis-simulator/deploy/Dockerfile -t skippy-simulator:0.2.0 .
FROM rust:1.88-slim AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY epcis-models ./epcis-models
COPY epcis-hash ./epcis-hash
COPY epcis-translate ./epcis-translate
COPY epcis-cli ./epcis-cli
COPY epcis-simulator ./epcis-simulator
RUN cargo build --release -p epcis-simulator

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /build/target/release/epcis-simulator /usr/local/bin/epcis-simulator
ENTRYPOINT ["/usr/local/bin/epcis-simulator"]
