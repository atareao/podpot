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
import { useIdioma } from '../../i18n/Idioma'
import { localeDe } from '../../i18n/traduccion'
import type { Traductor } from '../../i18n/traduccion'
import type { Clave } from '../../i18n/tipos'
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

const ETIQUETAS_DE_ESTADO: Record<string, { status: 'success' | 'processing' | 'default' | 'error' | 'warning'; clave: Clave }> = {
  running: { status: 'success', clave: 'cards.state.running' },
  stopped: { status: 'default', clave: 'cards.state.stopped' },
  failed: { status: 'error', clave: 'cards.state.failed' },
  starting: { status: 'processing', clave: 'cards.state.starting' },
  stopping: { status: 'processing', clave: 'cards.state.stopping' },
  restarting: { status: 'processing', clave: 'cards.state.restarting' },
  unit_not_loaded: { status: 'warning', clave: 'cards.state.unitNotLoaded' },
  container_absent: { status: 'warning', clave: 'cards.state.containerAbsent' },
  unknown: { status: 'default', clave: 'cards.state.unknown' },
  all_running: { status: 'success', clave: 'cards.state.allRunning' },
  all_stopped: { status: 'default', clave: 'cards.state.allStopped' },
  mixed: { status: 'warning', clave: 'cards.state.mixed' },
  blocked: { status: 'error', clave: 'cards.state.blocked' },
  created: { status: 'success', clave: 'cards.state.created' },
  not_created: { status: 'default', clave: 'cards.state.notCreated' },
  active: { status: 'success', clave: 'cards.state.active' },
  inactive: { status: 'default', clave: 'cards.state.inactive' },
}

const CLAVES_DE_TIPO: Record<string, Clave> = {
  container: 'cards.type.container',
  volume: 'cards.type.volume',
  network: 'cards.type.network',
  image: 'cards.type.image',
  build: 'cards.type.build',
  external: 'cards.type.external',
  unsupported: 'cards.type.unsupported',
}

/** La etiqueta de un estado; uno desconocido se enseña tal cual. */
function etiquetaDeEstado(t: Traductor, estado: string): string {
  const clave = ETIQUETAS_DE_ESTADO[estado]?.clave
  return clave !== undefined ? t(clave) : estado
}

/** La etiqueta de un tipo; uno desconocido se enseña tal cual. */
function etiquetaDeTipo(t: Traductor, tipo: string): string {
  const clave = CLAVES_DE_TIPO[tipo]
  return clave !== undefined ? t(clave) : tipo
}

