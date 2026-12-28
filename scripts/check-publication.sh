#!/usr/bin/env bash
# Comprobación de la línea base de publicación (fase 0, PR 1).
#
# Falla si el escaparate público vuelve a ser falso o inseguro: licencia
# ausente o sin titular, manifiestos sin MIT, versiones desalineadas, ejemplo
# compose inseguro, directorio literal $HOME o README sin enlazar.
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

if [ "${failures}" -gt 0 ]; then
    echo "❌ Publicación no válida: ${failures} problema(s)." >&2
    exit 1
fi
echo "✅ Publicación válida: MIT, versión ${cargo_version} alineada, sin compose ni \$HOME literal."
