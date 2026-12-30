import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Space, Typography } from 'antd'
import { ejecutarDownTarjeta, planDownTarjeta } from '../../api/modelo'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { mensajeDeError } from '../../api/errores'
import type { PlanDeDown, TrabajoDeAccion } from '../../types/modelo'

export interface DialogoDownProps {
  /** Id de la tarjeta que se baja. */
  id: string
  /** Nombre visible para el título. */
  nombre: string
  alCerrar: () => void
  /** Trabajo aceptado: la página espera su desenlace y avisa. */
  alTerminar: (trabajo: TrabajoDeAccion, nombre: string) => void
  /** Sin autenticación reciente: la página guía a reautenticarse. */
  alReautenticar: () => void
}

/**
 * Diálogo de Down con confirmación de lista exacta.
 *
 * Al abrir se pide el plan al servidor y se enseña tal cual:
 * servicios que se paran y ya parados, redes que se retiran,
 * redes respetadas con su motivo y con quién se comparten, y
 * volúmenes, imágenes y archivos conservados. La red retirada
 * vuelve sola al arrancar la tarjeta, porque su archivo no se
 * toca. Con bloqueos no se ofrece ejecutar. Nada de bajar con
 * un clic distraído ni de reejecutar solo tras reautenticarse:
 * al volver se abre el diálogo y se confirma de nuevo.
 */
export function DialogoDown({
  id,
  nombre,
  alCerrar,
  alTerminar,
  alReautenticar,
}: DialogoDownProps) {
  const [plan, setPlan] = useState<PlanDeDown | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [cargando, setCargando] = useState(true)
  const [ejecutando, setEjecutando] = useState(false)

  useEffect(() => {
    let vigente = true
    planDownTarjeta(id)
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
    // El plan se pide una vez al abrir el diálogo para esta tarjeta.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const puedeEjecutar = plan !== null && plan.executable && !ejecutando

  const ejecutar = async () => {
    if (plan === null) return
    setEjecutando(true)
    setError(null)
    try {
      const trabajo = await ejecutarDownTarjeta(id, plan)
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

  const enMarcha = plan?.services.filter((servicio) => servicio.running) ?? []
  const yaParados = plan?.services.filter((servicio) => !servicio.running) ?? []

  return (
    <Modal
      open
      title={`Down de la tarjeta ${nombre}`}
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>Cancelar</Button>
          <Button
            type="primary"
            danger
            onClick={() => void ejecutar()}
            disabled={!puedeEjecutar}
            loading={ejecutando}
          >
            Sí, hacer Down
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

            {enMarcha.length > 0 && (
              <div>
                <Typography.Text strong>Se pararán:</Typography.Text>
                <ul aria-label="Servicios que se paran">
                  {enMarcha.map((servicio) => (
                    <li key={servicio.service_id}>
                      {servicio.service_id} ({servicio.unit})
                    </li>
                  ))}
                </ul>
              </div>
            )}

            {yaParados.length > 0 && (
              <div>
                <Typography.Text strong>Ya están parados:</Typography.Text>
                <ul aria-label="Servicios ya parados">
                  {yaParados.map((servicio) => (
                    <li key={servicio.service_id}>{servicio.service_id}</li>
                  ))}
                </ul>
              </div>
            )}

            {plan.networks_to_remove.length > 0 && (
              <div>
                <Typography.Text strong>
                  Redes que se retiran con todo parado:
                </Typography.Text>
                <ul aria-label="Redes que se retiran">
                  {plan.networks_to_remove.map((red) => (
                    <li key={red.id}>
                      {red.id} ({red.name})
                      {!red.present && ' — ya no existe'}
                      {red.by_name && ' — nombrada por nombre crudo'}
                    </li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  La red retirada vuelve sola al arrancar la tarjeta,
                  porque su archivo no se toca. Si algo ajeno la retiene,
                  Podman se negará y se dirá parcial, sin forzar.
                </Typography.Text>
              </div>
            )}

            {plan.networks_preserved.length > 0 && (
              <div>
                <Typography.Text strong>Redes que se respetan:</Typography.Text>
                <ul aria-label="Redes que se respetan">
                  {plan.networks_preserved.map((red) => (
                    <li key={red.id ?? red.name}>{red.message}</li>
                  ))}
                </ul>
              </div>
            )}

            <div>
              <Typography.Text strong>Se conserva:</Typography.Text>
              {plan.preserved.length > 0 && (
                <ul aria-label="Volúmenes e imágenes que se conservan">
                  {plan.preserved.map((conservado) => (
                    <li key={conservado.id}>
                      {conservado.id}
                      {conservado.shared &&
                        ` (compartido con ${conservado.shared_with.join(', ')})`}
                    </li>
                  ))}
                </ul>
              )}
              <Typography.Text type="secondary">
                Down nunca borra volúmenes, imágenes ni archivos Quadlet:
                se conservan {plan.preserved_files.join(', ')}.
              </Typography.Text>
            </div>
          </>
        )}
      </Space>
    </Modal>
  )
}
