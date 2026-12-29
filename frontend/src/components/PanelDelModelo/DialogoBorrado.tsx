import { useEffect, useState } from 'react'
import { Alert, Button, Checkbox, Input, Modal, Space, Typography } from 'antd'
import {
  borrarEntidad,
  borrarTarjeta,
  planBorrarEntidad,
  planBorrarTarjeta,
} from '../../api/editor'
import { ErrorDeApi, esErrorDeReautenticacion } from '../../api/envelope'
import { mensajeDeError } from '../../api/errores'
import type {
  DetalleBloqueoBorrado,
  PlanDeBorrado,
  ResultadoBorrado,
} from '../../types/editor'

export interface DialogoBorradoProps {
  /** Tarjeta entera o una entidad: servicio o recurso. */
  tipo: 'tarjeta' | 'entidad'
  /** Id de tarjeta o nombre de archivo, según el tipo. */
  id: string
  /** Nombre visible para el título. */
  nombre: string
  alCerrar: () => void
  /** Ejecutado: la página avisa del desenlace y refresca el modelo. */
  alTerminar: (resultado: ResultadoBorrado) => void
  /** Sin autenticación reciente: la página guía a reautenticarse. */
  alReautenticar: () => void
}

/** El aviso de desenlace que enseña la página al terminar. */
export function descripcionDeBorrado(resultado: ResultadoBorrado): string {
  const identidad =
    resultado.target_type === 'card'
      ? `Tarjeta ${resultado.target_name}`
      : `«${resultado.target_name}»`
  return `${identidad}: ${resultado.message}`
}

function textoDeBloqueo(error: unknown): string {
  const base = mensajeDeError(error)
  if (error instanceof ErrorDeApi && error.code === 'delete_blocked') {
    const detalle = error.details as DetalleBloqueoBorrado | undefined
    if (detalle?.used_by !== undefined && detalle.used_by.length > 0) {
      const quien = detalle.used_by
        .map((uso) =>
          uso.card_name !== undefined
            ? `${uso.entity_id} (${uso.card_name})`
            : uso.entity_id,
        )
        .join(', ')
      return `${base} Lo usan: ${quien}.`
    }
  }
  return base
}

/**
 * Diálogo de borrado por capas con confirmación exacta.
 *
 * Al abrir se pide el plan al servidor y se enseña tal cual:
 * archivos exactos que se borran con copia previa, unidades que se
 * paran, recursos que se conservan con los compartidos y con quién,
 * el objeto real del recurso con su casilla aparte sin marcar y,
 * en volumen, el nombre exacto escrito entero. Un recurso
 * referenciado enseña el bloqueo diciendo quién lo usa y no ofrece
 * ejecutar. Nada de borrar con un clic distraído.
 */
