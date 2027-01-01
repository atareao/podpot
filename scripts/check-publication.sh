#!/usr/bin/env bash
# Comprobación de la línea base de publicación (fases 0 a 5).
#
# Falla si el escaparate público vuelve a ser falso o inseguro: licencia
# ausente o sin titular, manifiestos sin MIT, versiones desalineadas, ejemplo
# compose inseguro, directorio literal $HOME, README sin enlazar, ejemplo
# Quadlet degradado (sin OIDC, lista, hosts, secretos por archivo, keep-id o
# identidad propia, o con un secreto en claro), o modelo anterior de vuelta
# como vigente (agrupación por prefijo prometida, guía de migración a
# etiquetas ausente o sin enlazar, módulos retirados reaparecidos) o
# editor inseguro de vuelta como vigente (formulario provisional o
# guarda canónica prometidos, guía del editor ausente o sin enlazar,
# plan de la fase 2 sin archivar) o acciones incompletas de vuelta
# como estado (webhook vendido como no hecho, guía del webhook
# ausente o sin enlazar, plan de la fase 3 sin archivar, vigilante
# interno de jobs reaparecido) o consumo, terminal o limpieza
# vendidos como no hechos, guías de la fase 4 ausentes o sin
# enlazar, plan de la fase 4 sin archivar, resto de la fase 5
# vendido como hecho o Ajustes sin guía, sin montajes mínimos
# o sin plan.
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
        '^Volume=%h/\.config/podpot:%h/\.config/podpot$' \
        '^Volume=%h/\.local/state/podpot:%h/\.local/state/podpot$' \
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

# Fase 1: el modelo nuevo es el estado y el anterior no vuelve como vigente.
# Se guardan frases concretas de estado, no la palabra suelta: la migración
# y la historia pueden nombrar el prefijo y groups.toml sin prometerlos.
if grep -qiE 'grouped by[[:space:]]*$' README.md && grep -q 'name prefix' README.md; then
    fail "README.md promete agrupación por prefijo como vigente"
fi
if grep -q 'agrupadas' README.es.md && grep -q 'por prefijo de nombre' README.es.md; then
    fail "README.es.md promete agrupación por prefijo como vigente"
fi
if [ ! -f docs/migracion-fase-1.md ]; then
    fail "falta la guía de migración de la fase 1"
else
    grep -q 'docs/migracion-fase-1\.md' README.md \
        || fail "README.md no enlaza la guía de migración de la fase 1"
    grep -q 'docs/migracion-fase-1\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de migración de la fase 1"
    grep -q 'Label=podpot\.stack=' docs/migracion-fase-1.md \
        || fail "la guía de migración no enseña el etiquetado manual"
fi
for retirado in \
    backend/src/api/units.rs \
    backend/src/api/stream.rs \
    backend/src/quadlet/groups.rs \
    backend/src/quadlet/stack.rs \
    frontend/src/lib/groupByStack.ts \
    frontend/src/lib/estadoDelStack.ts \
    frontend/src/api/units.ts \
    frontend/src/hooks/useUnidadesEnVivo.ts; do
    [ ! -e "${retirado}" ] || fail "ha reaparecido un módulo retirado en la fase 1: ${retirado}"
done


# Fase 2: el editor seguro es el estado y la vía tipada no vuelve como
# vigente. Frases concretas de estado, no la palabra suelta: la historia
# puede nombrar lo retirado sin prometerlo.
if grep -qiE 'typed form provisional|provisional typed form' README.md; then
    fail "README.md promete el formulario tipado provisional como vigente"
fi
if grep -qiE 'formulario tipado provisional|aviso provisional' README.es.md; then
    fail "README.es.md promete el formulario tipado provisional como vigente"
fi
if grep -q 'unmodelled_content' README.md README.es.md AGENTS.md; then
    fail "la guarda canónica unmodelled_content vuelve como estado en README o AGENTS"
fi
if [ ! -f docs/editor-seguro.md ]; then
    fail "falta la guía del editor seguro"
else
    grep -q 'docs/editor-seguro\.md' README.md \
        || fail "README.md no enlaza la guía del editor seguro"
    grep -q 'docs/editor-seguro\.md' README.es.md \
        || fail "README.es.md no enlaza la guía del editor seguro"
    grep -q 'Sin generador' docs/editor-seguro.md \
        || fail "la guía del editor no dice qué pasa sin generador"
fi
if [ -e plans/PLAN-034.md ]; then
    fail "plans/PLAN-034.md sigue sin archivar tras cerrar la fase 2"
