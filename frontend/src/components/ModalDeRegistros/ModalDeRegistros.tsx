import { memo, useEffect, useMemo, useRef, useState } from 'react'
import { Alert, Button, Modal, Empty, Space } from 'antd'
import { useRegistrosDeTarjeta } from '../../hooks/useRegistrosDeTarjeta'
import { useIdioma } from '../../i18n/Idioma'
import { localeDe } from '../../i18n/traduccion'
import type { Traductor } from '../../i18n/traduccion'
import type { Idioma } from '../../i18n/tipos'
import type { LineaEnVisor } from '../../hooks/useRegistrosDeTarjeta'
import type { ServicioDelModelo, TarjetaDelModelo } from '../../types/modelo'

export interface ModalDeRegistrosProps {
  abierto: boolean
  /** Tarjeta cuyo canal SSE se abre mientras el modal está visible. */
  tarjeta: TarjetaDelModelo
  /** Servicios de la tarjeta, para el filtro y las marcas. */
  servicios: ServicioDelModelo[]
  /** Servicio con el que arranca el filtro, si se abrió desde él. */
  servicioInicial?: string | null
  onCerrar: () => void
}

/** Distancia al fondo (px) por debajo de la cual se considera «pegado al fondo». */
const UMBRAL_DE_FONDO_PX = 24

/** La hora de la línea en hora local, o nada si no viene. */
function horaDe(idioma: Idioma, linea: LineaEnVisor): string {
  if (linea.timestamp_ms === undefined) return ''
  return new Date(linea.timestamp_ms).toLocaleTimeString(localeDe(idioma), {
    hour12: false,
  })
}

/** Quién escribió la línea: servicio y origen, distinguibles. */
function origenDe(t: Traductor, linea: LineaEnVisor): string {
  if (linea.origin === 'action') {
    return linea.service_file !== undefined
      ? t('logs.actionOrigin', { file: linea.service_file })
      : t('logs.action')
  }
  return linea.service_file ?? linea.unit ?? 'journal'
}

const FilaDeRegistro = memo(function FilaDeRegistro({
  linea,
  hora,
  origen,
  marcaRecortada,
}: {
  linea: LineaEnVisor
  hora: string
  origen: string
  marcaRecortada: string
}) {
  return (
    <div style={{ display: 'flex', gap: 12, fontFamily: 'monospace' }}>
      <span style={{ color: '#8c8c8c', flexShrink: 0 }}>{hora}</span>
      <span style={{ color: '#8c8c8c', flexShrink: 0 }}>{origen}</span>
      <span>
        {linea.line}
        {linea.truncated ? marcaRecortada : ''}
      </span>
    </div>
  )
})

/** Una línea tal y como sale en la descarga de lo visible. */
function lineaDescargable(t: Traductor, idioma: Idioma, linea: LineaEnVisor): string {
  const hora = horaDe(idioma, linea)
  const marca = linea.truncated ? t('logs.truncated') : ''
  return `${hora === '' ? '' : `${hora} `}[${origenDe(t, linea)}] ${linea.line}${marca}`
}

/**
 * Visor de logs de una tarjeta en un modal: el único visor. Abrir
 * desde un servicio lo abre filtrado a ese servicio, sin segundo
 * canal. Filtro por servicio, búsqueda sobre lo cargado y descarga
 * de lo visible generada en el cliente. El journal degradado y el
 * `LogDriver=` no journald se enseñan dichos, sin fingir salida.
 */
