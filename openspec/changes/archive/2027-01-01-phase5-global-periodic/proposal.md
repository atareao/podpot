# Proposal

## Why

La comprobación ya dice qué servicios tienen actualización, pero actuar exige ir tarjeta a tarjeta y repetir la comprobación a mano. Este PR 5 de la fase 5 generaliza Update a una selección de varias tarjetas o a todo lo disponible del plan confirmado, anota imagen anterior y candidata antes de tocar nada y programa la comprobación periódica según Ajustes, coordinada con el temporizador nativo para no duplicar su noche. No vuelve atrás: la anotación se enseña como imagen anterior guardada y el botón es el PR 6.

## What Changes

- Plan global exacto en dos llamadas: seleccionados expresamente o todo lo disponible vigente, fuentes deduplicadas entre tarjetas, claves de exclusión de todas las tarjetas tocadas, re-resolución antes de ejecutar y resumen por servicio con parcial dicho.
- La propia nunca entra arrastrada por un todo; solo seleccionada expresamente, con aviso de corte y reautenticación si está en marcha. Parada se queda parada. Revertidos con bloqueo vigente, no comprobables y bloqueados por `AuthFile=` se excluyen o bloquean dichos en la lista previa.
- Imagen anterior y candidata anotadas en `update-state.toml` antes de descargar o reiniciar para cada servicio actualizado por podpot, también en Update de tarjeta; la ficha de `.image` anota sus servicios afectados sin reiniciarlos. Sin vuelta atrás todavía.
- Protección en limpieza adelantada a este PR: imagen anterior y candidata anotadas quedan fuera del barrido por identificador y digest, y estado ilegible bloquea las categorías de imágenes dicho. Así el PR 6 se aligera sin partir el cálculo.
- Planificador periódico que duerme hasta la hora debida desde Ajustes y la última comprobación persistida, despierta al cambiar Ajustes o anotarse una comprobación, recupera una vencida sin ráfaga y coordina con el temporizador nativo excluyendo políticas efectivas esa noche y anotando omitidas por temporizador nativo.
- Webhook de actualización disponible una vez por digest nuevo si se activa en Ajustes, con claves exactas y sin logs, contenido, secretos ni URL.
- Página de actualizaciones con selección, todo lo disponible, confirmación exacta, resumen final y estado de la periódica: última, próxima y omitidas por temporizador.
- Guía de actualización global y periódica y registro de ambas, con actor `podpot` en la periódica.

## Capabilities

### Modified Capabilities

- `actualizaciones`: actualización global desde la lista y comprobación periódica coordinada.
- `ajustes`: imagen anterior, candidata, bloqueo de revertida y digest avisado en el estado.
- `api-shell`: rutas globales tras la cerradura y reautenticación solo con la propia en marcha.
- `limpieza`: anterior y candidata protegidas y estado ilegible bloqueando imágenes.
- `modelo`: marca que caduca también al actualizar desde la lista y anterior guardada enseñada.
- `registros`: periódica con actor `podpot` y global por servicio.
- `ui`: selección, todo lo disponible, resumen y estado de la periódica.
- `alertas`: webhook de disponible una vez por digest.

## Impact

Backend: Update generalizado, anotación previa, planificador con zona horaria del sistema sin caja nueva, coordinación con el temporizador, webhook de disponible y protección en limpieza. Frontend: selección y confirmación en la página, resumen del trabajo y estado de la periódica. Sin dependencias nuevas y sin tocar workflows. La puerta de release sigue abierta: actualización global, periódica a su hora, webhook real y ligereza con la periódica armada entran en ella.
