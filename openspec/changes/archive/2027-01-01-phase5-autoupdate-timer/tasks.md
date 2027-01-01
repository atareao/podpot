# Tasks

## 1. Puerto del temporizador

- [x] 1.1 Tipos del temporizador y del servicio
      nativos y métodos acotados a los dos nombres
      fijos en el cliente systemd, con doble.
- [x] 1.2 Cliente D-Bus: lectura de estado,
      calendario, disparos, fragmento, drop-ins y
      comando; habilitar y arrancar, parar y
      deshabilitar, lanzar el servicio esperando su
      job.
- [x] 1.3 Degradados con remedio para ausente,
      enmascarado, estático, generado y enlazado, y
      poda leída del comando o desconocida.

## 2. Hora con drop-in propio

- [x] 2.1 Ruta del directorio de drop-ins resuelta
      al arrancar y montaje mínimo en el ejemplo.
- [x] 2.2 Escritura y retirada del drop-in con
      reset, copia previa, huella, recarga, reinicio
      si estaba activo y verificación de calendario
      y próximo disparo.
- [x] 2.3 Bloqueo ante drop-ins ajenos o propio
      tocado a mano, con la lista enseñada, y hora en
      solo lectura sin montaje con el montaje exacto.

## 3. API y modelo

- [x] 3.1 Vista del temporizador con políticas
      activas y en seco dicha como pendiente del
      PR 4, sin botón muerto.
- [x] 3.2 Activar, parar, lanzar como trabajo y
      cambiar o quitar la hora, con reautenticación
      reciente y nombres fijos sin vía genérica.
- [x] 3.3 Aviso real en el modelo y fuera el texto
      de temporizador no gobernado del PR 2.
- [x] 3.4 Registro de cambios y lanzamientos y
      tests backend del puerto, el drop-in y la API.

## 4. Panel

- [x] 4.1 Tipos y API del temporizador y página
      diferida de actualizaciones enlazada desde la
      principal.
- [x] 4.2 Estado, degradados, políticas activas sin
      temporizador, confirmaciones y hora propia.
- [x] 4.3 Etiquetas en últimas acciones y tests de
      frontend con texto exacto y consultas acotadas.

## 5. Documentación y cierre

- [x] 5.1 Guía del temporizador gobernado en estado
      hecho, con puerta de release abierta.
- [x] 5.2 README EN/ES, `AGENTS.md`,
      `plans/PLAN-037.md` y guía de política
      actualizados sin vender el resto de la fase.
- [x] 5.3 Specs fundidas y change archivado.
- [ ] 5.4 `openspec validate --strict`.
