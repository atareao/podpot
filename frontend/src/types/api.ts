/**
 * Espejo de los tipos de la API de podpot (`backend/`).
 *
 * La envoltura de todas las rutas de `/api/v1/*` es única: en el éxito
 * `{ "data": <payload> }` y en el error `{ "error": { "code", "message" } }`.
 */

/**
 * Estado de actividad (`ActiveState`) de una unidad systemd.
 *
 * Son los valores del enum de systemd: `active`, `reloading`, `inactive`,
 * `failed`, `activating`, `deactivating` y `maintenance`. El panel los trata de
 * forma tolerante: un valor desconocido no rompe la vista, así que
 * ampliar esta unión es barato.
 */
export type ActiveState =
  | 'active'
  | 'reloading'
  | 'inactive'
  | 'failed'
  | 'activating'
  | 'deactivating'
  | 'maintenance'

/**
 * Una entidad del modelo en la forma que los manejadores del panel
 * operan: identidad por nombre de archivo y unidad esperada. No es un
 * contrato de la API —la API publica la instantánea del modelo—; lo
 * construye `lib/unidadDelModelo` desde servicio o recurso.
 */
export interface QuadletUnit {
  name: string
  /**
   * Nombre de fichero real de la quadlet (`web.container`): su
   * **identidad**, la clave del editor, del borrado y de las acciones
   * del modelo. Lo publica el modelo; el panel **no** lo deduce del
   * nombre de unidad —esa regla inversa no es inyectiva—.
   */
  file_name: string
  /**
   * Tipo derivado de la extensión del fichero. `null` cuando la extensión no
   * corresponde a un tipo creable (systemd puede listar quadlets de tipos que
   * el panel no conoce); el panel no lo necesita para operar.
   */
  kind: TipoDeQuadlet | null
  active_state: ActiveState
  sub_state: string
  unit_file_state: string
  /**
   * Si es la unidad propia declarada de podpot: el panel la marca
   * protegida y deshabilita parar y borrar; editarla validada sí se
   * permite. La guarda de verdad vive en la API; esto es solo
   * presentación.
   */
  protected: boolean
}

/**
 * Tipos de quadlet que el panel gobierna: crear y editar. `.pod`, `.kube`,
 * `.artifact` y `.desktop` quedan excluidos y se enseñan no soportados.
 */
export type TipoDeQuadlet = 'container' | 'volume' | 'network' | 'image' | 'build'

/**
 * Definición leída de una quadlet (`GET /api/v1/quadlets/{name}`),
 * espejo **plano** de `DefinicionLeida` (`backend/src/quadlet/mod.rs`)
 * para la ficha de inspección.
 *
 * Es solo lectura: crear y editar son texto entero por la API de
 * contenido del editor. Los campos que el archivo no trae no viajan.
 */
export interface DefinicionDeQuadlet {
  /** Stem del fichero, sin extensión (p. ej. `web` para `web.container`). */
  name: string
  kind: TipoDeQuadlet
  /** `Image=` del contenedor o de la descarga (`.container` y `.image`). */
  image?: string
  /** `ContainerName=` del contenedor. */
  container_name?: string
  /** `PublishPort=` del contenedor, en orden. */
  publish_ports?: string[]
  /** `Volume=` del contenedor, en orden. */
  volumes?: string[]
  /** `Environment=` del contenedor, en orden. */
  environments?: string[]
  /** `VolumeName=` del volumen. */
  volume_name?: string
  /** `NetworkName=` de la red. */
  network_name?: string
  /** `Subnet=` de la red. */
  subnet?: string
  /** Tarjeta del servicio: `Label=podpot.stack=<nombre>`. Solo `.container`. */
  stack?: string
  /** `Network=` del contenedor, en orden: referencias por archivo o por nombre. */
  networks?: string[]
  /** `ImageTag=` de la construcción (`.build`). */
  image_tag?: string
  /** `File=` de la construcción (`.build`). */
  file?: string
}

