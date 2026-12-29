# Design

## Contexto

Los PR 1 a 5 de la fase 1 dejaron dos modelos conviviendo a
propósito para no dejar el panel inservible: el nuevo manda en el
panel y el viejo —listado de unidades con `stack` por prefijo y
`groups.toml`, su canal SSE y su acción por nombre de unidad—
quedó como peso muerto declarado. Este PR lo retira entero. La
regla de la retirada es simple: lo que ya no tiene consumidor se
borra; lo que sigue vivo —logs, trabajos, guardas— queda sobre la
identidad del modelo o sobre la identidad que systemd publica.

## Decisiones

- **Logs por archivo.** La ruta pasa a
  `GET /api/v1/model/entities/{file}/logs/stream`. El manejador
  reconstruye el modelo, busca el servicio por su nombre de
  archivo y resuelve su unidad esperada; un archivo que no es un
  servicio descubierto —recurso, no soportado, fuera de la raíz—
  contesta `404 unit_not_found` sin abrir el flujo ni preguntar a
  Podman. Debajo se conserva la guarda de Quadlet reconocida sobre
  el estado de la unidad. La fuente sigue siendo la API de Podman:
  journald es fase 3 y no se finge aquí.
- **Trabajos por unidad.** `GET /api/v1/jobs/stream` no cambia de
  ruta ni de payload: un job de systemd nace sobre una unidad y el
  panel lo asocia por la unidad esperada que el modelo publica.
  Cambiar ese identificador exigiría traducir cada job ajeno al
  panel a un archivo que puede no existir.
- **Puerto de systemd sin listado viejo.** `SystemdClient` pierde
  el método de listado de Quadlets generadas;
  `unidades_para_modelo` pasa a ser la única lectura de conjunto y
  deja de tener implementación por defecto sobre el listado. El
  cliente D-Bus y el doble ya la implementaban; los dobles de
  prueba se adaptan a ella.
- **Fan-out sin instantáneas.** El canal interno de instantáneas
  de unidades desaparece del estado: el vigilante avisa, el
  fan-out reenvía el aviso al canal del modelo y quien escucha
  reconstruye. Ya no se recalcula un listado que nadie lee.
- **Identidad sin *fallback*.** El modelo siempre publica el
  nombre de archivo de cada servicio y recurso, así que
  `identidadDe` devuelve ese nombre y nada más. Los dos escenarios
  de *fallback* ante identidad vacía salen de la spec vigente.
- **Tipo interno de unidad sin `stack`.** El adaptador que
  traduce servicio y recurso a la forma que los manejadores del
  panel ya operan se queda, pero sin campo `stack`: la tarjeta
  vive en el modelo, no en la unidad. Las fixtures de pantalla
  nombran la tarjeta como tarjeta.
- **Guía de migración sin asistente.** Sin migración asistida,
  como quedó cerrado: la guía enseña el etiquetado manual, qué se
  ve antes de etiquetar —tarjetas propias, nada escondido—, que
  `groups.toml` se ignora sin borrarse, que solo se gobierna la
  raíz y que la API vieja muere con su sustituta nombrada.
- **Publicación guardada.** La comprobación de publicación gana
  guardas de esta fase: ningún README promete agrupación por
  prefijo como vigente, la guía de migración existe y enlaza
  desde ambos README, y los módulos retirados no reaparecen.

## Riesgos

- **Consumidores olvidados.** Es el riesgo declarado del plan:
  tests que usaban la API vieja como ruta genérica protegida se
  migran a rutas del modelo, y la búsqueda en el árbol al cerrar
  comprueba que no queda `groups.toml` leído, campo `stack` de
  unidad ni agrupación por prefijo en código ni OpenSpec vigente.
  El `stack` del borrador tipado se queda: es el valor de la
  etiqueta `podpot.stack`, no el campo retirado.
- **Ruptura de API.** Quien consumiera la API vieja fuera del
  panel se rompe en este PR. Es la ruptura documentada del plan,
  con minor mientras la mayor sea 0 y sustituta nombrada en la
  guía.
- **Puerta de release.** Cerrar la fase 1 no la cierra: ejemplo
  Quadlet probado en la máquina de Lorenzo —incluido que `%h` y
  `%t` expanden—, ligereza medida allí y aprobación expresa antes
  de `main` o release. Queda escrito en el plan archivado, en
  `AGENTS.md` y en la guía de feature de la fase.
