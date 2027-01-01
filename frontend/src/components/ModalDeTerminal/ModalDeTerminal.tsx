import { Suspense, lazy } from 'react'
import { Button, Modal, Space, Spin, Typography } from 'antd'
import { useIdioma } from '../../i18n/Idioma'

const TerminalDiferida = lazy(() => import('./TerminalDiferida'))

export interface ModalDeTerminalProps {
  /** Archivo del servicio cuya terminal se abre. */
  archivo: string
  /** Cerrar el diálogo desmonta la vista y mata la sesión. */
  onCerrar: () => void
  /** Guía al step-up cuando falta reautenticación reciente. */
  onReautenticar?: () => void
}

/**
 * Diálogo de terminal de un servicio. La vista con xterm.js entra en
 * carga diferida —solo al abrir el primer diálogo, como el editor en
 * su ruta— y se desmonta al cerrar, cerrando el WebSocket y matando
 * la sesión con él. No hay terminal minimizada corriendo detrás.
 */
export function ModalDeTerminal({ archivo, onCerrar, onReautenticar }: ModalDeTerminalProps) {
  const { t } = useIdioma()
  return (
    <Modal
      open
      title={t('terminal.title', { file: archivo })}
      onCancel={onCerrar}
      width={960}
      style={{ maxWidth: '96vw' }}
      footer={<Button onClick={onCerrar}>{t('terminal.close')}</Button>}
    >
      <Suspense
        fallback={
          <Space size="small" role="status" aria-label={t('terminal.loadingLabel')}>
            <Spin size="small" aria-hidden="true" />
            <Typography.Text>{t('terminal.loading')}</Typography.Text>
          </Space>
        }
      >
        <TerminalDiferida archivo={archivo} onReautenticar={onReautenticar} />
      </Suspense>
    </Modal>
  )
}
