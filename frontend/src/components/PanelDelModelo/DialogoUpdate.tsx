import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Space, Typography } from 'antd'
import { ejecutarUpdate, planUpdate } from '../../api/modelo'
import type { DestinoDeUpdate } from '../../api/modelo'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { useIdioma } from '../../i18n/Idioma'
import type { Traductor } from '../../i18n/traduccion'
import type { PlanDeUpdate, TrabajoDeAccion } from '../../types/modelo'

export interface DialogoUpdateProps {
  /** Tarjeta o ficha del `.image` desde donde se actualiza. */
  destino: DestinoDeUpdate
  /** Id de la tarjeta o archivo `.image`. */
  id: string
  /** Nombre visible para el título y el aviso de desenlace. */
  nombre: string
  alCerrar: () => void
  /** Trabajo aceptado: la página espera su desenlace y avisa. */
  alTerminar: (trabajo: TrabajoDeAccion, nombre: string) => void
  /** Sin autenticación reciente: la página guía a reautenticarse. */
  alReautenticar: () => void
}

/** La vía de un servicio o fuente, dicha en llano. */
function viaEnLlano(t: Traductor, kind: string): string {
  switch (kind) {
    case 'registry':
      return t('dialogs.updateViaRegistry')
    case 'image':
      return t('dialogs.updateViaImage')
    case 'build':
      return t('dialogs.updateViaBuild')
    case 'local':
      return t('dialogs.updateViaLocal')
    default:
      return kind
  }
}

/**
 * Diálogo de Update con confirmación de lista exacta.
 *
 * Al abrir se pide el plan al servidor y se enseña tal cual:
 * servicios con su vía y si corren, fuentes deduplicadas con
 * compartido y tarjetas afectadas, bloqueos por servicio que
 * no detienen al resto y bloqueos del plan entero sin ofrecer
 * ejecutar. Solo se reinicia lo que corría y cambió de digest;
 * una tarjeta parada se queda parada. La propia en marcha
 * avisa del corte y pide reautenticación reciente antes de
 * nacer el trabajo: al volver se abre el diálogo y se confirma
 * de nuevo, nada se reejecuta solo. Desde la ficha del
 * `.image` se descarga sin reiniciar ningún servicio.
 */
export function DialogoUpdate({
  destino,
  id,
  nombre,
  alCerrar,
  alTerminar,
  alReautenticar,
}: DialogoUpdateProps) {
  const { t, mensajeError } = useIdioma()
  const [plan, setPlan] = useState<PlanDeUpdate | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [cargando, setCargando] = useState(true)
  const [ejecutando, setEjecutando] = useState(false)

  useEffect(() => {
    let vigente = true
    planUpdate(destino, id)
      .then((nuevoPlan) => {
        if (vigente) setPlan(nuevoPlan)
      })
      .catch((fallo: unknown) => {
        if (!vigente) return
        if (esErrorDeReautenticacion(fallo)) {
          alReautenticar()
          return
        }
        setError(mensajeError(fallo))
      })
      .finally(() => {
        if (vigente) setCargando(false)
      })
    return () => {
      vigente = false
    }
    // El plan se pide una vez al abrir el diálogo para este objetivo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const puedeEjecutar = plan !== null && plan.executable && !ejecutando

  const ejecutar = async () => {
    if (plan === null) return
    setEjecutando(true)
    setError(null)
    try {
      const trabajo = await ejecutarUpdate(destino, id, plan)
      alTerminar(trabajo, nombre)
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        alReautenticar()
        return
      }
      // El plan ya no vale tras un bloqueo: se cierra y se vuelve a
      // abrir para pedirlo de nuevo contra el modelo de ahora.
      setPlan(null)
      setError(mensajeError(fallo))
    } finally {
      setEjecutando(false)
    }
  }

  return (
    <Modal
      open
      title={
        destino === 'tarjeta'
          ? t('dialogs.updateCardTitle', { name: nombre })
          : t('dialogs.updateDownloadTitle', { name: nombre })
      }
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>{t('dialogs.cancel')}</Button>
          <Button
            type="primary"
            onClick={() => void ejecutar()}
            disabled={!puedeEjecutar}
            loading={ejecutando}
          >
            {destino === 'tarjeta'
              ? t('dialogs.updateConfirm')
              : t('dialogs.updateDownloadConfirm')}
          </Button>
        </Space>
      }
    >
      <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
        {cargando && (
          <Typography.Text>{t('dialogs.requestingExactPlan')}</Typography.Text>
        )}
        {error !== null && <Alert type="error" showIcon message={error} />}

        {plan !== null && (
          <>
            {plan.blockers.map((bloqueo) => (
              <Alert
                key={`${bloqueo.code}-${bloqueo.file_name ?? ''}`}
                type="error"
                showIcon
                message={bloqueo.message}
              />
            ))}
            {plan.warnings.map((aviso) => (
              <Alert key={aviso} type="warning" showIcon message={aviso} />
            ))}
            {plan.requires_reauth && (
              <Alert
                type="warning"
                showIcon
                message={t('dialogs.updateSelfReauth')}
              />
            )}

            {plan.services.length > 0 && (
              <div>
                <Typography.Text strong>
                  {destino === 'tarjeta'
                    ? t('dialogs.updateServicesCardHeading')
                    : t('dialogs.updateServicesImageHeading')}
                </Typography.Text>
                <ul aria-label={t('dialogs.updateServicesLabel')}>
                  {plan.services.map((servicio) => (
                    <li key={servicio.service_id}>
                      {servicio.service_id} ({servicio.unit}) —{' '}
                      {viaEnLlano(t, servicio.source_kind)}
                      {servicio.source_image !== undefined &&
                        `: ${servicio.source_image}`}
                      {servicio.running
                        ? t('dialogs.updateServiceRunning')
                        : t('dialogs.updateServiceStopped')}
                      {servicio.blocker !== undefined &&
                        t('dialogs.blockedSuffix', {
                          message: servicio.blocker.message,
                        })}
                    </li>
                  ))}
                </ul>
              </div>
            )}

            {plan.sources.length > 0 && (
              <div>
                <Typography.Text strong>{t('dialogs.updateSourcesHeading')}</Typography.Text>
                <ul aria-label={t('dialogs.updateSourcesLabel')}>
                  {plan.sources.map((fuente) => (
                    <li key={fuente.id}>
                      {fuente.id} — {viaEnLlano(t, fuente.kind)}
                      {fuente.image !== undefined && `: ${fuente.image}`}
                      {fuente.shared &&
                        t('dialogs.updateSourceShared', {
                          cards: fuente.shared_with.join(', '),
                        })}
                      {fuente.blocker !== undefined &&
                        t('dialogs.updateSourceBlocked', {
                          message: fuente.blocker.message,
                        })}
                    </li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  {destino === 'tarjeta'
                    ? t('dialogs.updateNoteCard')
                    : t('dialogs.updateNoteImage')}
                </Typography.Text>
              </div>
            )}
          </>
        )}
      </Space>
    </Modal>
  )
}