export function DialogoBorrado({
  tipo,
  id,
  nombre,
  alCerrar,
  alTerminar,
  alReautenticar,
}: DialogoBorradoProps) {
  const [plan, setPlan] = useState<PlanDeBorrado | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [cargando, setCargando] = useState(true)
  const [ejecutando, setEjecutando] = useState(false)
  const [borrarObjeto, setBorrarObjeto] = useState(false)
  const [nombreEscrito, setNombreEscrito] = useState('')

  useEffect(() => {
    let vigente = true
    const pedir =
      tipo === 'tarjeta' ? planBorrarTarjeta(id) : planBorrarEntidad(id)
    pedir
      .then((nuevoPlan) => {
        if (vigente) setPlan(nuevoPlan)
      })
      .catch((fallo: unknown) => {
        if (!vigente) return
        if (esErrorDeReautenticacion(fallo)) {
          alReautenticar()
          return
        }
        setError(textoDeBloqueo(fallo))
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

  const objeto = plan?.real_object
  const nombreListo =
    !borrarObjeto ||
    objeto === undefined ||
    !objeto.requires_typed_name ||
    nombreEscrito === objeto.name
  const puedeEjecutar =
    plan !== null && plan.executable && nombreListo && !ejecutando

  const ejecutar = async () => {
    if (plan === null) return
    setEjecutando(true)
    setError(null)
    try {
      const resultado =
        tipo === 'tarjeta'
          ? await borrarTarjeta(id, plan)
          : await borrarEntidad(id, plan, borrarObjeto, nombreEscrito)
      alTerminar(resultado)
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        alReautenticar()
        return
      }
      // El plan ya no vale tras un bloqueo: se cierra y se vuelve a
      // abrir para pedirlo de nuevo contra el modelo de ahora.
      setPlan(null)
      setError(textoDeBloqueo(fallo))
    } finally {
      setEjecutando(false)
    }
  }

  const titulo =
    tipo === 'tarjeta'
      ? `Borrar la tarjeta ${nombre}`
      : `Borrar «${nombre}»`

  return (
    <Modal
      open
      title={titulo}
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
            Sí, borrar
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
                description={
                  bloqueo.used_by !== undefined && bloqueo.used_by.length > 0
                    ? `Lo usan: ${bloqueo.used_by
                        .map((uso) =>
                          uso.card_name !== undefined
                            ? `${uso.entity_id} (${uso.card_name})`
                            : uso.entity_id,
                        )
                        .join(', ')}.`
                    : undefined
                }
              />
            ))}

            {plan.units_to_stop.length > 0 && (
              <div>
                <Typography.Text strong>Se pararán primero:</Typography.Text>
                <ul aria-label="Unidades que se paran">
                  {plan.units_to_stop.map((unidad) => (
                    <li key={unidad.service_id}>
                      {unidad.service_id} ({unidad.unit})
                    </li>
                  ))}
                </ul>
              </div>
            )}

            <div>
              <Typography.Text strong>Archivos que se borran:</Typography.Text>
              <ul aria-label="Archivos que se borran">
                {plan.files.map((archivo) => (
                  <li key={archivo.file_name}>{archivo.file_name}</li>
                ))}
              </ul>
              <Typography.Text type="secondary">
                Cada archivo deja copia previa restaurable y se pide una sola
                recarga de systemd.
              </Typography.Text>
            </div>

            {plan.preserved.length > 0 && (
              <div>
                <Typography.Text strong>Se conserva:</Typography.Text>
                <ul aria-label="Recursos que se conservan">
                  {plan.preserved.map((conservado) => (
                    <li key={conservado.id}>
                      {conservado.id}
                      {conservado.shared &&
                        ` (compartido con ${conservado.shared_with.join(', ')})`}
                    </li>
                  ))}
                </ul>
                <Typography.Text type="secondary">
                  El borrado normal conserva volúmenes, redes e imágenes
                  aunque el archivo se vaya.
                </Typography.Text>
              </div>
            )}

            {objeto !== undefined && (
              <div>
                <Typography.Text>
                  Objeto real: {objeto.name}
                  {objeto.present === false && ' (todavía no creado)'}
                  {objeto.present === null &&
                    ' (no se sabe si existe: la capa Podman no respondió)'}
                  .
                </Typography.Text>
                <div style={{ marginTop: 8 }}>
                  <Checkbox
                    checked={borrarObjeto}
                    disabled={!plan.executable || objeto.ambiguous}
                    onChange={(evento) => setBorrarObjeto(evento.target.checked)}
                  >
                    Borrar también el objeto real
                    {objeto.kind === 'volume' && ', con sus datos'}
                  </Checkbox>
                </div>
                {objeto.ambiguous && (
                  <Alert
                    type="warning"
                    showIcon
                    message="La imagen coincide con varias del inventario: el objeto real no se borra hasta resolver cuál es."
                    style={{ marginTop: 8 }}
                  />
                )}
                {!borrarObjeto && (
                  <Typography.Text type="secondary">
                    Sin marcar, solo se borra el archivo y el objeto real se
                    conserva.
                  </Typography.Text>
                )}
                {borrarObjeto && objeto.requires_typed_name && (
                  <div style={{ marginTop: 8 }}>
                    <Alert
                      type="warning"
                      showIcon
                      message="Los datos del volumen no tienen vuelta atrás."
                      style={{ marginBottom: 8 }}
                    />
                    <label htmlFor="nombre-volumen-borrado">
                      Escribe el nombre exacto del volumen: {objeto.name}
                    </label>
                    <Input
                      id="nombre-volumen-borrado"
                      style={{ display: 'block', marginTop: 8 }}
                      autoComplete="off"
                      value={nombreEscrito}
                      onChange={(evento) => setNombreEscrito(evento.target.value)}
                    />
                  </div>
                )}
                {borrarObjeto && !objeto.requires_typed_name && (
                  <Typography.Text type="secondary">
                    Si algo lo usa todavía, Podman se negará y se dirá parcial,
                    sin forzar.
                  </Typography.Text>
                )}
              </div>
            )}
          </>
        )}
      </Space>
    </Modal>
  )
}
