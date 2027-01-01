import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Radio, Space, Typography } from 'antd'
import { ejecutarPolitica, planPolitica } from '../../api/politica'
import type { DestinoDePolitica } from '../../api/politica'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { mensajeDeError } from '../../api/errores'
import { etiquetaDePolitica } from '../../lib/politica'
import type { PoliticaDestino } from '../../lib/politica'
import type { PlanDePolitica, ResultadoDePolitica } from '../../types/modelo'

export interface DialogoPoliticaProps {
  /** Servicio, tarjeta o aplicar el defecto a existentes. */
  destino: DestinoDePolitica
  /** Id del servicio o de la tarjeta; vacío al aplicar el defecto. */
  id: string
  /** Nombre visible para el título y el aviso de desenlace. */
  nombre: string
  /** Política declarada de partida, para el selector. */
  politicaActual?: string
  /** La propia de podpot: no se activa desde el panel. */
  protegida?: boolean
  alCerrar: () => void
  /** Cambio ejecutado: la página avisa y refresca el modelo. */
  alTerminar: (resultado: ResultadoDePolitica, nombre: string) => void
  /** Sin autenticación reciente: la página guía a reautenticarse. */
  alReautenticar: () => void
}

function destinoValido(politica: string | undefined): PoliticaDestino {
  return politica === 'registry' || politica === 'local' ? politica : 'none'
}

/**
 * Diálogo de política con selector y plan exacto.
 *
 * Al elegir se pide el plan al servidor y se enseña tal
 * cual: archivos exactos con su política de origen,
 * bloqueos con motivo y salida, exclusiones al aplicar
 * el defecto y avisos. Confirmar reescribe solo la
 * línea `AutoUpdate=` validando con el generador, con
 * copias previas y una recarga: nada se reinicia ni se
 * descarga, y la marca pendiente vive hasta recrear
 * cada contenedor. La propia no ofrece activarla; solo
 * quitar la puesta a mano, con reautenticación. Un
 * parcial al aplicar el defecto se enseña por elemento
 * sin cerrar el diálogo como si todo hubiera ido bien.
 */
