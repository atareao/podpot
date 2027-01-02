import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Space, Typography } from 'antd'
import { ejecutarBuild, planBuild } from '../../api/modelo'
import type { DestinoDeBuild } from '../../api/modelo'
import { useIdioma } from '../../i18n/Idioma'
import type { PlanDeBuild, TrabajoDeAccion } from '../../types/modelo'

export interface DialogoBuildProps {
  /** Tarjeta o ficha del `.build` desde donde se construye. */
  destino: DestinoDeBuild
  /** Id de la tarjeta o archivo `.build`. */
  id: string
  /** Nombre visible para el título y el aviso de desenlace. */
  nombre: string
  alCerrar: () => void
  /** Trabajo aceptado: la página espera su desenlace y avisa. */
  alTerminar: (trabajo: TrabajoDeAccion, nombre: string) => void
}

/**
 * Diálogo de Build con confirmación del plan ligero.
 *
 * Al abrir se pide el plan al servidor y se enseña tal cual:
 * `.build` a construir deduplicados, compartidos con las
 * tarjetas afectadas y servicios que usarán la imagen nueva en
 * su próximo reinicio. Construir no reinicia ningún contenedor:
 * aplicar la imagen nueva es Update o Restart, y la nota lo
 * dice antes de confirmar. Con bloqueos no se ofrece ejecutar.
 * Sin reautenticación: no se retira ni se reinicia nada que
 * corra.
 */
export function DialogoBuild({
  destino,
  id,
  nombre,
  alCerrar,
  alTerminar,
}: DialogoBuildProps) {
  const { t, mensajeError } = useIdioma()
  const [plan, setPlan] = useState<PlanDeBuild | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [cargando, setCargando] = useState(true)
  const [ejecutando, setEjecutando] = useState(false)

  useEffect(() => {
    let vigente = true
    planBuild(destino, id)
      .then((nuevoPlan) => {
        if (vigente) setPlan(nuevoPlan)
      })
      .catch((fallo: unknown) => {
        if (vigente) setError(mensajeError(fallo))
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
      const trabajo = await ejecutarBuild(destino, id, plan)
      alTerminar(trabajo, nombre)
    } catch (fallo) {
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
          ? t('dialogs.buildCardTitle', { name: nombre })
          : t('dialogs.buildTitle', { name: nombre })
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
            {t('dialogs.buildConfirm')}
          </Button>
        </Space>
      }
    >
      <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
        {cargando && (
          <Typography.Text>{t('dialogs.requestingPlan')}</Typography.Text>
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

            {plan.builds.length > 0 && (
              <div>
                <Typography.Text strong>{t('dialogs.buildListHeading')}</Typography.Text>
                <ul aria-label={t('dialogs.buildListLabel')}>
                  {plan.builds.map((build) => (
                    <li key={build.id}>
                      {build.id} ({build.unit})
                      {build.image !== undefined && ` → ${build.image}`}
                      {build.shared &&
                        t('dialogs.buildShared', {
                          cards: build.shared_with.join(', '),
                        })}
                      {build.affected_services.length > 0 &&
                        t('dialogs.buildAffected', {
                          services: build.affected_services.join(', '),
                        })}
                    </li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  {t('dialogs.buildNote')}
                </Typography.Text>
              </div>
            )}
          </>
        )}
      </Space>
    </Modal>
  )
}
