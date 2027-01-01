// @vitest-environment node
import { build } from 'vite'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

// Presupuesto por chunk individual: Vite separa `antd` de sus dependencias
// `rc-*` en chunks `vendor-antd*`, y cada uno debe quedar por debajo del
// umbral raw de 500 kB. No se suman tamaños entre chunks.
const UMBRAL_RAW = 500 * 1024
// La terminal diferida: el módulo ESM publicado de xterm.js pesa unos
// 345 kB sin minificar; el chunk minificado debe quedar bajo 400 KiB.
const UMBRAL_TERMINAL_RAW = 400 * 1024
// Cada idioma diferido —diccionario por zonas y locale de Ant Design—
// debe quedar bajo 96 KiB raw: el peso se mide en el build de CI.
const UMBRAL_LOCALE_RAW = 96 * 1024

const esChunkDeAntd = (nombre: string): boolean => /^vendor-antd/.test(nombre)
const esChunkDeTerminal = (nombre: string): boolean => /^vendor-terminal/.test(nombre)
const esChunkDeLocale = (nombre: string): boolean => /^locale-(es|en)/.test(nombre)

// `build()` puede devolver un watcher: solo los resultados con `output`
// contienen ficheros. Tipado mínimo para no depender de `rollup` como
// dependencia directa (Vite 7 no reexporta `OutputChunk`/`RollupOutput`).
interface ArchivoSalida {
  type: string
  fileName: string
  code?: string
}

interface ChunkSalida extends ArchivoSalida {
  type: 'chunk'
  code: string
  isEntry?: boolean
  imports?: string[]
  dynamicImports?: string[]
}

type SalidaBuild = Awaited<ReturnType<typeof build>>

// Rollup entrega la ruta completa (`assets/vendor-antd-*.js`); el nombre
// lógico del chunk es el último segmento.
const nombreLogico = (ruta: string): string => ruta.split('/').pop() ?? ruta

const chunksDe = (salida: SalidaBuild): ChunkSalida[] => {
  const resultados = Array.isArray(salida) ? salida : [salida]
  const archivos: ArchivoSalida[] = resultados.flatMap((resultado) =>
    'output' in resultado ? resultado.output : [],
  )

  return archivos.filter((f): f is ChunkSalida => f.type === 'chunk')
}

const chunksDeAntd = (salida: SalidaBuild): ChunkSalida[] =>
  chunksDe(salida).filter((f) => esChunkDeAntd(nombreLogico(f.fileName)))

const verificarPresupuesto = (chunks: ChunkSalida[], umbral: number = UMBRAL_RAW): void => {
  chunks.forEach((f) => {
    expect(f.code.length, `${f.fileName}: ${(f.code.length / 1024).toFixed(2)} kB`).toBeLessThan(
      umbral,
    )
  })
}

// Un solo build de producción para todas las afirmaciones de bundle.
let salidaCache: Promise<SalidaBuild> | null = null
const construir = (): Promise<SalidaBuild> => {
  salidaCache ??= build({
    mode: 'production',
    configFile: fileURLToPath(new URL('../vite.config.ts', import.meta.url)),
    logLevel: 'silent',
    build: { write: false },
  })
  return salidaCache
}

it('mantiene antd y @ant-design/icons como dependencias declaradas', () => {
  const contenido: unknown = JSON.parse(
    readFileSync(fileURLToPath(new URL('../package.json', import.meta.url)), 'utf8'),
  )
  const paquete = contenido as { dependencies: Record<string, string> }

  expect(paquete.dependencies.antd).toBeDefined()
  expect(paquete.dependencies['@ant-design/icons']).toBeDefined()
  expect(paquete.dependencies['@xterm/xterm']).toBeDefined()
  expect(paquete.dependencies['@xterm/addon-fit']).toBeDefined()
})

it('cada chunk de antd en el bundle de producción está por debajo de 500 kB', async () => {
  const salida: SalidaBuild = await construir()

  const chunks = chunksDeAntd(salida)

  expect(chunks.length).toBeGreaterThan(0)
  verificarPresupuesto(chunks)
})

it('informa del nombre y tamaño en kB si un chunk de antd alcanza el umbral', () => {
  const chunkEnElLimite: ChunkSalida = {
    type: 'chunk',
    fileName: 'assets/vendor-antd-Grande.js',
    code: 'x'.repeat(UMBRAL_RAW),
  }

  expect(() => verificarPresupuesto([chunkEnElLimite])).toThrow(/vendor-antd.*kB/)
})

