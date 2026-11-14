FROM rust:1-alpine AS chef
RUN apk add --no-cache musl-dev && cargo install cargo-chef --locked
ENV CARGO_TARGET_DIR=/target
WORKDIR /src

FROM chef AS recipe
COPY Cargo.toml ./
COPY app/packages app/packages
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=recipe /src/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml ./
COPY app/packages app/packages
RUN cargo build --release -p newtanks-server \
  && cp /target/release/newtanks-server /newtanks-server

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=builder /newtanks-server /newtanks-server
EXPOSE 3001
ENTRYPOINT ["/newtanks-server"]
