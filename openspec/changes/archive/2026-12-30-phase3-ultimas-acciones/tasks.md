# Tasks

## 1. Backend: registro con marca y ventana

- [x] 1.1 Módulo de acciones: entrada con identificador,
      hora, actor, acción, objetivo y resultado, marca
      `podpot-accion` con payload estructurado, parseo de
      vuelta acotado y ventana en memoria de 100 desde el
      arranque, alimentada por `registrar_accion`.
- [x] 1.2 Registro desde autenticación: inicio,
      reautenticación, cierre con sesión real y
      denegaciones por lista permitida en callback, gate
      y refresco, sin email, grupos ni secretos.
- [x] 1.3 Tests del registro emitido: marca parseable,
      sin contenido ni secretos, ventana acotada y
      denegación e inicio y cierre registrados.

## 2. Backend: lectura del journal propio y ruta

- [x] 2.1 Cola de una unidad en el puerto de journald
      —escaneo, plazo y salida acotados, degradado con
      montaje— y en el doble.
- [x] 2.2 `GET /api/v1/actions` tras el gate: fusión de
      journal y memoria sin duplicar por identificador,
      últimas 100 de más reciente a más antigua, fuente y
      degradado dichos, sin unidad propia declarada
      degradado con su motivo.
- [x] 2.3 Tests de la ruta: desde el journal, respaldo en
      memoria etiquetado, sin unidad declarada, fusión
      sin duplicar y sin sesión en modo OIDC.

## 3. Panel: zona de últimas acciones

- [x] 3.1 Tipos y cliente de últimas acciones y clave de
      caché.
- [x] 3.2 Zona en la pantalla principal con hora, actor,
      acción, objetivo y resultado en lenguaje llano,
      fuente dicha, degradado con montaje, refresco
      manual y al terminar acciones de la sesión.
- [x] 3.3 Tests frontend con texto exacto: lista,
      degradado en memoria y vacío dicho.

## 4. Documentación y cierre

- [x] 4.1 Guía de últimas acciones y estado hecho en
      README y AGENTS.md, sin vender el webhook como
      hecho.
- [x] 4.2 Specs fundidas, change archivado y PLAN-035
      actualizado con el PR 6 hecho en local.
- [x] 4.3 Verificación local completa y árbol limpio.
- [ ] 4.4 `openspec validate --strict` del change —la
      herramienta no está en esta máquina: queda sin
      marcar—.
