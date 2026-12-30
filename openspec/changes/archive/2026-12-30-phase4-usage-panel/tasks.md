# Tasks

## 1. Change y plan del repo

- [x] 1.1 Change de OpenSpec antes que el código, con
  deltas de consumo e interfaz.
- [x] 1.2 Plan de la fase 4 en `plans/PLAN-036.md` con el
  PR 1 fusionado en el #104 y el PR 2 hecho en local.

## 2. Canal y formato

- [x] 2.1 Tipos de la instantánea de consumo espejo del
  backend y hook `useConsumoEnVivo`: suscripción al
  montar, reemplazo entero por evento, ilegible ignorado,
  error que suelta lo viejo y cierre al desmontar.
- [x] 2.2 Formato de cifras con pruebas: CPU con un
  decimal, memoria en unidad binaria y límite dicho.
- [x] 2.3 Geometría de la gráfica con pruebas: escalas,
  segmentos cortados en los huecos y punto suelto.

## 3. Panel

- [x] 3.1 Componente de consumo: cifras, parcial con
  conteo, ausencia con guion y motivo, pendiente dicha y
  gráfica SVG propia con resumen en texto.
- [x] 3.2 Cifras y gráfica en la tarjeta, cifras en la
  fila de servicio, cifras y gráfica en su ficha y
  cifras en el externo contenedor, sin acciones nuevas.
- [x] 3.3 Cableado en la pantalla principal: el hook
  despierta el colector al montar y lo suelta al salir;
  canal degradado con aviso y motivo.
- [x] 3.4 Recuentos del panel titulados como recuentos
  de servicios, sin confundirlos con consumo.
- [x] 3.5 Tests de frontend con texto exacto y `within`,
  esperando datos con `findByText` e identidad derivada
  del fixture: hook, formato, geometría, componente y
  panel con parcial, ausencia y degradado.

## 4. Documentación y cierre del PR

- [x] 4.1 Guía del colector en estado hecho con el panel
  pintando, README EN/ES con el consumo hecho sin vender
  terminal ni limpieza, y `AGENTS.md` con su fila al día.
- [x] 4.2 Specs fundidas, plan del repo actualizado y
  change archivado.
- [ ] 4.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.
