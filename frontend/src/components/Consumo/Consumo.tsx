import { Space, Tag, Typography, theme } from 'antd'
import { useIdioma } from '../../i18n/Idioma'
import {
  dibujarSerie,
  formatearCpu,
  formatearMemoria,
  puntosDeSegmento,
} from '../../lib/consumo'

/** Un punto de ventana ya normalizado para pintar. */
export interface PuntoDeVentana {
  cpu_percent?: number
  memory_bytes?: number
}

export interface ConsumoProps {
  /** De quién es el consumo, para nombres accesibles y resumen. */
  contexto: string
  /** Aún sin instantánea del canal: espera dicha, sin cifras viejas. */
  esperando?: boolean
  cpuPercent?: number
  memoryBytes?: number
  memoryLimitBytes?: number
  /** Motivo llano de ausencia, degradado o CPU pendiente. */
  motivo?: string
  /** Conteo del parcial de tarjeta, si el agregado no cubre a todos. */
  parcial?: {
    enMarcha: number
    conMuestra: number
    conCpu: number
  } | null
  /** Ventana de 2 minutos; solo se dibuja si `conGrafica`. */
  historia?: PuntoDeVentana[]
  conGrafica?: boolean
}

const LIENZO = { ancho: 260, alto: 72, margen: 4 }

/**
 * Cifras de consumo y, donde hay sitio, su gráfica de 2 minutos.
 *
 * La agregación honesta se enseña tal cual llega: parcial con
 * su conteo, ausencia con guion y motivo, primera CPU
 * pendiente dicha como pendiente y ningún cero pintado como
 * medición. La gráfica es SVG propio sin librería, con hueco
 * donde no hubo muestra y resumen en texto con actual, máximo
 * de la ventana y servicios que faltan, para que el dato no
 * viva solo en el dibujo.
 */
export function Consumo({
  contexto,
  esperando = false,
  cpuPercent,
  memoryBytes,
  memoryLimitBytes,
  motivo,
  parcial = null,
  historia = [],
  conGrafica = false,
}: ConsumoProps) {
  const { token } = theme.useToken()
  const { t, idioma } = useIdioma()
  // Separador decimal por idioma, sin tocar el dato.
  const cpu = (valor: number): string => formatearCpu(valor, idioma)
  const memoria = (bytes: number): string => formatearMemoria(bytes, idioma)
  const serieCpu = dibujarSerie(
    historia.map((punto) => punto.cpu_percent),
    LIENZO,
    10,
  )
  const serieMemoria = dibujarSerie(
    historia.map((punto) => punto.memory_bytes),
    LIENZO,
    1024 * 1024,
  )
  const hayGrafica =
    conGrafica && (serieCpu.maximo !== null || serieMemoria.maximo !== null)
  const textoParcial =
    parcial !== null
      ? t('cards.usage.partialCounts', {
          count: parcial.enMarcha,
          withSample: parcial.conMuestra,
          running: parcial.enMarcha,
          withCpu: parcial.conCpu,
        })
      : null
  const resumen = [
    t('cards.usage.summaryStart', { context: contexto }),
    cpuPercent !== undefined
      ? t('cards.usage.cpuNow', { value: cpu(cpuPercent) })
      : t('cards.usage.cpuNoSample'),
    serieCpu.maximo !== null
      ? t('cards.usage.cpuMax', { value: cpu(serieCpu.maximo) })
      : t('cards.usage.cpuNoMax'),
    memoryBytes !== undefined
      ? t('cards.usage.memoryNow', { value: memoria(memoryBytes) })
      : t('cards.usage.memoryNoSample'),
    serieMemoria.maximo !== null
      ? t('cards.usage.memoryMax', { value: memoria(serieMemoria.maximo) })
      : t('cards.usage.memoryNoMax'),
    textoParcial !== null
      ? t('cards.usage.partialSummary', { partial: textoParcial })
      : t('cards.usage.noPartial'),
  ].join('; ')

  return (
    <div
      className="podpot-consumo"
      role="group"
      aria-label={t('cards.usage.label', { context: contexto })}
    >
      <Space size="small" wrap>
        <Typography.Text>
          CPU{' '}
          <strong>
            {cpuPercent !== undefined ? cpu(cpuPercent) : '—'}
          </strong>
          {cpuPercent === undefined && memoryBytes !== undefined
            ? t('cards.usage.pendingSuffix')
            : ''}
        </Typography.Text>
        <Typography.Text>
          {t('cards.usage.memoryLabel')}{' '}
          <strong>
            {memoryBytes !== undefined ? memoria(memoryBytes) : '—'}
          </strong>
          {memoryBytes !== undefined && memoryLimitBytes !== undefined
            ? t('cards.usage.memoryLimitSuffix', {
                limit: memoria(memoryLimitBytes),
              })
            : ''}
        </Typography.Text>
        {textoParcial !== null && (
          <Tag color="warning">{t('cards.usage.partialTag', { partial: textoParcial })}</Tag>
        )}
      </Space>
      {esperando ? (
        <Typography.Text type="secondary">
          {t('cards.usage.waiting')}
        </Typography.Text>
      ) : (
        motivo !== undefined && (
          <Typography.Text type="secondary">{motivo}</Typography.Text>
        )
      )}
      {conGrafica &&
        (hayGrafica ? (
          <>
            <svg
              className="podpot-consumo__grafica"
              viewBox={`0 0 ${LIENZO.ancho} ${LIENZO.alto}`}
              preserveAspectRatio="none"
              role="img"
              aria-label={resumen}
            >
              {serieMemoria.segmentos.map((segmento, indice) => (
                <polyline
                  key={`memoria-${indice}`}
                  points={puntosDeSegmento(segmento)}
                  fill="none"
                  stroke={token.colorSuccess}
                  strokeWidth={1.5}
                  vectorEffect="non-scaling-stroke"
                />
              ))}
              {serieMemoria.sueltos.map((punto, indice) => (
                <circle
                  key={`memoria-suelto-${indice}`}
                  cx={punto.x}
                  cy={punto.y}
                  r={2}
                  fill={token.colorSuccess}
                />
              ))}
              {serieCpu.segmentos.map((segmento, indice) => (
                <polyline
                  key={`cpu-${indice}`}
                  points={puntosDeSegmento(segmento)}
                  fill="none"
                  stroke={token.colorPrimary}
                  strokeWidth={1.5}
                  vectorEffect="non-scaling-stroke"
                />
              ))}
              {serieCpu.sueltos.map((punto, indice) => (
                <circle
                  key={`cpu-suelto-${indice}`}
                  cx={punto.x}
                  cy={punto.y}
                  r={2}
                  fill={token.colorPrimary}
                />
              ))}
            </svg>
            <Typography.Text type="secondary">
              {t('cards.usage.windowSummary', {
                cpu: serieCpu.maximo !== null ? cpu(serieCpu.maximo) : '—',
                memory:
                  serieMemoria.maximo !== null
                    ? memoria(serieMemoria.maximo)
                    : '—',
              })}
            </Typography.Text>
          </>
        ) : (
          !esperando && (
            <Typography.Text type="secondary">
              {t('cards.usage.noSamples')}
            </Typography.Text>
          )
        ))}
    </div>
  )
}
