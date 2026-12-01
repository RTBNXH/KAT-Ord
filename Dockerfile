# KAT-Ord (ord 0.29.1 fork).
#
# Hardened by the ORD-03 / ORD-04 remediation (2026-11-30):
# - Both base images are digest-pinned. Digests verified 2026-11-30 against
#   Docker Hub and the registry API (docker-content-digest header); see
#   SBOM.md in the chain repo root for the pinned values and sources.
# - The build is locked (`--locked`): Cargo.lock in the tree is authoritative.
# - The runtime stage runs as the unprivileged `ord` user, mirroring
#   deploy/ord.service (User=ord, Group=ord).
#
# Run hardened, e.g.:
#   docker run --read-only \
#     --cap-drop=ALL --cap-add=NET_BIND_SERVICE \
#     --security-opt=no-new-privileges:true \
#     --tmpfs /tmp:rw,noexec,nosuid,nodev \
#     -v ord-data:/var/lib/ord \
#     -p 80:80 -p 443:443 <image> server --http --https
# Notes: the image binds 80/443, so NET_BIND_SERVICE is the one capability
# kept (systemd grants the same via AmbientCapabilities=CAP_NET_BIND_SERVICE
# in deploy/ord.service). The index/data directory must be a writable
# volume when the rootfs is read-only; --tmpfs /tmp covers temp files.
FROM rust:1.85.0-bookworm@sha256:0ff31c9ffa641a62e48d543fb00b4960955ea375f40776f40f585b89e654cc5e AS builder

WORKDIR /usr/src/ord

COPY . .

RUN cargo build --locked --bin ord --release

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e

# Unprivileged runtime user (ORD-04). The ord data/index directory is owned
# by this user; see the run example above for the volume mount.
RUN groupadd --system ord \
  && useradd --system --gid ord --home-dir /var/lib/ord --no-create-home ord \
  && mkdir -p /var/lib/ord \
  && chown ord:ord /var/lib/ord

COPY --from=builder /usr/src/ord/target/release/ord /usr/local/bin
# openssl is version-pinned (bookworm main, verified 2026-11-30:
# openssl 3.0.20-1~deb12u2). --no-install-recommends keeps the runtime
# image minimal; apt lists are removed after install.
RUN apt-get update && apt-get install -y --no-install-recommends openssl=3.0.20-1~deb12u2 && rm -rf /var/lib/apt/lists/*

ENV RUST_BACKTRACE=1
ENV RUST_LOG=info

WORKDIR /var/lib/ord
USER ord
