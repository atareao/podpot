# Proposal

## Why

Los PR 1 y 2 de la fase 6 dejaron el despliegue
completo con generador gobernado e identidad automática,
pero la publicación sigue sin estrenar y sin decidir en
el escaparate: el ejemplo apunta a GHCR con `latest` sin
decir qué registro manda, qué versionado se sigue, cómo
se comprueba si hay versión nueva de podpot ni cómo se
vuelve atrás si la nueva falla. El workflow de release
existe desde antes y nunca se ha ejecutado contra la
puerta. Este PR 3 prepara la publicación sin cruzarla:
registro y versionado escritos, workflow auditado en
seco sin tocarlo, botón de versión solo al pulsar y
procedimiento manual de actualización y vuelta atrás.

## What Changes

- Registro GHCR y versionado semántico con minor por
  ruptura mientras la mayor sea 0, solo amd64 y
  actualización manual, escritos en README EN/ES, guía
  de despliegue, guía nueva de publicación y `AGENTS.md`.
  Etiquetas por versión exacta y `latest`; el ejemplo
  sigue en `latest` como punto de partida y dice fijar
  versión o digest en producción, sin fingir que ya hay
  una release que fijar. La primera release tras la
  puerta será la minor siguiente a 0.3.1 por las
  rupturas acumuladas, dicha como tal.
- Auditoría del workflow de release sin ejecutarlo ni
  tocarlo: qué dispara, qué permisos usa, qué construye
  y qué nunca hará solo. Los cambios que la auditoría
  pide quedan listados con su arreglo exacto para la
  interfaz web con la sesión de Lorenzo, porque la app
  de GitHub no tiene permiso de workflows. El más grave:
  el job de imagen descarga el commit que disparó el
  workflow, no el commit de bump, así que la imagen
  llevaría la versión anterior etiquetada como nueva.
- Botón de comprobar versión de podpot en la página de
  actualizaciones, distinguido de la comprobación de
  servicios: solo al pulsar pregunta al registro de la
  imagen declarada de la propia —digest de `latest` y
  etiquetas para nombrar la última versión semántica—,
  sin descargar, sin reiniciar, sin aviso automático,
  sin credenciales nuevas y con errores clasificados
  como en la comprobación de servicios. Enseña versión
  actual del binario, digest que corre, digest
  disponible y si hay versión nueva, y enlaza el
  procedimiento manual. Sin reautenticación: es una
  lectura ordenada por el usuario.
- Procedimiento manual de actualización y vuelta atrás
  de podpot en la guía de publicación, resumido y
  enlazado desde la de despliegue y desde el botón:
  fijar versión o digest anterior en el Quadlet propio,
  descargar, reiniciar sabiendo que el panel se corta y
  comprobar salud y versión al volver. Sin botón de
  revertirse a sí mismo: un panel caído no puede.
- Método de ligereza por versión dejado listo: qué
  cifras se publican con cada release y en qué
  condiciones, sin inventar ninguna cifra.
- Guardas de publicación del estado hecho con prueba
  negativa: vender la release como hecha o autorizada
  falla, y vender la publicación preparada como
  pendiente también.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `deploy`: registro, versionado, workflow auditado y
  vuelta atrás de podpot documentados tras la puerta.
- `actualizaciones`: comprobación de versión de podpot
  al pulsar sobre el cliente v2, sin descargar.
- `api-shell`: ruta de versión de podpot tras el gate y
  la guarda CSRF, cuerpo cerrado sin destinos del
  cliente.
- `ui`: sección de versión de podpot en la página de
  actualizaciones, distinguida de la de servicios.
- `registros`: comprobación de versión registrada con
  resumen, sin digest completo ni secretos.

## Impact

- Backend: cliente de registro gana listar etiquetas,
  vista y ruta de versión de podpot resolviendo la
  propia contra la foto del modelo, y registro
  resumido. Frontend: tipos, cliente y sección en la
  página de actualizaciones con tests. Documentación,
  ejemplo comentado y guardas. Sin tocar workflows,
  sin publicar nada y sin bilingüismo.
- Fuera, con su PR: bilingüismo PR 4 a 6; cierre PR 7.
  Fusionar a `main` y publicar, tras la puerta y con
  aprobación expresa.
- Puerta de release abierta, sin excepción: botón de
  versión contra GHCR real cuando haya imagen, ejemplo
  completo en su máquina, ligereza medida con todas sus
  condiciones, tabla rellenada y aprobación expresa
  antes de `main` o release.
