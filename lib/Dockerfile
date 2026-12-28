FROM rust:1-alpine AS chef
RUN apk add --no-cache musl-dev && cargo install cargo-chef --locked
ENV CARGO_TARGET_DIR=/target
WORKDIR /src

FROM chef AS recipe
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=recipe /src/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked -p neotanks-server \
  && cp /target/release/neotanks-server /neotanks-server

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=builder /neotanks-server /neotanks-server
EXPOSE 3001
ENTRYPOINT ["/neotanks-server"]
