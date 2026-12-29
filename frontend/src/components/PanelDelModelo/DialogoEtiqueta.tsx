import { useState } from 'react'
import { Alert, Button, Input, Modal, Radio, Select, Space, Typography } from 'antd'
import {
  moverServicio,
  planMoverServicio,
  planRenombrarTarjeta,
  renombrarTarjeta,
} from '../../api/editor'
import { ErrorDeApi, esErrorDeReautenticacion } from '../../api/envelope'
import { mensajeDeError } from '../../api/errores'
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
export function descripcionDeEtiqueta(resultado: ResultadoEtiqueta): string {
  const archivos = resultado.files.map((archivo) => archivo.file_name).join(', ')
  if (resultado.unchanged) {
    return 'Ya estaba en la tarjeta destino: no se tocó ningún archivo.'
  }
  const union = resultado.destination_existed
    ? ' Se unió a la tarjeta que ya existía.'
    : ''
  if (resultado.destination_card === undefined) {
    return `«${archivos}» quedó en tarjeta propia sin etiqueta. No se reinició nada.`
  }
  if (resultado.files.length === 1) {
    return `«${archivos}» movido a la tarjeta ${resultado.destination_card}.${union} No se reinició nada; lo que corre queda pendiente de aplicar.`
  }
  return `Tarjeta ${resultado.source_card ?? ''} renombrada a ${resultado.destination_card}: ${resultado.files.length} archivos reescritos (${archivos}).${union} No se reinició nada; lo que corre queda pendiente de aplicar.`
}

function detalleDe<T>(error: unknown): T | null {
  if (error instanceof ErrorDeApi && error.details !== undefined) {
    return error.details as T
  }
  return null
}

/** El texto de un bloqueo con su detalle: archivo, motivo o salida. */
function textoDeBloqueo(error: unknown): string {
  const base = mensajeDeError(error)
  if (error instanceof ErrorDeApi && error.code === 'partial_card_move') {
    const detalle = detalleDe<DetalleParcialEtiqueta>(error)
    if (detalle !== null) {
      const restaurados =
        detalle.restored.length > 0
          ? ` Restaurados: ${detalle.restored.join(', ')}.`
          : ''
      const sinRestaurar =
        detalle.not_restored.length > 0
          ? ` Sin restaurar: ${detalle.not_restored.join(', ')}; sus copias previas quedaron listadas en la ficha.`
          : ''
      return `${base}${restaurados}${sinRestaurar}`
    }
  }
  if (error instanceof ErrorDeApi && error.code === 'generator_rejected') {
    const detalle = detalleDe<DetalleRechazo>(error)
    if (detalle !== null) {
      const archivo =
        detalle.file_name !== undefined ? ` Archivo rechazado: ${detalle.file_name}.` : ''
      return `${base}${archivo} Salida del generador: ${detalle.generator_output}`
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
      setError(textoDeBloqueo(fallo))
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
      setError(textoDeBloqueo(fallo))
    } finally {
      setEjecutando(false)
    }
  }

  const titulo = esMover
    ? `Mover «${servicio!.id}» de tarjeta`
    : `Renombrar la tarjeta ${tarjeta!.name}`
  const textoConfirmar = esMover
    ? modo === 'propia'
      ? 'Sí, sacar a tarjeta propia'
      : 'Sí, mover'
    : 'Sí, renombrar'

  return (
    <Modal
      open
      title={titulo}
      onCancel={alCerrar}
      footer={
        <Space>
          <Button onClick={alCerrar}>Cancelar</Button>
          <Button
            onClick={() => void pedirPlan()}
            disabled={!destinoListo || pidiendoPlan || ejecutando}
            loading={pidiendoPlan}
          >
            Ver el plan exacto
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
              Ahora está en{' '}
              {servicio!.card_id.startsWith('own:')
                ? 'tarjeta propia sin etiqueta'
                : `la tarjeta ${servicio!.card_name}`}
              . Mover reescribe solo su línea de etiqueta.
            </Typography.Text>
            <Radio.Group
              aria-label="Destino del servicio"
              value={modo}
              onChange={(evento) => {
                setModo(evento.target.value as ModoDestino)
                alCambiarDestino()
              }}
            >
              <Radio value="existente" disabled={destinos.length === 0}>
                Tarjeta existente
              </Radio>
              <Radio value="nueva">Tarjeta nueva</Radio>
              <Radio value="propia">Tarjeta propia sin etiqueta</Radio>
            </Radio.Group>
            {modo === 'existente' && (
              <Select<string>
                aria-label="Tarjeta destino existente"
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
                <label htmlFor="nombre-tarjeta-nueva">Nombre de la tarjeta nueva</label>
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
                Se quita la etiqueta y el servicio quedará en tarjeta propia.
              </Typography.Text>
            )}
          </>
        ) : (
          <div>
            <Typography.Text>
              Renombrar reescribe la etiqueta de todos sus servicios de una vez.
              Los archivos y las unidades no cambian de nombre.
            </Typography.Text>
            <div style={{ marginTop: 12 }}>
              <label htmlFor="nombre-nuevo-tarjeta">Nombre nuevo de la tarjeta</label>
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
            message="El nombre de tarjeta no es válido: empieza por letra o dígito y sigue con letras, dígitos, guión, guión bajo o punto, hasta 200 caracteres."
          />
        )}

        {error !== null && <Alert type="error" showIcon message={error} />}

        {plan !== null && (
          <div>
            <Typography.Text strong>Plan exacto</Typography.Text>
            <Typography.Paragraph>
              {plan.source_card !== undefined
                ? `De la tarjeta ${plan.source_card} `
                : 'De tarjeta propia '}
              {plan.destination_card !== undefined
                ? `a la tarjeta ${plan.destination_card}.`
                : 'a tarjeta propia, quitando la etiqueta.'}
            </Typography.Paragraph>
            {plan.unchanged ? (
              <Alert
                type="info"
                showIcon
                message="Ya está en la tarjeta destino: no se tocaría ningún archivo."
              />
            ) : (
              <>
                {plan.destination_exists && (
                  <Alert
                    type="warning"
                    showIcon
                    message={`La tarjeta destino ya existe con estos servicios: ${plan.destination_services.join(', ')}. Los servicios se unen a ella.`}
                    style={{ marginBottom: 8 }}
                  />
                )}
                <Typography.Text>Archivos que se tocan:</Typography.Text>
                <ul aria-label="Archivos que se tocan">
                  {plan.files.map((archivo) => (
                    <li key={archivo.file_name}>{archivo.file_name}</li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  Solo se reescribe la línea de etiqueta de cada archivo, con
                  copia previa, validación de todos antes de escribir ninguno
                  y una sola recarga. No se reinicia ningún contenedor; lo que
                  corre quedará pendiente de aplicar.
                </Typography.Text>
                {!plan.generator.available && (
                  <Alert
                    type="warning"
                    showIcon
                    message={
                      plan.generator.message ??
                      'Sin generador alcanzable no se puede ejecutar: montar el del anfitrión para poder guardar.'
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
