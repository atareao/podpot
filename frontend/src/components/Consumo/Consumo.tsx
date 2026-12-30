import { Space, Tag, Typography, theme } from 'antd'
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
      ? `${parcial.conMuestra} de ${parcial.enMarcha} servicios con muestra, ${parcial.conCpu} con CPU`
      : null
  const resumen = [
    `Consumo de ${contexto} en los últimos 2 minutos:`,
    cpuPercent !== undefined
      ? `CPU ahora ${formatearCpu(cpuPercent)}`
      : 'CPU sin muestra ahora',
    serieCpu.maximo !== null
      ? `máximo de CPU ${formatearCpu(serieCpu.maximo)}`
      : 'sin máximo de CPU en la ventana',
    memoryBytes !== undefined
      ? `memoria ahora ${formatearMemoria(memoryBytes)}`
      : 'memoria sin muestra ahora',
    serieMemoria.maximo !== null
      ? `máximo de memoria ${formatearMemoria(serieMemoria.maximo)}`
      : 'sin máximo de memoria en la ventana',
    textoParcial !== null ? `parcial, ${textoParcial}` : 'sin parcial',
  ].join('; ')

  return (
    <div
      className="podpot-consumo"
      role="group"
      aria-label={`Consumo de ${contexto}`}
    >
      <Space size="small" wrap>
        <Typography.Text>
          CPU{' '}
          <strong>
            {cpuPercent !== undefined ? formatearCpu(cpuPercent) : '—'}
          </strong>
          {cpuPercent === undefined && memoryBytes !== undefined
            ? ' pendiente'
            : ''}
        </Typography.Text>
        <Typography.Text>
          Memoria{' '}
          <strong>
            {memoryBytes !== undefined
              ? formatearMemoria(memoryBytes)
              : '—'}
          </strong>
          {memoryBytes !== undefined && memoryLimitBytes !== undefined
            ? ` de ${formatearMemoria(memoryLimitBytes)}`
            : ''}
        </Typography.Text>
        {textoParcial !== null && (
          <Tag color="warning">Parcial: {textoParcial}</Tag>
        )}
      </Space>
      {esperando ? (
        <Typography.Text type="secondary">
          Esperando la primera lectura de consumo…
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
              Últimos 2 minutos · CPU máx.{' '}
              {serieCpu.maximo !== null
                ? formatearCpu(serieCpu.maximo)
                : '—'}{' '}
              · Memoria máx.{' '}
              {serieMemoria.maximo !== null
                ? formatearMemoria(serieMemoria.maximo)
                : '—'}
            </Typography.Text>
          </>
        ) : (
          !esperando && (
            <Typography.Text type="secondary">
              Sin muestras en la ventana todavía.
            </Typography.Text>
          )
        ))}
    </div>
  )
}
