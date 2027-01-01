import { useEffect, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { Alert, Button, Checkbox, Input, Modal, Space, Tag, Typography } from 'antd'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import {
  activarTemporizador,
  cambiarHora,
  lanzarInmediata,
  pararTemporizador,
  quitarHora,
  vistaTemporizador,
} from '../api/temporizador'
import {
  comprobarActualizaciones,
  comprobarVersionPodpot,
  comprobacionEnSeco,
  ejecutarUpdateGlobal,
  planUpdateGlobal,
  vistaComprobacion,
} from '../api/comprobacion'
import { mensajeDeError } from '../api/errores'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import { trabajoTerminado } from '../types/modelo'
import type { VistaTemporizador } from '../types/temporizador'
import type {
  ResultadoDeComprobacion,
  VistaComprobacion,
  VistaVersionPodpot,
} from '../types/comprobacion'
import type { PlanDeUpdate } from '../types/modelo'

type Confirmacion = 'activar' | 'parar' | 'inmediata' | 'hora' | 'quitar-hora' | null

function fecha(ms: number | undefined): string {
  if (ms === undefined) return 'sin fecha conocida'
  return new Date(ms).toLocaleString('es-ES', { hour12: false })
}

function digestCorto(digest: string | undefined): string {
  if (digest === undefined) return 'desconocido'
  return digest.length > 19 ? `${digest.slice(0, 19)}…` : digest
}

function estadoEnLlano(vista: VistaTemporizador): string {
  if (!vista.timer.exists) return 'no existe en el gestor de usuario'
  const activo = vista.timer.active_state ?? 'desconocido'
  const archivo = vista.timer.unit_file_state ?? 'desconocido'
  return `${activo}, ${archivo}${vista.timer.sub_state !== undefined ? ` (${vista.timer.sub_state})` : ''}`
}

function podaEnLlano(vista: VistaTemporizador): string {
  if (vista.prunes_images === true) {
    return 'el servicio de tu distribución poda imágenes tras actualizar: se leyó de su comando'
  }
  if (vista.prunes_images === false) {
    return 'el servicio no poda imágenes: se leyó de su comando'
  }
  return 'no se pudo leer el comando del servicio: si poda imágenes es desconocido'
}

/**
 * Página de actualizaciones: gobierna el temporizador
 * nativo de Podman sin reinventarlo. Estado, calendario,
 * políticas activas sin temporizador, activar o parar,
 * hora propia con drop-in e inmediata como trabajo, la
 * comprobación sin descargar con selección y todo lo
 * disponible de plan exacto, la periódica según Ajustes
 * y la en seco sobre políticas efectivas.
 */
const GRUPOS: { status: string; titulo: string }[] = [
  { status: 'available', titulo: 'Actualización disponible' },
  { status: 'up_to_date', titulo: 'Al día' },
  { status: 'not_checkable', titulo: 'No comprobable' },
]

function ListaDeComprobacion({
  vista,
  seleccionados,
  alCambiar,
}: {
  vista: VistaComprobacion
  seleccionados: string[]
  alCambiar: (id: string, marcado: boolean) => void
}) {
  if (vista.services.length === 0) {
    return (
      <Typography.Paragraph>
        Todavía no hay comprobación anotada: pulsa Comprobar actualizaciones
        y la lista quedará aquí sin descargar nada.
      </Typography.Paragraph>
    )
  }
  return (
    <>
      {GRUPOS.map((grupo) => {
        const servicios = vista.services.filter((s) => s.status === grupo.status)
        if (servicios.length === 0) return null
        return (
          <div key={grupo.status}>
            <Typography.Title level={3}>
              {grupo.titulo} ({servicios.length})
            </Typography.Title>
            <ul>
              {servicios.map((servicio: ResultadoDeComprobacion) => (
                <li key={servicio.service_id}>
                  {servicio.status !== 'up_to_date' && (
                    <Checkbox
                      aria-label={`Seleccionar ${servicio.service_id}`}
                      checked={seleccionados.includes(servicio.service_id)}
                      onChange={(evento) =>
                        alCambiar(servicio.service_id, evento.target.checked)
                      }
                      style={{ marginRight: 8 }}
                    />
                  )}
                  {servicio.card_name} / {servicio.service_name}{' '}
                  <Tag>{servicio.service_id}</Tag>
                  {servicio.previous_image_saved === true && (
                    <Tag color="blue">imagen anterior guardada</Tag>
                  )}
                  {servicio.reverted === true && (
                    <Tag color="volcano">actualización revertida</Tag>
                  )}
                  {servicio.declared_image !== undefined
                    ? ` ${servicio.declared_image}`
                    : ''}
                  : {servicio.message}
                  {servicio.remedy !== undefined
                    ? ` Salida: ${servicio.remedy}.`
                    : ''}
                </li>
              ))}
            </ul>
          </div>
        )
      })}
    </>
  )
}

function VersionDePodpot({ vista }: { vista: VistaVersionPodpot }) {
  const tipo =
    vista.status === 'available'
      ? 'warning'
      : vista.status === 'up_to_date'
        ? 'success'
        : 'info'
  const titulo =
    vista.status === 'available'
      ? vista.available_version !== undefined
        ? `Versión nueva de podpot: ${vista.available_version}`
        : 'Digest nuevo de podpot'
      : vista.status === 'up_to_date'
        ? `Podpot ${vista.current_version} está al día`
        : 'Versión de podpot no comprobable'
  return (
    <Alert
      type={tipo}
      showIcon
      message={titulo}
      description={
        <>
          <div>{vista.message}</div>
          <div>
            Versión actual: {vista.current_version}
            {vista.declared_image !== undefined
              ? ` · imagen declarada: ${vista.declared_image}`
              : ''}
          </div>
          <div>
            Digest que corre:{' '}
            <span title={vista.current_digest}>
              {digestCorto(vista.current_digest)}
            </span>
            {' · '}digest de latest:{' '}
            <span title={vista.available_digest}>
              {digestCorto(vista.available_digest)}
            </span>
          </div>
          {vista.remedy !== undefined && <div>Salida: {vista.remedy}.</div>}
        </>
      }
      style={{ marginBottom: 16 }}
    />
  )
}

export default function Actualizaciones() {
  const queryClient = useQueryClient()
  const [parametros] = useSearchParams()
  const [confirmando, setConfirmando] = useState<Confirmacion>(null)
  const [seleccionGuardada, setSeleccionGuardada] = useState<{
    identidad: string
    ids: string[]
  }>({ identidad: '', ids: [] })
  const [planGlobal, setPlanGlobal] = useState<{
    mode: 'selected' | 'all_available'
    requested: string[]
    plan: PlanDeUpdate
  } | null>(null)
  const [trabajoId, setTrabajoId] = useState<string | null>(null)
  const [horaGuardada, setHoraGuardada] = useState<{ identidad: string; valor: string } | null>(
    null,
  )
  const trabajos = useTrabajosEnVivo()
  const trabajo =
    trabajoId === null ? undefined : trabajos.trabajos.find((t) => t.id === trabajoId)
  const trabajoCerradoId =
    trabajo !== undefined && trabajoTerminado(trabajo) ? trabajo.id : null

  const consulta = useQuery({
    queryKey: ['temporizador'],
    queryFn: () => vistaTemporizador(),
    refetchOnWindowFocus: false,
  })
  const vista: VistaTemporizador | undefined = consulta.data
  const consultaComprobacion = useQuery({
    queryKey: ['comprobacion'],
    queryFn: () => vistaComprobacion(),
    refetchOnWindowFocus: false,
  })
  const comprobacion: VistaComprobacion | undefined = consultaComprobacion.data
  // Selección derivada en el render sobre la identidad de
  // la lista enseñada; sin limpiar en efecto.
  const identidadLista =
    comprobacion === undefined
      ? ''
      : comprobacion.services.map((servicio) => servicio.service_id).join(',')
  const seleccionados =
    seleccionGuardada.identidad === identidadLista
      ? seleccionGuardada.ids.filter((id) =>
          comprobacion?.services.some(
            (servicio) => servicio.service_id === id && servicio.status !== 'up_to_date',
          ),
        )
      : []
  const disponibles =
    comprobacion?.services.filter((servicio) => servicio.status === 'available') ?? []
  const alCambiarSeleccion = (id: string, marcado: boolean) =>
    setSeleccionGuardada({
      identidad: identidadLista,
      ids: marcado
        ? [...seleccionados, id]
        : seleccionados.filter((otro) => otro !== id),
    })

  // La hora del campo se deriva de la vista: lo tecleado
  // solo cuenta sobre la huella que se enseñó, sin
  // limpiar estado desde un efecto.
  const identidadHorario =
    vista === undefined
      ? ''
      : `${vista.schedule.own_time ?? ''}:${vista.schedule.fingerprint?.digest ?? ''}`
  const hora =
    horaGuardada !== null && horaGuardada.identidad === identidadHorario
      ? horaGuardada.valor
      : (vista?.schedule.own_time ?? '')
  const horaValida = /^([01]\d|2[0-3]):[0-5]\d$/.test(hora)

  const alTerminar = (nueva: VistaTemporizador) => {
    queryClient.setQueryData(['temporizador'], nueva)
    setConfirmando(null)
  }
  const activar = useMutation({ mutationFn: activarTemporizador, onSuccess: alTerminar })
  const parar = useMutation({ mutationFn: pararTemporizador, onSuccess: alTerminar })
  const inmediata = useMutation({
    mutationFn: lanzarInmediata,
    onSuccess: (creado) => {
      setTrabajoId(creado.id)
      setConfirmando(null)
    },
  })
  const alLanzarComprobacion = (creado: { id: string }) => {
    setTrabajoId(creado.id)
  }
  const comprobar = useMutation({
    mutationFn: comprobarActualizaciones,
    onSuccess: alLanzarComprobacion,
  })
  const pedirPlanGlobal = useMutation({
    mutationFn: (entrada: { mode: 'selected' | 'all_available'; services: string[] }) =>
      planUpdateGlobal(entrada.mode, entrada.services),
    onSuccess: (plan, entrada) =>
      setPlanGlobal({ mode: entrada.mode, requested: entrada.services, plan }),
  })
  const ejecutarGlobal = useMutation({
    mutationFn: () => {
      if (planGlobal === null) throw new Error('sin plan confirmado')
      return ejecutarUpdateGlobal(planGlobal.mode, planGlobal.requested, planGlobal.plan)
    },
    onSuccess: (creado) => {
      setTrabajoId(creado.id)
      setPlanGlobal(null)
    },
  })
  const enSeco = useMutation({
    mutationFn: comprobacionEnSeco,
    onSuccess: alLanzarComprobacion,
  })
  const versionPodpot = useMutation({ mutationFn: comprobarVersionPodpot })
  const guardarHora = useMutation({
    mutationFn: () => cambiarHora(hora, vista?.schedule.fingerprint),
    onSuccess: alTerminar,
  })
  const retirarHora = useMutation({
    mutationFn: () => quitarHora(vista?.schedule.fingerprint),
    onSuccess: alTerminar,
  })

  useEffect(() => {
    if (trabajoCerradoId !== null) {
      void queryClient.invalidateQueries({ queryKey: ['temporizador'] })
      void queryClient.invalidateQueries({ queryKey: ['comprobacion'] })
    }
  }, [trabajoCerradoId, queryClient])

  const error =
    consulta.error ??
    activar.error ??
    parar.error ??
    inmediata.error ??
    comprobar.error ??
    pedirPlanGlobal.error ??
    ejecutarGlobal.error ??
    enSeco.error ??
    consultaComprobacion.error ??
    guardarHora.error ??
    retirarHora.error
  const necesitaReauth =
    error !== null && error !== undefined && esErrorDeReautenticacion(error)
  const ocupado =
    activar.isPending ||
    parar.isPending ||
    inmediata.isPending ||
    comprobar.isPending ||
    pedirPlanGlobal.isPending ||
    ejecutarGlobal.isPending ||
    enSeco.isPending ||
    guardarHora.isPending ||
    retirarHora.isPending

  const confirmar = () => {
    if (confirmando === 'activar') activar.mutate()
    if (confirmando === 'parar') parar.mutate()
    if (confirmando === 'inmediata') inmediata.mutate()
    if (confirmando === 'hora') guardarHora.mutate()
    if (confirmando === 'quitar-hora') retirarHora.mutate()
  }

  const tituloConfirmacion: Record<Exclude<Confirmacion, null>, string> = {
    activar: 'Activar el temporizador',
    parar: 'Parar el temporizador',
    inmediata: 'Lanzar la actualización inmediata',
    hora: 'Cambiar la hora del temporizador',
    'quitar-hora': 'Quitar la hora propia',
  }
  const textoConfirmacion = (): string => {
    if (vista === undefined) return ''
    const calendario = vista.calendars.map((c) => c.spec).join(', ') || 'sin calendario leído'
    if (confirmando === 'activar') {
      return `Se habilitará y arrancará podman-auto-update.timer con su calendario (${calendario}). Podman actualizará solo los contenedores con política activa y reiniciará los que cambien de imagen.`
    }
    if (confirmando === 'parar') {
      return 'Se parará y deshabilitará podman-auto-update.timer. Las políticas activas quedarán declaradas pero no se aplicarán solas hasta volver a activarlo.'
    }
    if (confirmando === 'inmediata') {
      return `Se pedirá a Podman su actualización automática ahora, con su vuelta atrás nativa. ${podaEnLlano(vista)}. El detalle por contenedor saldrá del modelo, el journal y la siguiente foto.`
    }
    if (confirmando === 'hora') {
      return `Se escribirá el drop-in propio con la hora diaria ${hora}, se recargará systemd${vista.timer.active_state === 'active' ? ', se reiniciará el temporizador' : ''} y se verificará el calendario y el próximo disparo antes de decir hecho.`
    }
    return 'Se borrará solo el drop-in propio de podpot y el temporizador volverá al horario de paquete que declare systemd.'
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-actualizaciones">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-actualizaciones" level={1} style={{ marginTop: 0 }}>
          Actualizaciones
        </Typography.Title>
        <Link to="/" className="podpot-enlace-boton">
          Volver a Quadlets
        </Link>
      </div>
      <Typography.Paragraph type="secondary">
        El temporizador nativo de Podman aplica la política de cada servicio.
        Podpot lo gobierna sin reinventarlo: activar, parar, su hora y lanzar
        la inmediata es pedirle a Podman lo suyo.
      </Typography.Paragraph>
      {parametros.get('reautenticado') !== null && (
        <Alert
          type="info"
          showIcon
          message="Reautenticación hecha: confirma de nuevo; nada se ejecutó solo."
          style={{ marginBottom: 16 }}
        />
      )}
      {error !== null && error !== undefined && (
        <Alert
          type="error"
          showIcon
          message="No se pudo completar la operación del temporizador"
          description={mensajeDeError(error)}
          action={
            necesitaReauth ? (
              <Button
                size="small"
                onClick={() => irAReautenticar('/actualizaciones?reautenticado=1')}
              >
                Reautenticarse
              </Button>
            ) : (
              <Button size="small" onClick={() => void consulta.refetch()}>
                Reintentar
              </Button>
            )
          }
          style={{ marginBottom: 16 }}
        />
      )}
      {consulta.isPending && (
        <Typography.Paragraph>Cargando el temporizador…</Typography.Paragraph>
      )}
      {vista !== undefined && (
        <>
          {vista.warning !== undefined && (
            <Alert
              type="warning"
              showIcon
              message="Política activa sin temporizador"
              description={vista.warning}
              style={{ marginBottom: 16 }}
            />
          )}
          {vista.timer_degraded !== undefined && (
            <Alert
              type="warning"
              showIcon
              message={vista.timer_degraded.message}
              description={`Remedio: ${vista.timer_degraded.remedy}`}
              style={{ marginBottom: 16 }}
            />
          )}
          {vista.service_degraded !== undefined && (
            <Alert
              type="warning"
              showIcon
              message={vista.service_degraded.message}
              description={`Remedio: ${vista.service_degraded.remedy}`}
              style={{ marginBottom: 16 }}
            />
          )}
          <section aria-label="Estado del temporizador" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>Temporizador nativo</Typography.Title>
            <Typography.Paragraph>
              podman-auto-update.timer: {estadoEnLlano(vista)}.
            </Typography.Paragraph>
            <Typography.Paragraph>
              Calendario declarado por systemd:{' '}
              {vista.calendars.length > 0
                ? vista.calendars.map((c) => `${c.base}=${c.spec}`).join(', ')
                : 'ninguno leído'}
              . Próxima ejecución: {fecha(vista.next_elapse_at_ms)}. Último
              disparo: {fecha(vista.last_trigger_at_ms)}.
            </Typography.Paragraph>
            {vista.timer.fragment_path !== undefined && (
              <Typography.Paragraph type="secondary">
                Fragmento: {vista.timer.fragment_path}
                {vista.timer.drop_in_paths.length > 0
                  ? `; drop-ins: ${vista.timer.drop_in_paths.join(', ')}`
                  : '; sin drop-ins declarados'}
                .
              </Typography.Paragraph>
            )}
            <Typography.Paragraph type="secondary">
              Servicio podman-auto-update.service:{' '}
              {vista.service.exists
                ? `${vista.service.active_state ?? 'desconocido'}, ${vista.service.unit_file_state ?? 'desconocido'}`
                : 'no existe'}
              . {podaEnLlano(vista)}.
            </Typography.Paragraph>
            <Space wrap>
              <Button
                type="primary"
                disabled={vista.timer_degraded !== undefined || ocupado}
                onClick={() => setConfirmando('activar')}
              >
                Activar el temporizador
              </Button>
              <Button
                disabled={vista.timer_degraded !== undefined || ocupado}
                onClick={() => setConfirmando('parar')}
              >
                Parar el temporizador
              </Button>
              <Button
                disabled={vista.service_degraded !== undefined || ocupado}
                onClick={() => setConfirmando('inmediata')}
              >
                Actualizar ahora
              </Button>
              <Button onClick={() => void consulta.refetch()}>Refrescar</Button>
            </Space>
          </section>

          <section aria-label="Hora del temporizador" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>Hora diaria</Typography.Title>
            {vista.schedule.own_time !== undefined ? (
              <Typography.Paragraph>
                Hora propia de podpot: {vista.schedule.own_time} cada día, con
                su drop-in 50-podpot.conf.
              </Typography.Paragraph>
            ) : (
              <Typography.Paragraph>
                Sin hora propia: manda el horario de paquete que declara
                systemd.
              </Typography.Paragraph>
            )}
            {vista.schedule.read_only && (
              <Alert
                type="warning"
                showIcon
                message="La hora se enseña en solo lectura"
                description={`Falta el montaje del directorio de drop-ins en el Quadlet de podpot: ${vista.schedule.missing_mount ?? ''}. Crea el directorio en el anfitrión si no existe y reinicia podpot.`}
                style={{ marginBottom: 16 }}
              />
            )}
            {vista.schedule.blockers
              .filter((bloqueo) => bloqueo.code !== 'timer_drop_in_read_only')
              .map((bloqueo) => (
                <Alert
                  key={bloqueo.code}
                  type="warning"
                  showIcon
                  message={bloqueo.message}
                  description={`Remedio: ${bloqueo.remedy}`}
                  style={{ marginBottom: 16 }}
                />
              ))}
            <Space wrap align="start">
              <Input
                aria-label="Hora diaria del temporizador"
                placeholder="04:30"
                value={hora}
                disabled={vista.schedule.read_only}
                onChange={(evento) =>
                  setHoraGuardada({ identidad: identidadHorario, valor: evento.target.value })
                }
                style={{ width: 120 }}
              />
              <Button
                type="primary"
                disabled={
                  vista.schedule.read_only ||
                  vista.schedule.blockers.length > 0 ||
                  !horaValida ||
                  ocupado
                }
                onClick={() => setConfirmando('hora')}
              >
                Cambiar la hora
              </Button>
              {vista.schedule.own_time !== undefined && (
                <Button
                  disabled={
                    vista.schedule.read_only ||
                    vista.schedule.blockers.length > 0 ||
                    ocupado
                  }
                  onClick={() => setConfirmando('quitar-hora')}
                >
                  Quitar la hora propia
                </Button>
              )}
            </Space>
            {!horaValida && hora !== '' && (
              <Typography.Paragraph type="danger">
                La hora tiene que ser diaria en formato HH:MM, de 00:00 a 23:59.
              </Typography.Paragraph>
            )}
          </section>

          <section aria-label="Políticas activas" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>Políticas activas</Typography.Title>
            {vista.active_policies.length === 0 ? (
              <Typography.Paragraph>
                Ningún servicio declara política activa: el temporizador no
                tiene nada que aplicar.
              </Typography.Paragraph>
            ) : (
              <ul>
                {vista.active_policies.map((politica) => (
                  <li key={politica.file_name}>
                    {politica.card_name} / {politica.service_id}: {politica.declared}
                    {politica.pending ? ' (pendiente de aplicar)' : ''}{' '}
                    <Tag>{politica.file_name}</Tag>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section aria-label="Versión de podpot" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>Versión de podpot</Typography.Title>
            <Typography.Paragraph type="secondary">
              Esto es solo podpot, no tus servicios: al pulsar se pregunta
              al registro de su imagen declarada por el digest de latest y
              por las etiquetas, sin descargar nada y sin aviso
              automático. Sin pulsar no se pregunta nada. Actualizar
              podpot es a mano, con el procedimiento de la guía de
              publicación, y el panel se corta al reiniciar.
            </Typography.Paragraph>
            <Space wrap style={{ marginBottom: 16 }}>
              <Button
                type="primary"
                disabled={ocupado || versionPodpot.isPending}
                onClick={() => versionPodpot.mutate()}
              >
                Comprobar versión de podpot
              </Button>
              <a
                href="https://github.com/atareao/podpot/blob/development/docs/publicacion.md"
                target="_blank"
                rel="noreferrer"
              >
                Procedimiento de actualización y vuelta atrás
              </a>
            </Space>
            {versionPodpot.isPending && (
              <Typography.Paragraph>
                Preguntando al registro…
              </Typography.Paragraph>
            )}
            {versionPodpot.error !== null && versionPodpot.error !== undefined && (
              <Alert
                type="error"
                showIcon
                message="No se pudo comprobar la versión de podpot"
                description={mensajeDeError(versionPodpot.error)}
                style={{ marginBottom: 16 }}
              />
            )}
            {versionPodpot.data !== undefined && (
              <VersionDePodpot vista={versionPodpot.data} />
            )}
          </section>

          <section aria-label="Comprobación" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>
              Comprobación sin descargar
            </Typography.Title>
            <Typography.Paragraph type="secondary">
              Pregunta a cada registro por el digest de su etiqueta y compara
              en local lo demás: no descarga capas, no ejecuta unidades
              .image ni construye .build, y no reinicia nada. Desde esta
              lista se actualiza lo seleccionado o todo lo disponible, con
              plan exacto confirmado; la propia solo entra si se selecciona
              expresamente y lo parado se queda parado.
            </Typography.Paragraph>
            <Space wrap style={{ marginBottom: 16 }}>
              <Button
                type="primary"
                disabled={ocupado}
                onClick={() => comprobar.mutate()}
              >
                Comprobar actualizaciones
              </Button>
              <Button
                onClick={() => void consultaComprobacion.refetch()}
              >
                Refrescar la lista
              </Button>
              <Button
                disabled={ocupado || seleccionados.length === 0}
                onClick={() =>
                  pedirPlanGlobal.mutate({ mode: 'selected', services: seleccionados })
                }
              >
                Actualizar seleccionados
              </Button>
              <Button
                disabled={ocupado || disponibles.length === 0}
                onClick={() =>
                  pedirPlanGlobal.mutate({ mode: 'all_available', services: [] })
                }
              >
                Actualizar todo lo disponible
              </Button>
            </Space>
            {comprobacion?.last_check !== undefined && (
              <Typography.Paragraph>
                Última comprobación{' '}
                {comprobacion.last_check.origin === 'dry_run'
                  ? 'en seco'
                  : comprobacion.last_check.origin === 'periodic'
                    ? 'periódica'
                    : 'manual'}{' '}
                el {fecha(comprobacion.last_check.checked_at_ms)}:{' '}
                {comprobacion.last_check.available} disponibles,{' '}
                {comprobacion.last_check.up_to_date} al día,{' '}
                {comprobacion.last_check.not_checkable} no comprobables
                {(comprobacion.last_check.skipped ?? 0) > 0
                  ? `, ${comprobacion.last_check.skipped} omitidas por temporizador nativo`
                  : ''}
                .
              </Typography.Paragraph>
            )}
            {comprobacion?.last_check !== undefined &&
              !comprobacion.last_check.annotated && (
                <Alert
                  type="warning"
                  showIcon
                  message="La comprobación no se pudo anotar en el estado"
                  description={`${comprobacion.last_check.annotation_error ?? ''}${
                    comprobacion.last_check.missing_mount !== undefined
                      ? ` Montaje que falta: ${comprobacion.last_check.missing_mount}.`
                      : ''
                  } Sin anotar no hay marca en las tarjetas.`}
                  style={{ marginBottom: 16 }}
                />
              )}
            {comprobacion?.periodic !== undefined && (
              <Typography.Paragraph>
                Comprobación periódica: {comprobacion.periodic.frequency} a las{' '}
                {comprobacion.periodic.time} ({comprobacion.periodic.timezone});
                próxima{' '}
                {comprobacion.periodic.next_check_at_ms === undefined
                  ? 'sin programar'
                  : fecha(comprobacion.periodic.next_check_at_ms)}
                .
                {comprobacion.periodic.skipped_services.length > 0
                  ? ` Omitidas por temporizador nativo: ${comprobacion.periodic.skipped_services.join(', ')}.`
                  : ''}
              </Typography.Paragraph>
            )}
            {(comprobacion?.previous_images?.length ?? 0) > 0 && (
              <ul aria-label="Imágenes anteriores guardadas">
                {comprobacion?.previous_images?.map((anterior) => (
                  <li key={anterior.service_id}>
                    {anterior.service_id}: imagen anterior guardada{' '}
                    <Tag>{anterior.previous_image_id ?? anterior.previous_image_digest}</Tag>
                    {anterior.candidate_image_id !== undefined && (
                      <span> candidata {anterior.candidate_image_id}</span>
                    )}
                    {anterior.reverted === true && (
                      <Tag color="volcano">actualización revertida</Tag>
                    )}
                    {anterior.protection_until_ms !== undefined && (
                      <span>
                        {' '}
                        protegida en limpieza hasta{' '}
                        {fecha(anterior.protection_until_ms)}
                      </span>
                    )}
                  </li>
                ))}
              </ul>
            )}
            {comprobacion !== undefined && (
              <ListaDeComprobacion
                vista={comprobacion}
                seleccionados={seleccionados}
                alCambiar={alCambiarSeleccion}
              />
            )}
          </section>

          <section aria-label="Comprobación en seco" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>Comprobación en seco</Typography.Title>
            <Typography.Paragraph type="secondary">{vista.dry_run}.</Typography.Paragraph>
            <Button disabled={ocupado} onClick={() => enSeco.mutate()}>
              Comprobación en seco
            </Button>
          </section>

          {trabajo !== undefined && (
            <section aria-label="Resultado del trabajo" style={{ marginBottom: 24 }}>
              <Typography.Title level={2}>Resumen del trabajo</Typography.Title>
              <ul>
                {trabajo.elements.map((elemento) => (
                  <li key={elemento.id}>
                    {elemento.id}: {elemento.status}
                    {elemento.code !== undefined ? ` (${elemento.code})` : ''}
                    {elemento.message !== undefined ? ` — ${elemento.message}` : ''}
                  </li>
                ))}
              </ul>
            </section>
          )}
        </>
      )}
      <Modal
        title={
          planGlobal?.mode === 'all_available'
            ? 'Actualizar todo lo disponible'
            : 'Actualizar seleccionados'
        }
        open={planGlobal !== null}
        onCancel={() => setPlanGlobal(null)}
        onOk={() => ejecutarGlobal.mutate()}
        okText="Confirmar actualización"
        cancelText="Cancelar"
        confirmLoading={ejecutarGlobal.isPending}
        okButtonProps={{ disabled: planGlobal?.plan.executable !== true }}
      >
        {planGlobal !== null && (
          <>
            <Typography.Paragraph>
              Plan exacto: {planGlobal.plan.services.length} servicios y{' '}
              {planGlobal.plan.sources.length} fuentes; antes de descargar se
              anota la imagen anterior de cada servicio y queda protegida en
              limpieza.
            </Typography.Paragraph>
            <ul>
              {planGlobal.plan.services.map((servicio) => (
                <li key={servicio.service_id}>
                  {servicio.card_name ?? ''} / {servicio.service_id}:{' '}
                  {servicio.source_kind}
                  {servicio.running ? ' en marcha' : ' parado, se queda parado'}
                  {servicio.blocker !== undefined
                    ? ` — bloqueado: ${servicio.blocker.message}`
                    : ''}
                  {servicio.previous_image_saved === true
                    ? ' — imagen anterior guardada'
                    : ''}
                </li>
              ))}
            </ul>
            {planGlobal.plan.sources.length > 0 && (
              <ul aria-label="Fuentes del plan">
                {planGlobal.plan.sources.map((fuente) => (
                  <li key={fuente.id}>
                    {fuente.id}: {fuente.kind}
                    {fuente.affected_cards.length > 1
                      ? ` — compartida por ${fuente.affected_cards.map((tarjeta) => tarjeta.name).join(', ')}`
                      : ''}
                  </li>
                ))}
              </ul>
            )}
            {(planGlobal.plan.excluded?.length ?? 0) > 0 && (
              <ul aria-label="Excluidos del plan">
                {planGlobal.plan.excluded?.map((excluido) => (
                  <li key={excluido.service_id}>
                    {excluido.service_id}: {excluido.message}
                  </li>
                ))}
              </ul>
            )}
            {planGlobal.plan.warnings.map((aviso) => (
              <Alert key={aviso} type="warning" showIcon message={aviso} />
            ))}
            {planGlobal.plan.blockers.map((bloqueo) => (
              <Alert
                key={bloqueo.code}
                type="error"
                showIcon
                message={bloqueo.message}
              />
            ))}
          </>
        )}
      </Modal>
      <Modal
        title={confirmando === null ? '' : tituloConfirmacion[confirmando]}
        open={confirmando !== null}
        onCancel={() => setConfirmando(null)}
        onOk={confirmar}
        okText="Confirmar"
        cancelText="Cancelar"
        confirmLoading={ocupado}
      >
        <Typography.Paragraph>{textoConfirmacion()}</Typography.Paragraph>
      </Modal>
    </section>
  )
}
