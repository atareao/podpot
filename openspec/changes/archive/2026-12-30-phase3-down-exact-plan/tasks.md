# Tasks

## 1. Backend: plan y ejecución de Down

- [x] 1.1 Resolución del plan contra el modelo: servicios,
      redes a retirar, redes respetadas con motivo y con quién,
      conservados y bloqueos de preflight entero.
- [x] 1.2 Rutas de plan y ejecución con reautenticación
      siempre, listas confirmadas que vuelven y bloqueo si la
      membresía cambió desde el plan.
- [x] 1.3 Ejecución como trabajo en orden fijo: parar con
      resultado por servicio y retirar redes solo con todos
      parados, sin forzado y parcial por capas.
- [x] 1.4 Tarjeta propia protegida, registro por capa en el
      journal y salida en el flujo de la tarjeta.
- [x] 1.5 Tests backend: red propia retirada, compartida
      respetada con quién, externa y de sistema respetadas,
      servicio que no para sin retirar red, negativa de
      Podman dicha por capas, plan cambiado que bloquea,
      reautenticación también en el plan y propia protegida.

## 2. Panel: botón y confirmación

- [x] 2.1 Tipos y cliente del plan de Down y etiqueta de
      acción en curso para el tipo `down`.
- [x] 2.2 Diálogo de confirmación con la lista exacta en el
      molde del borrado, bloqueos enseñados sin ejecutar y
      reautenticación sin reejecutar solo.
- [x] 2.3 Botón Down en tarjeta y ficha, desactivado con
      motivo en la propia, y aviso de desenlace esperando el
      trabajo lanzado en la sesión.
- [x] 2.4 Tests frontend con texto exacto e identidad
      derivada del fixture.

## 3. Documentación y cierre

- [x] 3.1 Guía de Down y estado hecho en README y AGENTS.md,
      sin vender Build ni Update como hechos.
- [x] 3.2 Specs fundidas, change archivado y PLAN-035
      actualizado con el PR 3 hecho en local.
- [x] 3.3 Verificación local completa y árbol limpio.
- [ ] 3.4 `openspec validate --strict` del change —la
      herramienta no está en esta máquina: queda sin marcar—.
