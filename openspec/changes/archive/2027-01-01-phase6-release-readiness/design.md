# Design

## Decisiones del plan aplicadas

La 5 —GHCR y versionado semántico con minor por
ruptura mientras la mayor sea 0, solo amd64, etiquetas
por versión y `latest`, workflow auditado sin tocarlo—,
la 6 —botón de versión sobre el cliente v2 sin
descargar, sin aviso automático y sin botón de
actualizar podpot—, la 7 —vuelta atrás por digest
fijado documentada, sin mecanismo dentro del panel— y
la 14 en lo que toca: comprobar versión no pide
reautenticación y se registra con resumen sin digest
completo.

## Botón de versión: qué se pregunta y a quién

La propia se resuelve contra la foto del modelo, como
todo lo demás: servicios protegidos de la instantánea.
Sin ninguna protegida, o con varias por conflicto de
identidad, no se adivina cuál es podpot: resultado no
comprobable dicho, sin llamar a ningún registro. Con
una sola, su imagen declarada manda.

Se pregunta al repositorio de esa imagen declarada, no
a un registro fijo en el código: si el despliegue usa
su propio espejo, la versión se comprueba contra su
espejo. Dos preguntas, ambas sin descargar capas y sin
credenciales nuevas —token anónimo del desafío Bearer,
como la comprobación de servicios—:

- El digest de `latest` en ese repositorio, con el
  manifiesto HEAD y caída a GET acotado de siempre.
- Las etiquetas del repositorio, para nombrar la
  última versión semántica si la hay. Listar etiquetas
  es capacidad nueva del cliente v2: GET paginado con
  tope de páginas, mismo token una vez, redirecciones
  solo a HTTPS salvo loopback sin autorización a otro
  host, plazo por petición y errores clasificados
  igual que el manifiesto.

Por qué `latest` y no la etiqueta declarada: quien
fija una versión en su Quadlet —lo que la guía manda
en producción— preguntando por su propia etiqueta
siempre se vería al día y nunca sabría que hay
versión nueva. La decisión 6 del plan decía la
etiqueta declarada, o `latest` si va fijada por
digest; se afina a `latest` siempre, dicho aquí, porque
el botón existe para saber si hay versión nueva. La
etiqueta declarada se enseña tal cual, y si va fijada
por digest se dice que la comparación es contra ese
digest.

El digest que corre sale de la capa Podman de la
propia; si Podman no lo da, del digest fijado en la
declarada si lo hay; si ninguno, desconocido dicho y
sin veredicto de al día o disponible: se enseña el
digest disponible y que no se pudo comparar. Igual es
al día; distinto es disponible. La última versión
semántica de las etiquetas se enseña si supera a la
del binario; si el digest difiere pero ninguna
etiqueta semántica supera a la actual, se dice digest
distinto sin versión nueva nombrada —puede ser una
reconstrucción de la misma versión—, sin inventar un
número. Si listar etiquetas falla pero el digest
responde, el veredicto por digest se mantiene y la
versión disponible queda sin nombrar, dicho en el
mensaje: el digest es la verdad, el número es ayuda.

Sin imagen declarada, referencia no cualificada, local
o inválida: no comprobable con el motivo y la salida,
sin llamar. Registro caído, límite de ritmo con su
`Retry-After`, no encontrado —hoy, sin release
publicada, es lo esperable contra GHCR y el mensaje lo
dice sin fingir— y credencial rechazada: clasificados
como en servicios, sin reintentar solo.

## Ruta, registro y panel

`POST /api/v1/auto-update/self-version` en mutaciones
—guarda CSRF y Origin de la casa—, cuerpo cerrado sin
campos: el cliente no elige destino, registro ni
etiqueta. Sin reautenticación y sin trabajo en segundo
plano: es una sola fuente con plazo acotado y contesta
con la vista; un trabajo para una pregunta sería
ceremonia. Nada se anota en el estado persistente ni
queda marca: sin pulsar no hay llamada, y al recargar
la página no hay resultado viejo enseñado como actual.

Registro de acciones con resumen: acción
`self-version-check`, objetivo la propia si se
resolvió y resultado `up_to_date`, `available` o
`not_checkable`, sin digest completo, sin URL y sin
credenciales. Etiqueta en llano en últimas acciones.

En la página de actualizaciones, sección propia
*Versión de podpot* antes de la comprobación de
servicios, distinguida en el título y en el texto:
versión actual enseñada sin pulsar —la trae la vista
solo tras pulsar; antes, el texto dice que no se
pregunta nada hasta pulsar—, botón *Comprobar versión
de podpot*, resultado con digests acortados enseñados
enteros en el título del elemento, y enlace al
procedimiento de la guía. Sin botón de actualizar
podpot.

