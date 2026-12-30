# Tasks

## 1. Diagnóstico legible de rechazos

- [x] 1.1 Puerto de terminal con comprobar la shell
      sin abrir sesión; cliente real reutilizando la
      sonda en orden fijo y doble sin contar sesión.
- [x] 1.2 Ruta `POST …/terminal/check` en mutaciones,
      con gate, Host, Origin, CSRF y reautenticación,
      que repite las comprobaciones de apertura sin
      reservar, sin abrir y sin registrar.
- [x] 1.3 Tests de ruta: pasa con la shell, cada
      rechazo con su código, sin sesión abierta y sin
      registro.

## 2. Botón y diálogo en el panel

- [x] 2.1 Dependencias `@xterm/xterm` y
      `@xterm/addon-fit` declaradas con lock editado a
      mano e integridad real; chunk `vendor-terminal`
      fuera del `vendor` genérico.
- [x] 2.2 Botón *Terminal* en acciones de servicio,
      en tarjeta y ficha, desactivado con el motivo
      escrito junto a él; recursos y externos sin
      botón.
- [x] 2.3 Diálogo con componente diferido: tamaño
      inicial en la query, puente binario y de control,
      redimensionado por observador, estados enseñados
      sin fingir y cierre que mata la sesión.
- [x] 2.4 Rechazo antes de `ready` diagnosticado por
      la ruta de comprobación, con reautenticación
      guiada sin abrir sola; últimas acciones
      refrescadas al cerrar.
- [x] 2.5 Presupuesto del chunk diferido en el test de
      bundle, con prueba de que la entrada no lo
      importa de forma estática.
- [x] 2.6 Tests de frontend con doble de la librería y
      del WebSocket: motivos, apertura, entrada y
      salida, redimensionado, cierre, rechazo
      diagnosticado y parada a mitad.

## 3. Documentación y cierre

- [x] 3.1 Guía de la terminal en estado hecho con la
      vista de panel, sin vender la limpieza.
- [x] 3.2 README EN/ES, `AGENTS.md` y
      `plans/PLAN-036.md` actualizados: PR 3 fusionado
      en el #106 y PR 4 hecho en local.
- [x] 3.3 Specs fundidas en `terminal`, `ui`, `bundle`
      y `api-shell`, y change archivado.
- [x] 3.4 Verificación local completa: rustfmt,
      clippy, tests de librería sin el bloque lento,
      integración `arranque`, `git diff --check` y
      publicación. Frontend sin ejecutar en local por
      falta de pnpm: su primera prueba es CI.
- [ ] 3.5 `openspec validate --strict` si la
      herramienta existe en la máquina.