it('la terminal va diferida, con presupuesto y fuera de la primera carga', async () => {
  const chunks = chunksDe(await construir())
  const terminal = chunks.filter((f) => esChunkDeTerminal(nombreLogico(f.fileName)))

  expect(terminal.length).toBeGreaterThan(0)
  verificarPresupuesto(terminal, UMBRAL_TERMINAL_RAW)

  // Lo alcanzado estáticamente desde la entrada es la primera carga:
  // el chunk de terminal no puede estar ahí, y sí debe colgar de una
  // importación dinámica.
  const porNombre = new Map(chunks.map((f) => [f.fileName, f]))
  const alcanzados = new Set<string>()
  const cola = chunks.filter((f) => f.isEntry === true).map((f) => f.fileName)
  while (cola.length > 0) {
    const nombre = cola.pop() as string
    if (alcanzados.has(nombre)) continue
    alcanzados.add(nombre)
    for (const importado of porNombre.get(nombre)?.imports ?? []) {
      cola.push(importado)
    }
  }
  for (const chunk of terminal) {
    expect(alcanzados.has(chunk.fileName), `${chunk.fileName} en la primera carga`).toBe(false)
  }
  // Y sí cuelga de una importación dinámica: alcanzable estáticamente
  // desde algún chunk importado en diferido, no desde la entrada.
  const alcanzadosEnDiferido = new Set<string>()
  const colaDiferida = chunks.flatMap((f) => f.dynamicImports ?? [])
  while (colaDiferida.length > 0) {
    const nombre = colaDiferida.pop() as string
    if (alcanzadosEnDiferido.has(nombre)) continue
    alcanzadosEnDiferido.add(nombre)
    for (const importado of porNombre.get(nombre)?.imports ?? []) {
      colaDiferida.push(importado)
    }
  }
  expect(
    terminal.some((chunk) => alcanzadosEnDiferido.has(chunk.fileName)),
    'el chunk de terminal cuelga de una importación dinámica',
  ).toBe(true)
})

it('informa del nombre y tamaño si el chunk de terminal alcanza el umbral', () => {
  const chunkEnElLimite: ChunkSalida = {
    type: 'chunk',
    fileName: 'assets/vendor-terminal-Grande.js',
    code: 'x'.repeat(UMBRAL_TERMINAL_RAW),
  }

  expect(() => verificarPresupuesto([chunkEnElLimite], UMBRAL_TERMINAL_RAW)).toThrow(
    /vendor-terminal.*kB/,
  )
})

it('cada idioma va diferido, con presupuesto y fuera de la primera carga', async () => {
  const chunks = chunksDe(await construir())
  const locales = chunks.filter((f) => esChunkDeLocale(nombreLogico(f.fileName)))

  // Un chunk por idioma, ni uno solo con los dos diccionarios.
  expect(locales.some((f) => nombreLogico(f.fileName).startsWith('locale-es'))).toBe(true)
  expect(locales.some((f) => nombreLogico(f.fileName).startsWith('locale-en'))).toBe(true)
  verificarPresupuesto(locales, UMBRAL_LOCALE_RAW)

  const porNombre = new Map(chunks.map((f) => [f.fileName, f]))
  const alcanzados = new Set<string>()
  const cola = chunks.filter((f) => f.isEntry === true).map((f) => f.fileName)
  while (cola.length > 0) {
    const nombre = cola.pop() as string
    if (alcanzados.has(nombre)) continue
    alcanzados.add(nombre)
    for (const importado of porNombre.get(nombre)?.imports ?? []) {
      cola.push(importado)
    }
  }
  for (const chunk of locales) {
    expect(alcanzados.has(chunk.fileName), `${chunk.fileName} en la primera carga`).toBe(false)
  }
  const alcanzadosEnDiferido = new Set<string>()
  const colaDiferida = chunks.flatMap((f) => f.dynamicImports ?? [])
  while (colaDiferida.length > 0) {
    const nombre = colaDiferida.pop() as string
    if (alcanzadosEnDiferido.has(nombre)) continue
    alcanzadosEnDiferido.add(nombre)
    for (const importado of porNombre.get(nombre)?.imports ?? []) {
      colaDiferida.push(importado)
    }
  }
  for (const chunk of locales) {
    expect(
      alcanzadosEnDiferido.has(chunk.fileName),
      `${chunk.fileName} cuelga de una importación dinámica`,
    ).toBe(true)
  }
})

it('informa del nombre y tamaño si un chunk de idioma alcanza el umbral', () => {
  const chunkEnElLimite: ChunkSalida = {
    type: 'chunk',
    fileName: 'assets/locale-es-Grande.js',
    code: 'x'.repeat(UMBRAL_LOCALE_RAW),
  }

  expect(() => verificarPresupuesto([chunkEnElLimite], UMBRAL_LOCALE_RAW)).toThrow(
    /locale-es.*kB/,
  )
})
