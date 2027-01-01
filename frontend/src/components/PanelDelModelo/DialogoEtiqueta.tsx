import { useState } from 'react'
import { Alert, Button, Input, Modal, Radio, Select, Space, Typography } from 'antd'
import {
  moverServicio,
  planMoverServicio,
  planRenombrarTarjeta,
  renombrarTarjeta,
} from '../../api/editor'
import { ErrorDeApi, esErrorDeReautenticacion } from '../../api/envelope'
import { useIdioma } from '../../i18n/Idioma'
import type { Traductor } from '../../i18n/traduccion'
import { nombreValido } from '../../lib/plantillas'
import type {
  DetalleBloqueoEtiqueta,
  DetalleParcialEtiqueta,
  DetalleRechazo,
  PlanDeEtiqueta,
  ResultadoEtiqueta,
} from '../../types/editor'
import type { ServicioDelModelo, TarjetaDelModelo } from '../../types/modelo'

type ModoDestino = 'existente' | 'nueva' | 'propia'

export interface DialogoEtiquetaProps {
  /** Mover un servicio o renombrar una tarjeta entera. */
  tipo: 'mover' | 'renombrar'
  /** El servicio que se mueve, si es mover. */
  servicio?: ServicioDelModelo
  /** La tarjeta que se renombra, si es renombrar. */
  tarjeta?: TarjetaDelModelo
  /** Tarjetas etiquetadas no protegidas a las que unirse. */
  tarjetasDestino: TarjetaDelModelo[]
  alCerrar: () => void
  /** Ejecutado: la página avisa y refresca el modelo. */
  alTerminar: (resultado: ResultadoEtiqueta) => void
  /** Sin autenticación reciente: la página guía a reautenticarse. */
  alReautenticar: () => void
}

/** El aviso de desenlace que enseña la página al terminar. */
export function descripcionDeEtiqueta(
  t: Traductor,
  resultado: ResultadoEtiqueta,
): string {
  const archivos = resultado.files.map((archivo) => archivo.file_name).join(', ')
  if (resultado.unchanged) {
    return t('dialogs.labelResultUnchanged')
  }
  const union = resultado.destination_existed
    ? t('dialogs.labelResultJoined')
    : ''
  if (resultado.destination_card === undefined) {
    return t('dialogs.labelResultOwn', { files: archivos })
  }
  if (resultado.files.length === 1) {
    return t('dialogs.labelResultMoved', {
      files: archivos,
      card: resultado.destination_card,
      joined: union,
    })
  }
  return t('dialogs.labelResultRenamed', {
    source: resultado.source_card ?? '',
    card: resultado.destination_card,
    count: resultado.files.length,
    files: archivos,
    joined: union,
  })
}

function detalleDe<T>(error: unknown): T | null {
  if (error instanceof ErrorDeApi && error.details !== undefined) {
    return error.details as T
  }
  return null
}

/** El texto de un bloqueo con su detalle: archivo, motivo o salida. */
function textoDeBloqueo(
  t: Traductor,
  mensajeError: (error: unknown) => string,
  error: unknown,
): string {
  const base = mensajeError(error)
  if (error instanceof ErrorDeApi && error.code === 'partial_card_move') {
    const detalle = detalleDe<DetalleParcialEtiqueta>(error)
    if (detalle !== null) {
      const restaurados =
        detalle.restored.length > 0
          ? t('dialogs.labelPartialRestored', {
              files: detalle.restored.join(', '),
            })
          : ''
      const sinRestaurar =
        detalle.not_restored.length > 0
          ? t('dialogs.labelPartialNotRestored', {
              files: detalle.not_restored.join(', '),
            })
          : ''
      return `${base}${restaurados}${sinRestaurar}`
    }
  }
  if (error instanceof ErrorDeApi && error.code === 'generator_rejected') {
    const detalle = detalleDe<DetalleRechazo>(error)
    if (detalle !== null) {
      const archivo =
        detalle.file_name !== undefined
          ? t('dialogs.labelGeneratorRejectedFile', { file: detalle.file_name })
          : ''
      return `${base}${archivo}${t('dialogs.labelGeneratorOutput', {
        output: detalle.generator_output,
      })}`
    }
  }
  if (error instanceof ErrorDeApi && error.code === 'card_move_blocked') {
    const detalle = detalleDe<DetalleBloqueoEtiqueta>(error)
    if (detalle?.file_name !== undefined) {
      return `${detalle.file_name}: ${base}`
    }
  }
  return base
}

