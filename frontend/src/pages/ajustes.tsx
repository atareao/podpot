import { useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import {
  Alert,
  App,
  Button,
  Card,
  Checkbox,
  Input,
  Select,
  Space,
  Spin,
  Tag,
  Typography,
} from 'antd'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { guardarAjustes, obtenerAjustes } from '../api/ajustes'
import { mensajeDeError } from '../api/errores'
import { ErrorDeApi, esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { claves } from '../hooks/claves'
import { DialogoPolitica } from '../components/PanelDelModelo/DialogoPolitica'
import type { ResultadoDePolitica } from '../types/modelo'
import type { Ajustes as VistaAjustes, GuardarAjustes } from '../types/ajustes'

const ORIGENES: Record<string, string> = {
  default: 'valor seguro por defecto',
  file: 'archivo de Ajustes',
  legacy_env: 'variable heredada del Quadlet',
}

interface Borrador {
  default_auto_update: string
  check_frequency: string
  check_time: string
  webhook_update_available: boolean
  webhook_url: string
  rollback_window_minutes: string
  rollback_retention_days: string
}

function borradorDesde(vista: VistaAjustes): Borrador {
  return {
    default_auto_update: vista.default_auto_update,
    check_frequency: vista.check_frequency,
    check_time: vista.check_time,
    webhook_update_available: vista.webhook_update_available,
    webhook_url: vista.webhook_url ?? '',
    rollback_window_minutes: String(vista.rollback_window_minutes),
    rollback_retention_days: String(vista.rollback_retention_days),
  }
}

function erroresPorClave(error: unknown): Record<string, string> {
  if (!(error instanceof ErrorDeApi)) return {}
  const detalle = error.details
  if (typeof detalle !== 'object' || detalle === null) return {}
  const campos = (detalle as { fields?: unknown }).fields
  if (typeof campos !== 'object' || campos === null) return {}
  const salida: Record<string, string> = {}
  for (const [clave, mensaje] of Object.entries(campos)) {
    if (typeof mensaje === 'string') salida[clave] = mensaje
  }
  return salida
}

/**
 * Ajustes persistentes en HOME, aplicados sin reiniciar.
 * Arranque y cerradura no se tocan desde aquí: puerto,
 * hosts y OIDC siguen en el Quadlet. La política por
 * defecto manda ya al crear servicios y se puede aplicar
 * a los existentes con plan exacto; la frecuencia y hora
 * de comprobación y el aviso de disponible mandan desde
 * este guardado; el webhook también.
 */
export default function Ajustes() {
  const { notification } = App.useApp()
  const queryClient = useQueryClient()
  const [parametros] = useSearchParams()
  const [borradorGuardado, setBorradorGuardado] = useState<Borrador | null>(null)
  const [aplicandoDefecto, setAplicandoDefecto] = useState(false)

  const consulta = useQuery({
    queryKey: claves.ajustes,
    queryFn: ({ signal }) => obtenerAjustes(signal),
    refetchOnWindowFocus: false,
  })
  const vista = consulta.data
  const borrador =
    borradorGuardado ?? (vista === undefined ? null : borradorDesde(vista))

  const guardar = useMutation({
    mutationFn: (cuerpo: GuardarAjustes) => guardarAjustes(cuerpo),
    onSuccess: (nueva) => {
      queryClient.setQueryData(claves.ajustes, nueva)
      setBorradorGuardado(null)
      notification.success({ message: 'Ajustes guardados y aplicados sin reiniciar.' })
    },
  })

  const error = consulta.error ?? guardar.error
  const necesitaReauth =
    error !== null && error !== undefined && esErrorDeReautenticacion(error)
  const errores = erroresPorClave(guardar.error)
  const soloLectura = vista?.read_only ?? null

  const ventana = Number(borrador?.rollback_window_minutes)
  const plazo = Number(borrador?.rollback_retention_days)
  const horaValida = /^([01]\d|2[0-3]):[0-5]\d$/.test(borrador?.check_time ?? '')
  const url = borrador?.webhook_url.trim() ?? ''
  const urlValida = url === '' || /^https?:\/\/[^/\s]+/.test(url)
  const valido =
    borrador !== null &&
    horaValida &&
    urlValida &&
    Number.isInteger(ventana) &&
    ventana >= 1 &&
    ventana <= 60 &&
    Number.isInteger(plazo) &&
    plazo >= 1 &&
    plazo <= 90

  function origen(clave: string) {
    const valor = vista?.origins[clave]
    if (valor === undefined) return null
    return <Tag>{ORIGENES[valor] ?? valor}</Tag>
  }

  function errorDe(clave: string) {
    const mensaje = errores[clave]
    if (mensaje === undefined) return null
    return (
      <Typography.Text type="danger" role="alert" style={{ display: 'block' }}>
        {mensaje}
      </Typography.Text>
    )
  }

  function alGuardar() {
    if (vista === undefined || borrador === null || !valido) return
    guardar.mutate({
      default_auto_update: borrador.default_auto_update,
      check_frequency: borrador.check_frequency,
      check_time: borrador.check_time,
      webhook_update_available: borrador.webhook_update_available,
      webhook_url: url === '' ? null : url,
      rollback_window_minutes: ventana,
      rollback_retention_days: plazo,
      fingerprint: vista.fingerprint,
    })
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-ajustes">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-ajustes" level={1} style={{ marginTop: 0 }}>
          Ajustes
        </Typography.Title>
        <Link to="/" className="podpot-enlace-boton">
          Volver a Quadlets
        </Link>
      </div>
      <Typography.Paragraph type="secondary">
        Preferencias guardadas en HOME y aplicadas sin reiniciar. El puerto, los
        hosts permitidos y OIDC siguen en el Quadlet y no se tocan desde aquí.
      </Typography.Paragraph>

      {parametros.get('reautenticado') !== null && (
        <Alert
          type="info"
          showIcon
          message="Reautenticación hecha: revisa los ajustes y guarda de nuevo; nada se guardó solo y el borrador anterior no sobrevivió al salto."
          style={{ marginBottom: 16 }}
        />
      )}
      {error !== null && error !== undefined && (
        <Alert
          type="error"
          showIcon
          message="No se pudieron guardar los ajustes"
          description={mensajeDeError(error)}
          action={
            necesitaReauth ? (
              <Button size="small" onClick={() => irAReautenticar('/ajustes?reautenticado=1')}>
                Reautenticarse
              </Button>
            ) : (
              <Button
                size="small"
                onClick={() => {
                  setBorradorGuardado(null)
                  void consulta.refetch()
                }}
              >
                Recargar
              </Button>
            )
          }
          style={{ marginBottom: 16 }}
        />
      )}
      {consulta.isPending && (
        <Space size="small">
          <Spin size="small" aria-hidden="true" />
          <span role="status">Cargando los ajustes…</span>
        </Space>
      )}

      {vista !== undefined && borrador !== null && (
        <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
          {soloLectura !== null && (
            <Alert
              type="warning"
              showIcon
              message="Ajustes en solo lectura"
              description={`${soloLectura.reason}. Monta ${soloLectura.missing_mount} en el Quadlet de podpot para poder guardar.`}
            />
          )}
          {vista.file_error !== null && (
            <Alert
              type="warning"
              showIcon
              message="El archivo de ajustes no se pudo leer"
              description={`${vista.file_error}. Al guardar se conservará una copia del archivo corrupto junto a él.`}
            />
          )}
          {vista.unknown_keys.length > 0 && (
            <Alert
              type="info"
              showIcon
              message={`Claves desconocidas conservadas: ${vista.unknown_keys.join(', ')}`}
              description="podpot no las conoce y no las borra al guardar."
            />
          )}
          {vista.path_warnings.map((aviso) => (
            <Alert key={aviso} type="warning" showIcon message={aviso} />
          ))}

          <Card title="Actualizaciones" size="small">
            <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
              <div>
                <label htmlFor="politica-por-defecto">Política por defecto de servicios nuevos</label>{' '}
                {origen('default_auto_update')}
                <Select<string>
                  id="politica-por-defecto"
                  aria-label="Política por defecto de servicios nuevos"
                  style={{ width: 320, display: 'block', marginTop: 8 }}
                  value={borrador.default_auto_update}
                  disabled={soloLectura !== null}
                  options={[
                    { value: 'none', label: 'Sin autoactualización' },
                    { value: 'registry', label: 'Registro (AutoUpdate=registry)' },
                    { value: 'local', label: 'Local (AutoUpdate=local)' },
                  ]}
                  onChange={(valor) =>
                    setBorradorGuardado({ ...borrador, default_auto_update: valor })
                  }
                />
                <Typography.Text type="secondary">
                  Manda en la plantilla de cada servicio nuevo, enseñada en el editor
                  antes de guardar. A los existentes solo se aplica con el botón, con
                  la lista exacta y confirmación; nada se reinicia ni se descarga.
                </Typography.Text>
                <div style={{ marginTop: 8 }}>
                  <Button
                    disabled={
                      vista === undefined ||
                      borrador === null ||
                      borrador.default_auto_update !== vista.default_auto_update
                    }
                    onClick={() => setAplicandoDefecto(true)}
                  >
                    Aplicar a existentes
                  </Button>
                  {vista !== undefined &&
                    borrador !== null &&
                    borrador.default_auto_update !== vista.default_auto_update && (
                      <Typography.Text type="secondary" style={{ marginLeft: 8 }}>
                        Guarda primero la política nueva: el botón aplica la guardada,
                        no el borrador.
                      </Typography.Text>
                    )}
                </div>
                {errorDe('default_auto_update')}
              </div>
              <div>
                <label htmlFor="frecuencia-comprobacion">Comprobación periódica</label>{' '}
                {origen('check_frequency')}
                <Select<string>
                  id="frecuencia-comprobacion"
                  aria-label="Comprobación periódica"
                  style={{ width: 320, display: 'block', marginTop: 8 }}
                  value={borrador.check_frequency}
                  disabled={soloLectura !== null}
                  options={[
                    { value: 'off', label: 'Apagada' },
                    { value: 'hourly', label: 'Cada hora' },
                    { value: 'every_6_hours', label: 'Cada 6 horas' },
                    { value: 'daily', label: 'Diaria' },
                    { value: 'weekly', label: 'Semanal (lunes)' },
                  ]}
                  onChange={(valor) =>
                    setBorradorGuardado({ ...borrador, check_frequency: valor })
                  }
                />
                <Typography.Text type="secondary">
                  Manda al guardar, sin reiniciar: la próxima comprobación se
                  recalcula y la página de actualizaciones enseña cuándo cae.
                </Typography.Text>
                {errorDe('check_frequency')}
              </div>
              <div>
                <label htmlFor="hora-comprobacion">Hora de comprobación</label>{' '}
                {origen('check_time')}
                <Input
                  id="hora-comprobacion"
                  style={{ width: 120, display: 'block', marginTop: 8 }}
                  placeholder="04:00"
                  autoComplete="off"
                  value={borrador.check_time}
                  disabled={soloLectura !== null}
                  onChange={(evento) =>
                    setBorradorGuardado({ ...borrador, check_time: evento.target.value })
                  }
                />
                <Typography.Text type="secondary">
                  Para la diaria y para la semanal del lunes, en hora local.
                </Typography.Text>
                {errorDe('check_time')}
              </div>
              <div>
                <Checkbox
                  checked={borrador.webhook_update_available}
                  disabled={soloLectura !== null}
                  onChange={(evento) =>
                    setBorradorGuardado({
                      ...borrador,
                      webhook_update_available: evento.target.checked,
                    })
                  }
                >
                  Avisar por webhook de actualización disponible
                </Checkbox>{' '}
                {origen('webhook_update_available')}
                <Typography.Text type="secondary" style={{ display: 'block' }}>
                  Apagado por defecto; avisa una vez por digest nuevo, sin repetir en cada comprobación.
                </Typography.Text>
                {errorDe('webhook_update_available')}
              </div>
            </Space>
          </Card>

          <Card title="Webhook" size="small">
            <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
              <div>
                <label htmlFor="url-webhook">URL del webhook</label> {origen('webhook_url')}
                <Input
                  id="url-webhook"
                  style={{ width: 480, maxWidth: '100%', display: 'block', marginTop: 8 }}
                  placeholder="https://example.test/hook"
                  autoComplete="off"
                  value={borrador.webhook_url}
                  disabled={soloLectura !== null}
                  onChange={(evento) =>
                    setBorradorGuardado({ ...borrador, webhook_url: evento.target.value })
                  }
                />
                <Typography.Text type="secondary">
                  Vacía apaga el webhook. Manda al guardar, sin reiniciar: avisa de unidad
                  fallida y de recuperación. Cambiarla pide reautenticación reciente.
                </Typography.Text>
                {vista.webhook_state === 'legacy' && (
                  <Typography.Text type="secondary" style={{ display: 'block' }}>
                    Hoy manda la variable heredada del Quadlet; el primer guardado desde
                    aquí escribe el valor o el apagado y la variable deja de mandar.
                  </Typography.Text>
                )}
                {vista.webhook_legacy_tapped && (
                  <Typography.Text type="secondary" style={{ display: 'block' }}>
                    La variable heredada del Quadlet queda tapada por Ajustes.
                  </Typography.Text>
                )}
                {errorDe('webhook_url')}
              </div>
            </Space>
          </Card>

          <Card title="Vuelta atrás" size="small">
            <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
              <div>
                <label htmlFor="ventana-vuelta-atras">Ventana de vuelta atrás (minutos)</label>{' '}
                {origen('rollback_window_minutes')}
                <Input
                  id="ventana-vuelta-atras"
                  type="number"
                  min={1}
                  max={60}
                  style={{ width: 120, display: 'block', marginTop: 8 }}
                  value={borrador.rollback_window_minutes}
                  disabled={soloLectura !== null}
                  onChange={(evento) =>
                    setBorradorGuardado({
                      ...borrador,
                      rollback_window_minutes: evento.target.value,
                    })
                  }
                />
                <Typography.Text type="secondary">
                  Entre 1 y 60. Manda al armar la observación tras actualizar: si la imagen nueva rompe el servicio dentro de la ventana, podpot vuelve atrás solo. Cambiarla no reescribe ventanas abiertas.
                </Typography.Text>
                {errorDe('rollback_window_minutes')}
              </div>
              <div>
                <label htmlFor="plazo-vuelta-atras">Plazo de protección de la imagen anterior (días)</label>{' '}
                {origen('rollback_retention_days')}
                <Input
                  id="plazo-vuelta-atras"
                  type="number"
                  min={1}
                  max={90}
                  style={{ width: 120, display: 'block', marginTop: 8 }}
                  value={borrador.rollback_retention_days}
                  disabled={soloLectura !== null}
                  onChange={(evento) =>
                    setBorradorGuardado({
                      ...borrador,
                      rollback_retention_days: evento.target.value,
                    })
                  }
                />
                <Typography.Text type="secondary">
                  Entre 1 y 90. Manda en la protección de la anterior y en el bloqueo de la candidata revertida.
                </Typography.Text>
                {errorDe('rollback_retention_days')}
              </div>
            </Space>
          </Card>

          <Typography.Paragraph type="secondary">
            Archivo: {vista.path ?? 'sin resolver'}. Estado de actualizaciones:{' '}
            {vista.update_state.path ?? 'sin resolver'},{' '}
            {vista.update_state.services} servicio(s) anotado(s)
            {vista.update_state.file_error !== null
              ? `; ${vista.update_state.file_error}`
              : ''}
            .
          </Typography.Paragraph>

          <div>
            <Button
              type="primary"
              disabled={!valido || soloLectura !== null || guardar.isPending}
              loading={guardar.isPending}
              onClick={alGuardar}
            >
              Guardar ajustes
            </Button>
          </div>
        </Space>
      )}
      {aplicandoDefecto && (
        <DialogoPolitica
          destino="defecto"
          id=""
          nombre="los existentes"
          alCerrar={() => setAplicandoDefecto(false)}
          alTerminar={(resultado: ResultadoDePolitica) => {
            setAplicandoDefecto(false)
            void queryClient.invalidateQueries({ queryKey: claves.modelo })
            void queryClient.invalidateQueries({ queryKey: claves.acciones })
            const cambiados = resultado.files.filter(
              (a) => a.status === 'changed',
            ).length
            notification.success({
              message: resultado.unchanged
                ? 'Política por defecto: sin cambios en los existentes.'
                : `Política por defecto aplicada en ${cambiados} archivo(s), recargada y sin reiniciar nada: pendiente hasta recrear cada contenedor.`,
            })
          }}
          alReautenticar={() => {
            setAplicandoDefecto(false)
            irAReautenticar('/ajustes?reautenticado=1')
          }}
        />
      )}
    </section>
  )
}
