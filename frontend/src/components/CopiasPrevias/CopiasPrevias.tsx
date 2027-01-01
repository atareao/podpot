import { useState } from 'react'
import { Alert, App, Button, Space, Typography } from 'antd'
import { useQueryClient } from '@tanstack/react-query'

import {
  abrirContenido,
  abrirReferenciado,
  restaurarCopia,
  restaurarCopiaReferenciado,
} from '../../api/editor'
import { ErrorDeApi, esErrorDeReautenticacion } from '../../api/envelope'
import { irAReautenticar } from '../../api/sesion'
import { claves } from '../../hooks/claves'
import { useIdioma } from '../../i18n/Idioma'
import { useCopiasPrevias } from '../../hooks/useCopias'
import type { CopiaPrevia, IdentidadReferencia } from '../../types/editor'

const { Text } = Typography

interface Props {
  /** Archivo del que se listan las copias; en un referenciado, su
   * clave de caché compuesta por la identidad declarada. */
  archivo: string
  /** Nombre visible del archivo, si difiere de la clave. */
  etiqueta?: string
  /** Identidad declarada, si las copias son de un referenciado. */
  referenciado?: IdentidadReferencia
  /** Tras restaurar con éxito: el modelo se refresca fuera. */
  alRestaurar?: () => void
}

/**
 * Copias previas de un archivo en su ficha, con restaurar confirmado.
 *
 * La lista la carga React Query (`useCopiasPrevias`), como el resto
 * del panel, y se invalida tras restaurar: lo sustituido también se
 * copia, así que la lista nueva trae esa copia. Restaurar abre
 * primero para la huella base vigente y pasa por el mismo pipeline.
 * Un conflicto o una reautenticación se dicen sin fingir éxito; tras
 * reautenticar no se restaura solo, se confirma otra vez. El error de
 * restaurar vive aparte del de listar: recargar la lista no lo borra.
 *
 * La confirmación sale de la instancia de `App`, no del método
 * estático de `Modal`: el estático crea su propia raíz con la API
 * antigua de ReactDOM, que React 19 retiró, y el diálogo no llega
 * a pintarse ni en el panel ni en las pruebas.
 */
export function CopiasPrevias({ archivo, etiqueta, referenciado, alRestaurar }: Props) {
  const { t, mensajeError, formatoFechaHora } = useIdioma()
  const { modal } = App.useApp()
  const cliente = useQueryClient()
  const consulta = useCopiasPrevias(archivo, referenciado)
  const copias = consulta.data
  const [error, setError] = useState<string | null>(null)
  const [aviso, setAviso] = useState<string | null>(null)
  const [restaurando, setRestaurando] = useState<string | null>(null)
  const [pendienteReauth, setPendienteReauth] = useState(false)

  const errorDeLista =
    consulta.error instanceof Error
      ? mensajeError(consulta.error)
      : consulta.error
        ? t('editor.backups.listFailed')
        : null
  const mensajeDeError = error ?? errorDeLista

  function confirmarRestaurar(copia: CopiaPrevia) {
    modal.confirm({
      title: t('editor.backups.restoreConfirmTitle', {
        date: formatoFechaHora(copia.created_at * 1000),
      }),
      content: t('editor.backups.restoreConfirmBody', {
        file: etiqueta ?? archivo,
      }),
      okText: t('editor.backups.restore'),
      cancelText: t('editor.cancel'),
      onOk: () => restaurar(copia),
    })
  }

  async function restaurar(copia: CopiaPrevia) {
    setRestaurando(copia.id)
    setError(null)
    setAviso(null)
    try {
      if (referenciado !== undefined) {
        const abierto = await abrirReferenciado(referenciado)
        await restaurarCopiaReferenciado(referenciado, copia.id, abierto.fingerprint)
      } else {
        const abierto = await abrirContenido(archivo)
        await restaurarCopia(archivo, copia.id, abierto.fingerprint)
      }
      setAviso(t('editor.backups.restored'))
      await cliente.invalidateQueries({ queryKey: claves.copias(archivo) })
      alRestaurar?.()
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        setPendienteReauth(true)
      } else if (fallo instanceof ErrorDeApi && fallo.code === 'content_conflict') {
        setError(t('editor.backups.conflict'))
        await cliente.invalidateQueries({ queryKey: claves.copias(archivo) })
      } else {
        setError(
          fallo instanceof Error ? mensajeError(fallo) : t('editor.backups.restoreFailed'),
        )
      }
    } finally {
      setRestaurando(null)
    }
  }

  return (
    <div>
      <Text strong>{t('editor.backups.title')}</Text>
      {aviso && <Alert type="success" showIcon message={aviso} style={{ marginTop: 8 }} />}
      {mensajeDeError && (
        <Alert type="error" showIcon message={mensajeDeError} style={{ marginTop: 8 }} />
      )}
      {pendienteReauth && (
        <Alert
          type="warning"
          showIcon
          style={{ marginTop: 8 }}
          message={t('editor.backups.reauthTitle')}
          action={
            <Button
              size="small"
              onClick={() => irAReautenticar(window.location.pathname + window.location.search)}
            >
              {t('editor.reauthenticate')}
            </Button>
          }
        />
      )}
      {consulta.isPending && (
        <div>
          <Text type="secondary">{t('editor.backups.loading')}</Text>
        </div>
      )}
      {copias !== undefined && copias.length === 0 && (
        <div>
          <Text type="secondary">{t('editor.backups.empty')}</Text>
        </div>
      )}
      {copias !== undefined && copias.length > 0 && (
        <ul className="podpot-referencias">
          {copias.map((copia) => (
            <li key={copia.id}>
              <Space wrap>
                <span>
                  {t('editor.backups.savedBy', {
                    date: formatoFechaHora(copia.created_at * 1000),
                    actor: copia.actor,
                  })}
                </span>
                <Button
                  size="small"
                  loading={restaurando === copia.id}
                  onClick={() => confirmarRestaurar(copia)}
                >
                  {t('editor.backups.restore')}
                </Button>
              </Space>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