fi
if [ ! -f plans/PLAN-034-ARCHIVED.md ]; then
    fail "falta plans/PLAN-034-ARCHIVED.md con la fase 2 cerrada"
else
    grep -q 'plans/PLAN-034-ARCHIVED\.md' README.md \
        || fail "README.md no enlaza el plan archivado de la fase 2"
    grep -q 'plans/PLAN-034-ARCHIVED\.md' README.es.md \
        || fail "README.es.md no enlaza el plan archivado de la fase 2"
fi

# Fase 3: las acciones completas y el webhook son el estado. Frases
# concretas de estado, no la palabra suelta: la historia puede nombrar
# lo retirado sin prometerlo.
if grep -qiE 'failure webhook \(phase 3' README.md; then
    fail "README.md vende el webhook como no hecho"
fi
if grep -qiE 'webhook de fallos \(fase 3' README.es.md; then
    fail "README.es.md vende el webhook como no hecho"
fi
if grep -q 'webhook en PR 7' AGENTS.md; then
    fail "AGENTS.md vende el webhook como pendiente del PR 7"
fi
if [ ! -f docs/webhook.md ]; then
    fail "falta la guía del webhook"
else
    grep -q 'docs/webhook\.md' README.md \
        || fail "README.md no enlaza la guía del webhook"
    grep -q 'docs/webhook\.md' README.es.md \
        || fail "README.es.md no enlaza la guía del webhook"
    grep -q 'PODPOT_WEBHOOK_URL' docs/webhook.md \
        || fail "la guía del webhook no nombra su variable"
fi
grep -q 'PODPOT_WEBHOOK_URL' examples/podpot.container \
    || fail "el ejemplo Quadlet no nombra el webhook comentado"
if [ -e plans/PLAN-035.md ]; then
    fail "plans/PLAN-035.md sigue sin archivar tras cerrar la fase 3"
fi
if [ ! -f plans/PLAN-035-ARCHIVED.md ]; then
    fail "falta plans/PLAN-035-ARCHIVED.md con la fase 3 cerrada"
else
    grep -q 'plans/PLAN-035-ARCHIVED\.md' README.md \
        || fail "README.md no enlaza el plan archivado de la fase 3"
    grep -q 'plans/PLAN-035-ARCHIVED\.md' README.es.md \
        || fail "README.es.md no enlaza el plan archivado de la fase 3"
fi
if grep -rq 'ProgresoDeTrabajos' backend/src; then
    fail "el vigilante interno de jobs ha reaparecido en backend/src"
fi

# Fase 4: consumo, terminal y limpieza protegida son el estado.
# Frases concretas de estado, no la palabra suelta: la historia
# puede nombrar la fase sin venderla como pendiente.
if grep -qiE 'usage \(phase 4|terminal \(phase 4|cleanup \(phase 4' README.md; then
    fail "README.md vende consumo, terminal o limpieza como no hechos"
fi
if grep -qiE 'consumo \(fase 4|terminal \(fase 4|limpieza \(fase 4' README.es.md; then
    fail "README.es.md vende consumo, terminal o limpieza como no hechos"
fi
if grep -qE 'fase 4 en curso' AGENTS.md; then
    fail "AGENTS.md vende la fase 4 como en curso o en local"
fi
if grep -qiE 'governed auto-update is in|settings page is in' README.md; then
    fail "README.md vende la fase 5 como hecha"
fi
if grep -qiE 'auto-update gobernado ya está|ajustes ya están|vuelta atrás automática ya está' README.es.md; then
    fail "README.es.md vende la fase 5 como hecha"
fi
for guia in consumo-colector terminal-backend limpieza-protegida; do
    if [ ! -f "docs/${guia}.md" ]; then
        fail "falta la guía de la fase 4 docs/${guia}.md"
    else
        grep -q "docs/${guia}\\.md" README.md \
            || fail "README.md no enlaza la guía docs/${guia}.md"
        grep -q "docs/${guia}\\.md" README.es.md \
            || fail "README.es.md no enlaza la guía docs/${guia}.md"
    fi
done
grep -q 'colector duerme' docs/consumo-colector.md \
    || fail "la guía de consumo no dice que muestrea solo si se mira"
grep -q 'terminal_no_shell' docs/terminal-backend.md \
    || fail "la guía de terminal no dice qué pasa sin shell"
