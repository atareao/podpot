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
import { useIdioma } from '../i18n/Idioma'
import type { ContextoIdioma } from '../i18n/Idioma'
import type { Clave } from '../i18n/tipos'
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

function fecha(
  ms: number | undefined,
  t: ContextoIdioma['t'],
  formatoFechaHora: ContextoIdioma['formatoFechaHora'],
): string {
  if (ms === undefined) return t('updates.unknownDate')
  return formatoFechaHora(ms)
}

function digestCorto(
  digest: string | undefined,
  t: ContextoIdioma['t'],
): string {
  if (digest === undefined) return t('updates.unknown')
  return digest.length > 19 ? `${digest.slice(0, 19)}…` : digest
}

function estadoEnLlano(
  vista: VistaTemporizador,
  t: ContextoIdioma['t'],
): string {
  if (!vista.timer.exists) return t('updates.timerNotInUserManager')
  const activo = vista.timer.active_state ?? t('updates.unknown')
  const archivo = vista.timer.unit_file_state ?? t('updates.unknown')
  return `${activo}, ${archivo}${vista.timer.sub_state !== undefined ? ` (${vista.timer.sub_state})` : ''}`
}

function podaEnLlano(
  vista: VistaTemporizador,
  t: ContextoIdioma['t'],
): string {
  if (vista.prunes_images === true) {
    return t('updates.prunesYes')
  }
  if (vista.prunes_images === false) {
    return t('updates.prunesNo')
  }
  return t('updates.prunesUnknown')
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
const GRUPOS: { status: string; clave: Clave }[] = [
  { status: 'available', clave: 'updates.group.available' },
  { status: 'up_to_date', clave: 'updates.group.upToDate' },
  { status: 'not_checkable', clave: 'updates.group.notCheckable' },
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
  const { t, formatoNumero } = useIdioma()
  if (vista.services.length === 0) {
    return <Typography.Paragraph>{t('updates.checkEmpty')}</Typography.Paragraph>
  }
  return (
    <>
      {GRUPOS.map((grupo) => {
        const servicios = vista.services.filter((s) => s.status === grupo.status)
        if (servicios.length === 0) return null
        return (
          <div key={grupo.status}>
            <Typography.Title level={3}>
              {t('updates.groupHeading', {
                title: t(grupo.clave),
                count: formatoNumero(servicios.length),
              })}
            </Typography.Title>
            <ul>
              {servicios.map((servicio: ResultadoDeComprobacion) => (
                <li key={servicio.service_id}>
                  {servicio.status !== 'up_to_date' && (
                    <Checkbox
                      aria-label={t('updates.selectService', { id: servicio.service_id })}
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
                    <Tag color="blue">{t('updates.previousImageSaved')}</Tag>
                  )}
                  {servicio.reverted === true && (
                    <Tag color="volcano">{t('updates.updateReverted')}</Tag>
                  )}
                  {servicio.declared_image !== undefined
                    ? ` ${servicio.declared_image}`
                    : ''}
                  : {servicio.message}
                  {servicio.remedy !== undefined
                    ? ` ${t('updates.wayOut', { remedy: servicio.remedy })}`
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
  const { t } = useIdioma()
  const tipo =
    vista.status === 'available'
      ? 'warning'
      : vista.status === 'up_to_date'
        ? 'success'
        : 'info'
  const titulo =
    vista.status === 'available'
      ? vista.available_version !== undefined
        ? t('updates.podpotNewVersion', { version: vista.available_version })
        : t('updates.podpotNewDigest')
      : vista.status === 'up_to_date'
        ? t('updates.podpotUpToDate', { version: vista.current_version })
        : t('updates.podpotNotCheckable')
  return (
    <Alert
      type={tipo}
      showIcon
      message={titulo}
      description={
        <>
          <div>{vista.message}</div>
          <div>
            {t('updates.currentVersion', { version: vista.current_version })}
            {vista.declared_image !== undefined
              ? t('updates.declaredImageSuffix', {
                  image: vista.declared_image,
                })
              : ''}
          </div>
          <div>
            {t('updates.runningDigestLabel')}{' '}
            <span title={vista.current_digest}>
              {digestCorto(vista.current_digest, t)}
            </span>
            {' · '}
            {t('updates.latestDigestLabel')}{' '}
            <span title={vista.available_digest}>
              {digestCorto(vista.available_digest, t)}
            </span>
          </div>
          {vista.remedy !== undefined && (
            <div>{t('updates.wayOut', { remedy: vista.remedy })}</div>
          )}
        </>
      }
      style={{ marginBottom: 16 }}
    />
  )
}

export default function Actualizaciones() {
  const { t, mensajeError, formatoFechaHora, formatoNumero, idioma } =
    useIdioma()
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
      if (planGlobal === null) throw new Error(t('updates.noConfirmedPlan'))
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
    activar: t('updates.enableTimer'),
    parar: t('updates.stopTimer'),
    inmediata: t('updates.confirmImmediateTitle'),
    hora: t('updates.confirmTimeTitle'),
    'quitar-hora': t('updates.removeOwnTime'),
  }
  const textoConfirmacion = (): string => {
    if (vista === undefined) return ''
    const calendario =
      vista.calendars.map((c) => c.spec).join(', ') ||
      t('updates.noCalendarRead')
    if (confirmando === 'activar') {
      return t('updates.confirmEnable', { calendar: calendario })
    }
    if (confirmando === 'parar') {
      return t('updates.confirmStop')
    }
    if (confirmando === 'inmediata') {
      return t('updates.confirmImmediate', { pruning: podaEnLlano(vista, t) })
    }
    if (confirmando === 'hora') {
      return vista.timer.active_state === 'active'
        ? t('updates.confirmTimeRestart', { time: hora })
        : t('updates.confirmTimeNoRestart', { time: hora })
    }
    return t('updates.confirmRemoveTime')
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-actualizaciones">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-actualizaciones" level={1} style={{ marginTop: 0 }}>
          {t('shell.updates')}
        </Typography.Title>
        <Link to="/" className="podpot-enlace-boton">
          {t('shell.backToQuadlets')}
        </Link>
      </div>
      <Typography.Paragraph type="secondary">
        {t('updates.intro')}
      </Typography.Paragraph>
      {parametros.get('reautenticado') !== null && (
        <Alert
          type="info"
          showIcon
          message={t('updates.reauthDone')}
          style={{ marginBottom: 16 }}
        />
      )}
      {error !== null && error !== undefined && (
        <Alert
          type="error"
          showIcon
          message={t('updates.operationError')}
          description={mensajeError(error)}
          action={
            necesitaReauth ? (
              <Button
                size="small"
                onClick={() => irAReautenticar('/actualizaciones?reautenticado=1')}
              >
                {t('updates.reauthenticate')}
              </Button>
            ) : (
              <Button size="small" onClick={() => void consulta.refetch()}>
                {t('shell.retry')}
              </Button>
            )
          }
          style={{ marginBottom: 16 }}
        />
      )}
      {consulta.isPending && (
        <Typography.Paragraph>{t('updates.loadingTimer')}</Typography.Paragraph>
      )}
      {vista !== undefined && (
        <>
          {vista.warning !== undefined && (
            <Alert
              type="warning"
              showIcon
              message={t('updates.policyWithoutTimer')}
              description={vista.warning}
              style={{ marginBottom: 16 }}
            />
          )}
          {vista.timer_degraded !== undefined && (
            <Alert
              type="warning"
              showIcon
              message={vista.timer_degraded.message}
              description={t('updates.remedy', { remedy: vista.timer_degraded.remedy })}
              style={{ marginBottom: 16 }}
            />
          )}
          {vista.service_degraded !== undefined && (
            <Alert
              type="warning"
              showIcon
              message={vista.service_degraded.message}
              description={t('updates.remedy', { remedy: vista.service_degraded.remedy })}
              style={{ marginBottom: 16 }}
            />
          )}
          <section aria-label={t('updates.timerStateLabel')} style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>{t('updates.nativeTimer')}</Typography.Title>
            <Typography.Paragraph>
              {t('updates.timerStateLine', { state: estadoEnLlano(vista, t) })}
            </Typography.Paragraph>
            <Typography.Paragraph>
              {t('updates.calendarLine', {
                calendars:
                  vista.calendars.length > 0
                    ? vista.calendars
                        .map((c) => `${c.base}=${c.spec}`)
                        .join(', ')
                    : t('updates.noCalendarDeclared'),
                next: fecha(vista.next_elapse_at_ms, t, formatoFechaHora),
                last: fecha(vista.last_trigger_at_ms, t, formatoFechaHora),
              })}
            </Typography.Paragraph>
            {vista.timer.fragment_path !== undefined && (
              <Typography.Paragraph type="secondary">
                {t('updates.fragmentLine', {
                  path: vista.timer.fragment_path,
                  dropIns:
                    vista.timer.drop_in_paths.length > 0
                      ? t('updates.dropInsSuffix', {
                          paths: vista.timer.drop_in_paths.join(', '),
                        })
                      : t('updates.noDropInsSuffix'),
                })}
              </Typography.Paragraph>
            )}
            <Typography.Paragraph type="secondary">
              {t('updates.serviceLine', {
                state: vista.service.exists
                  ? `${vista.service.active_state ?? t('updates.unknown')}, ${vista.service.unit_file_state ?? t('updates.unknown')}`
                  : t('updates.doesNotExist'),
                pruning: podaEnLlano(vista, t),
              })}
            </Typography.Paragraph>
            <Space wrap>
              <Button
                type="primary"
                disabled={vista.timer_degraded !== undefined || ocupado}
                onClick={() => setConfirmando('activar')}
              >
                {t('updates.enableTimer')}
              </Button>
              <Button
                disabled={vista.timer_degraded !== undefined || ocupado}
                onClick={() => setConfirmando('parar')}
              >
                {t('updates.stopTimer')}
              </Button>
              <Button
                disabled={vista.service_degraded !== undefined || ocupado}
                onClick={() => setConfirmando('inmediata')}
              >
                {t('updates.updateNow')}
              </Button>
              <Button onClick={() => void consulta.refetch()}>{t('updates.refresh')}</Button>
            </Space>
          </section>

          <section aria-label={t('updates.timeSectionLabel')} style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>{t('updates.dailyTime')}</Typography.Title>
            {vista.schedule.own_time !== undefined ? (
              <Typography.Paragraph>
                {t('updates.ownTimeLine', {
                  time: vista.schedule.own_time ?? '',
                })}
              </Typography.Paragraph>
            ) : (
              <Typography.Paragraph>{t('updates.noOwnTime')}</Typography.Paragraph>
            )}
            {vista.schedule.read_only && (
              <Alert
                type="warning"
                showIcon
                message={t('updates.readOnlyTimeTitle')}
                description={t('updates.readOnlyTimeHint', {
                  mount: vista.schedule.missing_mount ?? '',
                })}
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
                  description={t('updates.remedy', { remedy: bloqueo.remedy })}
                  style={{ marginBottom: 16 }}
                />
              ))}
            <Space wrap align="start">
              <Input
                aria-label={t('updates.dailyTimeInputLabel')}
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
                {t('updates.changeTime')}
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
                  {t('updates.removeOwnTime')}
                </Button>
              )}
            </Space>
            {!horaValida && hora !== '' && (
              <Typography.Paragraph type="danger">
                {t('updates.invalidTime')}
              </Typography.Paragraph>
            )}
          </section>

          <section aria-label={t('updates.activePolicies')} style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>{t('updates.activePolicies')}</Typography.Title>
            {vista.active_policies.length === 0 ? (
              <Typography.Paragraph>
                {t('updates.noActivePolicies')}
              </Typography.Paragraph>
            ) : (
              <ul>
                {vista.active_policies.map((politica) => (
                  <li key={politica.file_name}>
                    {politica.card_name} / {politica.service_id}: {politica.declared}
                    {politica.pending ? t('updates.pendingSuffix') : ''}{' '}
                    <Tag>{politica.file_name}</Tag>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section aria-label={t('updates.podpotVersion')} style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>{t('updates.podpotVersion')}</Typography.Title>
            <Typography.Paragraph type="secondary">
              {t('updates.podpotVersionIntro')}
            </Typography.Paragraph>
            <Space wrap style={{ marginBottom: 16 }}>
              <Button
                type="primary"
                disabled={ocupado || versionPodpot.isPending}
                onClick={() => versionPodpot.mutate()}
              >
                {t('updates.checkPodpotVersion')}
              </Button>
              <a
                href={
                  idioma === 'en'
                    ? 'https://github.com/atareao/podpot/blob/development/docs/publicacion.en.md'
                    : 'https://github.com/atareao/podpot/blob/development/docs/publicacion.md'
                }
                target="_blank"
                rel="noreferrer"
              >
                {t('updates.updateProcedureLink')}
              </a>
            </Space>
            {versionPodpot.isPending && (
              <Typography.Paragraph>
                {t('updates.askingRegistry')}
              </Typography.Paragraph>
            )}
            {versionPodpot.error !== null && versionPodpot.error !== undefined && (
              <Alert
                type="error"
                showIcon
                message={t('updates.podpotVersionCheckError')}
                description={mensajeError(versionPodpot.error)}
                style={{ marginBottom: 16 }}
              />
            )}
            {versionPodpot.data !== undefined && (
              <VersionDePodpot vista={versionPodpot.data} />
            )}
          </section>

          <section aria-label={t('updates.checkLabel')} style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>
              {t('updates.checkHeading')}
            </Typography.Title>
            <Typography.Paragraph type="secondary">
              {t('updates.checkIntro')}
            </Typography.Paragraph>
            <Space wrap style={{ marginBottom: 16 }}>
              <Button
                type="primary"
                disabled={ocupado}
                onClick={() => comprobar.mutate()}
              >
                {t('updates.checkUpdates')}
              </Button>
              <Button
                onClick={() => void consultaComprobacion.refetch()}
              >
                {t('updates.refreshList')}
              </Button>
              <Button
                disabled={ocupado || seleccionados.length === 0}
                onClick={() =>
                  pedirPlanGlobal.mutate({ mode: 'selected', services: seleccionados })
                }
              >
                {t('updates.updateSelected')}
              </Button>
              <Button
                disabled={ocupado || disponibles.length === 0}
                onClick={() =>
                  pedirPlanGlobal.mutate({ mode: 'all_available', services: [] })
                }
              >
                {t('updates.updateAllAvailable')}
              </Button>
            </Space>
            {comprobacion?.last_check !== undefined && (
              <Typography.Paragraph>
                {t('updates.lastCheck', {
                  origin:
                    comprobacion.last_check.origin === 'dry_run'
                      ? t('updates.originDryRun')
                      : comprobacion.last_check.origin === 'periodic'
                        ? t('updates.originPeriodic')
                        : t('updates.originManual'),
                  date: fecha(
                    comprobacion.last_check.checked_at_ms,
                    t,
                    formatoFechaHora,
                  ),
                })}{' '}
                {t('updates.availableCount', {
                  count: comprobacion.last_check.available,
                  formatted: formatoNumero(comprobacion.last_check.available),
                })}
                ,{' '}
                {t('updates.upToDateCount', {
                  count: comprobacion.last_check.up_to_date,
                  formatted: formatoNumero(comprobacion.last_check.up_to_date),
                })}
                ,{' '}
                {t('updates.notCheckableCount', {
                  count: comprobacion.last_check.not_checkable,
                  formatted: formatoNumero(
                    comprobacion.last_check.not_checkable,
                  ),
                })}
                {(comprobacion.last_check.skipped ?? 0) > 0
                  ? t('updates.skippedByTimerSuffix', {
                      count: comprobacion.last_check.skipped ?? 0,
                      formatted: formatoNumero(
                        comprobacion.last_check.skipped ?? 0,
                      ),
                    })
                  : ''}
                .
              </Typography.Paragraph>
            )}
            {comprobacion?.last_check !== undefined &&
              !comprobacion.last_check.annotated && (
                <Alert
                  type="warning"
                  showIcon
                  message={t('updates.notAnnotatedTitle')}
                  description={t('updates.notAnnotatedHint', {
                    error: comprobacion.last_check.annotation_error ?? '',
                    mount:
                      comprobacion.last_check.missing_mount !== undefined
                        ? t('updates.missingMountSuffix', {
                            mount: comprobacion.last_check.missing_mount,
                          })
                        : '',
                  })}
                  style={{ marginBottom: 16 }}
                />
              )}
            {comprobacion?.periodic !== undefined && (
              <Typography.Paragraph>
                {t('updates.periodicLine', {
                  frequency: comprobacion.periodic.frequency,
                  time: comprobacion.periodic.time,
                  timezone: comprobacion.periodic.timezone,
                  next:
                    comprobacion.periodic.next_check_at_ms === undefined
                      ? t('updates.notScheduled')
                      : fecha(
                          comprobacion.periodic.next_check_at_ms,
                          t,
                          formatoFechaHora,
                        ),
                })}
                {comprobacion.periodic.skipped_services.length > 0
                  ? t('updates.periodicSkippedSuffix', {
                      services:
                        comprobacion.periodic.skipped_services.join(', '),
                    })
                  : ''}
              </Typography.Paragraph>
            )}
            {(comprobacion?.previous_images?.length ?? 0) > 0 && (
              <ul aria-label={t('updates.previousImagesLabel')}>
                {comprobacion?.previous_images?.map((anterior) => (
                  <li key={anterior.service_id}>
                    {anterior.service_id}: {t('updates.previousImageSaved')}{' '}
                    <Tag>{anterior.previous_image_id ?? anterior.previous_image_digest}</Tag>
                    {anterior.candidate_image_id !== undefined && (
                      <span>
                        {' '}
                        {t('updates.candidateSuffix', {
                          id: anterior.candidate_image_id,
                        })}
                      </span>
                    )}
                    {anterior.reverted === true && (
                      <Tag color="volcano">{t('updates.updateReverted')}</Tag>
                    )}
                    {anterior.protection_until_ms !== undefined && (
                      <span>
                        {' '}
                        {t('updates.protectedUntil', {
                          date: fecha(
                            anterior.protection_until_ms,
                            t,
                            formatoFechaHora,
                          ),
                        })}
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

          <section aria-label={t('updates.dryRun')} style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>{t('updates.dryRun')}</Typography.Title>
            <Typography.Paragraph type="secondary">{vista.dry_run}.</Typography.Paragraph>
            <Button disabled={ocupado} onClick={() => enSeco.mutate()}>
              {t('updates.dryRun')}
            </Button>
          </section>

          {trabajo !== undefined && (
            <section aria-label={t('updates.jobResultLabel')} style={{ marginBottom: 24 }}>
              <Typography.Title level={2}>{t('updates.jobSummary')}</Typography.Title>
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
            ? t('updates.updateAllAvailable')
            : t('updates.updateSelected')
        }
        open={planGlobal !== null}
        onCancel={() => setPlanGlobal(null)}
        onOk={() => ejecutarGlobal.mutate()}
        okText={t('updates.confirmUpdate')}
        cancelText={t('updates.cancel')}
        confirmLoading={ejecutarGlobal.isPending}
        okButtonProps={{ disabled: planGlobal?.plan.executable !== true }}
      >
        {planGlobal !== null && (
          <>
            <Typography.Paragraph>
              {t('updates.planSummary', {
                services: t('updates.planServicesCount', {
                  count: planGlobal.plan.services.length,
                  formatted: formatoNumero(planGlobal.plan.services.length),
                }),
                sources: t('updates.planSourcesCount', {
                  count: planGlobal.plan.sources.length,
                  formatted: formatoNumero(planGlobal.plan.sources.length),
                }),
              })}
            </Typography.Paragraph>
            <ul>
              {planGlobal.plan.services.map((servicio) => (
                <li key={servicio.service_id}>
                  {servicio.card_name ?? ''} / {servicio.service_id}:{' '}
                  {servicio.source_kind}
                  {servicio.running
                    ? t('updates.runningSuffix')
                    : t('updates.stoppedStaysSuffix')}
                  {servicio.blocker !== undefined
                    ? t('updates.blockedSuffix', {
                        message: servicio.blocker.message,
                      })
                    : ''}
                  {servicio.previous_image_saved === true
                    ? t('updates.previousImageSavedSuffix')
                    : ''}
                </li>
              ))}
            </ul>
            {planGlobal.plan.sources.length > 0 && (
              <ul aria-label={t('updates.planSourcesLabel')}>
                {planGlobal.plan.sources.map((fuente) => (
                  <li key={fuente.id}>
                    {fuente.id}: {fuente.kind}
                    {fuente.affected_cards.length > 1
                      ? t('updates.sharedBySuffix', {
                          cards: fuente.affected_cards
                            .map((tarjeta) => tarjeta.name)
                            .join(', '),
                        })
                      : ''}
                  </li>
                ))}
              </ul>
            )}
            {(planGlobal.plan.excluded?.length ?? 0) > 0 && (
              <ul aria-label={t('updates.planExcludedLabel')}>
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
        okText={t('updates.confirm')}
        cancelText={t('updates.cancel')}
        confirmLoading={ocupado}
      >
        <Typography.Paragraph>{textoConfirmacion()}</Typography.Paragraph>
      </Modal>
    </section>
  )
}
