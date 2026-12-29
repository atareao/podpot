#!/usr/bin/env bash
# Comprobación de la línea base de publicación (fase 0).
#
# Falla si el escaparate público vuelve a ser falso o inseguro: licencia
# ausente o sin titular, manifiestos sin MIT, versiones desalineadas, ejemplo
# compose inseguro, directorio literal $HOME, README sin enlazar o ejemplo
# Quadlet degradado (sin OIDC, lista, hosts, secretos por archivo, keep-id o
# identidad propia, o con un secreto en claro).
set -uo pipefail

cd "$(dirname "$0")/.." || exit 1

failures=0
fail() {
    echo "❌ $1" >&2
    failures=$((failures + 1))
}

# Licencia: archivo, titular y año.
if [ ! -f LICENSE ]; then
    fail "falta el archivo LICENSE"
else
    grep -q '^MIT License$' LICENSE || fail "LICENSE no es el texto MIT"
    grep -q '^Copyright (c) 2026 Lorenzo Carbonell$' LICENSE \
        || fail "LICENSE no consta a nombre de Lorenzo Carbonell, 2026"
fi

# Versiones y licencia en los manifiestos.
cargo_version="$(grep -m1 '^version' backend/Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')"
grep -q '^license = "MIT"$' backend/Cargo.toml \
    || fail "backend/Cargo.toml no declara license MIT"

lock_version="$(awk '/^name = "podpot"$/{getline; gsub(/"/, "", $3); print $3; exit}' backend/Cargo.lock)"

frontend_version="$(grep -m1 '"version"' frontend/package.json | sed -E 's/.*"version": *"([^"]+)".*/\1/')"
grep -q '"license": "MIT"' frontend/package.json \
    || fail "frontend/package.json no declara license MIT"

vampus_version="$(grep -m1 '^current_version:' .vampus.yml | sed -E 's/^current_version: *//')"

for pair in "Cargo.lock:${lock_version}" "frontend:${frontend_version}" "vampus:${vampus_version}"; do
    name="${pair%%:*}"
    version="${pair#*:}"
    if [ "${version}" != "${cargo_version}" ]; then
        fail "versión desalineada: Cargo.toml dice ${cargo_version} y ${name} dice ${version}"
    fi
done

# Sin ejemplos inseguros ni artefactos rotos.
[ ! -e compose.yaml ] || fail "compose.yaml ha reaparecido: el ejemplo inseguro está retirado"
[ ! -e '$HOME' ] || fail "el directorio literal \$HOME ha reaparecido"

# README bilingüe enlazado y sin relleno de release.
if grep -q 'Trigger release workflow' README.md; then
    fail "README.md conserva líneas de relleno de release"
fi
grep -q 'README\.es\.md' README.md || fail "README.md no enlaza README.es.md"
if [ ! -f README.es.md ]; then
    fail "falta README.es.md"
elif ! grep -q '](README\.md)' README.es.md; then
    fail "README.es.md no enlaza README.md"
fi
grep -q '](LICENSE)' README.md || fail "README.md no enlaza LICENSE"

# Ejemplo Quadlet: única vía documentada, con la cerradura completa.
example="examples/podpot.container"
if [ ! -f "${example}" ]; then
    fail "falta el ejemplo Quadlet ${example}"
else
    for required in \
        '^Image=ghcr\.io/atareao/podpot:' \
        '^ContainerName=podpot$' \
        '^UserNS=keep-id$' \
        '^PublishPort=127\.0\.0\.1:8080:8080$' \
        '^Environment=BIND_ADDRESS=0\.0\.0\.0:8080$' \
        '^Environment=PODPOT_OIDC_ISSUER_URL=https://' \
        '^Environment=PODPOT_OIDC_CLIENT_ID=' \
        '^Environment=PODPOT_OIDC_CLIENT_SECRET_FILE=/run/secrets/' \
        '^Environment=PODPOT_OIDC_REDIRECT_URL=https://.*/api/v1/auth/callback$' \
        '^Environment=PODPOT_SECRET_FILE=/run/secrets/' \
        '^Environment=PODPOT_ALLOWED_HOSTS=' \
        '^Environment=PODPOT_SELF_UNIT=podpot\.service$' \
        '^Environment=PODPOT_SELF_QUADLET=podpot\.container$' \
        '^Secret=podpot-oidc-client-secret,' \
        '^Secret=podpot-session-secret,' \
        '^Restart=on-failure$' \
        '^WantedBy=default\.target$'; do
        grep -q "${required}" "${example}" \
            || fail "el ejemplo Quadlet ha perdido: ${required}"
    done
    # Lista permitida activa, por usuarios o por grupos.
    if ! grep -qE '^Environment=PODPOT_ALLOWED_(USERS|GROUPS)=.' "${example}"; then
        fail "el ejemplo Quadlet no declara lista permitida activa"
    fi
    # Ningún secreto en claro: las variables de secreto solo por archivo.
    if grep -qE '^Environment=(PODPOT_OIDC_CLIENT_SECRET|PODPOT_SECRET)=' "${example}"; then
        fail "el ejemplo Quadlet lleva un secreto en claro por entorno"
    fi
    # Nada de privilegiado, red del anfitrión ni HOME completo.
    if grep -qiE '^(PodmanArgs=.*--privileged|Network=host|Volume=%h:%h)' "${example}"; then
        fail "el ejemplo Quadlet gana privilegios, red del anfitrión o HOME completo"
    fi
fi

if [ "${failures}" -gt 0 ]; then
    echo "❌ Publicación no válida: ${failures} problema(s)." >&2
    exit 1
fi
echo "✅ Publicación válida: MIT, versión ${cargo_version} alineada, sin compose ni \$HOME literal, ejemplo Quadlet con cerradura completa."