grep -q 'estimado' docs/limpieza-protegida.md \
    || fail "la guía de limpieza no dice que el espacio es estimado"
if [ -e plans/PLAN-036.md ]; then
    fail "plans/PLAN-036.md sigue sin archivar tras cerrar la fase 4"
fi
if [ ! -f plans/PLAN-036-ARCHIVED.md ]; then
    fail "falta plans/PLAN-036-ARCHIVED.md con la fase 4 cerrada"
else
    grep -q 'plans/PLAN-036-ARCHIVED\.md' README.md \
        || fail "README.md no enlaza el plan archivado de la fase 4"
    grep -q 'plans/PLAN-036-ARCHIVED\.md' README.es.md \
        || fail "README.es.md no enlaza el plan archivado de la fase 4"
    grep -q 'Puerta de release' plans/PLAN-036-ARCHIVED.md \
        || fail "el plan archivado de la fase 4 no anota la puerta de release"
fi

# Fase 5 PR 1: Ajustes en HOME es el estado; el resto de la
# fase no se vende como hecho.
if [ ! -f docs/ajustes.md ]; then
    fail "falta la guía de Ajustes docs/ajustes.md"
else
    grep -q 'docs/ajustes\.md' README.md \
        || fail "README.md no enlaza la guía de Ajustes"
    grep -q 'docs/ajustes\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de Ajustes"
    grep -q 'solo lectura' docs/ajustes.md \
        || fail "la guía de Ajustes no dice el degradado sin montaje"
fi
if [ ! -f plans/PLAN-037.md ]; then
    fail "falta plans/PLAN-037.md con la fase 5 en curso"
else
    grep -q 'plans/PLAN-037\.md' README.md \
        || fail "README.md no enlaza el plan de la fase 5"
    grep -q 'plans/PLAN-037\.md' README.es.md \
        || fail "README.es.md no enlaza el plan de la fase 5"
fi
if grep -qiE 'settings \(phase 5|webhook URL moves to settings' README.md; then
    fail "README.md vende Ajustes como no hecho"
fi
if grep -qiE 'se muda a ajustes ahí' README.es.md; then
    fail "README.es.md vende la mudanza del webhook como pendiente"
fi

# Fase 5 PR 2: la política gobernada es el estado; la
# comprobación y la vuelta atrás no se venden como
# hechos.
if [ ! -f docs/politica-autoactualizacion.md ]; then
    fail "falta la guía de política docs/politica-autoactualizacion.md"
else
    grep -q 'docs/politica-autoactualizacion\.md' README.md \
        || fail "README.md no enlaza la guía de política"
    grep -q 'docs/politica-autoactualizacion\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de política"
    grep -q 'pendiente de aplicar' docs/politica-autoactualizacion.md \
        || fail "la guía de política no dice la marca pendiente"
    grep -q 'puerta de release' docs/politica-autoactualizacion.md \
        || fail "la guía de política no dice la puerta de release abierta"
fi
if grep -qiE 'shown, not governed|timer is not governed|checking is in' README.md; then
    fail "README.md vende la política como no gobernada o el resto como hecho"
fi
if grep -qiE 'se enseña, no se gobierna|aún no se gobierna|vuelta atrás automática ya está|comprobación ya está' README.es.md; then
    fail "README.es.md vende la política como no gobernada o el resto como hecho"
fi

# Fase 5 PR 3: el temporizador gobernado es el estado;
# la comprobación en seco, la periódica y la vuelta
# atrás no se venden como hechos.
if [ ! -f docs/temporizador-autoactualizacion.md ]; then
    fail "falta la guía del temporizador docs/temporizador-autoactualizacion.md"
else
    grep -q 'docs/temporizador-autoactualizacion\.md' README.md \
        || fail "README.md no enlaza la guía del temporizador"
    grep -q 'docs/temporizador-autoactualizacion\.md' README.es.md \
        || fail "README.es.md no enlaza la guía del temporizador"
    grep -q '50-podpot.conf' docs/temporizador-autoactualizacion.md \
        || fail "la guía del temporizador no dice el drop-in propio"
    grep -q 'puerta de release' docs/temporizador-autoactualizacion.md \
        || fail "la guía del temporizador no dice la puerta de release abierta"
fi
grep -q 'podman-auto-update.timer.d:%h/.config/systemd/user/podman-auto-update.timer.d' examples/podpot.container \
    || fail "el ejemplo no monta el directorio de drop-ins del temporizador"
if grep -qiE 'dry-run checking is in|periodic checking is in' README.md; then
    fail "README.md vende la comprobación como hecha"
