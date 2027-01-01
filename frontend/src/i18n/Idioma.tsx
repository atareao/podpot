import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
} from 'react'
import type { ReactNode } from 'react'
import { Spin } from 'antd'
import type { Locale } from 'antd/es/locale'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { guardarIdioma, obtenerAjustes } from '../api/ajustes'
import { ErrorDeApi, ErrorDeProtocolo } from '../api/envelope'
import { ErrorDeRed } from '../api/client'
import { claves } from '../hooks/claves'
import { useSesion } from '../hooks/useSesion'
import type {
  Clave,
  DiccionarioCompleto,
  Idioma,
  PreferenciaIdioma,
} from './tipos'
import { crearTraductor, idiomaEfectivo, localeDe, tieneClave } from './traduccion'
import type { Parametros } from './traduccion'

/** Lo que el shell bilingüe consume del proveedor de idioma. */
export interface ContextoIdioma {
  /** Idioma efectivo enseñado ahora mismo. */
  idioma: Idioma
  /** Preferencia guardada: automática o expresa. */
  preferencia: PreferenciaIdioma
  /** Traduce una clave conocida con parámetros nombrados. */
  t: (clave: Clave, parametros?: Parametros) => string
  /** Mensaje de error traducido por código, con respaldo del servidor. */
  mensajeError: (error: unknown) => string
  /** Fecha y hora por idioma, sin cambiar el dato. */
  formatoFechaHora: (timestampMs: number) => string
  /** Número por idioma, sin cambiar el dato. */
  formatoNumero: (valor: number) => string
  /** Locale de Ant Design del idioma cargado. */
  localeAntd: Locale | undefined
  /** Cambia la preferencia y la guarda al instante. */
  cambiarPreferencia: (preferencia: PreferenciaIdioma) => void
  /** Si el selector puede guardar: sesión y Ajustes escribible. */
  puedeCambiar: boolean
  /** Guardado de idioma en vuelo. */
  guardandoIdioma: boolean
  /** Último fallo al guardar el idioma, si lo hubo. */
  errorIdioma: unknown
}

const Contexto = createContext<ContextoIdioma | null>(null)

/** Consume el idioma vigente; fuera del proveedor es un error de montaje. */
export function useIdioma(): ContextoIdioma {
  const contexto = useContext(Contexto)
  if (contexto === null) {
    throw new Error('useIdioma fuera de ProveedorDeIdioma')
  }
  return contexto
}

interface Cargado {
  idioma: Idioma
  diccionario: DiccionarioCompleto
  localeAntd?: Locale
}

async function cargar(idioma: Idioma): Promise<Cargado> {
  if (idioma === 'es') {
    const [diccionario, locale] = await Promise.all([
      import('./es'),
      import('antd/locale/es_ES'),
    ])
    return { idioma, diccionario: diccionario.diccionario, localeAntd: locale.default }
  }
  const [diccionario, locale] = await Promise.all([
    import('./en'),
    import('antd/locale/en_US'),
  ])
  return { idioma, diccionario: diccionario.diccionario, localeAntd: locale.default }
}

function preferenciaValida(valor: string | undefined): PreferenciaIdioma {
  return valor === 'es' || valor === 'en' || valor === 'auto' ? valor : 'auto'
}

export interface ProveedorDeIdiomaProps {
  children: ReactNode
  /**
   * Diccionario ya cargado y sin servidor: para pruebas
   * de componentes en un idioma declarado. En producción
   * no se pasa y manda Ajustes con carga diferida.
   */
  fijo?: { idioma: Idioma; diccionario: DiccionarioCompleto }
}

/**
 * Proveedor de idioma: preferencia guardada en Ajustes,
 * diccionario diferido por idioma y locale de Ant Design.
 *
 * Sin sesión o sin Ajustes alcanzable manda el navegador
 * y el selector se enseña desactivado con el motivo: la
 * preferencia vive en HOME y no hay cookie que divergir.
 * Al cambiar, el diccionario anterior sigue en pantalla
 * hasta que el nuevo llega; en el nacimiento, una carga
 * breve con la marca, sin claves crudas.
 */
export function ProveedorDeIdioma({ children, fijo }: ProveedorDeIdiomaProps) {
  if (fijo !== undefined) {
    return <ProveedorFijo fijo={fijo}>{children}</ProveedorFijo>
  }
  return <ProveedorConServidor>{children}</ProveedorConServidor>
}

