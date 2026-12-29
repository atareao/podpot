#!/usr/bin/env bash
# Medición de ligereza de podpot (fase 0, PR 7). Ver docs/ligereza.md.
#
# Mide un contenedor YA desplegado, por nombre, con muestras repetidas de
# las estadísticas de Podman y el tamaño de su imagen. No imprime variables
# de entorno ni secretos: solo nombre, imagen, digest, tamaño y muestras.
#
# Uso: bash scripts/measure-lightness.sh [contenedor] [segundos]
#   contenedor  nombre del contenedor desplegado (defecto: podpot)
#   segundos    muestras por estado, una por segundo (defecto: 60)
#
# Corre el script una vez por estado (reposo, mirando, con logs) y anota
# las condiciones de cada corrida en docs/ligereza.md.
set -euo pipefail

container="${1:-podpot}"
seconds="${2:-60}"

case "${seconds}" in
    ''|*[!0-9]*)
        echo "❌ Los segundos deben ser un entero positivo: ${seconds}" >&2
        exit 1
        ;;
esac
if [ "${seconds}" -lt 1 ]; then
    echo "❌ Los segundos deben ser un entero positivo: ${seconds}" >&2
    exit 1
fi

if ! command -v podman >/dev/null 2>&1; then
    echo "❌ No hay podman en esta máquina: la medición se hace donde podpot está desplegado." >&2
    exit 1
fi

if ! podman container exists "${container}"; then
    echo "❌ No existe el contenedor ${container}: despliega podpot primero (examples/podpot.container)." >&2
    exit 1
fi

image="$(podman inspect --format '{{.ImageName}}' "${container}")"
digest="$(podman image inspect --format '{{.Digest}}' "${image}" 2>/dev/null || echo 'sin-digest')"
size="$(podman image inspect --format '{{.Size}}' "${image}" 2>/dev/null || echo 'sin-tamaño')"

echo "# Medición de ligereza de podpot"
echo "fecha: $(date -Is)"
echo "contenedor: ${container}"
echo "podman: $(podman --version)"
echo "imagen: ${image}"
echo "digest: ${digest}"
echo "tamaño_imagen_bytes: ${size}"
echo "muestras: ${seconds} (una por segundo)"
echo "# Anota a mano: commit, máquina, unidades listadas, navegador y logs abiertos o no."
echo "muestra,memoria,cpu_porcentaje"

# Una muestra por segundo. --no-stream da la foto instantánea; el formato
# deja solo memoria y CPU, sin tocar entorno ni secretos del contenedor.
for i in $(seq 1 "${seconds}"); do
    sample="$(podman stats --no-stream --format '{{.MemUsage}},{{.CPUPerc}}' "${container}")"
    echo "${i},${sample}"
    if [ "${i}" -lt "${seconds}" ]; then
        sleep 1
    fi
done
