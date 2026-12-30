# Tasks

## 1. Backend: puerto de pull y plan de Update

- [x] 1.1 Puerto de descarga de Podman separado del
      inventario y del borrador, con progreso acotado,
      plazo largo, doble para pruebas y cableado en estado
      y arranque.
- [x] 1.2 Resolución del plan contra el modelo: vía por
      servicio, fuentes deduplicadas con afectadas,
      `AuthFile=` bloqueado por servicio con su salida,
      imagen local sin registro y bloqueos de lista no
      fiable.
- [x] 1.3 Rutas de plan y ejecución de tarjeta y de entidad
      `.image`, listas confirmadas que vuelven, bloqueo si
      la membresía cambió y reautenticación de la propia en
      marcha también en el plan.

## 2. Backend: ejecución como trabajo

- [x] 2.1 Fuentes en secuencia sin detenerse en el fallo de
      una: pull por API, `.image` y `.build` por D-Bus con
      plazo largo, fallo atribuido a sus servicios.
- [x] 2.2 Digest antes y después como identificador
      resuelto, reinicio solo de lo que corría y cambió,
      parada que se queda parada, no comprobable dicho sin
      reiniciar e imagen vieja huérfana dicha.
- [x] 2.3 Membresía del hub ampliada a los `.image`
      referenciados, salida en cada tarjeta afectada y
      registro por servicio en el journal.
- [x] 2.4 Tests backend: cambiado que reinicia, sin cambio
      que no reinicia, parada descargada sin levantarse,
      pull fallido que no detiene el resto, compartido una
      sola vez con fallo atribuido, `AuthFile=` bloqueado,
      no comprobable sin reiniciar, plan cambiado que
      bloquea, ficha del `.image` y propia con aviso y
      reautenticación.

## 3. Panel: botón, ficha y confirmación

- [x] 3.1 Tipos y cliente del plan de Update y etiqueta de
      acción en curso para el tipo `update`.
- [x] 3.2 Diálogo de confirmación en el molde de Down y
      Build, con lista exacta por servicio y fuente, aviso
      de compartido y de corte en la propia, bloqueos por
      servicio enseñados y reautenticación sin reejecutar
      solo.
- [x] 3.3 Botón Update en tarjeta y ficha, acción de
      descargar en la ficha del `.image` y aviso de
      desenlace esperando el trabajo lanzado en la sesión.
- [x] 3.4 Tests frontend con texto exacto e identidad
      derivada del fixture.

## 4. Documentación y cierre

- [x] 4.1 Guía de Update y estado hecho en README y
      AGENTS.md, sin vender la fase 5 como hecha.
- [x] 4.2 Specs fundidas, change archivado y PLAN-035
      actualizado con el PR 5 hecho en local.
- [x] 4.3 Verificación local completa y árbol limpio.
- [ ] 4.4 `openspec validate --strict` del change —la
      herramienta no está en esta máquina: queda sin marcar—.
