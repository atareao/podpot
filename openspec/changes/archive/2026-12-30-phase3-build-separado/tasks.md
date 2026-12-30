# Tasks

## 1. Backend: plan y ejecución de Build

- [x] 1.1 Resolución del plan contra el modelo: `.build`
      referenciados deduplicados, compartidos con tarjetas
      afectadas y servicios que usarán la imagen nueva,
      bloqueos de preflight entero y motivo sin builds.
- [x] 1.2 Rutas de plan y ejecución de tarjeta y de entidad
      `.build`, lista confirmada que vuelve y bloqueo si la
      membresía cambió desde el plan.
- [x] 1.3 Ejecución como trabajo en secuencia: reinicio de
      cada unidad `.build` por D-Bus con plazo largo propio,
      fallo que no detiene los demás y ningún contenedor
      reiniciado.
- [x] 1.4 Membresía del hub ampliada a los `.build`
      referenciados, salida en cada tarjeta afectada,
      tarjeta propia avisada sin bloquear y registro por
      elemento en el journal.
- [x] 1.5 Tests backend: build de tarjeta deduplicado,
      compartido con afectadas, sin builds con motivo,
      build fallido que no detiene los demás, plan cambiado
      que bloquea, referencia rota que bloquea, ficha de
      `.build` y propia permitida con aviso.

## 2. Panel: botón, ficha y confirmación

- [x] 2.1 Tipos y cliente del plan de Build y etiqueta de
      acción en curso para el tipo `build`.
- [x] 2.2 Diálogo de confirmación en el molde del Down, con
      aviso de compartido, bloqueos enseñados sin ejecutar y
      nota de que nada se reinicia.
- [x] 2.3 Botón Build en tarjeta y ficha, desactivado con
      motivo sin `.build` referenciado, acción de construir
      en la ficha del `.build` y aviso de desenlace esperando
      el trabajo lanzado en la sesión.
- [x] 2.4 Tests frontend con texto exacto e identidad
      derivada del fixture.

## 3. Documentación y cierre

- [x] 3.1 Guía de Build y estado hecho en README y
      AGENTS.md, sin vender Update como hecho.
- [x] 3.2 Specs fundidas, change archivado y PLAN-035
      actualizado con el PR 4 hecho en local.
- [x] 3.3 Verificación local completa y árbol limpio.
- [ ] 3.4 `openspec validate --strict` del change —la
      herramienta no está en esta máquina: queda sin marcar—.