function ProveedorFijo({
  children,
  fijo,
}: {
  children: ReactNode
  fijo: { idioma: Idioma; diccionario: DiccionarioCompleto }
}) {
  const valor = useMemo<ContextoIdioma>(() => {
    const t = crearTraductor(fijo.diccionario, fijo.idioma)
    const locale = localeDe(fijo.idioma)
    return {
      idioma: fijo.idioma,
      preferencia: fijo.idioma,
      t,
      mensajeError: (error: unknown) => mensajeConDiccionario(fijo.diccionario, t, error),
      formatoFechaHora: (timestampMs: number) =>
        new Date(timestampMs).toLocaleString(locale, { hour12: false }),
      formatoNumero: (numero: number) => numero.toLocaleString(locale),
      localeAntd: undefined,
      cambiarPreferencia: () => undefined,
      puedeCambiar: false,
      guardandoIdioma: false,
      errorIdioma: null,
    }
  }, [fijo])
  return <Contexto.Provider value={valor}>{children}</Contexto.Provider>
}

function mensajeConDiccionario(
  diccionario: DiccionarioCompleto,
  t: (clave: Clave, parametros?: Parametros) => string,
  error: unknown,
): string {
  if (error instanceof ErrorDeApi) {
    const clave = `errors.code.${error.code}`
    return tieneClave(diccionario, clave) ? t(clave) : error.message
  }
  if (error instanceof ErrorDeProtocolo) return t('errors.protocol')
  if (error instanceof ErrorDeRed) return t('errors.network')
  if (error instanceof Error) return error.message
  return t('errors.unexpected')
}

function ProveedorConServidor({ children }: { children: ReactNode }) {
  const { modo, sesion } = useSesion()
  const queryClient = useQueryClient()
  const puedeLeerAjustes = modo === 'disabled' || sesion !== null
  const consulta = useQuery({
    queryKey: claves.ajustes,
    queryFn: ({ signal }) => obtenerAjustes(signal),
    enabled: puedeLeerAjustes,
    refetchOnWindowFocus: false,
  })
  const [optimista, setOptimista] = useState<PreferenciaIdioma | null>(null)
  const [errorIdioma, setErrorIdioma] = useState<unknown>(null)
  const [cargado, setCargado] = useState<Cargado | null>(null)

  const preferencia: PreferenciaIdioma =
    optimista ?? preferenciaValida(consulta.data?.language)
  const idioma = idiomaEfectivo(
    preferencia,
    typeof navigator === 'undefined' ? 'es' : navigator.language,
  )

  useEffect(() => {
    document.documentElement.lang = idioma
  }, [idioma])

  useEffect(() => {
    if (cargado?.idioma === idioma) return
    let vigente = true
    void cargar(idioma).then((nuevo) => {
      if (vigente) setCargado(nuevo)
    })
    return () => {
      vigente = false
    }
  }, [cargado?.idioma, idioma])

  const guardar = useMutation({
    mutationFn: (nueva: PreferenciaIdioma) => guardarIdioma(nueva),
    onSuccess: (vista) => {
      queryClient.setQueryData(claves.ajustes, vista)
      setOptimista(null)
      setErrorIdioma(null)
    },
    onError: (error) => {
      setOptimista(null)
      setErrorIdioma(error)
    },
  })

  const puedeCambiar =
    consulta.data !== undefined &&
    consulta.data.read_only === null

  const cambiarPreferencia = useCallback(
    (nueva: PreferenciaIdioma) => {
      if (!puedeCambiar || guardar.isPending) return
      setErrorIdioma(null)
      setOptimista(nueva)
      guardar.mutate(nueva)
    },
    [puedeCambiar, guardar],
  )

  const valor = useMemo<ContextoIdioma | null>(() => {
    if (cargado === null) return null
    const t = crearTraductor(cargado.diccionario, cargado.idioma)
    const locale = localeDe(idioma)
    return {
      idioma,
      preferencia,
      t,
      mensajeError: (error: unknown) => mensajeConDiccionario(cargado.diccionario, t, error),
      formatoFechaHora: (timestampMs: number) =>
        new Date(timestampMs).toLocaleString(locale, { hour12: false }),
      formatoNumero: (numero: number) => numero.toLocaleString(locale),
      localeAntd: cargado.localeAntd,
      cambiarPreferencia,
      puedeCambiar,
      guardandoIdioma: guardar.isPending,
      errorIdioma,
    }
  }, [
    cargado,
    idioma,
    preferencia,
    cambiarPreferencia,
    puedeCambiar,
    guardar.isPending,
    errorIdioma,
  ])

  // Con Ajustes en el aire no se enseña el idioma del
  // navegador por si acaso: el guardado manda y un
  // parpadeo de idioma sería peor que la carga breve.
  if (valor === null || (puedeLeerAjustes && consulta.isPending)) {
    return (
      <div style={{ display: 'flex', alignItems: 'center', gap: 8, padding: 24 }}>
        <Spin size="small" />
        <span role="status">podpot</span>
      </div>
    )
  }

  return <Contexto.Provider value={valor}>{children}</Contexto.Provider>
}
