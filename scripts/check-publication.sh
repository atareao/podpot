#!/usr/bin/env bash
# Comprobación de la línea base de publicación (fases 0 a 6).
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
# enlazar, plan de la fase 4 sin archivar, o actualizaciones
# gobernadas y Ajustes vendidos como no hechos, guías de la
# fase 5 ausentes o sin enlazar, plan de la fase 5 sin
# archivar, despliegue completo, generador gobernado,
# diagnóstico SELinux o identidad automática vendidos
# como pendientes, publicación preparada o botón de
# versión vendidos como pendientes, documentación bilingüe o cierre
# de la fase 6 vendidos como pendientes, o release o puerta
# vendidas como hechas o autorizadas.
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
        '^Volume=%h:%h$' \
        '^Volume=%t:%t$' \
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
    # Nada de privilegiado, red del anfitrión ni reetiquetado
    # SELinux por defecto; HOME completo es el despliegue.
    if grep -qiE '^(PodmanArgs=.*--privileged|Network=host)' "${example}"; then
        fail "el ejemplo Quadlet gana privilegios o red del anfitrión"
    fi
    if grep -qE '^Volume=.*:(Z|z)(,|$)' "${example}"; then
        fail "el ejemplo Quadlet reetiqueta SELinux por defecto"
    fi
    # Sin montajes mínimos de dentro de HOME: HOME entero
    # ya los trae y mantenerlos enseñaría otro despliegue.
    if grep -qE '^Volume=%h/\.(config/containers/systemd|config/podpot|local/state/podpot|config/systemd/user/podman-auto-update\.timer\.d):' "${example}"; then
        fail "el ejemplo Quadlet conserva un montaje mínimo de dentro de HOME"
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
    grep -q 'docs/editor-seguro\.en\.md' README.md \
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
    grep -q 'docs/webhook\.en\.md' README.md \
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
for guia in consumo-colector terminal-backend limpieza-protegida; do
    if [ ! -f "docs/${guia}.md" ]; then
        fail "falta la guía de la fase 4 docs/${guia}.md"
    else
        grep -q "docs/${guia}\.en\.md" README.md \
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

# Fase 5: Ajustes en HOME, política y temporizador
# gobernados, comprobación, actualización global y
# periódica y vuelta atrás manual y automática son el
# estado; la fase 6 y la release no se venden como hechas.
if [ ! -f docs/ajustes.md ]; then
    fail "falta la guía de Ajustes docs/ajustes.md"
else
    grep -q 'docs/ajustes\.en\.md' README.md \
        || fail "README.md no enlaza la guía de Ajustes"
    grep -q 'docs/ajustes\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de Ajustes"
    grep -q 'solo lectura' docs/ajustes.md \
        || fail "la guía de Ajustes no dice el degradado sin montaje"
fi
if [ -e plans/PLAN-037.md ]; then
    fail "plans/PLAN-037.md sigue sin archivar tras cerrar la fase 5"
fi
if [ ! -f plans/PLAN-037-ARCHIVED.md ]; then
    fail "falta plans/PLAN-037-ARCHIVED.md con la fase 5 cerrada"
else
    grep -q 'plans/PLAN-037-ARCHIVED\.md' README.md \
        || fail "README.md no enlaza el plan archivado de la fase 5"
    grep -q 'plans/PLAN-037-ARCHIVED\.md' README.es.md \
        || fail "README.es.md no enlaza el plan archivado de la fase 5"
    grep -q 'Puerta de release' plans/PLAN-037-ARCHIVED.md \
        || fail "el plan archivado de la fase 5 no anota la puerta de release"
fi
if grep -qiE 'settings \(phase 5|webhook URL moves to settings' README.md; then
    fail "README.md vende Ajustes como no hecho"
fi
if grep -qiE 'se muda a ajustes ahí' README.es.md; then
    fail "README.es.md vende la mudanza del webhook como pendiente"
fi

# Fase 5 PR 2: la política gobernada es el estado.
if [ ! -f docs/politica-autoactualizacion.md ]; then
    fail "falta la guía de política docs/politica-autoactualizacion.md"
else
    grep -q 'docs/politica-autoactualizacion\.en\.md' README.md \
        || fail "README.md no enlaza la guía de política"
    grep -q 'docs/politica-autoactualizacion\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de política"
    grep -q 'pendiente de aplicar' docs/politica-autoactualizacion.md \
        || fail "la guía de política no dice la marca pendiente"
    grep -q 'puerta de release' docs/politica-autoactualizacion.md \
        || fail "la guía de política no dice la puerta de release abierta"
