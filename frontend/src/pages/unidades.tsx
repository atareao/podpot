import { useEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { Alert, App, Button, Typography } from 'antd'
import { useQueryClient } from '@tanstack/react-query'
import { PanelDelModelo } from '../components/PanelDelModelo/PanelDelModelo'
import { descripcionDeEtiqueta } from '../components/PanelDelModelo/DialogoEtiqueta'
import { descripcionDeBorrado } from '../components/PanelDelModelo/DialogoBorrado'
import type { ResultadoBorrado, ResultadoEtiqueta } from '../types/editor'
import { MetricasDelPanel } from '../components/MetricasDelPanel/MetricasDelPanel'
import { ModalDeRegistros } from '../components/ModalDeRegistros/ModalDeRegistros'
import { ModalDeDetalles } from '../components/ModalDeDetalles/ModalDeDetalles'
import { UltimasAcciones } from '../components/UltimasAcciones/UltimasAcciones'
import { ZonaDeDespliegue } from '../components/ZonaDeDespliegue/ZonaDeDespliegue'
import { identidadDe } from '../identidad'
import { useDetalleDeQuadlet } from '../hooks/useQuadlets'
import { useAccionDelModelo, useModelo } from '../hooks/useModelo'
import { claves } from '../hooks/claves'
import { unidadDeServicio } from '../lib/unidadDelModelo'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import { useConsumoEnVivo } from '../hooks/useConsumoEnVivo'
import { cancelarTrabajo } from '../api/modelo'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { useIdioma } from '../i18n/Idioma'
import type { Clave } from '../i18n/tipos'
import type { AccionDeUnidad, QuadletUnit } from '../types/api'
import type {
  ResultadoDeAccionDelModelo,
  ResultadoDePolitica,
  TarjetaDelModelo,
  TrabajoDeAccion,
} from '../types/modelo'
import { esTrabajo, trabajoTerminado } from '../types/modelo'

/** Duración de las notificaciones de éxito y error. */
const DURACION_DE_AVISO_S = 3

type TipoDeAviso = 'success' | 'error'

/**
 * Pantalla principal: tarjetas, recursos y externos del modelo de tres
 * verdades y sus acciones individuales. Crear vive en su propia página
 * (`/crear`, con atajos desde cada tarjeta y desde recursos) y editar
 * en la ruta diferida del editor (`/editar/<archivo>`): aquí ya no hay
 * formulario.
 *
 * Una acción nace como trabajo: el aviso de desenlace espera a
 * que el trabajo termine por el canal, con el resultado por
 * elemento, y el estado lo manda systemd por el canal del
 * modelo. Mientras un elemento corre, los botones de esa unidad
 * se deshabilitan; accionar otra vez la tarjeta encola un
 * segundo trabajo dicho como en cola, cancelable.
 *
 * La vuelta de la creación llega con `?creada=<fichero>`: se avisa y la
 * búsqueda del panel arranca precargada con ese fichero, para enseñar
 * lo creado desde el modelo refrescado sin inventar estado.
 *
 * El borrado es por capas con confirmación exacta en el diálogo
 * del panel: plan del servidor con archivos, unidades a parar,
 * conservados y objeto real con su casilla sin marcar. Borrar y
 * reiniciar la unidad propia son delicados: un `reauth_required`
 * salta a reautenticarse con retorno local y al volver nada se
 * reejecuta solo: se confirma de nuevo.
 *
 * Aplicar un cambio pendiente reinicia solo los servicios afectados
 * que ya corrían, uno a uno, con el resultado dicho sin resumir de
 * más. Un servicio parado no se levanta por aplicar.
 */
export default function Unidades() {
  const { t, mensajeError } = useIdioma()
  const { notification } = App.useApp()
  const navegar = useNavigate()
  const queryClient = useQueryClient()
  /**
   * Avisos breves del desenlace de cada operación. `notification` (no
   * `message`) deja el texto en un recuadro legible también en móvil.
   */
  const avisar = (tipo: TipoDeAviso, texto: string): void => {
    notification[tipo]({ message: texto, duration: DURACION_DE_AVISO_S })
  }
  const modelo = useModelo()
  const serviciosComoUnidades = useMemo(
    () => (modelo.data?.services ?? []).map(unidadDeServicio),
    [modelo.data],
  )
  // Canal de trabajos: instantánea al conectar y trabajo entero
  // en cada cambio. Alimenta el progreso por unidad y por
  // tarjeta y resuelve las esperas de desenlace de esta sesión.
  const trabajosEnVivo = useTrabajosEnVivo()
  // Canal de consumo: suscribirse al montar despierta el
  // colector del servidor y salir de la pantalla lo suelta,
  // para que duerma tras su gracia sin nadie mirando.
  const consumoEnVivo = useConsumoEnVivo()
  const trabajosRef = useRef<TrabajoDeAccion[]>([])
  useEffect(() => {
    trabajosRef.current = trabajosEnVivo.trabajos
  }, [trabajosEnVivo.trabajos])
  const esperasRef = useRef(
    new Map<string, (trabajo: TrabajoDeAccion) => void>(),
  )
  useEffect(() => {
    for (const trabajo of trabajosEnVivo.trabajos) {
      if (!trabajoTerminado(trabajo)) continue
      const resolver = esperasRef.current.get(trabajo.id)
      if (resolver !== undefined) {
        esperasRef.current.delete(trabajo.id)
        resolver(trabajo)
      }
    }
  }, [trabajosEnVivo.trabajos])

  /** Espera el desenlace de un trabajo por el canal, sin sondeo. */
  const esperarTrabajo = (trabajo: TrabajoDeAccion): Promise<TrabajoDeAccion> => {
    const actual =
      trabajosRef.current.find((candidato) => candidato.id === trabajo.id) ??
      trabajo
    if (trabajoTerminado(actual)) return Promise.resolve(actual)
    return new Promise((resolve) => {
      esperasRef.current.set(trabajo.id, resolve)
      const ya = trabajosRef.current.find(
        (candidato) => candidato.id === trabajo.id,
      )
      if (ya !== undefined && trabajoTerminado(ya)) {
        esperasRef.current.delete(trabajo.id)
        resolve(ya)
      }
    })
  }
  const accion = useAccionDelModelo()
  // Fichero recién creado en el editor: precarga la búsqueda del panel una
  // sola vez, al montar. La URL se limpia en el efecto de vuelta y la
  // búsqueda queda en manos del usuario.
  const [busquedaInicial] = useState(
    () => new URLSearchParams(window.location.search).get('creada') ?? '',
  )
  // Tarjeta cuyos logs se están viendo en el visor, si hay alguno
  // abierto, y el servicio con el que arranca el filtro si se abrió
  // desde él. Un solo visor y un solo canal por tarjeta.
  const [enRegistros, setEnRegistros] = useState<{
    tarjeta: TarjetaDelModelo
    servicioInicial: string | null
  } | null>(null)
  // Unidad que se inspecciona: su definición se lee con el endpoint tipado
  // de solo lectura.
  const [enInspeccion, setEnInspeccion] = useState<QuadletUnit | null>(null)
  const inspeccion = useDetalleDeQuadlet(enInspeccion?.file_name ?? null)

  // El aviso de vuelta y la limpieza de la URL corren una vez al cargar
  // el listado y la URL limpia impide repetirlos en refrescos.
  useEffect(() => {
    if (modelo.data === undefined) return
    const parametros = new URLSearchParams(window.location.search)
    const creada = parametros.get('creada')
    if (creada === null && parametros.get('reautenticado') === null) return
    window.history.replaceState(null, '', window.location.pathname)
    if (creada !== null) {
      avisar('success', t('home.created', { file: creada }))
      return
    }
    avisar('success', t('home.reauthDone'))
    // `avisar` se recrea en cada render; el efecto solo debe correr al
    // cargar el listado, y la URL limpia impide repetirlo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modelo.data])

  /**
   * Unidad con alguna operación en vuelo, si la hay. Se deriva —nunca se
   * duplica en un `useState` que podría desincronizarse— por orden de
   * gravedad: una acción de control. Los botones de esa fila se deshabilitan para no encadenar
   * sobre ella una operación destructiva.
   */
  const enCurso: string | null = (() => {
    if (accion.isPending) return accion.variables?.id ?? null
    return null
  })()

  const progresoPorUnidad = trabajosEnVivo.porUnidad

  /**
   * Enseña el resultado por elemento sin resumir de más: un parcial o
   * un bloqueo se dice tal cual, con el motivo de cada elemento. Si
   * el bloqueo es reautenticación, a reautenticarse y a confirmar de
   * nuevo al volver, sin reejecutar nada solo.
   */
  /** Las últimas acciones se refrescan al terminar lo de la sesión. */
  const invalidarAcciones = () => {
    void queryClient.invalidateQueries({ queryKey: claves.acciones })
  }

  const ensenarResultado = (
    resultado: ResultadoDeAccionDelModelo | TrabajoDeAccion,
    nombre: string,
    tipo: AccionDeUnidad | 'down' | 'build' | 'update',
  ) => {
    const elementos = esTrabajo(resultado) ? resultado.elements : resultado.results
    if (elementos.some((elemento) => elemento.code === 'reauth_required')) {
      irAReautenticar('/?reautenticado=1')
      return
    }
    invalidarAcciones()
    if (resultado.outcome === 'ok') {
      avisar('success', t('home.actionOk', { name: nombre, verb: t(`home.verb.${tipo}` as Clave) }))
      return
    }
    const detalle = elementos
      .map((elemento) =>
        elemento.status === 'ok'
          ? t('home.elementOk', { id: elemento.id })
          : `${elemento.id}: ${elemento.message ?? elemento.status}`,
      )
      .join('; ')
    avisar(
      'error',
      resultado.outcome === 'partial'
        ? t('home.actionPartial', { name: nombre, detail: detalle })
        : resultado.outcome === 'cancelled'
          ? t('home.actionCancelled', { name: nombre, detail: detalle })
          : t('home.actionNotActed', { name: nombre, detail: detalle }),
    )
  }

  const alAccionar = async (unidad: QuadletUnit, tipo: AccionDeUnidad) => {
    try {
      const respuesta = await accion.mutateAsync({
        tipo: 'entidad',
        id: unidad.file_name,
        accion: tipo,
      })
      const resultado = esTrabajo(respuesta)
        ? await esperarTrabajo(respuesta)
        : respuesta
      ensenarResultado(resultado, identidadDe(unidad), tipo)
    } catch (error) {
      if (esErrorDeReautenticacion(error)) {
        irAReautenticar('/?reautenticado=1')
        return
      }
      avisar('error', mensajeError(error))
    }
  }

  const alAccionarTarjeta = async (tarjeta: TarjetaDelModelo, tipo: AccionDeUnidad) => {
    try {
      const respuesta = await accion.mutateAsync({
        tipo: 'tarjeta',
        id: tarjeta.id,
        accion: tipo,
      })
      const resultado = esTrabajo(respuesta)
        ? await esperarTrabajo(respuesta)
        : respuesta
      ensenarResultado(resultado, t('home.cardName', { name: tarjeta.name }), tipo)
    } catch (error) {
      if (esErrorDeReautenticacion(error)) {
        irAReautenticar('/?reautenticado=1')
        return
      }
      avisar('error', mensajeError(error))
    }
  }

  /** Editar abre el editor diferido con el archivo como identidad. */
  const alEditar = (unidad: QuadletUnit) => {
    navegar(`/editar/${encodeURIComponent(unidad.file_name)}`)
  }

  /**
   * Aplicar un cambio pendiente: reiniciar uno a uno solo los
   * servicios afectados que ya corrían, con resultado por servicio.
   */
  const alAplicarPendiente = async (servicios: string[], contexto: string) => {
    const desenlaces: string[] = []
    for (const servicio of servicios) {
      try {
        const respuesta = await accion.mutateAsync({
          tipo: 'entidad',
          id: servicio,
          accion: 'restart',
        })
        const resultado = esTrabajo(respuesta)
          ? await esperarTrabajo(respuesta)
          : respuesta
        const elementos = esTrabajo(resultado)
          ? resultado.elements
          : resultado.results
        if (elementos.some((elemento) => elemento.code === 'reauth_required')) {
          irAReautenticar('/?reautenticado=1')
          return
        }
        desenlaces.push(
          resultado.outcome === 'ok'
            ? t('home.elementOk', { id: servicio })
            : `${servicio}: ${elementos[0]?.message ?? resultado.outcome}`,
        )
      } catch (error) {
        if (esErrorDeReautenticacion(error)) {
          irAReautenticar('/?reautenticado=1')
          return
        }
        desenlaces.push(`${servicio}: ${mensajeError(error)}`)
      }
    }
    const todoBien = desenlaces.every(
      (desenlace, indice) =>
        desenlace === t('home.elementOk', { id: servicios[indice] ?? '' }),
    )
    avisar(
      todoBien ? 'success' : 'error',
      todoBien
        ? t('home.pendingApplied', { context: contexto, detail: desenlaces.join('; ') })
        : t('home.pendingPartial', { context: contexto, detail: desenlaces.join('; ') }),
    )
  }

  /**
   * Mover o renombrar ejecutado: aviso con el desenlace exacto y
   * modelo refrescado, porque la agrupación nueva sale del archivo.
   * No se reinició nada; la marca pendiente lo dice en el panel.
   */
  const alTerminarEtiqueta = (resultado: ResultadoEtiqueta) => {
    invalidarAcciones()
    avisar('success', descripcionDeEtiqueta(t, resultado))
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
  }

  /**
   * Abre el visor de logs de la tarjeta del servicio, filtrado a él.
   * La tarjeta y el servicio salen del modelo; sin modelo no hay
   * visor que abrir.
   */
  const alVerRegistros = (unidad: QuadletUnit) => {
    const servicio = modelo.data?.services.find(
      (candidato) => candidato.id === unidad.file_name,
    )
    const tarjeta = modelo.data?.cards.find(
      (candidata) => candidata.id === servicio?.card_id,
    )
    if (servicio === undefined || tarjeta === undefined) return
    setEnRegistros({ tarjeta, servicioInicial: servicio.id })
  }

  /** Abre el visor de logs de la tarjeta entera, sin filtro. */
  const alVerRegistrosTarjeta = (tarjeta: TarjetaDelModelo) => {
    setEnRegistros({ tarjeta, servicioInicial: null })
  }

  /**
   * Borrado por capas ejecutado: aviso con el desenlace por capas
   * —parcial dicho parcial— y modelo refrescado.
   */
  const alTerminarBorrado = (resultado: ResultadoBorrado) => {
    invalidarAcciones()
    avisar(
      resultado.outcome === 'ok' ? 'success' : 'error',
      descripcionDeBorrado(t, resultado),
    )
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
  }

  /**
   * Down aceptado como trabajo: se espera su desenlace por el
   * canal y se enseña por elemento, parcial dicho parcial.
   */
  const alTerminarDown = async (trabajo: TrabajoDeAccion, nombre: string) => {
    const resultado = await esperarTrabajo(trabajo)
    ensenarResultado(resultado, t('home.cardName', { name: nombre }), 'down')
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
  }

  /**
   * Build aceptado como trabajo: se espera su desenlace por el
   * canal y se enseña por elemento, parcial dicho parcial.
   * Construir no reinició ningún contenedor.
   */
  const alTerminarBuild = async (trabajo: TrabajoDeAccion, nombre: string) => {
    const resultado = await esperarTrabajo(trabajo)
    ensenarResultado(resultado, nombre, 'build')
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
  }

  /**
   * Update aceptado como trabajo: se espera su desenlace por el
   * canal y se enseña por elemento, parcial dicho parcial. Solo
   * se reinició lo que corría y cambió de digest.
   */
  const alTerminarUpdate = async (trabajo: TrabajoDeAccion, nombre: string) => {
    const resultado = await esperarTrabajo(trabajo)
    ensenarResultado(resultado, nombre, 'update')
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
  }

  /**
   * Cambio de política ejecutado: aviso por elemento y
   * modelo refrescado. Nada se reinició: la marca
   * pendiente vive hasta recrear cada contenedor.
   */
  const alTerminarPolitica = (resultado: ResultadoDePolitica, nombre: string) => {
    const cambiados = resultado.files.filter((a) => a.status === 'changed').length
    const fallidos = resultado.files.filter((a) => a.status === 'failed')
    invalidarAcciones()
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
    if (fallidos.length > 0) {
      avisar(
        'error',
        t('home.policyFailed', {
          name: nombre,
          changed: cambiados,
          count: fallidos.length,
          files: fallidos.map((a) => a.file_name).join(', '),
        }),
      )
    } else if (resultado.unchanged) {
      avisar('success', t('home.policyUnchanged', { name: nombre }))
    } else {
      avisar(
        'success',
        t('home.policyApplied', { name: nombre, count: cambiados }),
      )
    }
  }

  /** Cancela un trabajo en cola; lo empezado no se ofrece. */
  const alCancelarTrabajo = async (id: string) => {
    try {
      await cancelarTrabajo(id)
      invalidarAcciones()
      avisar('success', t('home.jobCancelled'))
    } catch (error) {
      avisar('error', mensajeError(error))
    }
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-de-la-pantalla">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-de-la-pantalla" level={1} style={{ marginTop: 0 }}>
          {t('shell.quadletsTitle')}
        </Typography.Title>
        <Link to="/crear" className="podpot-enlace-boton">
          {t('shell.createQuadlet')}
        </Link>
        <Link to="/limpieza" className="podpot-enlace-boton">
          {t('shell.protectedCleanup')}
        </Link>
        <Link to="/actualizaciones" className="podpot-enlace-boton">
          {t('shell.updates')}
        </Link>
        <Link to="/ajustes" className="podpot-enlace-boton">
          {t('shell.settings')}
        </Link>
      </div>

      <div className="podpot-resumen">
        <MetricasDelPanel unidades={serviciosComoUnidades} />
      </div>

      {modelo.error !== null && (
        <Alert
          type="error"
          showIcon
          message={t('shell.loadQuadletsError')}
          description={mensajeError(modelo.error)}
          action={
            <Button size="small" onClick={() => void modelo.refetch()}>
              {t('shell.retry')}
            </Button>
          }
          style={{ marginBottom: 16 }}
        />
      )}

      <PanelDelModelo
        busquedaInicial={busquedaInicial}
        modelo={modelo.data}
        cargando={modelo.isPending}
        enCurso={enCurso}
        progresoPorUnidad={progresoPorUnidad}
        trabajos={trabajosEnVivo.trabajos}
        consumo={consumoEnVivo}
        onCancelarTrabajo={(id) => void alCancelarTrabajo(id)}
        onAccion={(unidad, tipo) => void alAccionar(unidad, tipo)}
        onAccionTarjeta={(tarjeta, tipo) => void alAccionarTarjeta(tarjeta, tipo)}
        onEditar={alEditar}
        onAplicarPendiente={(servicios, contexto) =>
          void alAplicarPendiente(servicios, contexto)
        }
        onRestaurarCopia={() =>
          void queryClient.invalidateQueries({ queryKey: claves.modelo })
        }
        onEtiquetaTerminada={alTerminarEtiqueta}
        onReautenticar={() => irAReautenticar('/?reautenticado=1')}
        onTerminalCerrada={invalidarAcciones}
        onVerRegistros={alVerRegistros}
        onVerRegistrosTarjeta={alVerRegistrosTarjeta}
        onBorradoTerminado={alTerminarBorrado}
        onDownTerminado={(trabajo, nombre) => void alTerminarDown(trabajo, nombre)}
        onBuildTerminado={(trabajo, nombre) => void alTerminarBuild(trabajo, nombre)}
        onUpdateTerminado={(trabajo, nombre) => void alTerminarUpdate(trabajo, nombre)}
        onPoliticaTerminada={alTerminarPolitica}
        onInspeccionar={setEnInspeccion}
      />

      <UltimasAcciones />

      <ZonaDeDespliegue />

      {enRegistros !== null && (
        <ModalDeRegistros
          abierto
          tarjeta={enRegistros.tarjeta}
          servicios={(modelo.data?.services ?? []).filter(
            (servicio) => servicio.card_id === enRegistros.tarjeta.id,
          )}
          servicioInicial={enRegistros.servicioInicial}
          onCerrar={() => setEnRegistros(null)}
        />
      )}

      {enInspeccion !== null && (
        <ModalDeDetalles
          abierto
          unidad={enInspeccion}
          detalle={inspeccion.data ?? null}
          error={inspeccion.error !== null ? mensajeError(inspeccion.error) : null}
          onCerrar={() => setEnInspeccion(null)}
        />
      )}

    </section>
  )
}
