FROM debian:trixie-slim AS blood
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates clang-19 curl git libc6-dev lld-19 && rm -rf /var/lib/apt/lists/*
ENV BLOOD_VERSION=0.0.21 BLOOD_SHA256=d04da5052614a835d88a8b8f8e6a49d1a0351bdb8d20b0428f71d397247ab53c
RUN curl -fsSL "https://github.com/anomalyco/blood/releases/download/v$BLOOD_VERSION/blood-$BLOOD_VERSION-linux-x86_64.tar.gz" -o /tmp/blood.tar.gz \
    && echo "$BLOOD_SHA256  /tmp/blood.tar.gz" | sha256sum -c - \
    && mkdir -p /opt/blood && tar -xzf /tmp/blood.tar.gz -C /opt/blood && rm /tmp/blood.tar.gz
ARG CPU=
ENV PATH="/opt/blood:$PATH" BLOOD_CC=clang-19 BLOOD_JOBS=4
WORKDIR /app
COPY workspace.blood package.lock* ./
COPY core core
COPY engine engine
COPY cli cli
COPY skills skills
COPY vendor/psychoscript vendor/psychoscript
RUN blood pkg fetch && blood check
RUN if [ -n "$CPU" ]; then export BLOOD_CPU="$CPU"; fi; mkdir -p /out && blood build pour.cli.main --opt 3 -o /out/pour

FROM node:22-bookworm-slim AS clerk
WORKDIR /app/engine/clerk
COPY engine/clerk/ ./
RUN npm ci --omit=dev --ignore-scripts --no-fund --no-audit

FROM debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl libsqlite3-0 nodejs \
    && rm -rf /var/lib/apt/lists/* && useradd --uid 10001 --create-home pour && install -d -o pour -g pour /data
WORKDIR /app
COPY --from=blood /out/pour /usr/local/bin/pour
COPY --from=clerk /app/engine/clerk engine/clerk
COPY engine/capture.mjs engine/
COPY examples/showcase examples/showcase
COPY site site
COPY web web
COPY recipes recipes
COPY skills skills
COPY deploy/install.sh deploy/entrypoint.sh deploy/server.mjs deploy/seed.mjs deploy/
USER pour
RUN ldd /usr/local/bin/pour && pour skill >/dev/null && node --check deploy/server.mjs && node --check deploy/seed.mjs
ENV PORT=8791
EXPOSE 8791
ENTRYPOINT ["/app/deploy/entrypoint.sh"]