fi
if grep -qiE 'comprobación en seco ya está|comprobación periódica ya está' README.es.md; then
    fail "README.es.md vende la comprobación como hecha"
fi

# Fase 5 PR 5: comprobación, actualizar desde la lista
# y periódica son el estado; la vuelta atrás automática
# no se vende como hecha.
if [ ! -f docs/comprobacion-actualizaciones.md ]; then
    fail "falta la guía de comprobación docs/comprobacion-actualizaciones.md"
else
    grep -q 'docs/comprobacion-actualizaciones\.md' README.md \
        || fail "README.md no enlaza la guía de comprobación"
    grep -q 'docs/comprobacion-actualizaciones\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de comprobación"
    grep -q 'sin descargar' docs/comprobacion-actualizaciones.md \
        || fail "la guía de comprobación no dice sin descargar"
    grep -q 'puerta de release' docs/comprobacion-actualizaciones.md \
        || fail "la guía de comprobación no dice la puerta de release abierta"
fi
if [ ! -f docs/actualizacion-global-periodica.md ]; then
    fail "falta la guía global docs/actualizacion-global-periodica.md"
else
    grep -q 'docs/actualizacion-global-periodica\.md' README.md \
        || fail "README.md no enlaza la guía global"
    grep -q 'docs/actualizacion-global-periodica\.md' README.es.md \
        || fail "README.es.md no enlaza la guía global"
    grep -q 'imagen anterior guardada' docs/actualizacion-global-periodica.md \
        || fail "la guía global no dice imagen anterior guardada"
    grep -q 'omitida por temporizador nativo' docs/actualizacion-global-periodica.md \
        || fail "la guía global no dice la coordinación con el nativo"
    grep -q 'puerta de release' docs/actualizacion-global-periodica.md \
        || fail "la guía global no dice la puerta de release abierta"
fi

# Fase 5 PR 6: la vuelta atrás manual es el estado; la
# automática es el PR 7.
if [ ! -f docs/vuelta-atras-manual.md ]; then
    fail "falta la guía de vuelta atrás docs/vuelta-atras-manual.md"
else
    grep -q 'docs/vuelta-atras-manual\.md' README.md \
        || fail "README.md no enlaza la guía de vuelta atrás"
    grep -q 'docs/vuelta-atras-manual\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de vuelta atrás"
    grep -q 'editar el Quadlet' docs/vuelta-atras-manual.md \
        || fail "la guía de vuelta atrás no dice sin editar el Quadlet"
    grep -q 'no obedece el bloqueo' docs/vuelta-atras-manual.md \
        || fail "la guía de vuelta atrás no dice el aviso del temporizador nativo"
    grep -q 'puerta de release' docs/vuelta-atras-manual.md \
        || fail "la guía de vuelta atrás no dice la puerta de release abierta"
fi

# Fase 5 PR 7: la vuelta atrás automática es el estado;
# el cierre de la fase no se vende como hecho.
if [ ! -f docs/vuelta-atras-automatica.md ]; then
    fail "falta la guía de vuelta automática docs/vuelta-atras-automatica.md"
else
    grep -q 'docs/vuelta-atras-automatica\.md' README.md \
        || fail "README.md no enlaza la guía de vuelta automática"
    grep -q 'docs/vuelta-atras-automatica\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de vuelta automática"
    grep -q 'coste cero' docs/vuelta-atras-automatica.md \
        || fail "la guía de vuelta automática no dice el coste cero fuera de ventana"
    grep -q 'puerta de release' docs/vuelta-atras-automatica.md \
        || fail "la guía de vuelta automática no dice la puerta de release abierta"
fi
if grep -qiE 'phase 5 is closed|fase 5 está cerrada' README.md README.es.md; then
    fail "README vende la fase 5 como cerrada"
fi

if [ "${failures}" -gt 0 ]; then
    echo "❌ Publicación no válida: ${failures} problema(s)." >&2
    exit 1
fi
echo "✅ Publicación válida: MIT, versión ${cargo_version} alineada, sin compose ni \$HOME literal, ejemplo Quadlet con cerradura completa, modelo de la fase 1, editor seguro de la fase 2, acciones completas con webhook de la fase 3, consumo, terminal y limpieza protegida de la fase 4, Ajustes en HOME, política gobernada, temporizador gobernado, comprobación sin descargar, actualización global, periódica, vuelta atrás manual y automática de la fase 5 como estado."
