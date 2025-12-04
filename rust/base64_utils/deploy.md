# local arch

```sh
cargo build --release
```

# docker to arm64 output

```sh
docker run --rm -v $(pwd):/app -w /app rust:latest bash -c "
  rustup target add aarch64-unknown-linux-gnu && \
  apt-get update && apt-get install -y gcc-aarch64-linux-gnu && \
  cargo build --release --target aarch64-unknown-linux-gnu"
```