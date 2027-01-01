import { useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import type { ReactNode } from 'react'
import { Alert, Badge, Button, Empty, Modal, Popconfirm, Select, Space, Spin, Tag, Tooltip, Typography } from 'antd'
import { etiquetaDeAccionEnCurso } from '../../acciones'
import { etiquetaDeAccion, iconoYAccion } from '../../acciones-icono'
import {
  estadosDelModelo,
  filtrarModelo,
  tiposDelModelo,
} from '../../lib/filtrosDelModelo'
import { unidadDeRecurso, unidadDeServicio } from '../../lib/unidadDelModelo'
import { CopiasPrevias } from '../CopiasPrevias/CopiasPrevias'
import { ModalDeTerminal } from '../ModalDeTerminal/ModalDeTerminal'
import { Consumo } from '../Consumo/Consumo'
import type { InstantaneaDeConsumo } from '../../types/consumo'
import { DialogoEtiqueta } from './DialogoEtiqueta'
import { DialogoBorrado } from './DialogoBorrado'
import { DialogoDown } from './DialogoDown'
import { DialogoBuild } from './DialogoBuild'
import { DialogoUpdate } from './DialogoUpdate'
import { DialogoVueltaAtras } from './DialogoVueltaAtras'
import { DialogoPolitica } from './DialogoPolitica'
import { etiquetaDePolitica } from '../../lib/politica'
import type { ResultadoBorrado, ResultadoEtiqueta } from '../../types/editor'
import type { ResultadoDePolitica } from '../../types/modelo'
import type { TrabajosEnCurso } from '../../hooks/useTrabajosEnVivo'
import type { AccionDeUnidad, QuadletUnit } from '../../types/api'
import type {
  CambioPendiente,
  Discrepancia,
  InstantaneaDelModelo,
  RecursoDelModelo,
  ReferenciaDelModelo,
  ServicioDelModelo,
  TarjetaDelModelo,
  TrabajoDeAccion,
} from '../../types/modelo'

export interface PanelDelModeloProps {
  /** Instantánea del modelo; `undefined` mientras carga la primera. */
  modelo: InstantaneaDelModelo | undefined
  cargando: boolean
  /** Acción individual solicitada sobre un servicio o recurso. */
  onAccion: (unidad: QuadletUnit, accion: AccionDeUnidad) => void
  /** Acción de tarjeta: solo sus servicios, nunca los recursos. */
  onAccionTarjeta: (tarjeta: TarjetaDelModelo, accion: AccionDeUnidad) => void
  onEditar: (unidad: QuadletUnit) => void
  /**
   * Aplicar un cambio pendiente: reiniciar solo los servicios
   * afectados que ya corrían. La confirmación vive aquí.
   */
  onAplicarPendiente?: (servicios: string[], contexto: string) => void
  /** Tras restaurar una copia en la ficha: refrescar el modelo. */
  onRestaurarCopia?: () => void
  /**
   * Mover o renombrar ejecutado desde el diálogo del panel: la
   * página avisa del desenlace y refresca el modelo. Sin esta
   * prop no se ofrecen mover ni renombrar.
   */
  onEtiquetaTerminada?: (resultado: ResultadoEtiqueta) => void
  /** Sin autenticación reciente al mover, renombrar, borrar o abrir terminal. */
  onReautenticar?: () => void
  /** Al cerrar el diálogo de terminal: refrescar últimas acciones. */
  onTerminalCerrada?: () => void
  onVerRegistros: (unidad: QuadletUnit) => void
  /**
   * Abre el visor de logs de la tarjeta entera. Sin esta prop no se
   * ofrece el botón de tarjeta; el de servicio abre el mismo visor
   * filtrado.
   */
  onVerRegistrosTarjeta?: (tarjeta: TarjetaDelModelo) => void
  /**
   * Borrado por capas ejecutado desde el diálogo del panel: la
   * página avisa del desenlace por capas y refresca el modelo. Sin
   * esta prop no se ofrece borrar.
   */
  onBorradoTerminado?: (resultado: ResultadoBorrado) => void
  /**
   * Down aceptado como trabajo desde el diálogo del panel: la
   * página espera su desenlace y avisa por elemento. Sin esta
   * prop no se ofrece Down.
   */
  onDownTerminado?: (trabajo: TrabajoDeAccion, nombre: string) => void
  /**
   * Build aceptado como trabajo desde el diálogo del panel: la
   * página espera su desenlace y avisa por elemento. Sin esta
   * prop no se ofrece Build ni construir en la ficha.
   */
  onBuildTerminado?: (trabajo: TrabajoDeAccion, nombre: string) => void
  /**
   * Update aceptado como trabajo desde el diálogo del panel: la
   * página espera su desenlace y avisa por elemento. Sin esta
   * prop no se ofrece Update ni descargar en la ficha.
   */
  onUpdateTerminado?: (trabajo: TrabajoDeAccion, nombre: string) => void
  /**
   * Cambio de política ejecutado desde el diálogo del panel: la
   * página avisa del desenlace y refresca el modelo. Sin esta
   * prop no se ofrece el botón de política.
   */
  onPoliticaTerminada?: (resultado: ResultadoDePolitica, nombre: string) => void
  /** Inspección de la definición tipada, cuando el tipo la admite. */
  onInspeccionar?: (unidad: QuadletUnit) => void
  /**
   * Búsqueda con la que arranca el filtro: la vuelta de la página de
   * creación precarga el fichero creado para enseñarlo sin inventar
   * estado. Después manda el usuario.
   */
  busquedaInicial?: string
  /** Nombre de unidad con una mutación en vuelo. */
  enCurso?: string | null
  progresoPorUnidad?: TrabajosEnCurso
  /** Trabajos de acción activos y recientes, del canal. */
  trabajos?: TrabajoDeAccion[]
  /** Cancela un trabajo en cola por su identificador. */
  onCancelarTrabajo?: (id: string) => void
  /**
   * Instantánea de consumo del canal, si la página lo suscribe.
   * Sin esta prop no se pinta consumo; a `null`, espera de la
   * primera lectura sin cifras viejas como actuales.
   */
  consumo?: InstantaneaDeConsumo | null
}

type Seleccion =
  | { tipo: 'tarjeta'; id: string }
  | { tipo: 'servicio'; id: string }
  | { tipo: 'recurso'; id: string }

const ETIQUETAS_DE_ESTADO: Record<string, { status: 'success' | 'processing' | 'default' | 'error' | 'warning'; etiqueta: string }> = {
  running: { status: 'success', etiqueta: 'En ejecución' },
  stopped: { status: 'default', etiqueta: 'Parada' },
  failed: { status: 'error', etiqueta: 'Fallida' },
  starting: { status: 'processing', etiqueta: 'Arrancando' },
  stopping: { status: 'processing', etiqueta: 'Parando' },
  restarting: { status: 'processing', etiqueta: 'Reiniciando' },
  unit_not_loaded: { status: 'warning', etiqueta: 'Unidad no cargada' },
  container_absent: { status: 'warning', etiqueta: 'Contenedor ausente' },
  unknown: { status: 'default', etiqueta: 'Desconocido' },
  all_running: { status: 'success', etiqueta: 'Todo en marcha' },
  all_stopped: { status: 'default', etiqueta: 'Todo parado' },
  mixed: { status: 'warning', etiqueta: 'Mezcla de en marcha y parado' },
  blocked: { status: 'error', etiqueta: 'Bloqueada por discrepancia' },
  created: { status: 'success', etiqueta: 'Creado' },
  not_created: { status: 'default', etiqueta: 'No creado' },
  active: { status: 'success', etiqueta: 'En ejecución' },
  inactive: { status: 'default', etiqueta: 'Parada' },
}

const ETIQUETAS_DE_TIPO: Record<string, string> = {
  container: 'Contenedores',
  volume: 'Volúmenes',
  network: 'Redes',
  image: 'Imágenes',
  build: 'Builds',
  external: 'Externos',
  unsupported: 'No soportados',
}

function etiquetaDeEstado(estado: string): string {
  return ETIQUETAS_DE_ESTADO[estado]?.etiqueta ?? estado
}

function Estado({ estado }: { estado: string }) {
  const descripcion = ETIQUETAS_DE_ESTADO[estado] ?? {
    status: 'default' as const,
    etiqueta: estado,
  }
  return <Badge status={descripcion.status} text={descripcion.etiqueta} />
}

function Discrepancias({ discrepancias }: { discrepancias: Discrepancia[] }) {
  if (discrepancias.length === 0) return null
  return (
    <ul className="podpot-discrepancias">
      {discrepancias.map((discrepancia, indice) => (
        <li key={`${discrepancia.code}-${discrepancia.subject}-${indice}`}>
          <Tag color="warning">{discrepancia.code}</Tag> {discrepancia.message}
          {discrepancia.action !== undefined && <> — {discrepancia.action}</>}
        </li>
      ))}
    </ul>
  )
}

interface MarcaPendienteProps {
  pendiente: CambioPendiente
  /** Quién lleva la marca, para el nombre accesible del botón. */
  contexto: string
  /** Servicios afectados que ya corrían: solo esos se reinician. */
  serviciosEnMarcha: string[]
  /** La tarjeta propia: marca sin botón, no se aplica hasta reiniciar. */
  protegida?: boolean
  onAplicarPendiente?: PanelDelModeloProps['onAplicarPendiente']
}

/**
 * Marca de cambio pendiente de aplicar con botón de aplicar.
 *
 * Guardar no reinicia nada: la marca dice que el archivo es más
 * nuevo que el arranque y el botón reinicia solo lo afectado que ya
 * corría, con confirmación que lo lista. Desconocido se enseña sin
 * botón y la propia sin botón que corte el panel sin aviso expreso.
 */
function MarcaPendiente({
  pendiente,
  contexto,
  serviciosEnMarcha,
  protegida = false,
  onAplicarPendiente,
}: MarcaPendienteProps) {
  if (pendiente.status === 'none') return null
  if (pendiente.status === 'unknown') {
    return <Tag color="default">Cambio pendiente: desconocido</Tag>
  }
  const tarjetas =
    pendiente.affected_cards.length > 0
      ? ` Tarjetas afectadas: ${pendiente.affected_cards.join(', ')}.`
      : ''
  return (
    <Space size="small" wrap>
      <Tag color="orange">Cambio pendiente de aplicar</Tag>
      {protegida ? (
        <Typography.Text type="secondary">
          No se aplica hasta el siguiente reinicio de podpot.
        </Typography.Text>
      ) : onAplicarPendiente !== undefined && serviciosEnMarcha.length > 0 ? (
        <Popconfirm
          title={`¿Aplicar el cambio pendiente de ${contexto}?`}
          description={`Se reiniciarán solo los servicios afectados que ya corrían: ${serviciosEnMarcha.join(', ')}.${tarjetas} Un servicio parado no se levanta por aplicar.`}
          okText="Sí, aplicar"
          cancelText="Cancelar"
          onConfirm={() => onAplicarPendiente(serviciosEnMarcha, contexto)}
        >
          <Button
            size="small"
            aria-label={`Aplicar cambio pendiente de ${contexto}`}
          >
            Aplicar
          </Button>
        </Popconfirm>
      ) : (
        <Typography.Text type="secondary">
          Ningún servicio afectado está en marcha: se aplicará en su próximo arranque.
        </Typography.Text>
      )}
    </Space>
  )
}

/**
 * La política de una tarjeta o servicio, dicha sin mentir:
 * declarada, mezclada si mezcla, pendiente hasta recrear y
 * avisos del modelo. Sin política ni marca no pinta ruido.
 */
function MarcaPolitica({
  estado,
  pendientes,
  avisos,
}: {
  estado: string
  pendientes: number
  avisos: string[]
}) {
  if (estado === 'none' && pendientes === 0) return null
  return (
    <Space size="small" wrap>
      <Tag color={estado === 'mixed' || estado === 'unsupported' ? 'warning' : 'blue'}>
        AutoUpdate: {etiquetaDePolitica(estado)}
      </Tag>
      {pendientes > 0 && (
        <Tag color="orange">
          Política pendiente de aplicar
          {pendientes > 1 ? ` (${pendientes} servicios)` : ''}
        </Tag>
      )}
      {avisos.map((aviso) => (
        <Typography.Text key={aviso} type="secondary">
          {aviso}
        </Typography.Text>
      ))}
    </Space>
  )
}

/**
 * La marca de actualización disponible de la última
 * comprobación anotada: en servicio, y agregada con
 * conteo en su tarjeta. Sin marca no pinta ruido.
 */
function MarcaDisponible({ servicios }: { servicios: number }) {
  if (servicios === 0) return null
  return (
    <Tag color="green">
      Actualización disponible{servicios > 1 ? ` (${servicios} servicios)` : ''}
    </Tag>
  )
}

/**
 * La marca de actualización revertida con bloqueo vigente:
 * en servicio, y agregada con conteo en su tarjeta.
 */
function MarcaRevertida({ servicios }: { servicios: number }) {
  if (servicios === 0) return null
  return (
    <Tag color="volcano">
      Actualización revertida{servicios > 1 ? ` (${servicios} servicios)` : ''}
    </Tag>
  )
}

/**
 * La marca de observación vigente tras actualizar: en
 * servicio, y agregada con conteo en su tarjeta.
 */
function MarcaObservacion({ servicios }: { servicios: number }) {
  if (servicios === 0) return null
  return (
    <Tag color="blue">
      En observación{servicios > 1 ? ` (${servicios} servicios)` : ''}
    </Tag>
  )
}

/** La señal de vuelta en llano. */
function etiquetaDeSenal(senal: string): string {
  switch (senal) {
    case 'unit_failed':
      return 'unidad fallida'
    case 'restart_loop':
      return 'bucle de reinicios'
    case 'health_unhealthy':
      return 'healthcheck unhealthy'
    case 'manual':
      return 'cancelada a mano'
    default:
      return senal
  }
}

interface AccionesProps {
  unidad: QuadletUnit
  /** Tipo del modelo: container, volume, network, image o build. */
  kind: string
  estado: string
  bloqueado: boolean
  cargada: boolean | null
  archivoValido: boolean
  esServicio: boolean
  /** Afectados si es un recurso compartido: se listan al confirmar. */
  afectados?: string[]
  enCurso: string | null
  progresoPorUnidad: TrabajosEnCurso
  onAccion: PanelDelModeloProps['onAccion']
  onEditar: PanelDelModeloProps['onEditar']
  onVerRegistros: PanelDelModeloProps['onVerRegistros']
  /** Abre el diálogo de borrado por capas de esta entidad. */
  onBorrarEntidad?: (unidad: QuadletUnit) => void
  /** Abre el diálogo de Build de esta entidad, si es un `.build`. */
  onConstruirEntidad?: (unidad: QuadletUnit) => void
  /** Abre el diálogo de descarga de esta entidad, si es un `.image`. */
  onDescargarEntidad?: (unidad: QuadletUnit) => void
  /** Abre el diálogo de terminal de este servicio. */
  onAbrirTerminal?: (unidad: QuadletUnit) => void
}

/**
 * Acciones individuales de un servicio o recurso, con los bloqueos
 * dichos: lo que aún no se puede accionar se desactiva con su motivo
 * en el aviso del control, sin fingir que funciona.
 */
function AccionesDeEntidad({
  unidad,
  kind,
  estado,
  bloqueado,
  cargada,
  archivoValido,
  esServicio,
  afectados,
  enCurso,
  progresoPorUnidad,
  onAccion,
  onEditar,
  onVerRegistros,
  onBorrarEntidad,
  onConstruirEntidad,
  onDescargarEntidad,
  onAbrirTerminal,
}: AccionesProps) {
  const identidad = unidad.file_name
  const kinds = progresoPorUnidad[unidad.name] ?? []
  const operando = enCurso === unidad.name || enCurso === identidad || kinds.length > 0
  const enMarcha = ['running', 'starting', 'restarting'].includes(estado) ||
    (kind !== 'container' && unidad.active_state === 'active')
  const motivoBloqueo = !archivoValido
    ? 'El archivo tiene errores: no se actúa sobre datos no fiables'
    : bloqueado
      ? 'Bloqueado por una discrepancia: resuélvela antes de actuar'
      : cargada === false
        ? 'La unidad no está cargada en systemd: pendiente de daemon-reload'
        : null
  // La terminal manda sobre el contenedor real: la unidad no cargada no
  // bloquea por sí sola si el servicio está en marcha, como en el backend.
  const motivoTerminal = !esServicio
    ? null
    : unidad.protected
      ? 'Terminal bloqueada: esa shell correría junto al socket, el bus y los secretos'
      : !archivoValido
        ? 'Terminal no disponible: el archivo tiene errores'
        : bloqueado
          ? 'Terminal no disponible: bloqueado por una discrepancia'
          : operando
            ? 'Terminal no disponible: hay una acción en curso'
            : estado !== 'running'
              ? `Terminal no disponible: el servicio está ${
                  estado === 'stopped'
                    ? 'parado'
                    : estado === 'failed'
                      ? 'fallido'
                      : etiquetaDeEstado(estado).toLocaleLowerCase()
                }`
              : null
  // `.image` y `.build` ya se editan y borran como el resto: el bloqueo
  // que los esperaba hasta la página de creación se retiró en el PR 5.

  const { nombre: arrancar, icono: iconoArrancar } = iconoYAccion('start')
  const { nombre: parar, icono: iconoParar } = iconoYAccion('stop')
  const { nombre: reiniciar, icono: iconoReiniciar } = iconoYAccion('restart')
  const { nombre: editar, icono: iconoEditar } = iconoYAccion('edit')
  const { nombre: logs, icono: iconoLogs } = iconoYAccion('logs')
  const { nombre: borrar, icono: iconoBorrar } = iconoYAccion('borrar')
  const { nombre: terminal, icono: iconoTerminal } = iconoYAccion('terminal')

  // Un recurso compartido se acciona desde su ficha listando antes
  // las tarjetas y servicios afectados: nadie toca lo compartido sin
  // ver a quién más afecta.
  const conConfirmacion = (accion: AccionDeUnidad, boton: ReactNode) =>
    afectados !== undefined && afectados.length > 0 ? (
      <Popconfirm
        title={`¿${etiquetaDeAccion(accion)} el recurso compartido «${identidad}»?`}
        description={`Afecta a: ${afectados.join(', ')}.`}
        okText="Sí"
        cancelText="Cancelar"
        onConfirm={() => onAccion(unidad, accion)}
      >
        {boton}
      </Popconfirm>
    ) : (
      boton
    )

  return (
    <>
      {kinds.length > 0 && (
        <div
          role="status"
          aria-label={`Acción en curso en ${identidad}: ${kinds.map(etiquetaDeAccionEnCurso).join(', ')}`}
          className="podpot-tarjeta__progreso"
        >
          <Space size="small" wrap>
            <Spin size="small" aria-hidden="true" />
            {kinds.map((kindEnCurso, indice) => (
              <Tag color="processing" key={`${kindEnCurso}-${indice}`}>
                {etiquetaDeAccionEnCurso(kindEnCurso)}
              </Tag>
            ))}
          </Space>
        </div>
      )}
      <Space size="small" wrap className="podpot-tarjeta__acciones">
        {conConfirmacion(
          'start',
          <Tooltip title={motivoBloqueo ?? etiquetaDeAccion('start')}>
          <Button
            size="small"
            aria-label={arrancar(identidad)}
            disabled={operando || motivoBloqueo !== null || enMarcha}
            onClick={
              afectados !== undefined && afectados.length > 0
                ? undefined
                : () => onAccion(unidad, 'start')
            }
          >
            {iconoArrancar}
          </Button>
          </Tooltip>,
        )}
        {conConfirmacion(
          'stop',
          <Tooltip
            title={
              unidad.protected
              ? 'La unidad de podpot no se puede parar desde el panel'
              : (motivoBloqueo ?? etiquetaDeAccion('stop'))
          }
        >
          <Button
            size="small"
            aria-label={parar(identidad)}
            disabled={operando || unidad.protected || motivoBloqueo !== null || !enMarcha}
            onClick={
              afectados !== undefined && afectados.length > 0
                ? undefined
                : () => onAccion(unidad, 'stop')
            }
          >
            {iconoParar}
          </Button>
          </Tooltip>,
        )}
        {unidad.protected ? (
          <Popconfirm
            title={`¿Reiniciar la unidad de podpot «${identidad}»?`}
            description="El panel se cortará mientras podpot reinicia y volverá solo. Pedirá reautenticación si hace más de 15 minutos."
            okText="Sí, reiniciar"
            cancelText="Cancelar"
            onConfirm={() => onAccion(unidad, 'restart')}
          >
            <Tooltip title={motivoBloqueo ?? etiquetaDeAccion('restart')}>
              <Button
                size="small"
                aria-label={reiniciar(identidad)}
                disabled={operando || motivoBloqueo !== null}
              >
                {iconoReiniciar}
              </Button>
            </Tooltip>
          </Popconfirm>
        ) : (
          conConfirmacion(
            'restart',
            <Tooltip title={motivoBloqueo ?? etiquetaDeAccion('restart')}>
            <Button
              size="small"
              aria-label={reiniciar(identidad)}
              disabled={operando || motivoBloqueo !== null}
              onClick={
                afectados !== undefined && afectados.length > 0
                  ? undefined
                  : () => onAccion(unidad, 'restart')
              }
            >
              {iconoReiniciar}
            </Button>
            </Tooltip>,
          )
        )}
        <Tooltip
          title={
            unidad.protected
              ? 'Editar la Quadlet de podpot: validada, sin aplicar hasta el siguiente reinicio'
              : !archivoValido
                ? 'El archivo tiene errores: ábrelo en el editor para arreglarlo'
                : etiquetaDeAccion('edit')
          }
        >
          <Button
            size="small"
            aria-label={editar(identidad)}
            disabled={operando}
            onClick={() => onEditar(unidad)}
          >
            {iconoEditar}
          </Button>
        </Tooltip>
        {esServicio && (
          <Tooltip title={etiquetaDeAccion('logs')}>
            <Button
              size="small"
              aria-label={logs(identidad)}
              onClick={() => onVerRegistros(unidad)}
            >
              {iconoLogs}
            </Button>
          </Tooltip>
        )}
        {esServicio && onAbrirTerminal !== undefined && (
          <>
            <Tooltip title={motivoTerminal ?? etiquetaDeAccion('terminal')}>
              <Button
                size="small"
                aria-label={terminal(identidad)}
                disabled={motivoTerminal !== null}
                onClick={() => onAbrirTerminal(unidad)}
              >
                {iconoTerminal} Terminal
              </Button>
            </Tooltip>
            {motivoTerminal !== null && (
              <Typography.Text type="secondary">{motivoTerminal}</Typography.Text>
            )}
          </>
        )}
        {kind === 'build' && onConstruirEntidad !== undefined && (
          <Tooltip
            title={
              motivoBloqueo ??
              'Construye la imagen sin reiniciar ningún contenedor'
            }
          >
            <Button
              size="small"
              aria-label={`Construir ${identidad}`}
              disabled={operando || motivoBloqueo !== null}
              onClick={() => onConstruirEntidad(unidad)}
            >
              Construir
            </Button>
          </Tooltip>
        )}
        {kind === 'image' && onDescargarEntidad !== undefined && (
          <Tooltip
            title={
              motivoBloqueo ??
              'Descarga la imagen sin reiniciar ningún servicio'
            }
          >
            <Button
              size="small"
              aria-label={`Descargar ${identidad}`}
              disabled={operando || motivoBloqueo !== null}
              onClick={() => onDescargarEntidad(unidad)}
            >
              Descargar
            </Button>
          </Tooltip>
        )}
        {onBorrarEntidad !== undefined && (
          <Tooltip
            title={
              unidad.protected
                ? 'La Quadlet de podpot no se borra desde el panel'
                : etiquetaDeAccion('borrar')
            }
          >
            <Button
              size="small"
              danger
              aria-label={borrar(identidad)}
              disabled={operando || unidad.protected}
              onClick={() => onBorrarEntidad(unidad)}
            >
              {iconoBorrar}
            </Button>
          </Tooltip>
        )}
      </Space>
    </>
  )
}

function Dato({ etiqueta, valor }: { etiqueta: string; valor: string | undefined }) {
  if (valor === undefined || valor === '') return null
  return (
    <>
      <dt>{etiqueta}</dt>
      <dd>{valor}</dd>
    </>
  )
}

function Referencias({
  entidad,
  referencias,
  recursosPorId,
  alAbrirRecurso,
}: {
  entidad: string
  referencias: ReferenciaDelModelo[]
  recursosPorId: Map<string, RecursoDelModelo>
  alAbrirRecurso: (id: string) => void
}) {
  if (referencias.length === 0) return null
  return (
    <div>
      <Typography.Text strong>Referencias</Typography.Text>
      <ul className="podpot-referencias">
        {referencias.map((referencia, indice) => {
          const destino =
            referencia.target_id !== undefined
              ? recursosPorId.get(referencia.target_id)
              : undefined
          const esArchivo = referencia.kind === 'filesystem'
          const ruta = referencia.file_path ?? referencia.value
          const consulta = new URLSearchParams({
            key: referencia.key,
            value: referencia.value,
          }).toString()
          return (
            <li key={`${referencia.key}-${referencia.value}-${indice}`}>
              <code>
                {referencia.key}={referencia.value}
              </code>{' '}
              {destino !== undefined ? (
                <Button
                  type="link"
                  size="small"
                  aria-label={`Ficha del recurso ${destino.id}`}
                  onClick={() => alAbrirRecurso(destino.id)}
                >
                  {destino.id}
                </Button>
              ) : esArchivo && referencia.editable ? (
                <Link
                  to={`/editar-referencia/${encodeURIComponent(entidad)}?${consulta}`}
                  aria-label={`Editar archivo referenciado ${ruta} de ${entidad}`}
                >
                  Editar archivo
                </Link>
              ) : esArchivo && referencia.target_id !== undefined ? (
                <Link
                  to={`/editar/${encodeURIComponent(referencia.target_id)}`}
                  aria-label={`Editar Quadlet destino ${referencia.target_id}`}
                >
                  Editar Quadlet destino
                </Link>
              ) : (
                <span>{referencia.target_name ?? referencia.resolution}</span>
              )}
              {referencia.by_name && <Tag>por nombre</Tag>}
              {destino?.shared === true && (
                <Tag color="blue">compartido con {destino.shared_with.join(', ')}</Tag>
              )}
              {esArchivo && referencia.file_path !== undefined && (
                <div>
                  <Typography.Text type="secondary">{referencia.file_path}</Typography.Text>
                  {referencia.real_path !== undefined &&
                    referencia.real_path !== referencia.file_path && (
                      <Typography.Text type="secondary">
                        {' '}
                        → ruta real {referencia.real_path}
                      </Typography.Text>
                    )}
                </div>
              )}
              {esArchivo && !referencia.editable && referencia.unavailable_reason !== undefined && (
                <div>
                  <Typography.Text type="secondary">
                    {referencia.unavailable_reason}
                  </Typography.Text>
                  {referencia.missing_mount !== undefined && (
                    <div>
                      <Typography.Text type="secondary">
                        Montaje que falta: <code>{referencia.missing_mount}</code>
                      </Typography.Text>
                    </div>
                  )}
                </div>
              )}
            </li>
          )
        })}
      </ul>
    </div>
  )
}


function serviciosEnMarcha(
  modelo: InstantaneaDelModelo,
  afectados: string[],
): string[] {
  const porId = new Map(modelo.services.map((servicio) => [servicio.id, servicio]))
  return afectados.filter((id) => {
    const servicio = porId.get(id)
    return (
      servicio !== undefined &&
      ['running', 'starting', 'restarting'].includes(servicio.state)
    )
  })
}

interface AccionesDeTarjetaProps {
  tarjeta: TarjetaDelModelo
  servicios: ServicioDelModelo[]
  recursosPorId: Map<string, RecursoDelModelo>
  enCurso: string | null
  /** Trabajos activos que afectan a esta tarjeta. */
  trabajos?: TrabajoDeAccion[]
  onCancelarTrabajo?: (id: string) => void
  onAccionTarjeta: PanelDelModeloProps['onAccionTarjeta']
  onAplicarPendiente?: PanelDelModeloProps['onAplicarPendiente']
  /** Renombrar la tarjeta por su etiqueta, si se ofrece. */
  onRenombrar?: () => void
  /** Borrar la tarjeta por capas, si se ofrece. */
  onBorrarTarjeta?: () => void
  /** Down con lista exacta, si se ofrece. */
  onDown?: () => void
  /** Build de los `.build` referenciados, si se ofrece. */
  onBuild?: () => void
  /** Update manual de la tarjeta, si se ofrece. */
  onUpdate?: () => void
  /** Política de autoactualización de la tarjeta, si se ofrece. */
  onPolitica?: () => void
  /** Abrir el visor de logs de la tarjeta, si se ofrece. */
  onVerRegistrosTarjeta?: () => void
}

/**
 * Acciones de tarjeta: solo sus servicios, nunca los recursos.
 *
 * Parar pide confirmación listando los servicios y los recursos
 * compartidos que se respetan; la propia protegida no se para y su
 * reinicio avisa del corte. Si un servicio está bloqueado, el lote
 * se desactiva con el motivo: el backend tampoco ejecutaría nada.
 */
function AccionesDeTarjeta({
  tarjeta,
  servicios,
  recursosPorId,
  enCurso,
  trabajos = [],
  onCancelarTrabajo,
  onAccionTarjeta,
  onAplicarPendiente,
  onRenombrar,
  onBorrarTarjeta,
  onDown,
  onBuild,
  onUpdate,
  onPolitica,
  onVerRegistrosTarjeta,
}: AccionesDeTarjetaProps) {
  const operando = enCurso === tarjeta.id
  const bloqueado = servicios.find(
    (servicio) =>
      servicio.blocked || !servicio.file.valid || servicio.systemd.loaded === false,
  )
  const motivoBloqueo =
    bloqueado !== undefined
      ? `${bloqueado.id} está bloqueado: resuelve su discrepancia antes de accionar la tarjeta`
      : null
  const enMarcha = servicios.filter((servicio) =>
    ['running', 'starting', 'restarting'].includes(servicio.state),
  ).length
  const builds = tarjeta.resource_ids.filter(
    (id) => recursosPorId.get(id)?.kind === 'build',
  )
  const compartidos = tarjeta.shared_resource_ids.map((id) => {
    const recurso = recursosPorId.get(id)
    return recurso !== undefined && recurso.shared_with.length > 0
      ? `${id} (compartido con ${recurso.shared_with.join(', ')})`
      : id
  })

  const activos = trabajos.filter(
    (trabajo) =>
      (trabajo.state === 'queued' || trabajo.state === 'running') &&
      trabajo.card_ids.includes(tarjeta.id),
  )

  return (
    <Space size="small" wrap className="podpot-grupo__acciones">
      {activos.map((trabajo) => (
        <span
          key={trabajo.id}
          role="status"
          aria-label={
            trabajo.state === 'queued'
              ? `Trabajo en cola en la tarjeta ${tarjeta.name}: ${etiquetaDeAccionEnCurso(trabajo.kind)}`
              : `Trabajo en curso en la tarjeta ${tarjeta.name}: ${etiquetaDeAccionEnCurso(trabajo.kind)}`
          }
          className="podpot-tarjeta__progreso"
        >
          <Space size="small" wrap>
            {trabajo.state === 'running' && <Spin size="small" aria-hidden="true" />}
            <Tag color={trabajo.state === 'queued' ? 'default' : 'processing'}>
              {trabajo.state === 'queued'
                ? `En cola: ${etiquetaDeAccionEnCurso(trabajo.kind)}`
                : `En curso: ${etiquetaDeAccionEnCurso(trabajo.kind)}`}
            </Tag>
            {trabajo.state === 'queued' && onCancelarTrabajo !== undefined && (
              <Button
                size="small"
                aria-label={`Cancelar el trabajo en cola de la tarjeta ${tarjeta.name}`}
                onClick={() => onCancelarTrabajo(trabajo.id)}
              >
                Cancelar
              </Button>
            )}
          </Space>
        </span>
      ))}
      <Tooltip title={motivoBloqueo ?? 'Arranca solo los servicios de la tarjeta'}>
        <Button
          size="small"
          aria-label={`Arrancar todo en la tarjeta ${tarjeta.name}`}
          disabled={operando || motivoBloqueo !== null || enMarcha === servicios.length}
          onClick={() => onAccionTarjeta(tarjeta, 'start')}
        >
          Arrancar todo
        </Button>
      </Tooltip>
      <Popconfirm
        title={`¿Parar la tarjeta «${tarjeta.name}»?`}
        description={`Se paran sus servicios: ${tarjeta.service_ids.join(', ')}.${
          compartidos.length > 0
            ? ` Se respetan los recursos compartidos: ${compartidos.join(', ')}.`
            : ' Los recursos referenciados no se tocan.'
        }`}
        okText="Sí, parar"
        cancelText="Cancelar"
        onConfirm={() => onAccionTarjeta(tarjeta, 'stop')}
      >
        <Tooltip
          title={
            tarjeta.protected
              ? 'La tarjeta de podpot no se puede parar desde el panel'
              : (motivoBloqueo ?? 'Para solo los servicios de la tarjeta')
          }
        >
          <Button
            size="small"
            aria-label={`Parar todo en la tarjeta ${tarjeta.name}`}
            disabled={operando || tarjeta.protected || motivoBloqueo !== null || enMarcha === 0}
          >
            Parar todo
          </Button>
        </Tooltip>
      </Popconfirm>
      {onDown !== undefined && (
        <Tooltip
          title={
            tarjeta.protected
              ? 'La tarjeta de podpot no se puede bajar desde el panel'
              : 'Para la tarjeta y retira solo la red que ninguna otra usa, con lista exacta'
          }
        >
          <Button
            size="small"
            danger
            aria-label={
              tarjeta.protected
                ? `Down de la tarjeta ${tarjeta.name}: no disponible, es la tarjeta de podpot`
                : `Down de la tarjeta ${tarjeta.name}`
            }
            disabled={operando || tarjeta.protected}
            onClick={onDown}
          >
            Down
          </Button>
        </Tooltip>
      )}
      {onBuild !== undefined && (
        <>
          <Tooltip
            title={
              builds.length === 0
                ? 'La tarjeta no referencia ningún .build: no hay imagen que construir'
                : 'Construye las imágenes de los .build referenciados sin reiniciar ningún contenedor'
            }
          >
            <Button
              size="small"
              aria-label={
                builds.length === 0
                  ? `Build de la tarjeta ${tarjeta.name}: no disponible, no referencia ningún .build`
                  : `Build de la tarjeta ${tarjeta.name}`
              }
              disabled={operando || builds.length === 0}
              onClick={onBuild}
            >
              Build
            </Button>
          </Tooltip>
          {builds.length === 0 && (
            <Typography.Text type="secondary">
              Sin .build referenciado
            </Typography.Text>
          )}
        </>
      )}
      {onUpdate !== undefined && (
        <Tooltip
          title={
            tarjeta.protected
              ? 'Actualiza la tarjeta de podpot: si la imagen cambió, el panel se cortará unos segundos y pedirá reautenticación reciente'
              : 'Descarga y construye las imágenes y reinicia solo lo que corría y cambió, con lista exacta'
          }
        >
          <Button
            size="small"
            aria-label={`Update de la tarjeta ${tarjeta.name}`}
            disabled={operando}
            onClick={onUpdate}
          >
            Update
          </Button>
        </Tooltip>
      )}
      {tarjeta.protected ? (
        <Popconfirm
          title={`¿Reiniciar la tarjeta de podpot «${tarjeta.name}»?`}
          description="El panel se cortará mientras podpot reinicia y volverá solo. Pedirá reautenticación si hace más de 15 minutos."
          okText="Sí, reiniciar"
          cancelText="Cancelar"
          onConfirm={() => onAccionTarjeta(tarjeta, 'restart')}
        >
          <Tooltip title={motivoBloqueo ?? 'Reinicia solo los servicios de la tarjeta'}>
            <Button
              size="small"
              aria-label={`Reiniciar todo en la tarjeta ${tarjeta.name}`}
              disabled={operando || motivoBloqueo !== null}
            >
              Reiniciar todo
            </Button>
          </Tooltip>
        </Popconfirm>
      ) : (
        <Tooltip title={motivoBloqueo ?? 'Reinicia solo los servicios de la tarjeta'}>
          <Button
            size="small"
            aria-label={`Reiniciar todo en la tarjeta ${tarjeta.name}`}
            disabled={operando || motivoBloqueo !== null}
            onClick={() => onAccionTarjeta(tarjeta, 'restart')}
          >
            Reiniciar todo
          </Button>
        </Tooltip>
      )}
      {onPolitica !== undefined && (
        <Tooltip title="Ver y cambiar la política AutoUpdate= de la tarjeta, con plan exacto y sin reiniciar">
          <Button
            size="small"
            aria-label={`Política de la tarjeta ${tarjeta.name}`}
            disabled={operando}
            onClick={onPolitica}
          >
            Política
          </Button>
        </Tooltip>
      )}
      {onVerRegistrosTarjeta !== undefined && (
        <Button
          size="small"
          aria-label={`Logs de la tarjeta ${tarjeta.name}`}
          onClick={onVerRegistrosTarjeta}
        >
          Logs
        </Button>
      )}
      {onBorrarTarjeta !== undefined && (
        <Tooltip
          title={
            tarjeta.protected
              ? 'La tarjeta de podpot no se borra desde el panel'
              : 'Borra sus servicios conservando volúmenes, redes e imágenes'
          }
        >
          <Button
            size="small"
            danger
            aria-label={`Borrar la tarjeta ${tarjeta.name}`}
            disabled={operando || tarjeta.protected}
            onClick={onBorrarTarjeta}
          >
            Borrar tarjeta
          </Button>
        </Tooltip>
      )}
      {!tarjeta.own_card && !tarjeta.protected && onRenombrar !== undefined && (
        <Button
          size="small"
          aria-label={`Renombrar la tarjeta ${tarjeta.name}`}
          disabled={operando}
          onClick={onRenombrar}
        >
          Renombrar tarjeta
        </Button>
      )}
      <MarcaPendiente
        pendiente={tarjeta.pending_change}
        contexto={`la tarjeta ${tarjeta.name}`}
        serviciosEnMarcha={servicios
          .filter(
            (servicio) =>
              tarjeta.pending_change.affected_services.includes(servicio.id) &&
              ['running', 'starting', 'restarting'].includes(servicio.state),
          )
          .map((servicio) => servicio.id)}
        protegida={tarjeta.protected}
        onAplicarPendiente={onAplicarPendiente}
      />
      {motivoBloqueo !== null && (
        <Typography.Text type="secondary">{motivoBloqueo}</Typography.Text>
      )}
    </Space>
  )
}

/** Cifras y gráfica de una tarjeta desde la instantánea de consumo. */
function ConsumoDeTarjeta({
  tarjeta,
  consumo,
  conGrafica = false,
}: {
  tarjeta: TarjetaDelModelo
  consumo: InstantaneaDeConsumo | null
  conGrafica?: boolean
}) {
  const agregado = consumo?.cards.find((candidata) => candidata.id === tarjeta.id)
  return (
    <Consumo
      contexto={`la tarjeta ${tarjeta.name}`}
      esperando={consumo === null}
      cpuPercent={agregado?.cpu_percent}
      memoryBytes={agregado?.memory_bytes}
      memoryLimitBytes={agregado?.memory_limit_bytes}
      motivo={
        agregado !== undefined && agregado.services_running === 0
          ? 'Sin consumo: ningún servicio en marcha.'
          : undefined
      }
      parcial={
        agregado?.partial === true
          ? {
              enMarcha: agregado.services_running,
              conMuestra: agregado.services_with_sample,
              conCpu: agregado.services_with_cpu,
            }
          : null
      }
      historia={agregado?.history ?? []}
      conGrafica={conGrafica}
    />
  )
}

/** Cifras de un servicio o externo desde la instantánea de consumo. */
function ConsumoDeContenedor({
  contexto,
  consumo,
  id,
  clase,
  conGrafica = false,
}: {
  contexto: string
  consumo: InstantaneaDeConsumo | null
  id: string
  clase: 'services' | 'externals'
  conGrafica?: boolean
}) {
  const muestra = consumo?.[clase].find((candidata) => candidata.id === id)
  return (
    <Consumo
      contexto={contexto}
      esperando={consumo === null}
      cpuPercent={muestra?.cpu_percent}
      memoryBytes={muestra?.memory_bytes}
      memoryLimitBytes={muestra?.memory_limit_bytes}
      motivo={muestra?.reason}
      historia={muestra?.history ?? []}
      conGrafica={conGrafica}
    />
  )
}

interface FichaProps {
  seleccion: Seleccion | null
  modelo: InstantaneaDelModelo
  alCerrar: () => void
  alSeleccionar: (seleccion: Seleccion) => void
  acciones: Omit<AccionesProps, 'unidad' | 'kind' | 'estado' | 'bloqueado' | 'cargada' | 'archivoValido' | 'esServicio' | 'afectados'>
  trabajos?: TrabajoDeAccion[]
  onCancelarTrabajo?: (id: string) => void
  onAccionTarjeta: PanelDelModeloProps['onAccionTarjeta']
  onInspeccionar?: PanelDelModeloProps['onInspeccionar']
  onAplicarPendiente?: PanelDelModeloProps['onAplicarPendiente']
  onRestaurarCopia?: PanelDelModeloProps['onRestaurarCopia']
  onMoverServicio?: (servicio: ServicioDelModelo) => void
  onRenombrarTarjeta?: (tarjeta: TarjetaDelModelo) => void
  onBorrarTarjeta?: (tarjeta: TarjetaDelModelo) => void
  onDownTarjeta?: (tarjeta: TarjetaDelModelo) => void
  onBuildTarjeta?: (tarjeta: TarjetaDelModelo) => void
  onUpdateTarjeta?: (tarjeta: TarjetaDelModelo) => void
  onPoliticaTarjeta?: (tarjeta: TarjetaDelModelo) => void
  onPoliticaServicio?: (servicio: ServicioDelModelo) => void
  onVueltaAtrasServicio?: (
    servicio: ServicioDelModelo,
    modo: 'rollback' | 'discard',
  ) => void
  onVerRegistrosTarjeta?: PanelDelModeloProps['onVerRegistrosTarjeta']
  consumo?: InstantaneaDeConsumo | null
}

/** Ficha de tarjeta, servicio o recurso con las tres verdades. */
function Ficha({ seleccion, modelo, alCerrar, alSeleccionar, acciones, trabajos, onCancelarTrabajo, onAccionTarjeta, onInspeccionar, onAplicarPendiente, onRestaurarCopia, onMoverServicio, onRenombrarTarjeta, onBorrarTarjeta, onDownTarjeta, onBuildTarjeta, onUpdateTarjeta, onPoliticaTarjeta, onPoliticaServicio, onVueltaAtrasServicio, onVerRegistrosTarjeta, consumo }: FichaProps) {
  const recursosPorId = new Map(modelo.resources.map((recurso) => [recurso.id, recurso]))
  const serviciosPorId = new Map(modelo.services.map((servicio) => [servicio.id, servicio]))

  if (seleccion === null) return null

  if (seleccion.tipo === 'tarjeta') {
    const tarjeta = modelo.cards.find((candidata) => candidata.id === seleccion.id)
    if (tarjeta === undefined) return null
    return (
      <Modal
        open
        title={`Tarjeta ${tarjeta.name}`}
        onCancel={alCerrar}
        footer={<Button onClick={alCerrar}>Cerrar</Button>}
      >
        <Space size="small" wrap>
          <Estado estado={tarjeta.state} />
          {tarjeta.own_card && <Tag>Tarjeta propia sin etiqueta</Tag>}
          {tarjeta.protected && <Tag color="gold">Unidad de podpot · protegida</Tag>}
        </Space>
        <MarcaPolitica
          estado={tarjeta.auto_update_policy.status}
          pendientes={tarjeta.auto_update_policy.pending_services.length}
          avisos={tarjeta.auto_update_policy.warnings}
        />
        <MarcaDisponible servicios={tarjeta.update_available_services.length} />
        <MarcaRevertida servicios={tarjeta.reverted_services.length} />
        <MarcaObservacion servicios={tarjeta.observed_services.length} />
        <AccionesDeTarjeta
          tarjeta={tarjeta}
          servicios={modelo.services.filter((servicio) => servicio.card_id === tarjeta.id)}
          recursosPorId={recursosPorId}
          enCurso={acciones.enCurso}
          trabajos={trabajos}
          onCancelarTrabajo={onCancelarTrabajo}
          onAccionTarjeta={onAccionTarjeta}
          onAplicarPendiente={onAplicarPendiente}
          onRenombrar={
            onRenombrarTarjeta !== undefined
              ? () => onRenombrarTarjeta(tarjeta)
              : undefined
          }
          onBorrarTarjeta={
            onBorrarTarjeta !== undefined
              ? () => onBorrarTarjeta(tarjeta)
              : undefined
          }
          onDown={
            onDownTarjeta !== undefined
              ? () => onDownTarjeta(tarjeta)
              : undefined
          }
          onBuild={
            onBuildTarjeta !== undefined
              ? () => onBuildTarjeta(tarjeta)
              : undefined
          }
          onUpdate={
            onUpdateTarjeta !== undefined
              ? () => onUpdateTarjeta(tarjeta)
              : undefined
          }
          onPolitica={
            onPoliticaTarjeta !== undefined
              ? () => onPoliticaTarjeta(tarjeta)
              : undefined
          }
          onVerRegistrosTarjeta={
            onVerRegistrosTarjeta !== undefined
              ? () => onVerRegistrosTarjeta(tarjeta)
              : undefined
          }
        />
        {consumo !== undefined && (
          <ConsumoDeTarjeta tarjeta={tarjeta} consumo={consumo} conGrafica />
        )}
        {!tarjeta.own_card && (
          <p>
            <Link
              to={`/crear?camino=servicio&tarjeta=${encodeURIComponent(tarjeta.name)}`}
              aria-label={`Crear servicio en la tarjeta ${tarjeta.name}`}
              className="podpot-atajo-creacion"
            >
              Crear servicio en esta tarjeta
            </Link>
          </p>
        )}
        <Typography.Text strong>Servicios</Typography.Text>
        <ul className="podpot-referencias">
          {tarjeta.service_ids.map((id) => (
            <li key={id}>
              <Button
                type="link"
                size="small"
                aria-label={`Ficha del servicio ${id}`}
                onClick={() => alSeleccionar({ tipo: 'servicio', id })}
              >
                {id}
              </Button>{' '}
              <Estado estado={serviciosPorId.get(id)?.state ?? 'unknown'} />
            </li>
          ))}
        </ul>
        {tarjeta.resource_ids.length > 0 && (
          <>
            <Typography.Text strong>Recursos referenciados</Typography.Text>
            <ul className="podpot-referencias">
              {tarjeta.resource_ids.map((id) => (
                <li key={id}>
                  <Button
                    type="link"
                    size="small"
                    aria-label={`Ficha del recurso ${id}`}
                    onClick={() => alSeleccionar({ tipo: 'recurso', id })}
                  >
                    {id}
                  </Button>
                  {tarjeta.shared_resource_ids.includes(id) && (
                    <Tag color="blue">compartido</Tag>
                  )}
                </li>
              ))}
            </ul>
          </>
        )}
        <Discrepancias discrepancias={tarjeta.discrepancies} />
      </Modal>
    )
  }

  const entidad =
    seleccion.tipo === 'servicio'
      ? serviciosPorId.get(seleccion.id)
      : recursosPorId.get(seleccion.id)
  if (entidad === undefined) return null
  const esServicio = seleccion.tipo === 'servicio'
  const servicio = esServicio ? (entidad as ServicioDelModelo) : null
  const recurso = esServicio ? null : (entidad as RecursoDelModelo)
  const unidad = servicio !== null ? unidadDeServicio(servicio) : unidadDeRecurso(recurso!)

  return (
    <Modal
      open
      title={`Ficha de ${entidad.id}`}
      onCancel={alCerrar}
      footer={<Button onClick={alCerrar}>Cerrar</Button>}
    >
      <Space size="small" wrap>
        <Estado estado={entidad.state} />
        {servicio?.protected === true && <Tag color="gold">Unidad de podpot · protegida</Tag>}
        {recurso?.shared === true && (
          <Tag color="blue">Compartido con {recurso.shared_with.join(', ')}</Tag>
        )}
      </Space>
      <dl className="podpot-tarjeta__datos">
        <Dato etiqueta="Archivo" valor={entidad.file.path} />
        <Dato etiqueta="Tipo" valor={entidad.file.kind} />
        <Dato etiqueta="Unidad systemd" valor={entidad.systemd.expected_unit} />
        <Dato
          etiqueta="Unidad cargada"
          valor={
            entidad.systemd.loaded === null
              ? 'desconocido: la capa systemd no respondió'
              : entidad.systemd.loaded
                ? 'sí'
                : 'no'
          }
        />
        <Dato etiqueta="Estado systemd" valor={entidad.systemd.active_state} />
        <Dato etiqueta="Sub-estado" valor={entidad.systemd.sub_state} />
        <Dato etiqueta="Objeto real esperado" valor={entidad.podman.expected_name} />
        <Dato etiqueta="Objeto real" valor={entidad.podman.name} />
        <Dato
          etiqueta="Existe en Podman"
          valor={
            entidad.podman.present === null
              ? 'desconocido: la capa Podman no respondió'
              : entidad.podman.present
                ? 'sí'
                : 'no'
          }
        />
        <Dato etiqueta="Estado real" valor={entidad.podman.state} />
        <Dato etiqueta="Imagen" valor={entidad.image} />
        <Dato etiqueta="Digest" valor={entidad.podman.image_digest} />
        <Dato
          etiqueta="AutoUpdate declarada"
          valor={
            servicio === null
              ? undefined
              : servicio.auto_update_policy.declared === 'unsupported'
                ? `${servicio.auto_update ?? ''} (no soportada)`
                : etiquetaDePolitica(servicio.auto_update_policy.declared)
          }
        />
        <Dato
          etiqueta="AutoUpdate efectiva"
          valor={
            servicio === null
              ? undefined
              : servicio.auto_update_policy.effective === null
                ? 'desconocida: sin contenedor que la diga'
                : etiquetaDePolitica(servicio.auto_update_policy.effective)
          }
        />
        <Dato etiqueta="LogDriver" valor={servicio?.log_driver} />
        <Dato etiqueta="Tarjeta" valor={servicio?.card_name} />
      </dl>
      {servicio !== null && consumo !== undefined && (
        <ConsumoDeContenedor
          contexto={servicio.id}
          consumo={consumo}
          id={servicio.id}
          clase="services"
          conGrafica
        />
      )}
      {entidad.file.errors.length > 0 && (
        <Alert
          type="error"
          showIcon
          message="El archivo tiene errores"
          description={entidad.file.errors.join(' ')}
          style={{ marginBottom: 12 }}
        />
      )}
      {recurso !== null && (
        <div>
          <Typography.Text strong>Quién lo usa</Typography.Text>
          {recurso.used_by.length === 0 ? (
            <Typography.Paragraph>Sin uso: ningún servicio lo referencia.</Typography.Paragraph>
          ) : (
            <ul className="podpot-referencias">
              {recurso.used_by.map((uso) => (
                <li key={`${uso.service_id}-${uso.card_id}`}>
                  <Button
                    type="link"
                    size="small"
                    aria-label={`Ficha del servicio ${uso.service_id}`}
                    onClick={() => alSeleccionar({ tipo: 'servicio', id: uso.service_id })}
                  >
                    {uso.service_id}
                  </Button>{' '}
                  en la tarjeta {uso.card_name}
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      <Referencias
        entidad={entidad.id}
        referencias={entidad.references}
        recursosPorId={recursosPorId}
        alAbrirRecurso={(id) => alSeleccionar({ tipo: 'recurso', id })}
      />
      <Discrepancias discrepancias={entidad.discrepancies} />
      <MarcaPendiente
        pendiente={entidad.pending_change}
        contexto={entidad.id}
        serviciosEnMarcha={serviciosEnMarcha(
          modelo,
          entidad.pending_change.affected_services,
        )}
        protegida={servicio?.protected === true}
        onAplicarPendiente={onAplicarPendiente}
      />
      <CopiasPrevias archivo={entidad.id} alRestaurar={onRestaurarCopia} />
      <AccionesDeEntidad
        {...acciones}
        unidad={unidad}
        kind={entidad.file.kind}
        estado={entidad.state}
        bloqueado={entidad.blocked}
        cargada={entidad.systemd.loaded}
        archivoValido={entidad.file.valid}
        esServicio={esServicio}
        afectados={
          recurso?.shared === true
            ? recurso.used_by.map((uso) => `${uso.service_id} (${uso.card_name})`)
            : undefined
        }
      />
      {servicio !== null && (
        <MarcaPolitica
          estado={servicio.auto_update_policy.declared}
          pendientes={servicio.auto_update_policy.pending ? 1 : 0}
          avisos={servicio.auto_update_policy.warnings}
        />
      )}
      {servicio !== null && (
        <MarcaDisponible servicios={servicio.update_available ? 1 : 0} />
      )}
      {servicio !== null && (
        <MarcaRevertida servicios={servicio.update_reverted ? 1 : 0} />
      )}
      {servicio !== null && (
        <MarcaObservacion
          servicios={servicio.observation.status === 'watching' ? 1 : 0}
        />
      )}
      {servicio !== null && servicio.observation.status !== 'none' && (
        <div style={{ marginTop: 8 }}>
          <Typography.Text strong>Observación tras actualizar</Typography.Text>
          <Typography.Paragraph type="secondary">
            {servicio.observation.status === 'watching' &&
              servicio.observation.until_ms !== undefined &&
              `En ventana hasta las ${new Date(servicio.observation.until_ms).toLocaleTimeString()}: si la imagen nueva rompe el servicio, podpot volverá atrás solo. `}
            {servicio.observation.status === 'cancelled' &&
              'Observación cancelada a mano: parar o reiniciar durante la ventana deja la vuelta atrás en manos de la persona. '}
            {servicio.observation.status === 'reverted_auto' &&
              `Revertida automática${servicio.observation.signal !== undefined ? ` por ${etiquetaDeSenal(servicio.observation.signal)}` : ''}. `}
            {servicio.observation.message}
          </Typography.Paragraph>
        </div>
      )}
      {servicio !== null && onVueltaAtrasServicio !== undefined && (
        <div style={{ marginTop: 8 }}>
          <Typography.Text strong>Vuelta atrás</Typography.Text>
          {servicio.rollback.message !== undefined && (
            <Typography.Paragraph type="secondary">
              {servicio.rollback.message}
              {servicio.rollback.candidate_digest !== undefined &&
                ` Candidata: ${servicio.rollback.candidate_digest}.`}
            </Typography.Paragraph>
          )}
          {(servicio.rollback.status === 'reverted' ||
            servicio.rollback.status === 'available') &&
            (servicio.auto_update_policy.effective === 'registry' ||
              servicio.auto_update_policy.effective === 'local') && (
              <Alert
                type="warning"
                showIcon
                message="El temporizador nativo de Podman no obedece el bloqueo de podpot: puede reintentar la candidata. Quita la política o para el temporizador si no quieres que lo haga."
                style={{ marginBottom: 8 }}
              />
            )}
          <Button
            size="small"
            aria-label={`Volver atrás ${servicio.id}`}
            disabled={servicio.rollback.status !== 'available'}
            onClick={() => onVueltaAtrasServicio(servicio, 'rollback')}
            style={{ marginRight: 8 }}
          >
            Volver atrás
          </Button>
          <Button
            size="small"
            aria-label={`Descartar la vuelta atrás de ${servicio.id}`}
            disabled={
              servicio.rollback.status !== 'available' &&
              servicio.rollback.status !== 'reverted'
            }
            onClick={() => onVueltaAtrasServicio(servicio, 'discard')}
          >
            Descartar la vuelta atrás
          </Button>
        </div>
      )}
      {servicio !== null && onPoliticaServicio !== undefined && (
        <Button
          size="small"
          aria-label={`Política de ${servicio.id}`}
          onClick={() => onPoliticaServicio(servicio)}
          style={{ marginTop: 8, marginRight: 8 }}
        >
          Política
        </Button>
      )}
      {servicio !== null && !servicio.protected && onMoverServicio !== undefined && (
        <Button
          size="small"
          aria-label={`Mover ${servicio.id} de tarjeta`}
          onClick={() => onMoverServicio(servicio)}
          style={{ marginTop: 8, marginRight: 8 }}
        >
          Mover de tarjeta
        </Button>
      )}
      {onInspeccionar !== undefined && unidad.kind !== null && (
        <Button
          size="small"
          aria-label={`Inspeccionar definición de ${entidad.id}`}
          onClick={() => onInspeccionar(unidad)}
          style={{ marginTop: 8 }}
        >
          Inspeccionar definición
        </Button>
      )}
    </Modal>
  )
}

/**
 * La casa según el modelo: tarjetas, recursos, externos y no
 * gobernados, con filtros en una línea y capas degradadas a la vista.
 *
 * Presentacional salvo las copias previas de la ficha y el diálogo
 * de mover o renombrar, que hablan con la API del editor. Las
 * acciones individuales y de tarjeta se delegan a la página; la
 * tarjeta solo acciona sus servicios, nunca los recursos
 * referenciados. Mover y renombrar reescriben solo la etiqueta con
 * plan exacto confirmado; la propia de podpot no ofrece ni lo uno
 * ni lo otro.
 */
export function PanelDelModelo({
  modelo,
  cargando,
  onAccion,
  onAccionTarjeta,
  onEditar,
  onAplicarPendiente,
  onRestaurarCopia,
  onEtiquetaTerminada,
  onReautenticar,
  onTerminalCerrada,
  onVerRegistros,
  onVerRegistrosTarjeta,
  onBorradoTerminado,
  onDownTerminado,
  onBuildTerminado,
  onUpdateTerminado,
  onPoliticaTerminada,
  onInspeccionar,
  busquedaInicial = '',
  enCurso = null,
  progresoPorUnidad = {},
  trabajos = [],
  onCancelarTrabajo,
  consumo,
}: PanelDelModeloProps) {
  const [busqueda, setBusqueda] = useState(busquedaInicial)
  const [tipo, setTipo] = useState<string | null>(null)
  const [estado, setEstado] = useState<string | null>(null)
  const [seleccion, setSeleccion] = useState<Seleccion | null>(null)
  const [dialogoBorrado, setDialogoBorrado] = useState<
    | { tipo: 'tarjeta'; id: string; nombre: string }
    | { tipo: 'entidad'; id: string; nombre: string }
    | null
  >(null)
  const [dialogoDown, setDialogoDown] = useState<{
    id: string
    nombre: string
  } | null>(null)
  const [dialogoBuild, setDialogoBuild] = useState<{
    destino: 'tarjeta' | 'entidad'
    id: string
    nombre: string
  } | null>(null)
  const [dialogoUpdate, setDialogoUpdate] = useState<{
    destino: 'tarjeta' | 'entidad'
    id: string
    nombre: string
  } | null>(null)
  const [dialogoTerminal, setDialogoTerminal] = useState<string | null>(null)
  const [dialogoVuelta, setDialogoVuelta] = useState<{
    id: string
    nombre: string
    modo: 'rollback' | 'discard'
  } | null>(null)
  const [dialogoPolitica, setDialogoPolitica] = useState<
    | { destino: 'tarjeta'; tarjeta: TarjetaDelModelo }
    | { destino: 'servicio'; servicio: ServicioDelModelo }
    | null
  >(null)
  const [dialogoEtiqueta, setDialogoEtiqueta] = useState<
    | { tipo: 'mover'; servicio: ServicioDelModelo }
    | { tipo: 'renombrar'; tarjeta: TarjetaDelModelo }
    | null
  >(null)

  const filtrado = useMemo(
    () =>
      modelo === undefined
        ? null
        : filtrarModelo(modelo, { busqueda, tipo, estado }),
    [modelo, busqueda, tipo, estado],
  )
  const tipos = useMemo(() => (modelo === undefined ? [] : tiposDelModelo(modelo)), [modelo])
  const estados = useMemo(
    () => (modelo === undefined ? [] : estadosDelModelo(modelo)),
    [modelo],
  )
  const recursosPorId = useMemo(
    () => new Map((modelo?.resources ?? []).map((recurso) => [recurso.id, recurso])),
    [modelo],
  )

  if (cargando && modelo === undefined) {
    return (
      <div role="status" aria-label="Cargando quadlets">
        <Space size="small">
          <Spin size="small" aria-hidden="true" />
          <span>Cargando quadlets…</span>
        </Space>
      </div>
    )
  }
  if (modelo === undefined || filtrado === null) return null

  const capasDegradadas = (
    [
      ['archivos', modelo.layers.files],
      ['systemd', modelo.layers.systemd],
      ['Podman', modelo.layers.podman],
    ] as const
  ).filter(([, capa]) => capa.status !== 'ok')

  const acciones = {
    enCurso,
    progresoPorUnidad,
    onAccion,
    onEditar,
    onVerRegistros,
    onBorrarEntidad:
      onBorradoTerminado !== undefined
        ? (unidad: QuadletUnit) =>
            setDialogoBorrado({
              tipo: 'entidad',
              id: unidad.file_name,
              nombre: unidad.file_name,
            })
        : undefined,
    onConstruirEntidad:
      onBuildTerminado !== undefined
        ? (unidad: QuadletUnit) =>
            setDialogoBuild({
              destino: 'entidad',
              id: unidad.file_name,
              nombre: unidad.file_name,
            })
        : undefined,
    onDescargarEntidad:
      onUpdateTerminado !== undefined
        ? (unidad: QuadletUnit) =>
            setDialogoUpdate({
              destino: 'entidad',
              id: unidad.file_name,
              nombre: unidad.file_name,
            })
        : undefined,
    onAbrirTerminal: (unidad: QuadletUnit) => setDialogoTerminal(unidad.file_name),
  }
  const hayFiltros = busqueda.trim() !== '' || tipo !== null || estado !== null
  const vacio =
    filtrado.tarjetas.length === 0 &&
    filtrado.recursos.length === 0 &&
    filtrado.externos.length === 0 &&
    filtrado.noGobernados.length === 0

  return (
    <div className="podpot-modelo">
      <div className="podpot-filtros" role="group" aria-label="Filtros del panel">
        <input
          type="text"
          aria-label="Buscar en el panel"
          placeholder="Buscar tarjeta, servicio, recurso o archivo"
          value={busqueda}
          onChange={(evento) => setBusqueda(evento.target.value)}
          className="podpot-filtros__busqueda"
        />
        <Select<string>
          aria-label="Filtrar por tipo"
          allowClear
          placeholder="Filtrar por tipo"
          style={{ minWidth: 180 }}
          value={tipo ?? undefined}
          options={tipos.map((valor) => ({
            label: ETIQUETAS_DE_TIPO[valor] ?? valor,
            value: valor,
          }))}
          onChange={(valor) => setTipo(valor ?? null)}
        />
        <Select<string>
          aria-label="Filtrar por estado"
          allowClear
          placeholder="Filtrar por estado"
          style={{ minWidth: 200 }}
          value={estado ?? undefined}
          options={estados.map((valor) => ({ label: etiquetaDeEstado(valor), value: valor }))}
          onChange={(valor) => setEstado(valor ?? null)}
        />
      </div>

      {capasDegradadas.map(([nombre, capa]) => (
        <Alert
          key={nombre}
          type="warning"
          showIcon
          message={`Capa ${nombre} degradada`}
          description={
            capa.message ??
            'Esta capa no respondió; el resto de la instantánea se sigue enseñando sin inventar su contenido.'
          }
          style={{ marginBottom: 12 }}
        />
      ))}

      {consumo !== undefined && consumo !== null && consumo.status !== 'ok' && (
        <Alert
          type="warning"
          showIcon
          message="Consumo degradado"
          description={
            consumo.message ??
            'El canal de consumo no responde; el resto del panel sigue habitable sin cifras inventadas.'
          }
          style={{ marginBottom: 12 }}
        />
      )}

      {vacio ? (
        <Empty
          description={
            hayFiltros ? 'No hay quadlets que coincidan con los filtros' : 'No hay quadlets'
          }
        />
      ) : (
        <>
          {filtrado.tarjetas.length > 0 && (
            <section aria-label="Tarjetas" className="podpot-zona">
              <Typography.Title level={2}>Tarjetas</Typography.Title>
              <div role="list" aria-label="Tarjetas del modelo" className="podpot-listado">
                {filtrado.tarjetas.map(({ tarjeta, servicios }) => {
                  const enMarcha = servicios.filter((servicio) =>
                    ['running', 'starting', 'restarting'].includes(servicio.state),
                  ).length
                  return (
                    <article
                      key={tarjeta.id}
                      role="listitem"
                      aria-label={`Tarjeta ${tarjeta.name}`}
                      className="podpot-grupo podpot-tarjeta-grande"
                    >
                      <div className="podpot-grupo__barra">
                        <button
                          type="button"
                          className="podpot-grupo__cabecera"
                          aria-label={`Detalle de la tarjeta ${tarjeta.name}`}
                          onClick={() => setSeleccion({ tipo: 'tarjeta', id: tarjeta.id })}
                        >
                          <span>{tarjeta.name}</span>
                          <Typography.Text type="secondary">
                            {servicios.length}{' '}
                            {servicios.length === 1 ? 'servicio' : 'servicios'}
                          </Typography.Text>
                        </button>
                        <span
                          role="status"
                          aria-label={`Tarjeta ${tarjeta.name}: ${enMarcha} de ${servicios.length} servicios en marcha, estado ${etiquetaDeEstado(tarjeta.state)}`}
                          className="podpot-grupo__indicador"
                        >
                          <Estado estado={tarjeta.state} />
                          <span className="podpot-grupo__contador">
                            ({enMarcha}/{servicios.length})
                          </span>
                        </span>
                      </div>
                      <Space size="small" wrap>
                        {tarjeta.own_card && <Tag>Tarjeta propia sin etiqueta</Tag>}
                        {tarjeta.protected && (
                          <Tag color="gold">Unidad de podpot · protegida</Tag>
                        )}
                      </Space>
                      <MarcaPolitica
                        estado={tarjeta.auto_update_policy.status}
                        pendientes={tarjeta.auto_update_policy.pending_services.length}
                        avisos={tarjeta.auto_update_policy.warnings}
                      />
                      <MarcaDisponible
                        servicios={tarjeta.update_available_services.length}
                      />
                      <MarcaRevertida servicios={tarjeta.reverted_services.length} />
                      <MarcaObservacion servicios={tarjeta.observed_services.length} />
                      <AccionesDeTarjeta
                        tarjeta={tarjeta}
                        servicios={modelo.services.filter(
                          (servicio) => servicio.card_id === tarjeta.id,
                        )}
                        recursosPorId={recursosPorId}
                        enCurso={enCurso}
                        trabajos={trabajos}
                        onCancelarTrabajo={onCancelarTrabajo}
                        onAccionTarjeta={onAccionTarjeta}
                        onAplicarPendiente={onAplicarPendiente}
                        onRenombrar={
                          onEtiquetaTerminada !== undefined
                            ? () => setDialogoEtiqueta({ tipo: 'renombrar', tarjeta })
                            : undefined
                        }
                        onBorrarTarjeta={
                          onBorradoTerminado !== undefined
                            ? () =>
                                setDialogoBorrado({
                                  tipo: 'tarjeta',
                                  id: tarjeta.id,
                                  nombre: tarjeta.name,
                                })
                            : undefined
                        }
                        onDown={
                          onDownTerminado !== undefined
                            ? () =>
                                setDialogoDown({
                                  id: tarjeta.id,
                                  nombre: tarjeta.name,
                                })
                            : undefined
                        }
                        onBuild={
                          onBuildTerminado !== undefined
                            ? () =>
                                setDialogoBuild({
                                  destino: 'tarjeta',
                                  id: tarjeta.id,
                                  nombre: tarjeta.name,
                                })
                            : undefined
                        }
                        onUpdate={
                          onUpdateTerminado !== undefined
                            ? () =>
                                setDialogoUpdate({
                                  destino: 'tarjeta',
                                  id: tarjeta.id,
                                  nombre: tarjeta.name,
                                })
                            : undefined
                        }
                        onPolitica={
                          onPoliticaTerminada !== undefined
                            ? () => setDialogoPolitica({ destino: 'tarjeta', tarjeta })
                            : undefined
                        }
                        onVerRegistrosTarjeta={
                          onVerRegistrosTarjeta !== undefined
                            ? () => onVerRegistrosTarjeta(tarjeta)
                            : undefined
                        }
                      />
                      {consumo !== undefined && (
                        <ConsumoDeTarjeta
                          tarjeta={tarjeta}
                          consumo={consumo}
                          conGrafica
                        />
                      )}
                      {!tarjeta.own_card && (
                        <Link
                          to={`/crear?camino=servicio&tarjeta=${encodeURIComponent(tarjeta.name)}`}
                          aria-label={`Crear servicio en la tarjeta ${tarjeta.name}`}
                          className="podpot-atajo-creacion"
                        >
                          Crear servicio en esta tarjeta
                        </Link>
                      )}
                      {/* Solo las de la tarjeta: las de cada servicio van en su ficha de la lista. */}
                      <Discrepancias
                        discrepancias={tarjeta.discrepancies.filter(
                          (discrepancia) =>
                            !tarjeta.service_ids.includes(discrepancia.subject) &&
                            !tarjeta.resource_ids.includes(discrepancia.subject),
                        )}
                      />
                      {tarjeta.resource_ids.length > 0 && (
                        <Space size="small" wrap>
                          <Typography.Text type="secondary">Recursos:</Typography.Text>
                          {tarjeta.resource_ids.map((id) => (
                            <span key={id}>
                              <Button
                                type="link"
                                size="small"
                                aria-label={`Ficha del recurso ${id}`}
                                onClick={() => setSeleccion({ tipo: 'recurso', id })}
                              >
                                {id}
                              </Button>
                              {tarjeta.shared_resource_ids.includes(id) && (
                                <Tag color="blue">
                                  compartido con{' '}
                                  {recursosPorId.get(id)?.shared_with.join(', ')}
                                </Tag>
                              )}
                            </span>
                          ))}
                        </Space>
                      )}
                      <div
                        role="list"
                        aria-label={`Servicios de la tarjeta ${tarjeta.name}`}
                        className="podpot-grupo__tarjetas"
                      >
                        {servicios.map((servicio) => (
                          <article
                            key={servicio.id}
                            role="listitem"
                            aria-label={`Servicio ${servicio.id}`}
                            className="podpot-tarjeta"
                          >
                            <button
                              type="button"
                              className="podpot-tarjeta__enlace"
                              aria-label={`Ficha del servicio ${servicio.id}`}
                              onClick={() =>
                                setSeleccion({ tipo: 'servicio', id: servicio.id })
                              }
                            >
                              <Typography.Text strong>{servicio.id}</Typography.Text>
                            </button>
                            <Typography.Text type="secondary">
                              {servicio.systemd.expected_unit}
                            </Typography.Text>
                            <div className="podpot-tarjeta__estado">
                              <Estado estado={servicio.state} />
                              {servicio.protected && (
                                <Tag color="gold">Unidad de podpot · protegida</Tag>
                              )}
                            </div>
                            <dl className="podpot-tarjeta__datos">
                              <Dato etiqueta="Imagen" valor={servicio.image} />
                              <Dato
                                etiqueta="Contenedor"
                                valor={servicio.podman.name ?? servicio.podman.expected_name}
                              />
                              <Dato
                                etiqueta="AutoUpdate declarada"
                                valor={etiquetaDePolitica(
                                  servicio.auto_update_policy.declared,
                                )}
                              />
                              <Dato
                                etiqueta="AutoUpdate efectiva"
                                valor={
                                  servicio.auto_update_policy.effective === null
                                    ? 'desconocida'
                                    : etiquetaDePolitica(
                                        servicio.auto_update_policy.effective,
                                      )
                                }
                              />
                            </dl>
                            <MarcaPolitica
                              estado={servicio.auto_update_policy.declared}
                              pendientes={servicio.auto_update_policy.pending ? 1 : 0}
                              avisos={servicio.auto_update_policy.warnings}
                            />
                            <MarcaDisponible
                              servicios={servicio.update_available ? 1 : 0}
                            />
                            <MarcaRevertida
                              servicios={servicio.update_reverted ? 1 : 0}
                            />
                            <MarcaObservacion
                              servicios={
                                servicio.observation.status === 'watching' ? 1 : 0
                              }
                            />
                            {consumo !== undefined && (
                              <ConsumoDeContenedor
                                contexto={servicio.id}
                                consumo={consumo}
                                id={servicio.id}
                                clase="services"
                              />
                            )}
                            <Discrepancias discrepancias={servicio.discrepancies} />
                            <MarcaPendiente
                              pendiente={servicio.pending_change}
                              contexto={servicio.id}
                              serviciosEnMarcha={serviciosEnMarcha(
                                modelo,
                                servicio.pending_change.affected_services,
                              )}
                              protegida={servicio.protected}
                              onAplicarPendiente={onAplicarPendiente}
                            />
                            <AccionesDeEntidad
                              {...acciones}
                              unidad={unidadDeServicio(servicio)}
                              kind="container"
                              estado={servicio.state}
                              bloqueado={servicio.blocked}
                              cargada={servicio.systemd.loaded}
                              archivoValido={servicio.file.valid}
                              esServicio
                            />
                            {onPoliticaTerminada !== undefined && (
                              <Button
                                size="small"
                                aria-label={`Política de ${servicio.id}`}
                                onClick={() =>
                                  setDialogoPolitica({ destino: 'servicio', servicio })
                                }
                              >
                                Política
                              </Button>
                            )}
                            {!servicio.protected &&
                              onEtiquetaTerminada !== undefined && (
                                <Button
                                  size="small"
                                  aria-label={`Mover ${servicio.id} de tarjeta`}
                                  onClick={() =>
                                    setDialogoEtiqueta({ tipo: 'mover', servicio })
                                  }
                                >
                                  Mover de tarjeta
                                </Button>
                              )}
                          </article>
                        ))}
                      </div>
                    </article>
                  )
                })}
              </div>
            </section>
          )}

          {filtrado.recursos.length > 0 && (
            <section aria-label="Recursos" className="podpot-zona">
              <div className="podpot-cabecera-de-pagina">
                <Typography.Title level={2}>Recursos</Typography.Title>
                <Link
                  to="/crear?camino=recurso"
                  aria-label="Crear recurso"
                  className="podpot-atajo-creacion"
                >
                  Crear recurso
                </Link>
              </div>
              <div role="list" aria-label="Recursos del modelo" className="podpot-grupo__tarjetas">
                {filtrado.recursos.map((recurso) => (
                  <article
                    key={recurso.id}
                    role="listitem"
                    aria-label={`Recurso ${recurso.id}`}
                    className="podpot-tarjeta"
                  >
                    <button
                      type="button"
                      className="podpot-tarjeta__enlace"
                      aria-label={`Ficha del recurso ${recurso.id}`}
                      onClick={() => setSeleccion({ tipo: 'recurso', id: recurso.id })}
                    >
                      <Typography.Text strong>{recurso.id}</Typography.Text>
                    </button>
                    <Typography.Text type="secondary">
                      {recurso.systemd.expected_unit}
                    </Typography.Text>
                    <Space size="small" wrap>
                      <Estado estado={recurso.state} />
                      <Tag>{ETIQUETAS_DE_TIPO[recurso.kind] ?? recurso.kind}</Tag>
                      {recurso.shared && (
                        <Tag color="blue">
                          Compartido con {recurso.shared_with.join(', ')}
                        </Tag>
                      )}
                    </Space>
                    <Typography.Text type="secondary">
                      {recurso.used_by.length === 0
                        ? 'Sin uso: ningún servicio lo referencia.'
                        : `Lo usan: ${recurso.used_by
                            .map((uso) => `${uso.service_id} (${uso.card_name})`)
                            .join(', ')}`}
                    </Typography.Text>
                    <Discrepancias discrepancias={recurso.discrepancies} />
                    <MarcaPendiente
                      pendiente={recurso.pending_change}
                      contexto={recurso.id}
                      serviciosEnMarcha={serviciosEnMarcha(
                        modelo,
                        recurso.pending_change.affected_services,
                      )}
                      onAplicarPendiente={onAplicarPendiente}
                    />
                    <AccionesDeEntidad
                      {...acciones}
                      unidad={unidadDeRecurso(recurso)}
                      kind={recurso.kind}
                      estado={recurso.state}
                      bloqueado={recurso.blocked}
                      cargada={recurso.systemd.loaded}
                      archivoValido={recurso.file.valid}
                      esServicio={false}
                      afectados={
                        recurso.shared
                          ? recurso.used_by.map(
                              (uso) => `${uso.service_id} (${uso.card_name})`,
                            )
                          : undefined
                      }
                    />
                  </article>
                ))}
              </div>
            </section>
          )}

          {filtrado.externos.length > 0 && (
            <section aria-label="Externos" className="podpot-zona">
              <Typography.Title level={2}>Externos</Typography.Title>
              <Typography.Paragraph type="secondary">
                Objetos de Podman sin Quadlet, en solo lectura y con su consumo
                cuando es un contenedor. Su única salida es la{' '}
                <Link to="/limpieza">limpieza protegida</Link>, con listas
                exactas y confirmaciones.
              </Typography.Paragraph>
              <div role="list" aria-label="Externos sin Quadlet" className="podpot-grupo__tarjetas">
                {filtrado.externos.map((externo) => (
                  <article
                    key={externo.id}
                    role="listitem"
                    aria-label={`Externo ${externo.name}`}
                    className="podpot-tarjeta"
                  >
                    <Typography.Text strong>{externo.name}</Typography.Text>
                    <Space size="small" wrap>
                      <Tag>Sin Quadlet</Tag>
                      <Tag>{ETIQUETAS_DE_TIPO[externo.kind] ?? externo.kind}</Tag>
                      {externo.state !== undefined && <Estado estado={externo.state} />}
                    </Space>
                    <dl className="podpot-tarjeta__datos">
                      <Dato etiqueta="Imagen" valor={externo.image} />
                      <Dato
                        etiqueta="Referenciado por"
                        valor={
                          externo.used_by.length > 0 ? externo.used_by.join(', ') : undefined
                        }
                      />
                    </dl>
                    {consumo !== undefined && externo.kind === 'container' && (
                      <ConsumoDeContenedor
                        contexto={externo.name}
                        consumo={consumo}
                        id={externo.id}
                        clase="externals"
                      />
                    )}
                    <Discrepancias discrepancias={externo.discrepancies} />
                  </article>
                ))}
              </div>
            </section>
          )}

          {filtrado.noGobernados.length > 0 && (
            <section aria-label="No soportados" className="podpot-zona">
              <Typography.Title level={2}>No soportados</Typography.Title>
              <div role="list" aria-label="Archivos no gobernados" className="podpot-grupo__tarjetas">
                {filtrado.noGobernados.map((archivo) => (
                  <article
                    key={archivo.file_name}
                    role="listitem"
                    aria-label={`Archivo no gobernado ${archivo.file_name}`}
                    className="podpot-tarjeta"
                  >
                    <Typography.Text strong>{archivo.file_name}</Typography.Text>
                    <Tag>{archivo.reason === 'excluded' ? 'Excluido' : 'No soportado'}</Tag>
                    <Typography.Text type="secondary">{archivo.message}</Typography.Text>
                    <Typography.Text type="secondary">
                      No se puede editar desde el panel.
                    </Typography.Text>
                  </article>
                ))}
              </div>
            </section>
          )}
        </>
      )}

      <Ficha
        seleccion={seleccion}
        modelo={modelo}
        alCerrar={() => setSeleccion(null)}
        alSeleccionar={setSeleccion}
        acciones={acciones}
        trabajos={trabajos}
        onCancelarTrabajo={onCancelarTrabajo}
        onAccionTarjeta={onAccionTarjeta}
        onInspeccionar={onInspeccionar}
        onAplicarPendiente={onAplicarPendiente}
        onRestaurarCopia={onRestaurarCopia}
        onMoverServicio={
          onEtiquetaTerminada !== undefined
            ? (servicio) => setDialogoEtiqueta({ tipo: 'mover', servicio })
            : undefined
        }
        onRenombrarTarjeta={
          onEtiquetaTerminada !== undefined
            ? (tarjeta) => setDialogoEtiqueta({ tipo: 'renombrar', tarjeta })
            : undefined
        }
        onVerRegistrosTarjeta={onVerRegistrosTarjeta}
        consumo={consumo}
        onDownTarjeta={
          onDownTerminado !== undefined
            ? (tarjeta) =>
                setDialogoDown({ id: tarjeta.id, nombre: tarjeta.name })
            : undefined
        }
        onBuildTarjeta={
          onBuildTerminado !== undefined
            ? (tarjeta) =>
                setDialogoBuild({
                  destino: 'tarjeta',
                  id: tarjeta.id,
                  nombre: tarjeta.name,
                })
            : undefined
        }
        onUpdateTarjeta={
          onUpdateTerminado !== undefined
            ? (tarjeta) =>
                setDialogoUpdate({
                  destino: 'tarjeta',
                  id: tarjeta.id,
                  nombre: tarjeta.name,
                })
            : undefined
        }
        onBorrarTarjeta={
          onBorradoTerminado !== undefined
            ? (tarjeta) =>
                setDialogoBorrado({
                  tipo: 'tarjeta',
                  id: tarjeta.id,
                  nombre: tarjeta.name,
                })
            : undefined
        }
        onPoliticaTarjeta={
          onPoliticaTerminada !== undefined
            ? (tarjeta) => setDialogoPolitica({ destino: 'tarjeta', tarjeta })
            : undefined
        }
        onPoliticaServicio={
          onPoliticaTerminada !== undefined
            ? (servicio) => setDialogoPolitica({ destino: 'servicio', servicio })
            : undefined
        }
        onVueltaAtrasServicio={
          onUpdateTerminado !== undefined
            ? (servicio, modo) =>
                setDialogoVuelta({ id: servicio.id, nombre: servicio.name, modo })
            : undefined
        }
      />

      {dialogoTerminal !== null && (
        <ModalDeTerminal
          key={dialogoTerminal}
          archivo={dialogoTerminal}
          onCerrar={() => {
            setDialogoTerminal(null)
            onTerminalCerrada?.()
          }}
          onReautenticar={() => {
            setDialogoTerminal(null)
            onTerminalCerrada?.()
            onReautenticar?.()
          }}
        />
      )}

      {dialogoEtiqueta !== null && onEtiquetaTerminada !== undefined && (
        <DialogoEtiqueta
          key={
            dialogoEtiqueta.tipo === 'mover'
              ? `mover-${dialogoEtiqueta.servicio.id}`
              : `renombrar-${dialogoEtiqueta.tarjeta.id}`
          }
          tipo={dialogoEtiqueta.tipo}
          servicio={
            dialogoEtiqueta.tipo === 'mover' ? dialogoEtiqueta.servicio : undefined
          }
          tarjeta={
            dialogoEtiqueta.tipo === 'renombrar' ? dialogoEtiqueta.tarjeta : undefined
          }
          tarjetasDestino={modelo.cards.filter(
            (tarjeta) => !tarjeta.own_card && !tarjeta.protected,
          )}
          alCerrar={() => setDialogoEtiqueta(null)}
          alTerminar={(resultado) => {
            setDialogoEtiqueta(null)
            onEtiquetaTerminada(resultado)
          }}
          alReautenticar={() => {
            setDialogoEtiqueta(null)
            onReautenticar?.()
          }}
        />
      )}

      {dialogoDown !== null && onDownTerminado !== undefined && (
        <DialogoDown
          key={dialogoDown.id}
          id={dialogoDown.id}
          nombre={dialogoDown.nombre}
          alCerrar={() => setDialogoDown(null)}
          alTerminar={(trabajo, nombre) => {
            setDialogoDown(null)
            onDownTerminado(trabajo, nombre)
          }}
          alReautenticar={() => {
            setDialogoDown(null)
            onReautenticar?.()
          }}
        />
      )}

      {dialogoBuild !== null && onBuildTerminado !== undefined && (
        <DialogoBuild
          key={`${dialogoBuild.destino}-${dialogoBuild.id}`}
          destino={dialogoBuild.destino}
          id={dialogoBuild.id}
          nombre={dialogoBuild.nombre}
          alCerrar={() => setDialogoBuild(null)}
          alTerminar={(trabajo, nombre) => {
            setDialogoBuild(null)
            onBuildTerminado(trabajo, nombre)
          }}
        />
      )}

      {dialogoUpdate !== null && onUpdateTerminado !== undefined && (
        <DialogoUpdate
          key={`${dialogoUpdate.destino}-${dialogoUpdate.id}`}
          destino={dialogoUpdate.destino}
          id={dialogoUpdate.id}
          nombre={dialogoUpdate.nombre}
          alCerrar={() => setDialogoUpdate(null)}
          alTerminar={(trabajo, nombre) => {
            setDialogoUpdate(null)
            onUpdateTerminado(trabajo, nombre)
          }}
          alReautenticar={() => {
            setDialogoUpdate(null)
            onReautenticar?.()
          }}
        />
      )}

      {dialogoVuelta !== null && onUpdateTerminado !== undefined && (
        <DialogoVueltaAtras
          key={`${dialogoVuelta.modo}-${dialogoVuelta.id}`}
          archivo={dialogoVuelta.id}
          nombre={dialogoVuelta.nombre}
          modo={dialogoVuelta.modo}
          alCerrar={() => setDialogoVuelta(null)}
          alTerminar={(trabajo, nombre) => {
            setDialogoVuelta(null)
            onUpdateTerminado(trabajo, nombre)
          }}
          alReautenticar={() => {
            setDialogoVuelta(null)
            onReautenticar?.()
          }}
        />
      )}

      {dialogoPolitica !== null && onPoliticaTerminada !== undefined && (
        <DialogoPolitica
          key={
            dialogoPolitica.destino === 'tarjeta'
              ? `politica-tarjeta-${dialogoPolitica.tarjeta.id}`
              : `politica-servicio-${dialogoPolitica.servicio.id}`
          }
          destino={dialogoPolitica.destino}
          id={
            dialogoPolitica.destino === 'tarjeta'
              ? dialogoPolitica.tarjeta.id
              : dialogoPolitica.servicio.id
          }
          nombre={
            dialogoPolitica.destino === 'tarjeta'
              ? dialogoPolitica.tarjeta.name
              : dialogoPolitica.servicio.id
          }
          politicaActual={
            dialogoPolitica.destino === 'tarjeta'
              ? dialogoPolitica.tarjeta.auto_update_policy.status
              : dialogoPolitica.servicio.auto_update_policy.declared
          }
          protegida={
            dialogoPolitica.destino === 'tarjeta'
              ? dialogoPolitica.tarjeta.protected
              : dialogoPolitica.servicio.protected
          }
          alCerrar={() => setDialogoPolitica(null)}
          alTerminar={(resultado, nombre) => {
            setDialogoPolitica(null)
            onPoliticaTerminada(resultado, nombre)
          }}
          alReautenticar={() => {
            setDialogoPolitica(null)
            onReautenticar?.()
          }}
        />
      )}

      {dialogoBorrado !== null && onBorradoTerminado !== undefined && (
        <DialogoBorrado
          key={`${dialogoBorrado.tipo}-${dialogoBorrado.id}`}
          tipo={dialogoBorrado.tipo}
          id={dialogoBorrado.id}
          nombre={dialogoBorrado.nombre}
          alCerrar={() => setDialogoBorrado(null)}
          alTerminar={(resultado) => {
            setDialogoBorrado(null)
            setSeleccion(null)
            onBorradoTerminado(resultado)
          }}
          alReautenticar={() => {
            setDialogoBorrado(null)
            onReautenticar?.()
          }}
        />
      )}
    </div>
  )
}