export function DialogoPolitica({
  destino,
  id,
  nombre,
  politicaActual,
  protegida = false,
  alCerrar,
  alTerminar,
  alReautenticar,
}: DialogoPoliticaProps) {
  const [politica, setPolitica] = useState<PoliticaDestino>(() =>
    destinoValido(politicaActual),
  )
  const [resultado, setResultado] = useState<ResultadoDePolitica | null>(null)
  const [ejecutando, setEjecutando] = useState(false)
  // El plan pedido se guarda etiquetado con la identidad de la
  // petición —destino, id y política elegida— y cargando, plan
  // y error se derivan en el render: al cambiar el selector la
  // etiqueta deja de casar y se enseña cargando sin plan viejo
  // ejecutable, sin limpiar estado dentro del efecto.
  const clave = `${destino}:${id}:${politica}`
  const [estadoPlan, setEstadoPlan] = useState<{
    clave: string
    plan: PlanDePolitica | null
    error: string | null
  } | null>(null)
  const [errorEjecucion, setErrorEjecucion] = useState<{
    clave: string
    mensaje: string
  } | null>(null)
  const estadoVigente =
    estadoPlan !== null && estadoPlan.clave === clave ? estadoPlan : null
  const cargando = estadoVigente === null
  const plan = estadoVigente?.plan ?? null
  const error =
    errorEjecucion !== null && errorEjecucion.clave === clave
      ? errorEjecucion.mensaje
      : (estadoVigente?.error ?? null)

  useEffect(() => {
    let vigente = true
    const clavePedida = clave
    planPolitica(destino, id, destino === 'defecto' ? undefined : politica)
      .then((nuevoPlan) => {
        if (vigente) setEstadoPlan({ clave: clavePedida, plan: nuevoPlan, error: null })
      })
      .catch((fallo: unknown) => {
        if (!vigente) return
        if (esErrorDeReautenticacion(fallo)) {
          setEstadoPlan({ clave: clavePedida, plan: null, error: null })
          alReautenticar()
          return
        }
        setEstadoPlan({ clave: clavePedida, plan: null, error: mensajeDeError(fallo) })
      })
    return () => {
      vigente = false
    }
    // El plan se pide al abrir y al cambiar el selector.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [politica])

  const puedeEjecutar =
    plan !== null && plan.executable && !plan.unchanged && !ejecutando && resultado === null

  const ejecutar = async () => {
    if (plan === null) return
    setEjecutando(true)
    setErrorEjecucion(null)
    try {
      const desenlace = await ejecutarPolitica(destino, id, plan)
      if (desenlace.partial) {
        setResultado(desenlace)
        setEstadoPlan({ clave, plan: null, error: null })
      } else {
        alTerminar(desenlace, nombre)
      }
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        alReautenticar()
        return
      }
      // El plan ya no vale tras un bloqueo: se descarta y se
      // vuelve a pedir cambiando el selector o reabriendo.
      setEstadoPlan({ clave, plan: null, error: null })
      setErrorEjecucion({ clave, mensaje: mensajeDeError(fallo) })
    } finally {
      setEjecutando(false)
    }
  }

  const titulo =
    destino === 'defecto'
      ? 'Aplicar la política por defecto a los existentes'
      : destino === 'tarjeta'
        ? `Política de la tarjeta ${nombre}`
        : `Política de ${nombre}`

  return (
    <Modal
      open
      title={titulo}
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>{resultado !== null ? 'Cerrar' : 'Cancelar'}</Button>
          {resultado === null && (
            <Button
              type="primary"
              onClick={() => void ejecutar()}
              disabled={!puedeEjecutar}
              loading={ejecutando}
            >
              Sí, aplicar la política
            </Button>
          )}
        </Space>
      }
    >
      <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
        {destino !== 'defecto' && (
          <div>
            <Typography.Text strong>Política de autoactualización:</Typography.Text>
            <Radio.Group
              aria-label="Política de autoactualización"
              value={politica}
              onChange={(evento) => setPolitica(evento.target.value as PoliticaDestino)}
              style={{ display: 'flex', flexDirection: 'column', gap: 8, marginTop: 8 }}
            >
              <Radio value="none">Sin autoactualización</Radio>
              <Radio value="registry" disabled={protegida}>
                Registro (AutoUpdate=registry)
              </Radio>
              <Radio value="local" disabled={protegida}>
                Local (AutoUpdate=local)
              </Radio>
            </Radio.Group>
            {protegida && (
              <Typography.Text type="secondary">
                podpot no se activa la autoactualización a sí mismo desde el panel:
                solo se puede quitar la declarada a mano, con reautenticación
                reciente.
              </Typography.Text>
            )}
            {politicaActual === 'unsupported' && (
              <Typography.Text type="secondary" style={{ display: 'block' }}>
                La política declarada hoy no es soportada: elige una de las tres para
                arreglarla.
              </Typography.Text>
            )}
            {politicaActual === 'mixed' && (
              <Typography.Text type="secondary" style={{ display: 'block' }}>
                La tarjeta mezcla políticas por servicio: aplicar una la deja igual
                en todos.
              </Typography.Text>
            )}
          </div>
        )}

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
            {plan.exclusions.map((exclusion) => (
              <Alert
                key={`${exclusion.code}-${exclusion.file_name ?? ''}`}
                type="warning"
                showIcon
                message={`Excluido: ${exclusion.message}`}
              />
            ))}
            {plan.warnings.map((aviso) => (
              <Alert key={aviso} type="warning" showIcon message={aviso} />
            ))}
            {plan.requires_reauth && (
              <Alert
                type="warning"
                showIcon
                message="Esta operación pide reautenticación reciente."
              />
            )}
            {plan.unchanged ? (
              <Typography.Text>
                Nada cambiaría: ya está en la política{' '}
                {etiquetaDePolitica(plan.policy)}.
              </Typography.Text>
            ) : (
              <div>
                <Typography.Text strong>Archivos que se tocarían:</Typography.Text>
                <ul aria-label="Archivos del plan de política">
                  {plan.files.map((archivo) => (
                    <li key={archivo.file_name}>
                      {archivo.file_name} — de{' '}
                      {etiquetaDePolitica(archivo.current_policy)} a{' '}
                      {etiquetaDePolitica(plan.policy)}
                      {archivo.changes ? '' : ' (sin cambio)'}
                    </li>
                  ))}
                </ul>
              </div>
            )}
            {plan.unchanged_services.length > 0 && (
              <Typography.Text type="secondary">
                Ya están en la política por defecto y no se tocan:{' '}
                {plan.unchanged_services.join(', ')}.
              </Typography.Text>
            )}
            <Typography.Text type="secondary">
              Se reescribe solo la línea AutoUpdate= validando con el generador,
              con copia previa de cada archivo y una recarga de systemd. Nada se
              reinicia ni se descarga: la política queda pendiente de aplicar
              hasta recrear cada contenedor.
            </Typography.Text>
          </>
        )}

        {resultado !== null && (
          <div>
            <Alert
              type="warning"
              showIcon
              message="Aplicado con parcial: algún elemento falló y el resto se aplicó."
              style={{ marginBottom: 8 }}
            />
            <ul aria-label="Resultado por archivo">
              {resultado.files.map((archivo) => (
                <li key={archivo.file_name}>
                  {archivo.file_name} —{' '}
                  {archivo.status === 'changed'
                    ? 'cambiado'
                    : archivo.status === 'unchanged'
                      ? 'sin cambio'
                      : `falló: ${archivo.message ?? 'sin motivo'}`}
                </li>
              ))}
            </ul>
          </div>
        )}
      </Space>
    </Modal>
  )
}
