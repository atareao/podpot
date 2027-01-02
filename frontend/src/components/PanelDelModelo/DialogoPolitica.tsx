import { useEffect, useState } from 'react'
import { Alert, Button, Modal, Radio, Space, Typography } from 'antd'
import { ejecutarPolitica, planPolitica } from '../../api/politica'
import type { DestinoDePolitica } from '../../api/politica'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { useIdioma } from '../../i18n/Idioma'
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
  const { t, mensajeError } = useIdioma()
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
        setEstadoPlan({ clave: clavePedida, plan: null, error: mensajeError(fallo) })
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
      setErrorEjecucion({ clave, mensaje: mensajeError(fallo) })
    } finally {
      setEjecutando(false)
    }
  }

  const titulo =
    destino === 'defecto'
      ? t('dialogs.policyApplyDefaultTitle')
      : destino === 'tarjeta'
        ? t('dialogs.policyCardTitle', { name: nombre })
        : t('dialogs.policyTitle', { name: nombre })

  return (
    <Modal
      open
      title={titulo}
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>
            {resultado !== null ? t('dialogs.close') : t('dialogs.cancel')}
          </Button>
          {resultado === null && (
            <Button
              type="primary"
              onClick={() => void ejecutar()}
              disabled={!puedeEjecutar}
              loading={ejecutando}
            >
              {t('dialogs.policyConfirm')}
            </Button>
          )}
        </Space>
      }
    >
      <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
        {destino !== 'defecto' && (
          <div>
            <Typography.Text strong>{t('dialogs.policyHeading')}</Typography.Text>
            <Radio.Group
              aria-label={t('dialogs.policyLabel')}
              value={politica}
              onChange={(evento) => setPolitica(evento.target.value as PoliticaDestino)}
              style={{ display: 'flex', flexDirection: 'column', gap: 8, marginTop: 8 }}
            >
              <Radio value="none">{t('dialogs.policyNone')}</Radio>
              <Radio value="registry" disabled={protegida}>
                {t('dialogs.policyRegistry')}
              </Radio>
              <Radio value="local" disabled={protegida}>
                {t('dialogs.policyLocal')}
              </Radio>
            </Radio.Group>
            {protegida && (
              <Typography.Text type="secondary">
                {t('dialogs.policyProtectedNote')}
              </Typography.Text>
            )}
            {politicaActual === 'unsupported' && (
              <Typography.Text type="secondary" style={{ display: 'block' }}>
                {t('dialogs.policyUnsupportedNote')}
              </Typography.Text>
            )}
            {politicaActual === 'mixed' && (
              <Typography.Text type="secondary" style={{ display: 'block' }}>
                {t('dialogs.policyMixedNote')}
              </Typography.Text>
            )}
          </div>
        )}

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
            {plan.exclusions.map((exclusion) => (
              <Alert
                key={`${exclusion.code}-${exclusion.file_name ?? ''}`}
                type="warning"
                showIcon
                message={t('dialogs.policyExcluded', { message: exclusion.message })}
              />
            ))}
            {plan.warnings.map((aviso) => (
              <Alert key={aviso} type="warning" showIcon message={aviso} />
            ))}
            {plan.requires_reauth && (
              <Alert
                type="warning"
                showIcon
                message={t('dialogs.policyRequiresReauth')}
              />
            )}
            {plan.unchanged ? (
              <Typography.Text>
                {t('dialogs.policyUnchanged', {
                  policy: etiquetaDePolitica(t, plan.policy),
                })}
              </Typography.Text>
            ) : (
              <div>
                <Typography.Text strong>{t('dialogs.policyFilesHeading')}</Typography.Text>
                <ul aria-label={t('dialogs.policyFilesLabel')}>
                  {plan.files.map((archivo) => (
                    <li key={archivo.file_name}>
                      {t('dialogs.policyFileChange', {
                        file: archivo.file_name,
                        from: etiquetaDePolitica(t, archivo.current_policy),
                        to: etiquetaDePolitica(t, plan.policy),
                        unchanged: archivo.changes
                          ? ''
                          : t('dialogs.policyFileUnchanged'),
                      })}
                    </li>
                  ))}
                </ul>
              </div>
            )}
            {plan.unchanged_services.length > 0 && (
              <Typography.Text type="secondary">
                {t('dialogs.policyAlreadyDefault', {
                  services: plan.unchanged_services.join(', '),
                })}
              </Typography.Text>
            )}
            <Typography.Text type="secondary">
              {t('dialogs.policyNote')}
            </Typography.Text>
          </>
        )}

        {resultado !== null && (
          <div>
            <Alert
              type="warning"
              showIcon
              message={t('dialogs.policyPartial')}
              style={{ marginBottom: 8 }}
            />
            <ul aria-label={t('dialogs.policyResultLabel')}>
              {resultado.files.map((archivo) => (
                <li key={archivo.file_name}>
                  {t('dialogs.policyResultLine', {
                    file: archivo.file_name,
                    status:
                      archivo.status === 'changed'
                        ? t('dialogs.policyResultChanged')
                        : archivo.status === 'unchanged'
                          ? t('dialogs.policyResultUnchanged')
                          : t('dialogs.policyResultFailed', {
                              message:
                                archivo.message ??
                                t('dialogs.policyResultNoReason'),
                            }),
                  })}
                </li>
              ))}
            </ul>
          </div>
        )}
      </Space>
    </Modal>
  )
}
