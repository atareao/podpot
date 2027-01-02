# Comprobación de actualizaciones sin descargar

[English](comprobacion-actualizaciones.en.md)

Estado: hecho en el PR 4 de la fase 5, con actualizar
desde la lista y la comprobación periódica en el PR 5
—ver `docs/actualizacion-global-periodica.md`—; la
vuelta atrás manual en el PR 6 —ver
`docs/vuelta-atras-manual.md`— y la automática en el
PR 7, con la fase 5 cerrada en `development` al
fusionar su cierre. La puerta de release sigue
abierta sin excepción: nada de esto autoriza fusionar a
`main` ni publicar release hasta probar el ejemplo en
la máquina de Lorenzo —comprobación contra sus
registros reales incluida—, medir la ligereza real allí
también durante una comprobación y obtener su
aprobación expresa.

La página *Actualizaciones* gana la comprobación sin
descargar: el botón *Comprobar actualizaciones* lista
cada servicio como *actualización disponible*, *al día*
o *no comprobable* con motivo y salida. Comprobar no
descarga capas, no ejecuta unidades `.image`, no
construye `.build` y no reinicia nada. Desde la lista se
actualiza lo seleccionado o todo lo disponible con plan
exacto, y la periódica repite la comprobación según
Ajustes. No pide
reautenticación, porque no toca nada.

## Cómo se comprueba cada vía

- **Registro**: cliente directo de la API v2 del
  registro, porque el endpoint compat de distribución
  no existe en el suelo Podman 5.2. Petición de
  cabeceras del manifiesto con caída a GET acotado a
  4 MiB si el registro no admite la primera, `Accept`
  de índice y manifiesto OCI y Docker, y digest de la
  cabecera `Docker-Content-Digest` o calculado con
  SHA-256 del cuerpo si falta. El digest comparable es
  el del índice o lista que el registro devuelve para
  la etiqueta, contrastado con los digests de
  repositorio locales del mismo repositorio. Si solo
  hay digest de plataforma o no casa de forma segura,
  el resultado es no comprobable dicho, nunca
  disponible inventado. Parado y sin imagen en disco,
  con digest remoto conocido, sí es disponible sin
  descargar: descargar es justo lo que falta, y se dice
  así.
- **Token y credenciales**: si el registro pide token,
  se sigue su desafío Bearer una sola vez. La
  credencial sale solo del `AuthFile=` declarado y
  alcanzable —del servicio o del `.image` que lo
  alimenta— o del archivo de autenticación del usuario
  si está montado en las rutas conocidas de Podman y
  Docker. Vive en memoria durante el flujo y nunca
  entra en registro, errores ni estado. Declarado y no
  alcanzable es no comprobable con el montaje exacto o
  la salida `.image`, como en Update; no se finge
  anónimo.
- **Redirecciones y ritmo**: se siguen a mano, máximo
  cinco, solo a HTTPS salvo registro en loopback, y sin
  credencial ni token a otro host. HTTPS siempre salvo
  loopback, donde HTTP vale. Plazo de 20 segundos por
  fuente, cuatro fuentes a la vez y serialización por
  registro. Un límite de ritmo se respeta no
  reintentando: se enseña con su `Retry-After` si
  viene. Errores clasificados por servicio: límite de
  ritmo, credencial rechazada, no encontrado, registro
  caído o plazo, respuesta no utilizable.
- **Nombre corto y digest fijado**: una imagen sin
  cualificar es no comprobable dicha, porque Podman la
  resolvería con su configuración de registros no
  cualificados, que podpot no lee; la salida es
  cualificarla. Deduplicar fuentes no es resolver: el
  nombre corto no se funde con su forma cualificada.
  Una referencia fijada por digest está al día si la
  imagen local casa con ese digest y no comprobable si
  no hay imagen local que lo confirme; nunca
  disponible.
- **`local`**: se compara la imagen local resuelta de
  la referencia declarada con la que usa el contenedor;
  si difieren hay actualización disponible local sin
  aplicar. Parado con su imagen en disco está al día
  sin levantar nada.
- **`.image`**: primero lo local —*descargada y sin
  aplicar* si la imagen en disco difiere de la del
  contenedor— y además su referencia de registro por la
  vía v2 sin ejecutar la unidad: *en el registro y sin
  descargar* si hay digest nuevo sobre la resuelta. Las
  dos se distinguen en la lista.
- **`.build`**: se compara su imagen resultante en
  disco con la del contenedor. Sin imagen construida
  nueva que difiera, no comprobable sin construir,
  dicho tal cual; la salida es usar Build y volver a
  comprobar.

Las fuentes se deduplican como en Update: dos servicios
con la misma imagen cualificada se comprueban una vez y
el resultado se atribuye a cada uno. El servicio parado
se comprueba igual contra su imagen declarada, y la
propia de podpot entra en la lista como un servicio
más, porque comprobar no corta nada.

## En seco, marca y estado

La comprobación en seco del temporizador nace aquí con
el mismo motor, acotada a servicios con política
efectiva `registry` o `local`: lo declarado pendiente
de aplicar no entra, porque el temporizador aplica la
etiqueta del contenedor, y la página lo dice.

La última comprobación se anota en el estado
persistente `~/.local/state/podpot/update-state.toml`,
separado de Ajustes y sin base de datos, con resumen
por conteos y resultado por servicio. Sin montaje o con
conflicto, la comprobación funciona y dice que no pudo
anotar, con el montaje exacto; sin anotar no hay marca
fingida. La marca *Actualización disponible* vive en
tarjeta —agregada con conteo— y en fila de servicio, y
caduca sola al comprobar al día, al actualizar o al
cambiar la imagen declarada: sale del estado anotado
contrastado con la foto vigente.

Comprobar es trabajo en segundo plano con clave de
exclusión global, seguido por el canal de trabajos; la
lista detallada se lee de
`GET /api/v1/auto-update/check` y se lanza con
`POST /api/v1/auto-update/check` o, en seco, con
`POST /api/v1/auto-update/timer/dry-run`, cuerpos
cerrados y sin reautenticación.

## Registro

La comprobación manual y la en seco quedan en últimas
acciones con una línea de resumen —disponibles, al día,
no comprobables—, nunca una por servicio y nunca con
credenciales ni URL con token.
