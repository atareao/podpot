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
 * forma tolerante: un valor desconocido no rompe la vista (ver
 * `components/TablaDeUnidades`), así que ampliar esta unión es barato.
 */
export type ActiveState =
  | 'active'
  | 'reloading'
  | 'inactive'
  | 'failed'
  | 'activating'
  | 'deactivating'
  | 'maintenance'

/** Una quadlet descubierta, con el estado que reporta `systemd --user`. */
export interface QuadletUnit {
  name: string
  /**
   * Nombre de fichero real de la quadlet (`web.container`): su **identidad**,
   * la clave de `PATCH`/`DELETE`. Lo publica la API (basename de la
   * procedencia que informa systemd), así que el panel **no** lo deduce del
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
   * Stack al que pertenece la unidad, calculado por el backend. El panel solo
   * lo usa para agrupar: no reconstruye esta relación desde el nombre de la
   * unidad ni desde el `file_name`.
   */
  stack: string
  /**
   * Si es la unidad propia declarada de podpot: el panel la marca
   * protegida y deshabilita parar, editar y borrar. La guarda de verdad
   * vive en la API; esto es solo presentación.
   */
  protected: boolean
}

/**
 * Tipos de quadlet que el panel gobierna: crear y editar. `.pod`, `.kube`,
 * `.artifact` y `.desktop` quedan excluidos y se enseñan no soportados.
 */
export type TipoDeQuadlet = 'container' | 'volume' | 'network' | 'image' | 'build'

/**
 * Cuerpo de `POST /api/v1/quadlets`, espejo **plano** de `QuadletDraft`
 * (`backend/src/quadlet/mod.rs`).
 *
 * El backend usa `#[serde(deny_unknown_fields)]`: **no** existe una clave
 * `fields` ni ninguna anidada, y mandar un campo de más da `400`. El cuerpo del
 * fichero **nunca** viaja: se renderiza en el servidor desde estos campos.
 *
 * `.container` y `.image` exigen `image`; `.build` exige `image_tag` y
 * `file`; `volume` y `network` se conforman con `name` y `kind`. El resto de
 * campos son opcionales. Crear no arranca nada: guardar escribe el fichero y
 * recarga systemd, y el arranque sigue siendo decisión del usuario.
 */
export interface PeticionDeCreacion {
  /** Stem del fichero, sin extensión (p. ej. `web` para `web.container`). */
  name: string
  kind: TipoDeQuadlet
  /** `Image=` del contenedor o de la descarga (`.container` y `.image`, obligatoria). */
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
  /**
   * Tarjeta del servicio: se renderiza como `Label=podpot.stack=<nombre>`.
   * Solo `.container`; un recurso nace sin etiqueta. El nombre se valida con
   * el mismo charset que el stem antes de tocar disco.
   */
  stack?: string
  /** `Network=` del contenedor, en orden: referencias por archivo o por nombre. */
  networks?: string[]
  /** `ImageTag=` de la construcción (`.build`, obligatorio). */
  image_tag?: string
  /** `File=` de la construcción (`.build`, obligatorio). */
  file?: string
}

/** Quadlet recién creada: el fichero escrito, el nombre de unidad y su tipo. */
export interface QuadletCreada {
  /** Nombre del fichero escrito (`web.container`). */
  file_name: string
  /** Nombre de unidad generado (`<stem>.service` o `<stem>-<ext>.service`). */
  unit_name: string
  kind: TipoDeQuadlet
}

/**
 * Resultado de `PATCH`/`DELETE /api/v1/quadlets/{name}` sobre una quadlet
 * existente.
 *
 * Espejo de `QuadletOutcome` (`backend/src/api/quadlets.rs`), la misma forma que
 * devuelve la creación: el fichero afectado, su nombre de unidad y su tipo.
 */
export interface QuadletAfectada {
  /** Nombre del fichero afectado (`web.container`). */
  file_name: string
  /** Nombre de unidad afectado (`web.service`). */
  unit_name: string
  /** Tipo de la quadlet afectada. */
  kind: TipoDeQuadlet
}

/**
 * Definición leída de una quadlet (`GET /api/v1/quadlets/{name}`).
 *
 * Es el mismo contrato **plano** de la escritura —lo que el servidor lee del
 * fichero y con lo que lo vuelve a renderizar—: el `GET` no añade ni el nombre de
 * fichero ni el de unidad, que el panel ya conoce por la fila. El alias existe
 * para que el sentido de la lectura se lea en las firmas, no para modelar campos
 * que la API no manda.
 */
export type QuadletDetalle = PeticionDeCreacion

/** Acciones de control admitidas por la API. */
export type AccionDeUnidad = 'start' | 'stop' | 'restart'

// ─── Registros (logs) ────────────────────────────────────────────────────────

/** Origen de una línea de registro: salida estándar o error estándar. */
export type OrigenDeRegistro = 'stdout' | 'stderr'

/**
 * Una línea de registro del contenedor de una quadlet.
 *
 * Es el `data` del evento `log` del canal
 * `GET /api/v1/units/{name}/logs/stream`: cada evento llega envuelto como
 * `{data: {line, stream}}`, así que esto es lo que devuelve `desenvolver`.
 */
export interface LineaDeRegistro {
  /** La línea, sin el salto final. */
  line: string
  /** De qué salida procede. */
  stream: OrigenDeRegistro
}

/** Resultado de una acción de control. */
export interface ResultadoDeAccion {
  name: string
  active_state: ActiveState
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
