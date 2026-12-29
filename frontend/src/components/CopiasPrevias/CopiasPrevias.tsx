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

function fecha(epochSegundos: number): string {
  return new Date(epochSegundos * 1000).toLocaleString('es-ES')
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
      ? consulta.error.message
      : consulta.error
        ? 'no se pudieron listar las copias'
        : null
  const mensajeDeError = error ?? errorDeLista

  function confirmarRestaurar(copia: CopiaPrevia) {
    modal.confirm({
      title: `Restaurar la copia del ${fecha(copia.created_at)}`,
      content: `Se sustituirá el contenido actual de ${etiqueta ?? archivo} por el de esa copia. Lo sustituido también se copiará antes, así que se podrá volver. Nada se reinicia: quedará pendiente de aplicar.`,
      okText: 'Restaurar',
      cancelText: 'Cancelar',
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
      setAviso('Copia restaurada. Queda pendiente de aplicar: nada se ha reiniciado.')
      await cliente.invalidateQueries({ queryKey: claves.copias(archivo) })
      alRestaurar?.()
    } catch (fallo) {
      if (esErrorDeReautenticacion(fallo)) {
        setPendienteReauth(true)
      } else if (fallo instanceof ErrorDeApi && fallo.code === 'content_conflict') {
        setError(
          'El archivo cambió en disco mientras se restauraba. Vuelve a intentarlo para restaurar sobre lo que hay ahora.',
        )
        await cliente.invalidateQueries({ queryKey: claves.copias(archivo) })
      } else {
        setError(fallo instanceof Error ? fallo.message : 'no se pudo restaurar la copia')
      }
    } finally {
      setRestaurando(null)
    }
  }

  return (
    <div>
      <Text strong>Copias previas</Text>
      {aviso && <Alert type="success" showIcon message={aviso} style={{ marginTop: 8 }} />}
      {mensajeDeError && (
        <Alert type="error" showIcon message={mensajeDeError} style={{ marginTop: 8 }} />
      )}
      {pendienteReauth && (
        <Alert
          type="warning"
          showIcon
          style={{ marginTop: 8 }}
          message="Restaurar pide reautenticación reciente"
          action={
            <Button
              size="small"
              onClick={() => irAReautenticar(window.location.pathname + window.location.search)}
            >
              Reautenticarse
            </Button>
          }
        />
      )}
      {consulta.isPending && (
        <div>
          <Text type="secondary">Cargando copias…</Text>
        </div>
      )}
      {copias !== undefined && copias.length === 0 && (
        <div>
          <Text type="secondary">Todavía no hay copias previas de este archivo.</Text>
        </div>
      )}
      {copias !== undefined && copias.length > 0 && (
        <ul className="podpot-referencias">
          {copias.map((copia) => (
            <li key={copia.id}>
              <Space wrap>
                <span>
                  {fecha(copia.created_at)} · guardó {copia.actor}
                </span>
                <Button
                  size="small"
                  loading={restaurando === copia.id}
                  onClick={() => confirmarRestaurar(copia)}
                >
                  Restaurar
                </Button>
              </Space>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