function Estado({ estado }: { estado: string }) {
  const { t } = useIdioma()
  const descripcion = ETIQUETAS_DE_ESTADO[estado]
  return (
    <Badge
      status={descripcion?.status ?? 'default'}
      text={etiquetaDeEstado(t, estado)}
    />
  )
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
  const { t } = useIdioma()
  if (pendiente.status === 'none') return null
  if (pendiente.status === 'unknown') {
    return <Tag color="default">{t('cards.pending.unknown')}</Tag>
  }
  const tarjetas =
    pendiente.affected_cards.length > 0
      ? t('cards.pending.affectedCards', {
          cards: pendiente.affected_cards.join(', '),
        })
      : ''
  return (
    <Space size="small" wrap>
      <Tag color="orange">{t('cards.pending.tag')}</Tag>
      {protegida ? (
        <Typography.Text type="secondary">
          {t('cards.pending.protectedNote')}
        </Typography.Text>
      ) : onAplicarPendiente !== undefined && serviciosEnMarcha.length > 0 ? (
        <Popconfirm
          title={t('cards.pending.confirmTitle', { context: contexto })}
          description={t('cards.pending.confirmDescription', {
            services: serviciosEnMarcha.join(', '),
            affected: tarjetas,
          })}
          okText={t('cards.pending.confirmOk')}
          cancelText={t('cards.cancel')}
          onConfirm={() => onAplicarPendiente(serviciosEnMarcha, contexto)}
        >
          <Button
            size="small"
            aria-label={t('cards.pending.applyLabel', { context: contexto })}
          >
            {t('cards.pending.apply')}
          </Button>
        </Popconfirm>
      ) : (
        <Typography.Text type="secondary">
          {t('cards.pending.noneRunning')}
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
  const { t } = useIdioma()
  if (estado === 'none' && pendientes === 0) return null
  return (
    <Space size="small" wrap>
      <Tag color={estado === 'mixed' || estado === 'unsupported' ? 'warning' : 'blue'}>
        AutoUpdate: {etiquetaDePolitica(t, estado)}
      </Tag>
      {pendientes > 0 && (
        <Tag color="orange">
          {t('cards.policyPending', { count: pendientes })}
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
  const { t } = useIdioma()
  if (servicios === 0) return null
  return (
    <Tag color="green">
      {t('cards.updateAvailable', { count: servicios })}
    </Tag>
  )
}

/**
 * La marca de actualización revertida con bloqueo vigente:
 * en servicio, y agregada con conteo en su tarjeta.
 */
function MarcaRevertida({ servicios }: { servicios: number }) {
  const { t } = useIdioma()
  if (servicios === 0) return null
  return (
    <Tag color="volcano">
      {t('cards.updateReverted', { count: servicios })}
    </Tag>
  )
}

/**
 * La marca de observación vigente tras actualizar: en
 * servicio, y agregada con conteo en su tarjeta.
 */
function MarcaObservacion({ servicios }: { servicios: number }) {
  const { t } = useIdioma()
  if (servicios === 0) return null
  return (
    <Tag color="blue">
      {t('cards.underObservation', { count: servicios })}
    </Tag>
  )
}

/** La señal de vuelta en llano. */
function etiquetaDeSenal(t: Traductor, senal: string): string {
  switch (senal) {
    case 'unit_failed':
      return t('cards.signal.unitFailed')
    case 'restart_loop':
      return t('cards.signal.restartLoop')
    case 'health_unhealthy':
      return t('cards.signal.healthUnhealthy')
    case 'manual':
      return t('cards.signal.manual')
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
  const { t } = useIdioma()
  const identidad = unidad.file_name
  const kinds = progresoPorUnidad[unidad.name] ?? []
  const operando = enCurso === unidad.name || enCurso === identidad || kinds.length > 0
  const enMarcha = ['running', 'starting', 'restarting'].includes(estado) ||
    (kind !== 'container' && unidad.active_state === 'active')
  const motivoBloqueo = !archivoValido
    ? t('cards.blocked.fileErrors')
    : bloqueado
      ? t('cards.blocked.discrepancy')
      : cargada === false
        ? t('cards.blocked.unitNotLoaded')
        : null
  // La terminal manda sobre el contenedor real: la unidad no cargada no
  // bloquea por sí sola si el servicio está en marcha, como en el backend.
  const motivoTerminal = !esServicio
    ? null
    : unidad.protected
      ? t('cards.terminal.blockedProtected')
      : !archivoValido
        ? t('cards.terminal.fileErrors')
        : bloqueado
          ? t('cards.terminal.discrepancy')
          : operando
            ? t('cards.terminal.actionRunning')
            : estado !== 'running'
              ? t('cards.terminal.unavailableState', {
                  state:
                    estado === 'stopped'
                      ? t('cards.terminal.stateStopped')
                      : estado === 'failed'
                        ? t('cards.terminal.stateFailed')
                        : etiquetaDeEstado(t, estado).toLocaleLowerCase(),
                })
              : null
  // `.image` y `.build` ya se editan y borran como el resto: el bloqueo
  // que los esperaba hasta la página de creación se retiró en el PR 5.

  const { nombre: arrancar, icono: iconoArrancar } = iconoYAccion(t, 'start')
  const { nombre: parar, icono: iconoParar } = iconoYAccion(t, 'stop')
  const { nombre: reiniciar, icono: iconoReiniciar } = iconoYAccion(t, 'restart')
  const { nombre: editar, icono: iconoEditar } = iconoYAccion(t, 'edit')
  const { nombre: logs, icono: iconoLogs } = iconoYAccion(t, 'logs')
  const { nombre: borrar, icono: iconoBorrar } = iconoYAccion(t, 'borrar')
  const { nombre: terminal, icono: iconoTerminal } = iconoYAccion(t, 'terminal')

  // Un recurso compartido se acciona desde su ficha listando antes
  // las tarjetas y servicios afectados: nadie toca lo compartido sin
  // ver a quién más afecta.
  const conConfirmacion = (accion: AccionDeUnidad, boton: ReactNode) =>
    afectados !== undefined && afectados.length > 0 ? (
      <Popconfirm
        title={t('cards.sharedAction.confirmTitle', {
          action: etiquetaDeAccion(t, accion),
          id: identidad,
        })}
        description={t('cards.sharedAction.confirmDescription', {
          affected: afectados.join(', '),
        })}
        okText={t('cards.yes')}
        cancelText={t('cards.cancel')}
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
          aria-label={t('cards.actionRunningLabel', {
            id: identidad,
            actions: kinds.map((kind) => etiquetaDeAccionEnCurso(t, kind)).join(', '),
          })}
          className="podpot-tarjeta__progreso"
        >
          <Space size="small" wrap>
            <Spin size="small" aria-hidden="true" />
            {kinds.map((kindEnCurso, indice) => (
              <Tag color="processing" key={`${kindEnCurso}-${indice}`}>
                {etiquetaDeAccionEnCurso(t, kindEnCurso)}
              </Tag>
            ))}
          </Space>
        </div>
      )}
      <Space size="small" wrap className="podpot-tarjeta__acciones">
        {conConfirmacion(
          'start',
          <Tooltip title={motivoBloqueo ?? etiquetaDeAccion(t, 'start')}>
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
              ? t('cards.stopProtectedTooltip')
              : (motivoBloqueo ?? etiquetaDeAccion(t, 'stop'))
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
            title={t('cards.restartOwn.confirmTitle', { id: identidad })}
            description={t('cards.restartOwn.description')}
            okText={t('cards.restartOwn.ok')}
            cancelText={t('cards.cancel')}
            onConfirm={() => onAccion(unidad, 'restart')}
          >
            <Tooltip title={motivoBloqueo ?? etiquetaDeAccion(t, 'restart')}>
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
            <Tooltip title={motivoBloqueo ?? etiquetaDeAccion(t, 'restart')}>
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
              ? t('cards.editProtectedTooltip')
              : !archivoValido
                ? t('cards.editFileErrorsTooltip')
                : etiquetaDeAccion(t, 'edit')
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
          <Tooltip title={etiquetaDeAccion(t, 'logs')}>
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
            <Tooltip title={motivoTerminal ?? etiquetaDeAccion(t, 'terminal')}>
              <Button
                size="small"
                aria-label={terminal(identidad)}
                disabled={motivoTerminal !== null}
                onClick={() => onAbrirTerminal(unidad)}
              >
                {iconoTerminal} {t('cards.terminal.button')}
              </Button>
            </Tooltip>
            {motivoTerminal !== null && (
              <Typography.Text type="secondary">{motivoTerminal}</Typography.Text>
            )}
          </>
        )}
        {kind === 'build' && onConstruirEntidad !== undefined && (
          <Tooltip
            title={motivoBloqueo ?? t('cards.build.tooltip')}
          >
            <Button
              size="small"
              aria-label={t('cards.build.label', { id: identidad })}
              disabled={operando || motivoBloqueo !== null}
              onClick={() => onConstruirEntidad(unidad)}
            >
              {t('cards.build.button')}
            </Button>
          </Tooltip>
        )}
        {kind === 'image' && onDescargarEntidad !== undefined && (
          <Tooltip
            title={motivoBloqueo ?? t('cards.download.tooltip')}
          >
            <Button
              size="small"
              aria-label={t('cards.download.label', { id: identidad })}
              disabled={operando || motivoBloqueo !== null}
              onClick={() => onDescargarEntidad(unidad)}
            >
              {t('cards.download.button')}
            </Button>
          </Tooltip>
        )}
        {onBorrarEntidad !== undefined && (
          <Tooltip
            title={
              unidad.protected
                ? t('cards.deleteProtectedTooltip')
                : etiquetaDeAccion(t, 'borrar')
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
  const { t } = useIdioma()
  if (referencias.length === 0) return null
  return (
    <div>
      <Typography.Text strong>{t('cards.references.title')}</Typography.Text>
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
                  aria-label={t('cards.references.resourceSheet', { id: destino.id })}
                  onClick={() => alAbrirRecurso(destino.id)}
                >
                  {destino.id}
                </Button>
              ) : esArchivo && referencia.editable ? (
                <Link
                  to={`/editar-referencia/${encodeURIComponent(entidad)}?${consulta}`}
                  aria-label={t('cards.references.editFileLabel', {
                    path: ruta,
                    entity: entidad,
                  })}
                >
                  {t('cards.references.editFile')}
                </Link>
              ) : esArchivo && referencia.target_id !== undefined ? (
                <Link
                  to={`/editar/${encodeURIComponent(referencia.target_id)}`}
                  aria-label={t('cards.references.editTargetLabel', {
                    id: referencia.target_id,
                  })}
                >
                  {t('cards.references.editTarget')}
                </Link>
              ) : (
                <span>{referencia.target_name ?? referencia.resolution}</span>
              )}
              {referencia.by_name && <Tag>{t('cards.references.byName')}</Tag>}
              {destino?.shared === true && (
                <Tag color="blue">
                  {t('cards.sharedWith', {
                    cards: destino.shared_with.join(', '),
                  })}
                </Tag>
              )}
              {esArchivo && referencia.file_path !== undefined && (
                <div>
                  <Typography.Text type="secondary">{referencia.file_path}</Typography.Text>
                  {referencia.real_path !== undefined &&
                    referencia.real_path !== referencia.file_path && (
                      <Typography.Text type="secondary">
                        {t('cards.references.realPath', {
                          path: referencia.real_path,
                        })}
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
                        {t('cards.references.missingMount')}<code>{referencia.missing_mount}</code>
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
  const { t } = useIdioma()
  const operando = enCurso === tarjeta.id
  const bloqueado = servicios.find(
    (servicio) =>
      servicio.blocked || !servicio.file.valid || servicio.systemd.loaded === false,
  )
  const motivoBloqueo =
    bloqueado !== undefined
      ? t('cards.card.blocked', { id: bloqueado.id })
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
      ? t('cards.card.sharedWith', {
          id,
          cards: recurso.shared_with.join(', '),
        })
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
          aria-label={t(
            trabajo.state === 'queued'
              ? 'cards.card.jobQueuedLabel'
              : 'cards.card.jobRunningLabel',
            {
              name: tarjeta.name,
              action: etiquetaDeAccionEnCurso(t, trabajo.kind),
            },
          )}
          className="podpot-tarjeta__progreso"
        >
          <Space size="small" wrap>
            {trabajo.state === 'running' && <Spin size="small" aria-hidden="true" />}
            <Tag color={trabajo.state === 'queued' ? 'default' : 'processing'}>
              {t(
                trabajo.state === 'queued'
                  ? 'cards.card.queuedTag'
                  : 'cards.card.runningTag',
                { action: etiquetaDeAccionEnCurso(t, trabajo.kind) },
              )}
            </Tag>
            {trabajo.state === 'queued' && onCancelarTrabajo !== undefined && (
              <Button
                size="small"
                aria-label={t('cards.card.cancelJobLabel', {
                  name: tarjeta.name,
                })}
                onClick={() => onCancelarTrabajo(trabajo.id)}
              >
                {t('cards.cancel')}
              </Button>
            )}
          </Space>
        </span>
      ))}
      <Tooltip title={motivoBloqueo ?? t('cards.card.startAllTooltip')}>
        <Button
          size="small"
          aria-label={t('cards.card.startAllLabel', { name: tarjeta.name })}
          disabled={operando || motivoBloqueo !== null || enMarcha === servicios.length}
          onClick={() => onAccionTarjeta(tarjeta, 'start')}
        >
          {t('cards.card.startAll')}
        </Button>
      </Tooltip>
      <Popconfirm
        title={t('cards.card.stopConfirmTitle', { name: tarjeta.name })}
        description={
          compartidos.length > 0
            ? t('cards.card.stopConfirmDescriptionShared', {
                services: tarjeta.service_ids.join(', '),
                shared: compartidos.join(', '),
              })
            : t('cards.card.stopConfirmDescription', {
                services: tarjeta.service_ids.join(', '),
              })
        }
        okText={t('cards.card.stopOk')}
        cancelText={t('cards.cancel')}
        onConfirm={() => onAccionTarjeta(tarjeta, 'stop')}
      >
        <Tooltip
          title={
            tarjeta.protected
              ? t('cards.card.stopProtectedTooltip')
              : (motivoBloqueo ?? t('cards.card.stopTooltip'))
          }
        >
          <Button
            size="small"
            aria-label={t('cards.card.stopAllLabel', { name: tarjeta.name })}
            disabled={operando || tarjeta.protected || motivoBloqueo !== null || enMarcha === 0}
          >
            {t('cards.card.stopAll')}
          </Button>
        </Tooltip>
      </Popconfirm>
      {onDown !== undefined && (
        <Tooltip
          title={
            tarjeta.protected
              ? t('cards.card.downProtectedTooltip')
              : t('cards.card.downTooltip')
          }
        >
          <Button
            size="small"
            danger
            aria-label={t(
              tarjeta.protected
                ? 'cards.card.downUnavailableLabel'
                : 'cards.card.downLabel',
              { name: tarjeta.name },
            )}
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
                ? t('cards.card.buildNoBuildTooltip')
                : t('cards.card.buildTooltip')
            }
          >
            <Button
              size="small"
              aria-label={t(
                builds.length === 0
                  ? 'cards.card.buildUnavailableLabel'
                  : 'cards.card.buildLabel',
                { name: tarjeta.name },
              )}
              disabled={operando || builds.length === 0}
              onClick={onBuild}
            >
              Build
            </Button>
          </Tooltip>
          {builds.length === 0 && (
            <Typography.Text type="secondary">
              {t('cards.card.noBuildNote')}
            </Typography.Text>
          )}
        </>
      )}
      {onUpdate !== undefined && (
        <Tooltip
          title={
            tarjeta.protected
              ? t('cards.card.updateProtectedTooltip')
              : t('cards.card.updateTooltip')
          }
        >
          <Button
            size="small"
            aria-label={t('cards.card.updateLabel', { name: tarjeta.name })}
            disabled={operando}
            onClick={onUpdate}
          >
            Update
          </Button>
        </Tooltip>
      )}
      {tarjeta.protected ? (
        <Popconfirm
          title={t('cards.card.restartOwnConfirmTitle', { name: tarjeta.name })}
          description={t('cards.restartOwn.description')}
          okText={t('cards.restartOwn.ok')}
          cancelText={t('cards.cancel')}
          onConfirm={() => onAccionTarjeta(tarjeta, 'restart')}
        >
          <Tooltip title={motivoBloqueo ?? t('cards.card.restartTooltip')}>
            <Button
              size="small"
              aria-label={t('cards.card.restartAllLabel', { name: tarjeta.name })}
              disabled={operando || motivoBloqueo !== null}
            >
              {t('cards.card.restartAll')}
            </Button>
          </Tooltip>
        </Popconfirm>
      ) : (
        <Tooltip title={motivoBloqueo ?? t('cards.card.restartTooltip')}>
          <Button
            size="small"
            aria-label={t('cards.card.restartAllLabel', { name: tarjeta.name })}
            disabled={operando || motivoBloqueo !== null}
            onClick={() => onAccionTarjeta(tarjeta, 'restart')}
          >
            {t('cards.card.restartAll')}
          </Button>
        </Tooltip>
      )}
      {onPolitica !== undefined && (
        <Tooltip title={t('cards.card.policyTooltip')}>
          <Button
            size="small"
            aria-label={t('cards.cardPolicyLabel', { name: tarjeta.name })}
            disabled={operando}
            onClick={onPolitica}
          >
            {t('cards.policy')}
          </Button>
        </Tooltip>
      )}
      {onVerRegistrosTarjeta !== undefined && (
        <Button
          size="small"
          aria-label={t('cards.card.logsLabel', { name: tarjeta.name })}
          onClick={onVerRegistrosTarjeta}
        >
          {t('cards.card.logs')}
        </Button>
      )}
      {onBorrarTarjeta !== undefined && (
        <Tooltip
          title={
            tarjeta.protected
              ? t('cards.card.deleteProtectedTooltip')
              : t('cards.card.deleteTooltip')
          }
        >
          <Button
            size="small"
            danger
            aria-label={t('cards.card.deleteLabel', { name: tarjeta.name })}
            disabled={operando || tarjeta.protected}
            onClick={onBorrarTarjeta}
          >
            {t('cards.card.delete')}
          </Button>
        </Tooltip>
      )}
      {!tarjeta.own_card && !tarjeta.protected && onRenombrar !== undefined && (
        <Button
          size="small"
          aria-label={t('cards.card.renameLabel', { name: tarjeta.name })}
          disabled={operando}
          onClick={onRenombrar}
        >
          {t('cards.card.rename')}
        </Button>
      )}
      <MarcaPendiente
        pendiente={tarjeta.pending_change}
        contexto={t('cards.cardContext', { name: tarjeta.name })}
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
  const { t } = useIdioma()
  const agregado = consumo?.cards.find((candidata) => candidata.id === tarjeta.id)
  return (
    <Consumo
      contexto={t('cards.cardContext', { name: tarjeta.name })}
      esperando={consumo === null}
      cpuPercent={agregado?.cpu_percent}
      memoryBytes={agregado?.memory_bytes}
      memoryLimitBytes={agregado?.memory_limit_bytes}
      motivo={
        agregado !== undefined && agregado.services_running === 0
          ? t('cards.usage.noneRunning')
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
  const { t, idioma } = useIdioma()
  const recursosPorId = new Map(modelo.resources.map((recurso) => [recurso.id, recurso]))
  const serviciosPorId = new Map(modelo.services.map((servicio) => [servicio.id, servicio]))

  if (seleccion === null) return null

  if (seleccion.tipo === 'tarjeta') {
    const tarjeta = modelo.cards.find((candidata) => candidata.id === seleccion.id)
    if (tarjeta === undefined) return null
    return (
      <Modal
        open
        title={t('cards.cardTitle', { name: tarjeta.name })}
        onCancel={alCerrar}
        footer={<Button onClick={alCerrar}>{t('cards.close')}</Button>}
      >
        <Space size="small" wrap>
          <Estado estado={tarjeta.state} />
          {tarjeta.own_card && <Tag>{t('cards.ownCardTag')}</Tag>}
          {tarjeta.protected && <Tag color="gold">{t('cards.protectedTag')}</Tag>}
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
              aria-label={t('cards.sheet.createServiceLabel', {
                name: tarjeta.name,
              })}
              className="podpot-atajo-creacion"
            >
              {t('cards.sheet.createService')}
            </Link>
          </p>
        )}
        <Typography.Text strong>{t('cards.sheet.servicesTitle')}</Typography.Text>
        <ul className="podpot-referencias">
          {tarjeta.service_ids.map((id) => (
            <li key={id}>
              <Button
                type="link"
                size="small"
                aria-label={t('cards.sheet.serviceSheet', { id })}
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
            <Typography.Text strong>{t('cards.sheet.referencedResources')}</Typography.Text>
            <ul className="podpot-referencias">
              {tarjeta.resource_ids.map((id) => (
                <li key={id}>
                  <Button
                    type="link"
                    size="small"
                    aria-label={t('cards.references.resourceSheet', { id })}
                    onClick={() => alSeleccionar({ tipo: 'recurso', id })}
                  >
                    {id}
                  </Button>
                  {tarjeta.shared_resource_ids.includes(id) && (
                    <Tag color="blue">{t('cards.sharedTag')}</Tag>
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
      title={t('cards.sheet.title', { id: entidad.id })}
      onCancel={alCerrar}
      footer={<Button onClick={alCerrar}>{t('cards.close')}</Button>}
    >
      <Space size="small" wrap>
        <Estado estado={entidad.state} />
        {servicio?.protected === true && <Tag color="gold">{t('cards.protectedTag')}</Tag>}
        {recurso?.shared === true && (
          <Tag color="blue">
            {t('cards.sharedWithCapital', {
              cards: recurso.shared_with.join(', '),
            })}
          </Tag>
        )}
      </Space>
      <dl className="podpot-tarjeta__datos">
        <Dato etiqueta={t('cards.data.file')} valor={entidad.file.path} />
        <Dato etiqueta={t('cards.data.type')} valor={entidad.file.kind} />
        <Dato etiqueta={t('cards.data.systemdUnit')} valor={entidad.systemd.expected_unit} />
        <Dato
          etiqueta={t('cards.data.unitLoaded')}
          valor={
            entidad.systemd.loaded === null
              ? t('cards.data.unknownSystemdLayer')
              : entidad.systemd.loaded
                ? t('cards.data.yes')
                : t('cards.data.no')
          }
        />
        <Dato etiqueta={t('cards.data.systemdState')} valor={entidad.systemd.active_state} />
        <Dato etiqueta={t('cards.data.subState')} valor={entidad.systemd.sub_state} />
        <Dato etiqueta={t('cards.data.expectedRealObject')} valor={entidad.podman.expected_name} />
        <Dato etiqueta={t('cards.data.realObject')} valor={entidad.podman.name} />
        <Dato
          etiqueta={t('cards.data.existsInPodman')}
          valor={
            entidad.podman.present === null
              ? t('cards.data.unknownPodmanLayer')
              : entidad.podman.present
                ? t('cards.data.yes')
                : t('cards.data.no')
          }
        />
        <Dato etiqueta={t('cards.data.realState')} valor={entidad.podman.state} />
        <Dato etiqueta={t('cards.data.image')} valor={entidad.image} />
        <Dato etiqueta={t('cards.data.digest')} valor={entidad.podman.image_digest} />
        <Dato
          etiqueta={t('cards.data.declaredAutoUpdate')}
          valor={
            servicio === null
              ? undefined
              : servicio.auto_update_policy.declared === 'unsupported'
                ? t('cards.data.unsupportedPolicy', {
                    value: servicio.auto_update ?? '',
                  })
                : etiquetaDePolitica(t, servicio.auto_update_policy.declared)
          }
        />
        <Dato
          etiqueta={t('cards.data.effectiveAutoUpdate')}
          valor={
            servicio === null
              ? undefined
              : servicio.auto_update_policy.effective === null
                ? t('cards.data.unknownEffective')
                : etiquetaDePolitica(t, servicio.auto_update_policy.effective)
          }
        />
        <Dato etiqueta={t('cards.data.logDriver')} valor={servicio?.log_driver} />
        <Dato etiqueta={t('cards.data.card')} valor={servicio?.card_name} />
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
          message={t('cards.sheet.fileErrors')}
          description={entidad.file.errors.join(' ')}
          style={{ marginBottom: 12 }}
        />
      )}
      {recurso !== null && (
        <div>
          <Typography.Text strong>{t('cards.sheet.whoUses')}</Typography.Text>
          {recurso.used_by.length === 0 ? (
            <Typography.Paragraph>{t('cards.sheet.unused')}</Typography.Paragraph>
          ) : (
            <ul className="podpot-referencias">
              {recurso.used_by.map((uso) => (
                <li key={`${uso.service_id}-${uso.card_id}`}>
                  <Button
                    type="link"
                    size="small"
                    aria-label={t('cards.sheet.serviceSheet', {
                      id: uso.service_id,
                    })}
                    onClick={() => alSeleccionar({ tipo: 'servicio', id: uso.service_id })}
                  >
                    {uso.service_id}
                  </Button>
                  {t('cards.sheet.usedInCard', { card: uso.card_name })}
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
          <Typography.Text strong>{t('cards.observation.title')}</Typography.Text>
          <Typography.Paragraph type="secondary">
            {servicio.observation.status === 'watching' &&
              servicio.observation.until_ms !== undefined &&
              t('cards.observation.watching', {
                time: new Date(
                  servicio.observation.until_ms,
                ).toLocaleTimeString(localeDe(idioma)),
              })}
            {servicio.observation.status === 'cancelled' &&
              t('cards.observation.cancelled')}
            {servicio.observation.status === 'reverted_auto' &&
              (servicio.observation.signal !== undefined
                ? t('cards.observation.revertedAutoBySignal', {
                    signal: etiquetaDeSenal(t, servicio.observation.signal),
                  })
                : t('cards.observation.revertedAuto'))}
            {servicio.observation.message}
          </Typography.Paragraph>
        </div>
      )}
      {servicio !== null && onVueltaAtrasServicio !== undefined && (
        <div style={{ marginTop: 8 }}>
          <Typography.Text strong>{t('cards.rollback.title')}</Typography.Text>
          {servicio.rollback.message !== undefined && (
            <Typography.Paragraph type="secondary">
              {servicio.rollback.message}
              {servicio.rollback.candidate_digest !== undefined &&
                t('cards.rollback.candidate', {
                  digest: servicio.rollback.candidate_digest,
                })}
            </Typography.Paragraph>
          )}
          {(servicio.rollback.status === 'reverted' ||
            servicio.rollback.status === 'available') &&
            (servicio.auto_update_policy.effective === 'registry' ||
              servicio.auto_update_policy.effective === 'local') && (
              <Alert
                type="warning"
                showIcon
                message={t('cards.rollback.nativeTimerWarning')}
                style={{ marginBottom: 8 }}
              />
            )}
          <Button
            size="small"
            aria-label={t('cards.rollback.label', { id: servicio.id })}
            disabled={servicio.rollback.status !== 'available'}
            onClick={() => onVueltaAtrasServicio(servicio, 'rollback')}
            style={{ marginRight: 8 }}
          >
            {t('cards.rollback.button')}
          </Button>
          <Button
            size="small"
            aria-label={t('cards.rollback.discardLabel', { id: servicio.id })}
            disabled={
              servicio.rollback.status !== 'available' &&
              servicio.rollback.status !== 'reverted'
            }
            onClick={() => onVueltaAtrasServicio(servicio, 'discard')}
          >
            {t('cards.rollback.discard')}
          </Button>
        </div>
      )}
      {servicio !== null && onPoliticaServicio !== undefined && (
        <Button
          size="small"
          aria-label={t('cards.policyLabel', { id: servicio.id })}
          onClick={() => onPoliticaServicio(servicio)}
          style={{ marginTop: 8, marginRight: 8 }}
        >
          {t('cards.policy')}
        </Button>
      )}
      {servicio !== null && !servicio.protected && onMoverServicio !== undefined && (
        <Button
          size="small"
          aria-label={t('cards.moveLabel', { id: servicio.id })}
          onClick={() => onMoverServicio(servicio)}
          style={{ marginTop: 8, marginRight: 8 }}
        >
          {t('cards.move')}
        </Button>
      )}
      {onInspeccionar !== undefined && unidad.kind !== null && (
        <Button
          size="small"
          aria-label={t('cards.sheet.inspectLabel', { id: entidad.id })}
          onClick={() => onInspeccionar(unidad)}
          style={{ marginTop: 8 }}
        >
          {t('cards.sheet.inspect')}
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
  const { t } = useIdioma()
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
      <div role="status" aria-label={t('cards.panel.loadingLabel')}>
        <Space size="small">
          <Spin size="small" aria-hidden="true" />
          <span>{t('cards.panel.loading')}</span>
        </Space>
      </div>
    )
  }
  if (modelo === undefined || filtrado === null) return null

  const capasDegradadas = (
    [
      [t('cards.panel.layerFiles'), modelo.layers.files],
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
      <div
        className="podpot-filtros"
        role="group"
        aria-label={t('cards.panel.filtersLabel')}
      >
        <input
          type="text"
          aria-label={t('cards.panel.searchLabel')}
          placeholder={t('cards.panel.searchPlaceholder')}
          value={busqueda}
          onChange={(evento) => setBusqueda(evento.target.value)}
          className="podpot-filtros__busqueda"
        />
        <Select<string>
          aria-label={t('cards.panel.filterType')}
          allowClear
          placeholder={t('cards.panel.filterType')}
          style={{ minWidth: 180 }}
          value={tipo ?? undefined}
          options={tipos.map((valor) => ({
            label: etiquetaDeTipo(t, valor),
            value: valor,
          }))}
          onChange={(valor) => setTipo(valor ?? null)}
        />
        <Select<string>
          aria-label={t('cards.panel.filterState')}
          allowClear
          placeholder={t('cards.panel.filterState')}
          style={{ minWidth: 200 }}
          value={estado ?? undefined}
          options={estados.map((valor) => ({ label: etiquetaDeEstado(t, valor), value: valor }))}
          onChange={(valor) => setEstado(valor ?? null)}
        />
      </div>

      {capasDegradadas.map(([nombre, capa]) => (
        <Alert
          key={nombre}
          type="warning"
          showIcon
          message={t('cards.panel.layerDegraded', { layer: nombre })}
          description={capa.message ?? t('cards.panel.layerDegradedFallback')}
          style={{ marginBottom: 12 }}
        />
      ))}

      {consumo !== undefined && consumo !== null && consumo.status !== 'ok' && (
        <Alert
          type="warning"
          showIcon
          message={t('cards.panel.usageDegraded')}
          description={consumo.message ?? t('cards.panel.usageDegradedFallback')}
          style={{ marginBottom: 12 }}
        />
      )}

      {vacio ? (
        <Empty
          description={t(
            hayFiltros ? 'cards.panel.emptyFiltered' : 'cards.panel.empty',
          )}
        />
      ) : (
        <>
          {filtrado.tarjetas.length > 0 && (
            <section aria-label={t('cards.panel.cardsTitle')} className="podpot-zona">
              <Typography.Title level={2}>{t('cards.panel.cardsTitle')}</Typography.Title>
              <div
                role="list"
                aria-label={t('cards.panel.cardsListLabel')}
                className="podpot-listado"
              >
                {filtrado.tarjetas.map(({ tarjeta, servicios }) => {
                  const enMarcha = servicios.filter((servicio) =>
                    ['running', 'starting', 'restarting'].includes(servicio.state),
                  ).length
                  return (
                    <article
                      key={tarjeta.id}
                      role="listitem"
                      aria-label={t('cards.cardTitle', { name: tarjeta.name })}
                      className="podpot-grupo podpot-tarjeta-grande"
                    >
                      <div className="podpot-grupo__barra">
                        <button
                          type="button"
                          className="podpot-grupo__cabecera"
                          aria-label={t('cards.panel.cardDetailLabel', { name: tarjeta.name })}
                          onClick={() => setSeleccion({ tipo: 'tarjeta', id: tarjeta.id })}
                        >
                          <span>{tarjeta.name}</span>
                          <Typography.Text type="secondary">
                            {t('cards.panel.serviceCount', {
                              count: servicios.length,
                            })}
                          </Typography.Text>
                        </button>
                        <span
                          role="status"
                          aria-label={t('cards.panel.cardStatusLabel', {
                            name: tarjeta.name,
                            running: enMarcha,
                            total: servicios.length,
                            state: etiquetaDeEstado(t, tarjeta.state),
                          })}
                          className="podpot-grupo__indicador"
                        >
                          <Estado estado={tarjeta.state} />
                          <span className="podpot-grupo__contador">
                            ({enMarcha}/{servicios.length})
                          </span>
                        </span>
                      </div>
                      <Space size="small" wrap>
                        {tarjeta.own_card && <Tag>{t('cards.ownCardTag')}</Tag>}
                        {tarjeta.protected && (
                          <Tag color="gold">{t('cards.protectedTag')}</Tag>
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
                          aria-label={t('cards.sheet.createServiceLabel', {
                            name: tarjeta.name,
                          })}
                          className="podpot-atajo-creacion"
                        >
                          {t('cards.sheet.createService')}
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
                          <Typography.Text type="secondary">{t('cards.panel.resourcesPrefix')}</Typography.Text>
                          {tarjeta.resource_ids.map((id) => (
                            <span key={id}>
                              <Button
                                type="link"
                                size="small"
                                aria-label={t('cards.references.resourceSheet', { id })}
                                onClick={() => setSeleccion({ tipo: 'recurso', id })}
                              >
                                {id}
                              </Button>
                              {tarjeta.shared_resource_ids.includes(id) && (
                                <Tag color="blue">
                                  {t('cards.sharedWith', {
                                    cards:
                                      recursosPorId
                                        .get(id)
                                        ?.shared_with.join(', ') ?? '',
                                  })}
                                </Tag>
                              )}
                            </span>
                          ))}
                        </Space>
                      )}
                      <div
                        role="list"
                        aria-label={t('cards.panel.servicesOfCardLabel', { name: tarjeta.name })}
                        className="podpot-grupo__tarjetas"
                      >
                        {servicios.map((servicio) => (
                          <article
                            key={servicio.id}
                            role="listitem"
                            aria-label={t('cards.panel.serviceLabel', { id: servicio.id })}
                            className="podpot-tarjeta"
                          >
                            <button
                              type="button"
                              className="podpot-tarjeta__enlace"
                              aria-label={t('cards.sheet.serviceSheet', {
                                id: servicio.id,
                              })}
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
                                <Tag color="gold">{t('cards.protectedTag')}</Tag>
                              )}
                            </div>
                            <dl className="podpot-tarjeta__datos">
                              <Dato etiqueta={t('cards.data.image')} valor={servicio.image} />
                              <Dato
                                etiqueta={t('cards.data.container')}
                                valor={servicio.podman.name ?? servicio.podman.expected_name}
                              />
                              <Dato
                                etiqueta={t('cards.data.declaredAutoUpdate')}
                                valor={etiquetaDePolitica(t,
                                  servicio.auto_update_policy.declared,
                                )}
                              />
                              <Dato
                                etiqueta={t('cards.data.effectiveAutoUpdate')}
                                valor={
                                  servicio.auto_update_policy.effective === null
                                    ? t('cards.data.unknownShort')
                                    : etiquetaDePolitica(t,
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
                                aria-label={t('cards.policyLabel', { id: servicio.id })}
                                onClick={() =>
                                  setDialogoPolitica({ destino: 'servicio', servicio })
                                }
                              >
                                {t('cards.policy')}
                              </Button>
                            )}
                            {!servicio.protected &&
                              onEtiquetaTerminada !== undefined && (
                                <Button
                                  size="small"
                                  aria-label={t('cards.moveLabel', { id: servicio.id })}
                                  onClick={() =>
                                    setDialogoEtiqueta({ tipo: 'mover', servicio })
                                  }
                                >
                                  {t('cards.move')}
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
            <section aria-label={t('cards.panel.resourcesTitle')} className="podpot-zona">
              <div className="podpot-cabecera-de-pagina">
                <Typography.Title level={2}>
                  {t('cards.panel.resourcesTitle')}
                </Typography.Title>
                <Link
                  to="/crear?camino=recurso"
                  aria-label={t('cards.panel.createResource')}
                  className="podpot-atajo-creacion"
                >
                  {t('cards.panel.createResource')}
                </Link>
              </div>
              <div
                role="list"
                aria-label={t('cards.panel.resourcesListLabel')}
                className="podpot-grupo__tarjetas"
              >
                {filtrado.recursos.map((recurso) => (
                  <article
                    key={recurso.id}
                    role="listitem"
                    aria-label={t('cards.panel.resourceLabel', { id: recurso.id })}
                    className="podpot-tarjeta"
                  >
                    <button
                      type="button"
                      className="podpot-tarjeta__enlace"
                      aria-label={t('cards.references.resourceSheet', {
                        id: recurso.id,
                      })}
                      onClick={() => setSeleccion({ tipo: 'recurso', id: recurso.id })}
                    >
                      <Typography.Text strong>{recurso.id}</Typography.Text>
                    </button>
                    <Typography.Text type="secondary">
                      {recurso.systemd.expected_unit}
                    </Typography.Text>
                    <Space size="small" wrap>
                      <Estado estado={recurso.state} />
                      <Tag>{etiquetaDeTipo(t, recurso.kind)}</Tag>
                      {recurso.shared && (
                        <Tag color="blue">
                          {t('cards.sharedWithCapital', {
                            cards: recurso.shared_with.join(', '),
                          })}
                        </Tag>
                      )}
                    </Space>
                    <Typography.Text type="secondary">
                      {recurso.used_by.length === 0
                        ? t('cards.sheet.unused')
                        : t('cards.panel.usedBy', {
                            list: recurso.used_by
                              .map((uso) => `${uso.service_id} (${uso.card_name})`)
                              .join(', '),
                          })}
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
            <section aria-label={t('cards.panel.externalsTitle')} className="podpot-zona">
              <Typography.Title level={2}>
                {t('cards.panel.externalsTitle')}
              </Typography.Title>
              <Typography.Paragraph type="secondary">
                {t('cards.panel.externalsIntroBefore')}
                <Link to="/limpieza">{t('cards.panel.externalsCleanupLink')}</Link>
                {t('cards.panel.externalsIntroAfter')}
              </Typography.Paragraph>
              <div
                role="list"
                aria-label={t('cards.panel.externalsListLabel')}
                className="podpot-grupo__tarjetas"
              >
                {filtrado.externos.map((externo) => (
                  <article
                    key={externo.id}
                    role="listitem"
                    aria-label={t('cards.panel.externalLabel', { name: externo.name })}
                    className="podpot-tarjeta"
                  >
                    <Typography.Text strong>{externo.name}</Typography.Text>
                    <Space size="small" wrap>
                      <Tag>{t('cards.panel.noQuadletTag')}</Tag>
                      <Tag>{etiquetaDeTipo(t, externo.kind)}</Tag>
                      {externo.state !== undefined && <Estado estado={externo.state} />}
                    </Space>
                    <dl className="podpot-tarjeta__datos">
                      <Dato etiqueta={t('cards.data.image')} valor={externo.image} />
                      <Dato
                        etiqueta={t('cards.data.referencedBy')}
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
            <section aria-label={t('cards.panel.unsupportedTitle')} className="podpot-zona">
              <Typography.Title level={2}>
                {t('cards.panel.unsupportedTitle')}
              </Typography.Title>
              <div
                role="list"
                aria-label={t('cards.panel.unsupportedListLabel')}
                className="podpot-grupo__tarjetas"
              >
                {filtrado.noGobernados.map((archivo) => (
                  <article
                    key={archivo.file_name}
                    role="listitem"
                    aria-label={t('cards.panel.unsupportedFileLabel', { file: archivo.file_name })}
                    className="podpot-tarjeta"
                  >
                    <Typography.Text strong>{archivo.file_name}</Typography.Text>
                    <Tag>
                      {t(
                        archivo.reason === 'excluded'
                          ? 'cards.panel.excludedTag'
                          : 'cards.panel.unsupportedTag',
                      )}
                    </Tag>
                    <Typography.Text type="secondary">{archivo.message}</Typography.Text>
                    <Typography.Text type="secondary">
                      {t('cards.panel.notEditable')}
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
