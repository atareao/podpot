# Proposal

## Why

La política y el temporizador ya se gobiernan, pero nadie sabe si hay digest nuevo sin descargar: Update baja primero y compara después. Este PR 4 de la fase 5 añade la comprobación manual sin descargar —registro por API v2 directa, comparación local para `local`, `.image` y `.build`, fuentes deduplicadas, marca en tarjeta y página, última comprobación en el estado persistente— y resuelve la comprobación en seco del temporizador sobre políticas efectivas con el mismo motor. No actualiza desde la lista, no programa periódicas y no vuelve atrás: eso es PR 5 en adelante.

## What Changes

- Puerto de comprobación con cliente directo de registro v2: cabeceras del manifiesto con caída a GET acotado, `Accept` de índice y manifiesto OCI y Docker, digest de cabecera o calculado, token cuando el registro lo pide y credenciales solo de `AuthFile=` alcanzable o del archivo de autenticación del usuario montado, en memoria y nunca en registro, errores ni estado.
- Comparación local sin ejecutar nada: imagen resuelta contra la del contenedor para `local`, `.image` y `.build`; `.image` además contra su registro distinguiendo descargada sin aplicar de en el registro sin descargar; `.build` sin imagen nueva, no comprobable sin construir.
- Fuentes deduplicadas como en Update, concurrencia acotada con serialización por registro, plazo por fuente, `Retry-After` respetado sin reintentos y errores clasificados por servicio.
- Comprobación manual y en seco como trabajo con resultado por servicio, sin reautenticación, última comprobación y resultado anotados en `update-state.toml` y marca de disponible en tarjeta y página que caduca al comprobar al día, al actualizar o al cambiar la imagen declarada.
- Lista en la página con disponible, al día y no comprobable con motivo y salida, sin botón de actualizar.
- Guía de comprobación y registro con resumen, sin una línea por servicio.

## Capabilities

### Modified Capabilities

- `actualizaciones`: comprobación sin descargar y en seco sobre políticas efectivas.
- `ajustes`: última comprobación y resultado en el estado persistente.
- `modelo`: marca de actualización disponible que caduca.
- `api-shell`: rutas de comprobación tras la cerradura, sin reautenticación.
- `ui`: lista de comprobación con motivos y marca en tarjeta.
- `registros`: comprobación registrada con resumen.

## Impact

Backend: módulo nuevo de comprobación con cliente de registro y doble, API nueva, marca derivada en la instantánea y estado anotado. Frontend: tipos y API de comprobación, sección en la página de actualizaciones y marca en tarjeta y servicio. Sin dependencias nuevas —`reqwest` y `base64` ya están; el digest calculado se hace con SHA-256 propio acotado o caja ya presente si la hay— y sin tocar workflows. La puerta de release sigue abierta: comprobación contra sus registros entra en ella.