fi
if grep -qiE 'shown, not governed|timer is not governed' README.md; then
    fail "README.md vende la política como no gobernada"
fi
if grep -qiE 'se enseña, no se gobierna|aún no se gobierna' README.es.md; then
    fail "README.es.md vende la política como no gobernada"
fi

# Fase 5 PR 3: el temporizador gobernado es el estado.
if [ ! -f docs/temporizador-autoactualizacion.md ]; then
    fail "falta la guía del temporizador docs/temporizador-autoactualizacion.md"
else
    grep -q 'docs/temporizador-autoactualizacion\.en\.md' README.md \
        || fail "README.md no enlaza la guía del temporizador"
    grep -q 'docs/temporizador-autoactualizacion\.md' README.es.md \
        || fail "README.es.md no enlaza la guía del temporizador"
    grep -q '50-podpot.conf' docs/temporizador-autoactualizacion.md \
        || fail "la guía del temporizador no dice el drop-in propio"
    grep -q 'puerta de release' docs/temporizador-autoactualizacion.md \
        || fail "la guía del temporizador no dice la puerta de release abierta"
fi
# El directorio de drop-ins vive dentro de HOME: sin
# montaje propio desde el despliegue completo.

# Fase 5 PR 5: comprobación, actualizar desde la lista
# y periódica son el estado.
if [ ! -f docs/comprobacion-actualizaciones.md ]; then
    fail "falta la guía de comprobación docs/comprobacion-actualizaciones.md"
else
    grep -q 'docs/comprobacion-actualizaciones\.en\.md' README.md \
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
    grep -q 'docs/actualizacion-global-periodica\.en\.md' README.md \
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

# Fase 5 PR 6: la vuelta atrás manual es el estado.
if [ ! -f docs/vuelta-atras-manual.md ]; then
    fail "falta la guía de vuelta atrás docs/vuelta-atras-manual.md"
else
    grep -q 'docs/vuelta-atras-manual\.en\.md' README.md \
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

# Fase 5 PR 7 y cierre: la vuelta atrás automática es
# el estado y la fase está cerrada al fusionar el
# cierre; la release no se vende como hecha ni
# autorizada.
if [ ! -f docs/vuelta-atras-automatica.md ]; then
    fail "falta la guía de vuelta automática docs/vuelta-atras-automatica.md"
else
    grep -q 'docs/vuelta-atras-automatica\.en\.md' README.md \
        || fail "README.md no enlaza la guía de vuelta automática"
    grep -q 'docs/vuelta-atras-automatica\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de vuelta automática"
    grep -q 'coste cero' docs/vuelta-atras-automatica.md \
        || fail "la guía de vuelta automática no dice el coste cero fuera de ventana"
    grep -q 'puerta de release' docs/vuelta-atras-automatica.md \
        || fail "la guía de vuelta automática no dice la puerta de release abierta"
fi
if grep -qiE 'phase 5 is under way|phase 5 closing|rest of phase 5|settings \(phase 5|governed auto-update \(phase 5|rollback \(phase 5' README.md; then
    fail "README.md vende la fase 5 como no hecha o en curso"
fi
if grep -qiE 'fase 5 está en curso|el cierre de la fase 5|ajustes \(fase 5|vuelta atrás \(fase 5' README.es.md; then
    fail "README.es.md vende la fase 5 como no hecha o en curso"
fi
if grep -qE 'fase 5 en curso|cierre pendiente' AGENTS.md; then
    fail "AGENTS.md vende la fase 5 como en curso o con el cierre pendiente"
fi
# Fase 6 PR 1: el despliegue completo es el estado y su
# guía es la puerta; venderlo como pendiente es el fallo.
if [ ! -f docs/despliegue.md ]; then
    fail "falta la guía de despliegue docs/despliegue.md"
else
    grep -q 'docs/despliegue\.en\.md' README.md \
        || fail "README.md no enlaza la guía de despliegue"
    grep -q 'docs/despliegue\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de despliegue"
    grep -q 'SELinux' docs/despliegue.md \
        || fail "la guía de despliegue no trata SELinux"
    grep -q 'fuera de HOME' docs/despliegue.md \
        || fail "la guía de despliegue no dice la referencia fuera de HOME"
    grep -q 'puerta de release' docs/despliegue.md \
        || fail "la guía de despliegue no dice la puerta de release abierta"
fi
if grep -qiE 'full specified deployment.*phase 6|whole HOME mounted.*not yet' README.md; then
    fail "README.md vende el despliegue completo como pendiente"
fi
if grep -qiE 'despliegue especificado completo.*fase 6|HOME completo sigue siendo' README.es.md docs/ajustes.md; then
    fail "el escaparate vende el despliegue completo como pendiente"
