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
import { useIdioma } from '../i18n/Idioma'
import type { Clave, PreferenciaIdioma } from '../i18n/tipos'
import { ErrorDeApi, esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { claves } from '../hooks/claves'
import { DialogoPolitica } from '../components/PanelDelModelo/DialogoPolitica'
import type { ResultadoDePolitica } from '../types/modelo'
import type { Ajustes as VistaAjustes, GuardarAjustes } from '../types/ajustes'

const ORIGENES = new Set(['default', 'file', 'legacy_env'])
const ERRORES_CONOCIDOS = new Set([
  'default_auto_update',
  'check_frequency',
  'check_time',
  'webhook_update_available',
  'webhook_url',
  'rollback_window_minutes',
  'rollback_retention_days',
  'language',
  'fingerprint',
])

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
  const {
    t,
    mensajeError,
    preferencia,
    cambiarPreferencia,
    puedeCambiar,
    guardandoIdioma,
    errorIdioma,
  } = useIdioma()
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
      notification.success({ message: t('settings.saved') })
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
    return <Tag>{ORIGENES.has(valor) ? t(`settings.origin.${valor}` as Clave) : valor}</Tag>
  }

  function errorDe(clave: string) {
    const mensaje = errores[clave]
    if (mensaje === undefined) return null
    return (
      <Typography.Text type="danger" role="alert" style={{ display: 'block' }}>
        {ERRORES_CONOCIDOS.has(clave) ? t(`settings.error.${clave}` as Clave) : mensaje}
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
      language: vista.language,
      fingerprint: vista.fingerprint,
    })
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-ajustes">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-ajustes" level={1} style={{ marginTop: 0 }}>
          {t('settings.title')}
        </Typography.Title>
        <Link to="/" className="podpot-enlace-boton">
          {t('shell.backToQuadlets')}
        </Link>
      </div>
      <Typography.Paragraph type="secondary">
        {t('settings.intro')}
      </Typography.Paragraph>

      {parametros.get('reautenticado') !== null && (
        <Alert
          type="info"
          showIcon
          message={t('settings.reauthDone')}
          style={{ marginBottom: 16 }}
        />
      )}
      {error !== null && error !== undefined && (
        <Alert
          type="error"
          showIcon
          message={t('settings.saveError')}
          description={mensajeError(error)}
          action={
            necesitaReauth ? (
              <Button size="small" onClick={() => irAReautenticar('/ajustes?reautenticado=1')}>
                {t('settings.reauthenticate')}
              </Button>
            ) : (
              <Button
                size="small"
                onClick={() => {
                  setBorradorGuardado(null)
                  void consulta.refetch()
                }}
              >
                {t('settings.reload')}
              </Button>
            )
          }
          style={{ marginBottom: 16 }}
        />
      )}
      {consulta.isPending && (
        <Space size="small">
          <Spin size="small" aria-hidden="true" />
          <span role="status">{t('settings.loading')}</span>
        </Space>
      )}

      {vista !== undefined && borrador !== null && (
        <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
          {soloLectura !== null && (
            <Alert
              type="warning"
              showIcon
              message={t('settings.readOnly')}
              description={t('settings.readOnlyHint', { reason: soloLectura.reason, mount: soloLectura.missing_mount })}
            />
          )}
          {vista.file_error !== null && (
            <Alert
              type="warning"
              showIcon
              message={t('settings.fileUnreadable')}
              description={t('settings.fileUnreadableHint', { error: vista.file_error })}
            />
          )}
          {vista.unknown_keys.length > 0 && (
            <Alert
              type="info"
              showIcon
              message={t('settings.unknownKeys', { keys: vista.unknown_keys.join(', ') })}
              description={t('settings.unknownKeysHint')}
            />
          )}
          {vista.path_warnings.map((aviso) => (
            <Alert key={aviso} type="warning" showIcon message={aviso} />
          ))}

          <Card title={t('settings.languageCard')} size="small">
            <div>
              <label htmlFor="idioma-panel">{t('settings.language')}</label>{' '}
              {origen('language')}
              <Select<PreferenciaIdioma>
                id="idioma-panel"
                aria-label={t('settings.language')}
                style={{ width: 320, display: 'block', marginTop: 8 }}
                value={preferencia}
                disabled={!puedeCambiar || guardandoIdioma}
                loading={guardandoIdioma}
                options={[
                  { value: 'auto', label: t('shell.languageAuto') },
                  { value: 'es', label: t('shell.languageSpanish') },
                  { value: 'en', label: t('shell.languageEnglish') },
                ]}
                onChange={cambiarPreferencia}
              />
              <Typography.Text type="secondary">{t('settings.languageHint')}</Typography.Text>
              {errorIdioma !== null && (
                <Typography.Text type="danger" role="alert" style={{ display: 'block' }}>
                  {t('settings.languageError', { error: mensajeError(errorIdioma) })}
                </Typography.Text>
              )}
              {errorDe('language')}
            </div>
          </Card>

          <Card title={t('settings.updatesCard')} size="small">
            <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
              <div>
                <label htmlFor="politica-por-defecto">{t('settings.defaultPolicy')}</label>{' '}
                {origen('default_auto_update')}
                <Select<string>
                  id="politica-por-defecto"
                  aria-label={t('settings.defaultPolicy')}
                  style={{ width: 320, display: 'block', marginTop: 8 }}
                  value={borrador.default_auto_update}
                  disabled={soloLectura !== null}
                  options={[
                    { value: 'none', label: t('settings.policyNone') },
                    { value: 'registry', label: t('settings.policyRegistry') },
                    { value: 'local', label: t('settings.policyLocal') },
                  ]}
                  onChange={(valor) =>
                    setBorradorGuardado({ ...borrador, default_auto_update: valor })
                  }
                />
                <Typography.Text type="secondary">
                  {t('settings.defaultPolicyHint')}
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
                    {t('settings.applyToExisting')}
                  </Button>
                  {vista !== undefined &&
                    borrador !== null &&
                    borrador.default_auto_update !== vista.default_auto_update && (
                      <Typography.Text type="secondary" style={{ marginLeft: 8 }}>
                        {t('settings.applySavedFirst')}
                      </Typography.Text>
                    )}
                </div>
                {errorDe('default_auto_update')}
              </div>
              <div>
                <label htmlFor="frecuencia-comprobacion">{t('settings.checkFrequency')}</label>{' '}
                {origen('check_frequency')}
                <Select<string>
                  id="frecuencia-comprobacion"
                  aria-label={t('settings.checkFrequency')}
                  style={{ width: 320, display: 'block', marginTop: 8 }}
                  value={borrador.check_frequency}
                  disabled={soloLectura !== null}
                  options={[
                    { value: 'off', label: t('settings.frequencyOff') },
                    { value: 'hourly', label: t('settings.frequencyHourly') },
                    { value: 'every_6_hours', label: t('settings.frequencyEvery6') },
                    { value: 'daily', label: t('settings.frequencyDaily') },
                    { value: 'weekly', label: t('settings.frequencyWeekly') },
                  ]}
                  onChange={(valor) =>
                    setBorradorGuardado({ ...borrador, check_frequency: valor })
                  }
                />
                <Typography.Text type="secondary">
                  {t('settings.checkFrequencyHint')}
                </Typography.Text>
                {errorDe('check_frequency')}
              </div>
              <div>
                <label htmlFor="hora-comprobacion">{t('settings.checkTime')}</label>{' '}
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
                  {t('settings.checkTimeHint')}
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
                  {t('settings.webhookAvailable')}
                </Checkbox>{' '}
                {origen('webhook_update_available')}
                <Typography.Text type="secondary" style={{ display: 'block' }}>
                  {t('settings.webhookAvailableHint')}
                </Typography.Text>
                {errorDe('webhook_update_available')}
              </div>
            </Space>
          </Card>

          <Card title={t('settings.webhookCard')} size="small">
            <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
              <div>
                <label htmlFor="url-webhook">{t('settings.webhookUrl')}</label> {origen('webhook_url')}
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
                  {t('settings.webhookUrlHint')}
                </Typography.Text>
                {vista.webhook_state === 'legacy' && (
                  <Typography.Text type="secondary" style={{ display: 'block' }}>
                    {t('settings.webhookLegacy')}
                  </Typography.Text>
                )}
                {vista.webhook_legacy_tapped && (
                  <Typography.Text type="secondary" style={{ display: 'block' }}>
                    {t('settings.webhookLegacyTapped')}
                  </Typography.Text>
                )}
                {errorDe('webhook_url')}
              </div>
            </Space>
          </Card>

          <Card title={t('settings.rollbackCard')} size="small">
            <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
              <div>
                <label htmlFor="ventana-vuelta-atras">{t('settings.rollbackWindow')}</label>{' '}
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
                  {t('settings.rollbackWindowHint')}
                </Typography.Text>
                {errorDe('rollback_window_minutes')}
              </div>
              <div>
                <label htmlFor="plazo-vuelta-atras">{t('settings.rollbackRetention')}</label>{' '}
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
                  {t('settings.rollbackRetentionHint')}
                </Typography.Text>
                {errorDe('rollback_retention_days')}
              </div>
            </Space>
          </Card>

          <Typography.Paragraph type="secondary">
            {t('settings.fileState', {
              path: vista.path ?? t('settings.unresolved'),
              statePath: vista.update_state.path ?? t('settings.unresolved'),
              count: vista.update_state.services,
              error:
                vista.update_state.file_error !== null
                  ? `; ${vista.update_state.file_error}`
                  : '',
            })}
          </Typography.Paragraph>

          <div>
            <Button
              type="primary"
              disabled={!valido || soloLectura !== null || guardar.isPending}
              loading={guardar.isPending}
              onClick={alGuardar}
            >
              {t('settings.save')}
            </Button>
          </div>
        </Space>
      )}
      {aplicandoDefecto && (
        <DialogoPolitica
          destino="defecto"
          id=""
          nombre={t('settings.existingName')}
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
                ? t('settings.policyNoChanges')
                : t('settings.policyApplied', { count: cambiados }),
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