/** La definición leída, con el sentido de la lectura en las firmas. */
export type QuadletDetalle = DefinicionDeQuadlet

/** Acciones de control admitidas por la API. */
export type AccionDeUnidad = 'start' | 'stop' | 'restart'

// ─── Registros (logs) ────────────────────────────────────────────────────────

/** Origen de una línea de registro: journal de la unidad o acción. */
export type OrigenDeRegistro = 'journal' | 'action'

/**
 * Una línea de registro de una tarjeta.
 *
 * Es el `data` del evento `log` del canal
 * `GET /api/v1/model/cards/{id}/logs/stream`: cada evento llega
 * envuelto como `{data: {...}}` y su `id` SSE es la secuencia.
 */
export interface LineaDeRegistro {
  /** Secuencia creciente del hub; llave de la reanudación. */
  sequence: number
  /** Hora en milisegundos desde la época, si la fuente la da. */
  timestamp_ms?: number
  /** Archivo del servicio, si su unidad casa con uno de la tarjeta. */
  service_file?: string
  /** Unidad de la que salió, si se conoce. */
  unit?: string
  /** Journal o acción, distinguibles siempre. */
  origin: OrigenDeRegistro
  /** Prioridad de journald (0 emergente … 7 depuración), si viene. */
  priority?: number
  /** La línea, sin el salto final y recortada al tope si pasó. */
  line: string
  /** Si la línea llegó más larga que el tope y se recortó. */
  truncated: boolean
}

/**
 * El estado del journal de una tarjeta: el `data` del evento
 * `log-state`. Degradado lleva motivo y montaje exacto que falta.
 */
export interface EstadoDeJournal {
  state: 'ok' | 'degraded'
  reason?: string
  missing_mount?: string
}

// ─── Progreso de trabajos (jobs) ─────────────────────────────────────────────

/** Fase del ciclo de vida de un job: se crea (`new`) o termina (`done`). */
export type FaseDeJob = 'new' | 'done'

/**
 * Progreso de un job de systemd sobre una unidad.
 *
 * Es el `data` del evento `job` del canal `GET /api/v1/jobs/stream`: cada evento
 * llega envuelto como `{data: {...}}`, así que esto es lo que devuelve
 * `desenvolver`. En la fase `new` el `result` va a `null`; en la fase `done`
 * lleva el desenlace (`done`, `failed`, …).
 *
 * `unit` es el **nombre de unidad** (`web.service`) —lo que alimenta el canal—,
 * no el de fichero: es la clave con la que el panel asocia el progreso a la fila.
 */
export interface ProgresoDeJob {
  /** Identificador del job en systemd. */
  job: number
  /** Nombre de unidad sobre la que corre el job. */
  unit: string
  /** Tipo de job de systemd (`start`, `stop`, `restart`, …). */
  kind: string
  /** Fase: `new` al crearse, `done` al terminar. */
  phase: FaseDeJob
  /** Desenlace en la fase `done`; `null` en `new`. */
  result: string | null
}

// ─── Autenticación ───────────────────────────────────────────────────────────

/**
 * Modo de autenticación activo. `disabled` (dev en loopback) no exige sesión;
 * `oidc` protege la superficie de negocio y exige entrar.
 */
export type ModoDeAutenticacion = 'disabled' | 'oidc'

/** `GET /api/v1/health` (público) — estado y modo de autenticación, nada más. */
export interface Health {
  status: string
  auth_mode: ModoDeAutenticacion
}

/**
 * `GET /api/v1/auth/session` (protegida). En modo `disabled` esa ruta **no
 * existe** —contesta `404`—, así que el panel no la llama.
 */
export interface Sesion {
  sub: string
  email: string
  /** Cuándo se autenticó de verdad ante el proveedor; `null` si no envió `auth_time`. */
  auth_time: number | null
  /** Hasta cuándo la autenticación cuenta como reciente; `null` en el mismo caso. */
  recent_auth_until: number | null
}