/**
 * Diálogo de mover un servicio o renombrar una tarjeta.
 *
 * Primero se elige destino —tarjeta existente, tarjeta nueva por
 * nombre o tarjeta propia quitando la etiqueta— y se pide el plan
 * exacto al servidor: archivos que se tocan, origen, destino y si
 * el destino ya existe y los servicios se unen a él. Solo con ese
 * plan a la vista se confirma la ejecución, que exige sus huellas.
 * No se reinicia nada y lo que corre queda pendiente de aplicar.
 */
export function DialogoEtiqueta({
  tipo,
  servicio,
  tarjeta,
  tarjetasDestino,
  alCerrar,
  alTerminar,
  alReautenticar,
}: DialogoEtiquetaProps) {
  const { t, mensajeError } = useIdioma()
  const esMover = tipo === 'mover'
  const destinos = tarjetasDestino.filter(
    (candidata) =>
      servicio === undefined ||
      servicio.card_id.startsWith('own:') ||
      candidata.name !== servicio.card_name,
  )
  const [modo, setModo] = useState<ModoDestino>(
    destinos.length > 0 ? 'existente' : 'nueva',
  )
  const [destinoExistente, setDestinoExistente] = useState<string | undefined>(
    destinos[0]?.name,
  )
  const [nombreNuevo, setNombreNuevo] = useState('')
  const [plan, setPlan] = useState<PlanDeEtiqueta | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [pidiendoPlan, setPidiendoPlan] = useState(false)
  const [ejecutando, setEjecutando] = useState(false)

  const destino: string | null | undefined = esMover
    ? modo === 'propia'
      ? null
      : modo === 'existente'
        ? destinoExistente
        : nombreNuevo.trim()
    : nombreNuevo.trim()
  const nombreInvalido =
    typeof destino === 'string' && destino !== '' && !nombreValido(destino)
  const destinoListo =
    destino === null || (typeof destino === 'string' && destino !== '' && !nombreInvalido)

  const alCambiarDestino = () => {
    // El plan enseñado era de otro destino: deja de valer.
    setPlan(null)
    setError(null)
  }

  const pedirPlan = async () => {
    if (!destinoListo || destino === undefined) return
    setPidiendoPlan(true)
    setError(null)
    try {
      const nuevoPlan = esMover
        ? await planMoverServicio(servicio!.id, destino)
        : await planRenombrarTarjeta(tarjeta!.id, destino as string)
      setPlan(nuevoPlan)
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        alReautenticar()
        return
      }
      setPlan(null)
      setError(textoDeBloqueo(t, mensajeError, fallo))
    } finally {
      setPidiendoPlan(false)
    }
  }

  const ejecutar = async () => {
    if (plan === null || destino === undefined) return
    setEjecutando(true)
    setError(null)
    try {
      const resultado = esMover
        ? await moverServicio(servicio!.id, destino, plan)
        : await renombrarTarjeta(tarjeta!.id, destino as string, plan)
      alTerminar(resultado)
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        alReautenticar()
        return
      }
      // El plan ya no vale tras un bloqueo: se pide de nuevo.
      setPlan(null)
      setError(textoDeBloqueo(t, mensajeError, fallo))
    } finally {
      setEjecutando(false)
    }
  }

  const titulo = esMover
    ? t('dialogs.labelMoveTitle', { id: servicio!.id })
    : t('dialogs.labelRenameTitle', { name: tarjeta!.name })
  const textoConfirmar = esMover
    ? modo === 'propia'
      ? t('dialogs.labelConfirmOwn')
      : t('dialogs.labelConfirmMove')
    : t('dialogs.labelConfirmRename')

  return (
    <Modal
      open
      title={titulo}
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>{t('dialogs.cancel')}</Button>
          <Button
            onClick={() => void pedirPlan()}
            disabled={!destinoListo || pidiendoPlan || ejecutando}
            loading={pidiendoPlan}
          >
            {t('dialogs.labelViewExactPlan')}
          </Button>
          <Button
            type="primary"
            onClick={() => void ejecutar()}
            disabled={
              plan === null ||
              plan.unchanged ||
              !plan.generator.available ||
              ejecutando
            }
            loading={ejecutando}
          >
            {textoConfirmar}
          </Button>
        </Space>
      }
    >
      <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
        {esMover ? (
          <>
            <Typography.Text>
              {t('dialogs.labelCurrent', {
                where: servicio!.card_id.startsWith('own:')
                  ? t('dialogs.labelCurrentOwnCard')
                  : t('dialogs.labelCurrentCard', {
                      name: servicio!.card_name,
                    }),
              })}
            </Typography.Text>
            <Radio.Group
              aria-label={t('dialogs.labelDestinationLabel')}
              value={modo}
              onChange={(evento) => {
                setModo(evento.target.value as ModoDestino)
                alCambiarDestino()
              }}
            >
              <Radio value="existente" disabled={destinos.length === 0}>
                {t('dialogs.labelExistingCard')}
              </Radio>
              <Radio value="nueva">{t('dialogs.labelNewCard')}</Radio>
              <Radio value="propia">{t('dialogs.labelOwnCard')}</Radio>
            </Radio.Group>
            {modo === 'existente' && (
              <Select<string>
                aria-label={t('dialogs.labelExistingDestination')}
                style={{ minWidth: 220 }}
                value={destinoExistente}
                options={destinos.map((candidata) => ({
                  label: candidata.name,
                  value: candidata.name,
                }))}
                onChange={(valor) => {
                  setDestinoExistente(valor)
                  alCambiarDestino()
                }}
              />
            )}
            {modo === 'nueva' && (
              <div>
                <label htmlFor="nombre-tarjeta-nueva">{t('dialogs.labelNewCardName')}</label>
                <Input
                  id="nombre-tarjeta-nueva"
                  style={{ width: 220, display: 'block', marginTop: 8 }}
                  placeholder="atareao"
                  autoComplete="off"
                  value={nombreNuevo}
                  onChange={(evento) => {
                    setNombreNuevo(evento.target.value)
                    alCambiarDestino()
                  }}
                />
              </div>
            )}
            {modo === 'propia' && (
              <Typography.Text type="secondary">
                {t('dialogs.labelOwnNote')}
              </Typography.Text>
            )}
          </>
        ) : (
          <div>
            <Typography.Text>{t('dialogs.labelRenameNote')}</Typography.Text>
            <div style={{ marginTop: 12 }}>
              <label htmlFor="nombre-nuevo-tarjeta">{t('dialogs.labelNewName')}</label>
              <Input
                id="nombre-nuevo-tarjeta"
                style={{ width: 220, display: 'block', marginTop: 8 }}
                placeholder="atareao"
                autoComplete="off"
                value={nombreNuevo}
                onChange={(evento) => {
                  setNombreNuevo(evento.target.value)
                  alCambiarDestino()
                }}
              />
            </div>
          </div>
        )}

        {nombreInvalido && (
          <Alert
            type="error"
            showIcon
            message={t('dialogs.labelInvalidName')}
          />
        )}

        {error !== null && <Alert type="error" showIcon message={error} />}

        {plan !== null && (
          <div>
            <Typography.Text strong>{t('dialogs.labelExactPlan')}</Typography.Text>
            <Typography.Paragraph>
              {t('dialogs.labelPlanRoute', {
                from:
                  plan.source_card !== undefined
                    ? t('dialogs.labelPlanFromCard', { card: plan.source_card })
                    : t('dialogs.labelPlanFromOwn'),
                to:
                  plan.destination_card !== undefined
                    ? t('dialogs.labelPlanToCard', {
                        card: plan.destination_card,
                      })
                    : t('dialogs.labelPlanToOwn'),
              })}
            </Typography.Paragraph>
            {plan.unchanged ? (
              <Alert
                type="info"
                showIcon
                message={t('dialogs.labelPlanUnchanged')}
              />
            ) : (
              <>
                {plan.destination_exists && (
                  <Alert
                    type="warning"
                    showIcon
                    message={t('dialogs.labelDestinationExists', {
                      services: plan.destination_services.join(', '),
                    })}
                    style={{ marginBottom: 8 }}
                  />
                )}
                <Typography.Text>{t('dialogs.labelFilesTouchedHeading')}</Typography.Text>
                <ul aria-label={t('dialogs.labelFilesTouchedLabel')}>
                  {plan.files.map((archivo) => (
                    <li key={archivo.file_name}>{archivo.file_name}</li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  {t('dialogs.labelPlanNote')}
                </Typography.Text>
                {!plan.generator.available && (
                  <Alert
                    type="warning"
                    showIcon
                    message={
                      plan.generator.message ??
                      t('dialogs.labelGeneratorUnavailable')
                    }
                    style={{ marginTop: 8 }}
                  />
                )}
              </>
            )}
          </div>
        )}
      </Space>
    </Modal>
  )
}
