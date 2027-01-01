# Design

## Decisiones del plan aplicadas

Las decisiones 2, 3, 9, 10 y 16 del plan de fase 5: estado persistente separado con degradado dicho si falta el montaje, cliente directo de registro v2 sin descargar capas, comparación local sin ejecutar nada y comprobación manual sin reautenticación registrada con resumen.

## Motor y fuentes

El motor resuelve cada servicio contra la instantánea y el inventario de una sola lectura, como Update: referencia a `.image` o `.build` es esa fuente; el resto, registro o local según la imagen declarada, deduplicado por forma canónica. Una fuente compartida se comprueba una vez y su resultado se atribuye a cada servicio. Concurrencia máxima de cuatro fuentes y serialización por registro con semáforo por host; plazo por fuente de 20 segundos. Sin reintentos: un `Retry-After` se respeta no reintentando y se enseña como límite de ritmo con su espera si viene.

La comprobación es trabajo `update-check` con clave de exclusión global propia: puede tardar con muchos registros y el canal de trabajos ya sabe contarlo; la en seco es el mismo trabajo acotado a servicios con política efectiva `registry` o `local`, sin duplicar motor. Elementos del trabajo: un servicio por elemento con su resultado en llano. La lista detallada vive en el estado y se lee por `GET /api/v1/auto-update/check`.

## Cliente de registro

Referencia parseada a registro, repositorio y etiqueta o digest. Nombre corto sin cualificar: no comprobable dicho, porque Podman lo resolvería con su configuración de registros no cualificados que podpot no lee; la salida es cualificar la imagen. Fijada por digest: al día por construcción si la imagen local casa con ese digest, y no comprobable si no hay imagen local que lo confirme; nunca disponible. Local —`localhost/` sin puerto o identificador—: comparación local.

Petición `HEAD /v2/<repo>/manifests/<etiqueta>` con `Accept` de índice OCI, lista Docker, manifiesto OCI y manifiesto Docker; si el registro contesta 405 o 501 a HEAD, caída a GET con cuerpo acotado a 4 MiB. Digest de `Docker-Content-Digest` si viene y casa con el formato; si falta en GET, SHA-256 del cuerpo. Redirecciones a mano, máximo cinco: solo HTTPS salvo registro en loopback, y sin cabecera de autorización a otro host. Esquema: HTTPS siempre salvo registro en loopback, donde HTTP vale como en Podman con registro inseguro local.

401 con `WWW-Authenticate: Bearer` dispara el flujo de token: `realm`, `service` y `scope` del desafío, GET al realm con credencial básica si la hay, token de `token` o `access_token`, un solo reintento con Bearer. Credencial: `AuthFile=` declarado del servicio —o del `.image` que lo alimenta— si la ruta resuelta es alcanzable; si no, el archivo de autenticación del usuario si está montado en las rutas conocidas de Podman y Docker bajo HOME y `XDG_RUNTIME_DIR`. Formato `auths` con `auth` base64 o usuario y contraseña. Credencial declarada no alcanzable: no comprobable con el montaje exacto o la salida `.image`, como en Update, sin fingir anónimo. Nunca en registro, errores ni estado: los errores nombran registro y repositorio, no la credencial ni la URL con token.

Comparación: el digest remoto casa contra los digests de repositorio locales del mismo repositorio —la imagen resuelta y la del contenedor—. Si casa con la del contenedor o, parado, con la resuelta: al día. Si la imagen local existe con digest de ese repositorio distinto: disponible. Si no hay digest local comparable de ese repositorio —imagen sin descargar, solo digest de plataforma o inventario degradado—: no comprobable dicho, nunca disponible inventado. Excepción honesta: parado sin imagen local pero con digest remoto conocido es disponible sin descargar, porque descargar es justo lo que falta; se dice así. En marcha sin digest local comparable no se inventa.

Errores clasificados: límite de ritmo 429 con `Retry-After`, credencial rechazada 401/403 tras token, no encontrado 404, registro caído o plazo, respuesta no utilizable. Cada uno con motivo y salida en llano por servicio.

## Comparación local

`local`: imagen resuelta de la referencia contra la del contenedor; difieren, disponible local; iguales, al día; parado con resuelta, al día sin aplicar nada; sin resuelta, no comprobable dicho. `.build`: igual contra su imagen resultante; sin imagen resultante local nueva que difiera, no comprobable sin construir si el contenedor no casa o no hay resultante, y al día si casa. `.image`: primero lo local —descargada y sin aplicar si la resuelta difiere de la del contenedor— y además su referencia de registro por la vía v2: si el registro tiene digest nuevo sobre la resuelta, disponible en el registro sin descargar; el resultado distingue las dos. Su `AuthFile=` manda como credencial.

Servicio parado se comprueba igual contra su imagen declarada; la marca no levanta nada. Propia incluida en la lista como un servicio más: comprobar no corta nada.

## Estado y marca

`update-state.toml` gana `last_check` —hora, origen manual o en seco, resumen por conteos y si se pudo anotar— y tabla `services` por archivo con imagen declarada, estado, motivo, código, digest remoto o identificador resuelto, imagen del contenedor y hora. Guardado con la disciplina existente, conservando claves desconocidas y lo que PR posteriores anoten. Sin montaje o conflicto: la comprobación funciona y dice que no pudo anotar; la marca en tarjeta sale del estado anotado, así que sin anotar no hay marca fingida.

La marca se deriva al componer la instantánea del panel: resultado disponible vigente solo si la imagen declarada sigue siendo la comprobada y ni la imagen del contenedor ni la resuelta cambiaron desde la comprobación; si cambió cualquiera, la marca caduca sin enseñar disponible viejo. Al comprobar al día, el resultado nuevo sustituye y la marca desaparece. Tarjeta con servicios disponibles lleva la marca agregada con conteo.

## API y página

`GET /api/v1/auto-update/check` tras el gate: última comprobación, resultados por servicio con tarjeta, estado, motivo y salida, y degradado de estado si no se pudo anotar. `POST /api/v1/auto-update/check` y `POST /api/v1/auto-update/timer/dry-run` en mutaciones tras CSRF, sin reautenticación, cuerpos cerrados, 202 con el trabajo. La vista del temporizador deja de decir la en seco pendiente: dice que se resuelve aquí.

La página gana sección de comprobación: botón comprobar, botón en seco junto al temporizador, última comprobación con resumen, lista agrupada disponible, al día y no comprobable con motivo y salida, y resultado del trabajo seguido por el canal. Sin botón de actualizar: es PR 5 y se dice. Marca *Actualización disponible* en tarjeta y fila de servicio.

## Huecos resueltos con criterio

- Rutas y campos en inglés; página y guía en español.
- Nombre corto no comprobable en vez de asumir Docker Hub: la configuración de registros no cualificados de Podman no se lee y asumirla inventaría digest.
- Plazo por fuente de 20 segundos y concurrencia de cuatro, como el colector.
- La en seco comprueba políticas efectivas; declarada pendiente de aplicar no entra, porque el temporizador aplica la etiqueta, y se dice en la página.
- Sin caja nueva para SHA-256: `sha2` ya estaba en el árbol como transitiva y pasa a dependencia directa, igual que `base64` desde pruebas; el lock solo mueve la lista de podpot. Dicho en la guía y en `Cargo.toml`.
