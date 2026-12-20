# Vuuut in a container. SQLite needs no Docker; this is for people who run
# everything in containers anyway.
#
#   docker build -t vuuut .
#   docker run -d -p 1971:1971 -v vuuut:/var/lib/vuuut \
#     -e VUUUT_URL=http://localhost:1971 vuuut
#
# Everything the site writes (database, uploads, themes) is in the volume at
# /var/lib/vuuut/content. Settings come from VUUUT_* environment variables
# (`__` nests: VUUUT_DATABASE__CLIENT=mysql) or a config.production.json
# mounted at /var/lib/vuuut/. The free Wayletter theme is written into an
# empty volume on first start.
#
# The release workflow builds the published image from Dockerfile.release,
# which copies the already-built release binaries instead of compiling.

FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends nasm && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN cargo build --release -p vuuut && strip target/release/vuuut

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home-dir /var/lib/vuuut --create-home --shell /usr/sbin/nologin vuuut
COPY --from=build /src/target/release/vuuut /usr/local/bin/vuuut
USER vuuut
WORKDIR /var/lib/vuuut
ENV VUUUT_ENV=production \
    VUUUT_SERVER__HOST=0.0.0.0 \
    VUUUT_SERVER__PORT=1971
VOLUME ["/var/lib/vuuut/content"]
EXPOSE 1971
CMD ["vuuut"]
