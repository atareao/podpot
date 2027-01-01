import { Button, Modal } from 'antd'
import { useIdioma } from '../../i18n/Idioma'
import type { Traductor } from '../../i18n/traduccion'
import type { QuadletDetalle, QuadletUnit } from '../../types/api'

export interface ModalDeDetallesProps {
  abierto: boolean
  /** Fila de la que se pidieron los detalles; solo se usa para el título. */
  unidad: QuadletUnit
  /** Respuesta de `GET /api/v1/quadlets/{name}`, o `null` si aún no llegó. */
  detalle: QuadletDetalle | null
  /** Error de carga, mostrado dentro del modal sin afectar al panel de detrás. */
  error: string | null
  onCerrar: () => void
}

interface CampoProps {
  etiqueta: string
  valores: string[]
}

function Campo({ etiqueta, valores }: CampoProps) {
  return (
    <div style={{ marginBottom: 12 }}>
      <div style={{ color: 'var(--ant-color-text-secondary, #595959)', fontSize: 12 }}>{etiqueta}</div>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: '4px 12px' }}>
        {valores.map((valor) => (
          <span key={valor}>{valor}</span>
        ))}
      </div>
    </div>
  )
}

function camposDelDetalle(detalle: QuadletDetalle, t: Traductor): CampoProps[] {
  const campos: CampoProps[] = []
  const anadir = (etiqueta: string, valores: string[] | string | undefined): void => {
    if (valores === undefined) return
    if (typeof valores === 'string') {
      if (valores !== '') campos.push({ etiqueta, valores: [valores] })
    } else if (valores.length > 0) {
      campos.push({ etiqueta, valores })
    }
  }

  anadir(t('editor.details.image'), detalle.image)
  anadir(t('editor.details.containerName'), detalle.container_name)
  anadir(t('editor.details.publishPorts'), detalle.publish_ports)
  anadir(t('editor.details.volumes'), detalle.volumes)
  anadir(t('editor.details.environments'), detalle.environments)
  anadir(t('editor.details.volumeName'), detalle.volume_name)
  anadir(
    t('editor.details.connection'),
    [detalle.network_name, detalle.subnet].filter((valor) => valor !== undefined),
  )
  anadir(t('editor.details.card'), detalle.stack)
  anadir(t('editor.details.referencedNetworks'), detalle.networks)
  anadir(t('editor.details.imageTag'), detalle.image_tag)
  anadir(t('editor.details.buildFile'), detalle.file)
  return campos
}

/**
 * Detalle de una quadlet con los campos que realmente publica la API. No inventa
 * información (por ejemplo un estado de salud) que el endpoint no devuelve.
 */
export function ModalDeDetalles({
  abierto,
  unidad,
  detalle,
  error,
  onCerrar,
}: ModalDeDetallesProps) {
  const { t } = useIdioma()
  const campos = detalle === null ? [] : camposDelDetalle(detalle, t)

  return (
    <Modal
      open={abierto}
      title={t('editor.details.title', { file: unidad.file_name })}
      onCancel={onCerrar}
      footer={<Button onClick={onCerrar}>{t('editor.details.close')}</Button>}
    >
      {error !== null ? (
        <p role="alert">{error}</p>
      ) : detalle === null ? (
        <p>{t('editor.details.empty')}</p>
      ) : (
        campos.map((campo) => <Campo key={campo.etiqueta} {...campo} />)
      )}
    </Modal>
  )
}