fi

# Fase 6 PR 2: generador gobernado, SELinux fino e
# identidad automática son el estado; venderlos como
# pendientes o recomendar desactivar SELinux es el fallo.
grep -q 'zona de despliegue' docs/despliegue.md \
    || fail "la guía de despliegue no enseña la zona de despliegue"
grep -qi 'identidad propia' docs/despliegue.md \
    || fail "la guía de despliegue no trata la identidad propia automática"
grep -q '/sys/fs/selinux/enforce' docs/despliegue.md \
    || fail "la guía de despliegue no dice cómo se lee el modo SELinux"
if grep -qiE 'governed generator.*next PR|automatic self identity \(phase 6, next' README.md; then
    fail "README.md vende el generador gobernado o la identidad automática como pendientes"
fi
if grep -qiE 'generador gobernado.*PR siguiente|identidad propia automática \(fase 6, PR siguiente\)|diagnóstico fino por distribución llega|reconocerla sin' README.es.md docs/despliegue.md docs/editor-seguro.md; then
    fail "el escaparate vende el generador gobernado, el diagnóstico SELinux o la identidad automática como pendientes"
fi
if grep -qiE 'desactiva SELinux y|setenforce 0|SELINUX=disabled' docs/despliegue.md examples/podpot.container; then
    fail "la guía o el ejemplo recomiendan desactivar SELinux"
fi


# Fase 6 PR 3: la publicación preparada y el botón de
# versión son el estado; venderlos como pendientes o la
# release como hecha o autorizada es el fallo.
if [ ! -f docs/publicacion.md ]; then
    fail "falta la guía de publicación docs/publicacion.md"
else
    grep -q 'docs/publicacion\.en\.md' README.md \
        || fail "README.md no enlaza la guía de publicación"
    grep -q 'docs/publicacion\.md' README.es.md \
        || fail "README.es.md no enlaza la guía de publicación"
    grep -q 'ghcr.io/atareao/podpot' docs/publicacion.md \
        || fail "la guía de publicación no nombra el registro GHCR"
    grep -qi 'solo amd64' docs/publicacion.md \
        || fail "la guía de publicación no dice solo amd64"
    grep -q 'minor por ruptura' docs/publicacion.md \
        || fail "la guía de publicación no dice el versionado"
    grep -q 'puerta de release sigue abierta' docs/publicacion.md \
        || fail "la guía de publicación no dice la puerta abierta"
    grep -q 'construye el commit equivocado' docs/publicacion.md \
        || fail "la guía de publicación no audita el job de imagen del workflow"
    grep -q 'Comprobar versión de podpot' docs/publicacion.md \
        || fail "la guía de publicación no dice el botón de versión"
fi
if grep -qiE 'prepared publishing.*phase 6|version button \(phase 6\)|publishing is prepared and the release is published' README.md; then
    fail "README.md vende la publicación preparada como pendiente o la release como hecha"
fi
if grep -qiE 'publicación preparada con botón de versión \(fase 6\)|la release ya está publicada|release publicada en GHCR' README.es.md docs/publicacion.md; then
    fail "el escaparate vende la publicación preparada como pendiente o la release como hecha"
fi

# Fase 6 PR 6 y cierre: panel entero y guías vivas
# bilingües y la fase cerrada son el estado; venderlos
# como pendientes o la release o la puerta como hechas
# es el fallo. Paridad de
# guías vivas guardada: gemela, enlace mutuo y mismo
# número de secciones; históricos con nota de archivo.
grep -qi 'the whole panel is bilingual' README.md \
    || fail "README.md no dice el panel entero bilingüe como estado"
grep -qi 'el panel entero ya es bilingüe' README.es.md \
    || fail "README.es.md no dice el panel entero bilingüe como estado"
grep -qi 'living guides are bilingual' README.md \
    || fail "README.md no dice las guías vivas bilingües como estado"
grep -qi 'las guías vivas también son' README.es.md \
    || fail "README.es.md no dice las guías vivas bilingües como estado"
grep -qi 'idioma del panel' docs/ajustes.md \
    || fail "la guía de ajustes no trata el idioma"
if grep -qiE 'whole panel bilingual.*next PR|stay in Spanish until|bilingual guides \(phase 6\)|guides are not bilingual|phase 6 is under way|only its closeout left|not yet: a closed phase 6|release is authorized|release gate (is )?(passed|crossed|open no longer)' README.md; then
    fail "README.md vende el bilingüismo o el cierre como pendientes o la release o la puerta como hechas"
