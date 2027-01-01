import { useEffect, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { Alert, Button, Input, Modal, Space, Tag, Typography } from 'antd'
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
  comprobacionEnSeco,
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
} from '../types/comprobacion'

type Confirmacion = 'activar' | 'parar' | 'inmediata' | 'hora' | 'quitar-hora' | null

function fecha(ms: number | undefined): string {
  if (ms === undefined) return 'sin fecha conocida'
  return new Date(ms).toLocaleString('es-ES', { hour12: false })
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
 * hora propia con drop-in e inmediata como trabajo, y
 * la comprobación sin descargar con su lista y la en
 * seco del temporizador sobre políticas efectivas.
 */
const GRUPOS: { status: string; titulo: string }[] = [
  { status: 'available', titulo: 'Actualización disponible' },
  { status: 'up_to_date', titulo: 'Al día' },
  { status: 'not_checkable', titulo: 'No comprobable' },
]

function ListaDeComprobacion({ vista }: { vista: VistaComprobacion }) {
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
                  {servicio.card_name} / {servicio.service_name}{' '}
                  <Tag>{servicio.service_id}</Tag>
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

export default function Actualizaciones() {
  const queryClient = useQueryClient()
  const [parametros] = useSearchParams()
  const [confirmando, setConfirmando] = useState<Confirmacion>(null)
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
  const enSeco = useMutation({
    mutationFn: comprobacionEnSeco,
    onSuccess: alLanzarComprobacion,
  })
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

          <section aria-label="Comprobación" style={{ marginBottom: 24 }}>
            <Typography.Title level={2}>
              Comprobación sin descargar
            </Typography.Title>
            <Typography.Paragraph type="secondary">
              Pregunta a cada registro por el digest de su etiqueta y compara
              en local lo demás: no descarga capas, no ejecuta unidades
              .image ni construye .build, y no reinicia nada. Actualizar
              desde esta lista todavía no existe: de momento la lista dice
              qué hay y la marca vive en cada tarjeta.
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
            </Space>
            {comprobacion?.last_check !== undefined && (
              <Typography.Paragraph>
                Última comprobación{' '}
                {comprobacion.last_check.origin === 'dry_run'
                  ? 'en seco'
                  : 'manual'}{' '}
                el {fecha(comprobacion.last_check.checked_at_ms)}:{' '}
                {comprobacion.last_check.available} disponibles,{' '}
                {comprobacion.last_check.up_to_date} al día,{' '}
                {comprobacion.last_check.not_checkable} no comprobables.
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
            {comprobacion !== undefined && (
              <ListaDeComprobacion vista={comprobacion} />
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
            <section aria-label="Resultado de la inmediata" style={{ marginBottom: 24 }}>
              <Typography.Title level={2}>Actualización inmediata</Typography.Title>
              <ul>
                {trabajo.elements.map((elemento) => (
                  <li key={elemento.id}>
                    {elemento.unit}: {elemento.status}
                    {elemento.message !== undefined ? ` — ${elemento.message}` : ''}
                  </li>
                ))}
              </ul>
            </section>
          )}
        </>
      )}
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
