# Proposal

## Why

La fase 6 ya entregó el despliegue completo en el
ejemplo, el generador gobernado con SELinux e
identidad propia automática, la publicación preparada
con botón de versión, los cimientos de traducción, el
panel entero bilingüe y la documentación bilingüe en
los PR #120, #121, #122, #123, #124 y #125. Queda el
cierre documental: que el escaparate diga fases 0 a 6
cerradas en `development` al fusionar este PR sin
vender la release ni la puerta como pasada, que lo
único que falta quede nombrado —probar en la máquina
de Lorenzo para abrir la puerta— y que el plan quede
archivado con la puerta anotada abierta. Cerrar la
fase no autoriza `main` ni release.

## What Changes

- README EN/ES y `AGENTS.md` en estado hecho: fases 0 a
  6 cerradas en `development` al fusionar este PR,
  despliegue completo y bilingüismo de panel y guías
  como hechos con sus guías enlazadas, y lo siguiente
  dicho con honestidad: la puerta de release abierta
  sin excepción hasta la prueba entera en la máquina de
  Lorenzo, la ligereza medida allí con todas sus
  condiciones, la tabla rellenada y su aprobación
  expresa.
- Barrido de restos: textos que venden la fase 6 en
  curso o el cierre pendiente, notas de idioma
  caducadas tras enlaces ya en el otro idioma y specs
  vigentes que aún prohíben vender el cierre como
  hecho, alineados; los documentos históricos se dejan
  como historia de su fase.
- El enlace del panel a la guía de publicación pasa a
  seguir el idioma del panel —gemela inglesa en
  inglés, española en español—, cerrando lo anotado en
  el PR 6; cambio mínimo de frontend con su aserción
  en ambos idiomas.
- Guardas en `scripts/check-publication.sh`: plan de
  la fase 6 archivado y enlazado desde ambos README
  con la puerta anotada, y frases concretas que vendan
  la fase 6 como pendiente o en curso, la release como
  hecha o autorizada o la puerta como pasada, con
  prueba negativa doble. Las guardas que prohibían
  vender el cierre como hecho se retiran: cerrado es
  ahora el estado.
- `plans/PLAN-038.md` archivado como
  `plans/PLAN-038-ARCHIVED.md` con criterios de salida
  comprobados uno a uno y la puerta de release anotada
  abierta como único criterio sin marcar.
- Sin subida de versión: sigue 0.3.1 y la minor por las
  rupturas va con la release aprobada tras la puerta.
  Sin workflows: los siete cambios del workflow de
  release siguen escritos en `docs/publicacion.md`
  para la interfaz web con la sesión de Lorenzo.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `deploy`: la línea base de publicación guarda también
  el estado hecho de la fase 6 y el plan archivado, y
  deja de prohibir vender el cierre como hecho; la
  release y la puerta siguen sin venderse como hechas.
- `idiomas`: el cierre de la fase se dice hecho sin
  vender la release, y el enlace del panel a la guía
  de publicación sigue el idioma del panel.
- `ui`: el enlace al procedimiento de actualización y
  vuelta atrás de podpot apunta a la guía en el idioma
  del panel.

## Impact

- Documentación, plan archivado, specs alineadas,
  comprobación de publicación y un enlace de frontend
  por idioma. Sin API y sin workflows.
- Fuera, tras la puerta: fusionar a `main`, publicar
  imagen o release y aplicar los cambios del workflow
  de release por la interfaz web.
- Puerta de release abierta, sin excepción: ejemplo
  completo probado en la máquina de Lorenzo —`%h` y
  `%t` expandiendo HOME entero, referenciados repartidos
  editables, generador montado contra su Podman real,
  journal montado leído de verdad con sus permisos,
  consumo y terminal contra su Podman real, limpieza
  sin tocar lo referenciado en su casa, ajustes y
  estado persistidos en su HOME incluido el idioma,
  webhook contra su receptor real, política con
  etiqueta efectiva tras recrear, temporizador contra
  su systemd real, comprobación contra sus registros,
  actualización global y vuelta atrás manual y
  automática contra su Podman real, limpieza sin
  ofrecer la anterior protegida, identidad automática
  en su despliegue, SELinux por distribución y botón
  de versión contra GHCR real—, ligereza medida allí en
  reposo, mirando con el colector despierto, con la
  periódica armada, durante una comprobación, con
  vigilancia en ventana y con el despliegue completo y
  los diccionarios cargados, tabla de
  `docs/ligereza.md` rellenada y aprobación expresa
  antes de `main` o release.
