import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Space, Typography } from 'antd'
import {
  ejecutarDescarteVueltaAtras,
  ejecutarVueltaAtras,
  planDescarteVueltaAtras,
  planVueltaAtras,
} from '../../api/comprobacion'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { useIdioma } from '../../i18n/Idioma'
import type { PlanDeVueltaAtras, TrabajoDeAccion } from '../../types/modelo'

export interface DialogoVueltaAtrasProps {
  /** Archivo `.container` del servicio objetivo. */
  archivo: string
  /** Nombre visible para el título. */
  nombre: string
  /** `rollback` vuelve atrás; `discard` descarta la vuelta atrás. */
  modo: 'rollback' | 'discard'
  alCerrar: () => void
  /** Trabajo aceptado: la página espera su desenlace y avisa. */
  alTerminar: (trabajo: TrabajoDeAccion, nombre: string) => void
  /** Sin autenticación reciente: la página guía a reautenticarse. */
  alReautenticar: () => void
}

/**
 * Diálogo de vuelta atrás manual y de su descarte, con
 * confirmación de lista exacta.
 *
 * Al abrir se pide el plan al servidor y se enseña tal cual:
 * todos los servicios que comparten la referencia, avisos
 * —parado pendiente de arranque, propia con corte,
 * temporizador nativo que no obedece el bloqueo— y bloqueos
 * sin ofrecer ejecutar. Volver atrás reetiqueta la imagen
 * anterior con la referencia declarada, sin editar el
 * Quadlet, y reinicia solo lo que corría; la candidata queda
 * bloqueada durante el plazo. Descartar reetiqueta la
 * candidata como declarada si sigue en disco, sin reiniciar,
 * y libera la protección en limpieza. Plan y ejecución
 * piden reautenticación reciente.
 */
export function DialogoVueltaAtras({
  archivo,
  nombre,
  modo,
  alCerrar,
  alTerminar,
  alReautenticar,
}: DialogoVueltaAtrasProps) {
  const { t, mensajeError } = useIdioma()
  const [plan, setPlan] = useState<PlanDeVueltaAtras | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [cargando, setCargando] = useState(true)
  const [ejecutando, setEjecutando] = useState(false)

  useEffect(() => {
    let vigente = true
    const pedir = modo === 'rollback' ? planVueltaAtras : planDescarteVueltaAtras
    pedir(archivo)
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
      const trabajo =
        modo === 'rollback'
          ? await ejecutarVueltaAtras(archivo, plan)
          : await ejecutarDescarteVueltaAtras(archivo, plan)
      alTerminar(trabajo, nombre)
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        alReautenticar()
        return
      }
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
        modo === 'rollback'
          ? t('dialogs.rollbackTitle', { name: nombre })
          : t('dialogs.rollbackDiscardTitle', { name: nombre })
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
            {modo === 'rollback'
              ? t('dialogs.rollbackConfirm')
              : t('dialogs.rollbackDiscardConfirm')}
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
                key={`${bloqueo.code}-${bloqueo.message}`}
                type="error"
                showIcon
                message={bloqueo.message}
              />
            ))}
            {plan.warnings.map((aviso) => (
              <Alert key={aviso} type="warning" showIcon message={aviso} />
            ))}
            {plan.reference !== undefined && (
              <Typography.Text>
                {t('dialogs.rollbackReference', {
                  reference: plan.reference,
                  candidate:
                    plan.candidate_digest !== undefined
                      ? t('dialogs.rollbackCandidate', {
                          digest: plan.candidate_digest,
                        })
                      : '',
                })}
              </Typography.Text>
            )}
            {plan.services.length > 0 && (
              <div>
                <Typography.Text strong>
                  {t('dialogs.rollbackServicesHeading')}
                </Typography.Text>
                <ul aria-label={t('dialogs.rollbackServicesLabel')}>
                  {plan.services.map((servicio) => (
                    <li key={servicio.service_id}>
                      {t('dialogs.rollbackServiceCard', {
                        id: servicio.service_id,
                        unit: servicio.unit,
                        card: servicio.card_name,
                      })}
                      {modo === 'rollback'
                        ? servicio.running
                          ? t('dialogs.rollbackRunning')
                          : t('dialogs.rollbackStopped')
                        : t('dialogs.rollbackNoRestart')}
                      {servicio.blocker !== undefined &&
                        t('dialogs.blockedSuffix', {
                          message: servicio.blocker.message,
                        })}
                    </li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  {modo === 'rollback'
                    ? t('dialogs.rollbackNote')
                    : t('dialogs.rollbackDiscardNote')}
                </Typography.Text>
              </div>
            )}
          </>
        )}
      </Space>
    </Modal>
  )
}
