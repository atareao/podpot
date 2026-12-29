# Design

## Contexto

El modelo del PR 2 publica tarjetas, servicios, recursos y
discrepancias; el panel del PR 3 lo enseña con el lote desactivado.
Las acciones individuales actuales van por nombre de unidad a la
ruta vieja, cuya guarda solo exige Quadlet reconocida: una unidad
generada desde otra ruta sigue accionable y el lote viejo tocaría
recursos del grupo.

## Decisiones

- **Rutas del modelo por identidad.** `POST
  /api/v1/model/cards/{id}/{action}` y `POST
  /api/v1/model/entities/{file}/{action}`, con la identidad estable
  del plan: tarjeta por su `id` del modelo y entidad por nombre de
  archivo. La unidad se resuelve desde la instantánea reconstruida
  en la petición, nunca desde lo que mande el cliente.
- **Resultado por elemento, siempre.** La respuesta lleva acción,
  objetivo, desenlace (`ok`, `partial`, `failed` o `blocked`) y un
  resultado por servicio o recurso con su estado o su motivo. Un
  parcial no se resume como éxito y un bloqueo no se disfraza de
  error genérico: el panel enseña la lista. La reautenticación y la
  protección viajan como código por elemento para que el panel
  guíe igual que hoy.
- **Preflight de tarjeta.** Antes de accionar se comprueban todos
  los servicios: si alguno está bloqueado —archivo con error,
  unidad no cargada o procedencia ajena, conflicto, referencia que
  impide actuar, propia protegida en Stop, reautenticación en
  Restart de la propia— no se acciona ninguno y cada uno dice su
  motivo o que no se ejecutó por el bloqueo de otro.
- **Secuencia sin trabajos nuevos.** Cada servicio se acciona en
  orden con el mecanismo actual de job confirmado por unidad; un
  fallo no detiene a los demás y queda dicho por servicio. El
  `ActionJob` con progreso y salida en logs es fase 3.
- **Guarda de raíz.** Accionar o pedir logs exige que la unidad sea
  la esperada por un archivo descubierto en la raíz y que su
  procedencia case con ese archivo; si no, `unit_not_found` sin
  llamar a Start, Stop ni Restart. La guarda de Quadlet reconocida
  de la capa systemd se conserva debajo, como segunda cerradura.
- **Registro por elemento.** Cada elemento accionado o bloqueado se
  registra en el journal con actor, tarjeta o recurso, acción y
  resultado, sin contenido ni secretos.
- **Confirmaciones en el panel.** Stop de tarjeta lista servicios
  y recursos compartidos respetados; accionar un recurso compartido
  lista tarjetas y servicios afectados antes de confirmar; Restart
  de la tarjeta propia avisa del corte y pide reautenticación como
  hoy.

## Riesgos

- La guarda de raíz estrecha lo accionable: unidades generadas
  desde otra ruta dejan de accionarse y de dar logs; la guía de
  migración del PR 6 lo dirá, y aquí queda dicho en la spec.
- La instantánea se reconstruye por acción: coste de escaneo ya
  aceptado en el PR 2, sin caché nueva.