Rutas y campos del cable en inglés como el resto;
sección y guía en español hasta el bilingüismo.

## Workflow de release auditado, sin tocarlo

Leído `.github/workflows/release.yml` entero. Lo que
ya está bien: dispara solo al empujar a `main`, la
guarda del commit `chore: release` evita el bucle,
comprueba la línea base de publicación antes de
bumpear, el bump sigue la regla cerrada —ruptura sube
minor mientras la mayor sea 0, `feat` minor, resto
patch; sin tag previo el rango es todo el historial y
la primera release sale minor, la siguiente a 0.3.1—,
vampus actualiza Cargo y frontend, el lock se refresca
solo en la entrada de podpot, el tag destino se
comprueba libre antes de etiquetar, changelog con
git-cliff, tag anotado, imagen a GHCR con versión y
`latest`, GitHub Release tras la imagen y resincronizado
de `development` que avisa sin tumbar la release.

Lo que la auditoría pide cambiar, listado para la
interfaz web con la sesión de Lorenzo porque la app no
tiene permiso de workflows; nada de esto entra en este
PR y el workflow no se da por probado hasta su primera
ejecución tras la puerta:

1. **El job de imagen construye el commit equivocado.**
   Su `actions/checkout@v4` sin `ref` descarga el commit
   que disparó el workflow, anterior al bump que
   `prepare` empuja a `main`: la imagen llevaría el
   binario con la versión vieja etiquetada como nueva, y
   el botón de versión compararía contra un digest que
   no casa con su número. Arreglo: descargar el tag que
   `prepare` ya expone como salida.
2. **La arquitectura no está fijada.** Solo amd64 es
   decisión cerrada y hoy lo cumple el runner por
   accidente: `platforms: linux/amd64` explícito en el
   paso de construcción, sin manifiesto
   multi-arquitectura.
3. **Permisos anchos para todos los jobs.** El bloque
   superior da `contents: write` y `packages: write` a
   los tres. Mínimos por job: `prepare` contenidos,
   `image` paquetes y lectura de contenidos, `release`
   contenidos. El PAT de administrador que usa
   `prepare` para empujar a `main` sigue haciendo falta
   con ruleset en repo personal; que sea de alcance
   mínimo y solo de este repo queda en su mano.
4. **Herramientas sin fijar.** Acciones por etiqueta
   mayor, `dtolnay/rust-toolchain@master`, vampus desde
   el HEAD de su repo y git-cliff en su última versión:
   una release debería construirse con lo mismo que se
   auditó. Fijar por SHA o versión exacta antes de la
   primera ejecución.
5. **`git add -A` en el commit de release** puede barrer
   cualquier archivo que un paso anterior deje en el
   árbol. Limitar a los archivos de versión, el lock y
   el changelog.
6. **Sin puerta de tests en el workflow.** Confía en el
   CI del PR que fusiona a `main`; un empuje directo a
   `main` publicaría sin tests. O protección de rama
   que exija CI verde, o un job de tests antes de
   `prepare`. Se lista; no se decide aquí.
7. **Sin firma ni atestación.** El plan no lo pide y no
   se inventa: la integridad de quien despliega es
   fijar versión o digest, y el digest lo enseña el
   botón. Atestación de procedencia queda como mejora
   posterior con sus permisos propios, nombrada en la
   guía sin venderla como hecha.

Qué nunca hará solo, dicho en la guía: no se dispara
desde `development`, no actualiza podpot en ninguna
máquina, no publica otra arquitectura y no salta la
puerta: fusionar a `main` es la decisión expresa que
lo dispara, tras la prueba y la aprobación.

## Huecos resueltos con criterio

- `latest` siempre, contra la letra de la decisión 6,
  por el motivo de arriba: fijar versión no debe
  cegar el botón.
- Etiquetas para nombrar la versión, con el digest
  como verdad si listar falla.
- Sin trabajo en segundo plano ni anotación en estado:
  una fuente, plazo acotado y ningún resultado viejo.
- La guía de publicación es nueva y la de despliegue
  resume y enlaza, en vez de engordar la puerta de
  instalación con la auditoría entera.
- El ejemplo no cambia de imagen: sigue `latest` con
  la nota de fijar, ahora diciendo que hasta la
  primera release no hay versión que fijar y que la
  imagen puede no existir aún en GHCR.