fi
if grep -qiE 'siguen en español hasta el PR|panel entero bilingüe.*PR siguiente|las guías bilingües \(fase 6\)|guías todavía no son bilingües|fase 6 está en curso|solo el cierre pendiente|todavía no es: una fase 6 cerrada|release está autorizada|puerta de release (está )?(pasada|cruzada)' README.es.md docs/ajustes.md; then
    fail "el escaparate vende el bilingüismo o el cierre como pendientes o la release o la puerta como hechas"
fi
if grep -qE 'fase 6 en curso|cierre PR 7|docs/bilingual-guides' AGENTS.md; then
    fail "AGENTS.md vende la fase 6 como en curso o con el cierre pendiente"
fi
grep -qi 'phases 0' README.md && grep -qi 'are closed in' README.md \
    || fail "README.md no dice las fases cerradas como estado"
grep -qi 'están cerradas en' README.es.md \
    || fail "README.es.md no dice las fases cerradas como estado"
if [ -e plans/PLAN-038.md ]; then
    fail "plans/PLAN-038.md sigue sin archivar tras cerrar la fase 6"
fi
if [ ! -f plans/PLAN-038-ARCHIVED.md ]; then
    fail "falta plans/PLAN-038-ARCHIVED.md con la fase 6 cerrada"
else
    grep -q 'plans/PLAN-038-ARCHIVED\.md' README.md \
        || fail "README.md no enlaza el plan archivado de la fase 6"
    grep -q 'plans/PLAN-038-ARCHIVED\.md' README.es.md \
        || fail "README.es.md no enlaza el plan archivado de la fase 6"
    grep -q 'Puerta de release: abierta' plans/PLAN-038-ARCHIVED.md \
        || fail "el plan archivado de la fase 6 no anota la puerta de release abierta"
fi
guias_vivas="despliegue publicacion editor-seguro ajustes logs-journald limpieza-protegida ligereza webhook trabajos-de-accion down-con-lista-exacta build-separado update-manual ultimas-acciones consumo-colector terminal-backend politica-autoactualizacion temporizador-autoactualizacion comprobacion-actualizaciones actualizacion-global-periodica vuelta-atras-manual vuelta-atras-automatica"
for guia in ${guias_vivas}; do
    if [ ! -f "docs/${guia}.md" ] || [ ! -f "docs/${guia}.en.md" ]; then
        fail "guía viva sin gemela: docs/${guia}.md / docs/${guia}.en.md"
        continue
    fi
    grep -q "](${guia}\.en\.md)" "docs/${guia}.md" \
        || fail "docs/${guia}.md no enlaza su gemela inglesa"
    grep -q "](${guia}\.md)" "docs/${guia}.en.md" \
        || fail "docs/${guia}.en.md no enlaza su gemela española"
    grep -q "docs/${guia}\.en\.md" README.md \
        || fail "README.md no enlaza la guía viva docs/${guia}.en.md"
    grep -q "docs/${guia}\.md" README.es.md \
        || fail "README.es.md no enlaza la guía viva docs/${guia}.md"
    secciones_es="$(grep -cE '^#{2,} ' "docs/${guia}.md")"
    secciones_en="$(grep -cE '^#{2,} ' "docs/${guia}.en.md")"
    if [ "${secciones_es}" != "${secciones_en}" ]; then
        fail "paridad de secciones descasada en ${guia}: ${secciones_es} es / ${secciones_en} en"
    fi
done
for doc in docs/*.md; do
    case "${doc}" in
        *.en.md) continue ;;
    esac
    base="$(basename "${doc}" .md)"
    case " ${guias_vivas} " in
        *" ${base} "*) continue ;;
    esac
    grep -q 'Nota de archivo' "${doc}" \
        || fail "${doc} es histórico o interno sin nota de archivo"
done

if [ "${failures}" -gt 0 ]; then
    echo "❌ Publicación no válida: ${failures} problema(s)." >&2
    exit 1
fi
echo "✅ Publicación válida: MIT, versión ${cargo_version} alineada, sin compose ni \$HOME literal, ejemplo Quadlet de despliegue completo con cerradura completa, modelo de la fase 1, editor seguro de la fase 2, acciones completas con webhook de la fase 3, consumo, terminal y limpieza protegida de la fase 4, actualizaciones gobernadas con Ajustes de la fase 5 y despliegue completo con generador gobernado, diagnóstico SELinux, identidad automática y publicación preparada con botón de versión y panel entero bilingüe de la fase 6 como estado, con guías vivas bilingües de paridad guardada e históricos con nota de archivo, con la fase 6 cerrada y sin vender la release ni la puerta como pasadas."
