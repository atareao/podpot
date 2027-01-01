# syntax=docker/dockerfile:1
# ═══════════════════════════════════════════════════════════════════════════
# podpot — imagen de producción multi-stage
#
#   etapa 1 (ui-builder):    compila el panel de `frontend/` (pnpm)  → frontend/dist
#   etapa 2 (rust-builder):  compila el binario de release           → backend/target/release/podpot
#   etapa 3 (runtime):       solo binario + panel, usuario no-root, sin toolchain
#
# Reglas del spike (AGENTS.md §Spike validado): la imagen corre como usuario
# no-root cuyo uid coincide con el del host (por defecto 1000) y NO instala
# nada en runtime; TODAS las dependencias se hornean aquí.
#
# El HEALTHCHECK solo sobrevive si se construye en formato Docker:
#   podman build --format docker -t localhost/podpot:dev .
# (el formato OCI de buildah lo descarta en silencio, igual que en kesto).
# ═══════════════════════════════════════════════════════════════════════════

# ── Etapa 1: panel (React + Antd) ──────────────────────────────────────────
FROM node:24-bookworm-slim AS ui-builder

WORKDIR /app/frontend

# pnpm 12 por corepack. Los manifiestos primero, para cachear la instalación.
COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./
RUN corepack enable && corepack prepare pnpm@12 --activate

# Instalación reproducible: el lockfile manda.
RUN pnpm install --frozen-lockfile

# El resto del panel, y el build de producción (`tsc -b && vite build`).
COPY frontend/ ./
RUN pnpm run build

# ── Etapa 2: binario de release de Rust ────────────────────────────────────
FROM rust:1.97-bookworm AS rust-builder

WORKDIR /app

# Caché de dependencias: se compilan las dependencias contra un `main.rs`/`lib.rs`
# vacíos, de modo que esta capa se reutiliza mientras Cargo.toml/Cargo.lock no
# cambien. El crate tiene lib + bin, así que se estuban los dos.
COPY backend/Cargo.toml backend/Cargo.lock ./backend/
RUN mkdir -p backend/src \
    && echo '' > backend/src/lib.rs \
    && echo 'fn main() {}' > backend/src/main.rs \
    && cargo build --release --locked --manifest-path backend/Cargo.toml \
    && rm -rf backend/src

COPY backend/src/ ./backend/src/
# `touch` de TODO el árbol: los ficheros copiados heredan el mtime del host, que
# puede ser anterior al artefacto del stub; sin refrescarlo, cargo daría la capa
# de caché por buena y no recompilaría la librería de verdad.
RUN find backend/src -type f -exec touch {} + \
    && cargo build --release --locked --manifest-path backend/Cargo.toml

# ── Etapa 3: runtime mínimo ────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

# Solo lo que hace falta: el HEALTHCHECK (curl + CA raíz) y el lector
# de journald. `journalctl` vive en el paquete `systemd` de Debian
# —no hay paquete suelto— y con su librería privada instalada suma
# unos 15 MB en bookworm amd64 (systemd 9,7 MB + libsystemd-shared
# 5,4 MB, medido en packages.debian.org): es el precio dicho de leer
# el journal sin montar el binario del anfitrión ni enlazar
# libsystemd. Se instala en BUILD, NUNCA en runtime: es la regla
# «imagen autocontenida» del spec.
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl ca-certificates systemd \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# El panel lo sirve el propio backend (una sola imagen autocontenida).
COPY --from=ui-builder /app/frontend/dist /app/static
COPY --from=rust-builder /app/backend/target/release/podpot /app/podpot

# uid/gid que coincide con el del host (spike: 1000). Con `--userns=keep-id` el
# proceso corre con el uid del host; si el tuyo no es 1000, reconstrúyela con
# `--build-arg PODPOT_UID=$(id -u) --build-arg PODPOT_GID=$(id -g)`.
ARG PODPOT_UID=1000
ARG PODPOT_GID=1000

# Usuario no-root. Sin base de datos ni directorio de datos: el estado sale de
# archivos, systemd y Podman, y el registro va al journal.
RUN groupadd --gid "${PODPOT_GID}" podpot \
    && useradd --uid "${PODPOT_UID}" --gid "${PODPOT_GID}" --no-create-home --home-dir /app podpot \
    && chown -R "${PODPOT_UID}:${PODPOT_GID}" /app

USER ${PODPOT_UID}:${PODPOT_GID}

# El panel se sirve desde aquí dentro del backend. El bind por defecto es
# loopback; en el despliegue Quadlet (examples/podpot.container, única vía
# documentada) se sobreescribe a 0.0.0.0 dentro del contenedor, y por eso
# exige OIDC completo con lista permitida y secretos por archivo aunque el
# puerto se publique solo en loopback. Sin compose ni SQLite; el ejemplo
# monta HOME completo en escritura en la misma ruta dentro y fuera, con
# journal, generador del anfitrión y zona horaria comentados.
ENV PODPOT_STATIC_DIR=/app/static

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=3s --start-period=10s \
    CMD curl -fsS http://127.0.0.1:8080/api/v1/health || exit 1

CMD ["/app/podpot"]