export function ModalDeRegistros({
  abierto,
  tarjeta,
  servicios,
  servicioInicial = null,
  onCerrar,
}: ModalDeRegistrosProps) {
  const { t, idioma } = useIdioma()
  const { lineas, estado, error } = useRegistrosDeTarjeta(abierto ? tarjeta.id : null)
  const [busqueda, setBusqueda] = useState('')
  const [filtro, setFiltro] = useState<string>(servicioInicial ?? '')
  const contenedor = useRef<HTMLDivElement>(null)
  const fin = useRef<HTMLDivElement>(null)
  const pegadoAlFondo = useRef(true)

  const visibles = useMemo(() => {
    const texto = busqueda.trim().toLocaleLowerCase()
    return lineas.filter((linea) => {
      if (
        filtro !== '' &&
        linea.origin !== 'action' &&
        linea.service_file !== filtro
      ) {
        return false
      }
      if (texto === '') return true
      return (
        linea.line.toLocaleLowerCase().includes(texto) ||
        (linea.service_file ?? '').toLocaleLowerCase().includes(texto) ||
        (linea.unit ?? '').toLocaleLowerCase().includes(texto)
      )
    })
  }, [lineas, busqueda, filtro])

  const sinJournal = servicios.filter(
    (servicio) =>
      servicio.log_driver !== undefined &&
      servicio.log_driver !== '' &&
      servicio.log_driver !== 'journald',
  )

  const alDesplazar = (): void => {
    const elemento = contenedor.current
    if (elemento === null) return
    const distancia = elemento.scrollHeight - elemento.scrollTop - elemento.clientHeight
    pegadoAlFondo.current = distancia <= UMBRAL_DE_FONDO_PX
  }

  useEffect(() => {
    if (!pegadoAlFondo.current) return
    fin.current?.scrollIntoView?.({ block: 'end' })
  }, [visibles])

  const descargar = (): void => {
    const contenido = visibles.map((linea) => lineaDescargable(t, idioma, linea)).join('\n')
    const blob = new Blob([contenido], { type: 'text/plain;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const enlace = document.createElement('a')
    enlace.href = url
    enlace.download = `registros-${tarjeta.name}.log`
    enlace.click()
    URL.revokeObjectURL(url)
  }

  return (
    <Modal
      open={abierto}
      title={t('logs.title', { name: tarjeta.name })}
      onCancel={onCerrar}
      width={860}
      footer={
        <Space>
          <Button onClick={descargar} disabled={visibles.length === 0}>
            {t('logs.downloadVisible')}
          </Button>
          <Button onClick={onCerrar}>{t('logs.close')}</Button>
        </Space>
      }
    >
      <Space wrap style={{ marginBottom: 12 }}>
        <select
          aria-label={t('logs.filterByService')}
          value={filtro}
          onChange={(evento) => setFiltro(evento.target.value)}
          style={{ padding: '8px 12px' }}
        >
          <option value="">{t('logs.allServices')}</option>
          {servicios.map((servicio) => (
            <option key={servicio.id} value={servicio.id}>
              {servicio.id}
            </option>
          ))}
        </select>
        <input
          type="text"
          aria-label={t('logs.search')}
          placeholder={t('logs.search')}
          value={busqueda}
          onChange={(evento) => setBusqueda(evento.target.value)}
          style={{ padding: '8px 12px', boxSizing: 'border-box' }}
        />
      </Space>
      {estado?.state === 'degraded' && (
        <Alert
          type="warning"
          showIcon
          message={estado.reason ?? t('logs.journalUnreadable')}
          description={
            estado.missing_mount !== undefined ? (
              <span>
                {t('logs.missingMount')}
                <pre style={{ margin: '4px 0 0', whiteSpace: 'pre-wrap' }}>
                  {estado.missing_mount}
                </pre>
              </span>
            ) : undefined
          }
          style={{ marginBottom: 12 }}
        />
      )}
      {sinJournal.length > 0 && (
        <Alert
          type="info"
          showIcon
          message={t('logs.noJournalOutput', {
            services: sinJournal
              .map((servicio) => `${servicio.id} (LogDriver=${servicio.log_driver})`)
              .join(', '),
          })}
          style={{ marginBottom: 12 }}
        />
      )}
      {error !== null && (
        <Alert type="warning" showIcon message={error === 'logs.readError' ? t('logs.readError') : error} style={{ marginBottom: 12 }} />
      )}
      <div
        ref={contenedor}
        role="log"
        aria-live="off"
        aria-label={t('logs.title', { name: tarjeta.name })}
        onScroll={alDesplazar}
        style={{
          maxHeight: 420,
          overflowY: 'auto',
          border: '1px solid #f0f0f0',
          borderRadius: 8,
          padding: 12,
        }}
      >
        {visibles.length === 0 ? (
          <Empty description={t('logs.empty')} />
        ) : (
          visibles.map((linea) => (
            <FilaDeRegistro
              key={linea.clave}
              linea={linea}
              hora={horaDe(idioma, linea)}
              origen={origenDe(t, linea)}
              marcaRecortada={t('logs.truncated')}
            />
          ))
        )}
        <div ref={fin} />
      </div>
    </Modal>
  )
}
