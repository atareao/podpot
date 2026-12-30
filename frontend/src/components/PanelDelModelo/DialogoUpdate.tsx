import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Space, Typography } from 'antd'
import { ejecutarUpdate, planUpdate } from '../../api/modelo'
import type { DestinoDeUpdate } from '../../api/modelo'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { mensajeDeError } from '../../api/errores'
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
function viaEnLlano(kind: string): string {
  switch (kind) {
    case 'registry':
      return 'descarga de registro'
    case 'image':
      return 'descarga por su .image'
    case 'build':
      return 'construcción por su .build'
    case 'local':
      return 'imagen local ya en disco'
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
        setError(mensajeDeError(fallo))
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
      setError(mensajeDeError(fallo))
    } finally {
      setEjecutando(false)
    }
  }

  return (
    <Modal
      open
      title={
        destino === 'tarjeta'
          ? `Update de la tarjeta ${nombre}`
          : `Descargar ${nombre}`
      }
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>Cancelar</Button>
          <Button
            type="primary"
            onClick={() => void ejecutar()}
            disabled={!puedeEjecutar}
            loading={ejecutando}
          >
            {destino === 'tarjeta' ? 'Sí, actualizar' : 'Sí, descargar'}
          </Button>
        </Space>
      }
    >
      <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
        {cargando && <Typography.Text>Pidiendo el plan exacto…</Typography.Text>}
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
                message="Actualizar la propia pide reautenticación reciente: si la imagen cambió, el panel se cortará unos segundos al reiniciarla."
              />
            )}

            {plan.services.length > 0 && (
              <div>
                <Typography.Text strong>
                  {destino === 'tarjeta'
                    ? 'Servicios de la tarjeta:'
                    : 'Servicios que usan esta imagen:'}
                </Typography.Text>
                <ul aria-label="Servicios del plan de Update">
                  {plan.services.map((servicio) => (
                    <li key={servicio.service_id}>
                      {servicio.service_id} ({servicio.unit}) —{' '}
                      {viaEnLlano(servicio.source_kind)}
                      {servicio.source_image !== undefined &&
                        `: ${servicio.source_image}`}
                      {servicio.running
                        ? ' — en marcha: se reinicia solo si la imagen cambió'
                        : ' — parado: se queda parado'}
                      {servicio.blocker !== undefined &&
                        ` — bloqueado: ${servicio.blocker.message}`}
                    </li>
                  ))}
                </ul>
              </div>
            )}

            {plan.sources.length > 0 && (
              <div>
                <Typography.Text strong>Fuentes, una vez cada una:</Typography.Text>
                <ul aria-label="Fuentes del plan de Update">
                  {plan.sources.map((fuente) => (
                    <li key={fuente.id}>
                      {fuente.id} — {viaEnLlano(fuente.kind)}
                      {fuente.image !== undefined && `: ${fuente.image}`}
                      {fuente.shared &&
                        ` — compartido con ${fuente.shared_with.join(', ')}: la imagen nueva afectará a esas tarjetas en su próximo reinicio si no se actualizan`}
                      {fuente.blocker !== undefined &&
                        ` — bloqueada: ${fuente.blocker.message}`}
                    </li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  {destino === 'tarjeta'
                    ? 'Primero se descarga y se construye; después se reinicia solo lo que corría y cambió de digest. Si nada cambió, nada se reinicia, y la imagen vieja queda en disco como huérfana para la limpieza. La salida se lee en el flujo de logs de la tarjeta.'
                    : 'Descargar no reinicia ningún servicio: aplicar la imagen nueva es Update de la tarjeta o Restart. La salida se lee en el flujo de logs de las tarjetas afectadas.'}
                </Typography.Text>
              </div>
            )}
          </>
        )}
      </Space>
    </Modal>
  )
}
