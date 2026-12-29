import { useEffect, useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import { Alert, App, Button, Card, Space, Spin, Typography } from 'antd'
import { PanelDelModelo } from '../components/PanelDelModelo/PanelDelModelo'
import { MetricasDelPanel } from '../components/MetricasDelPanel/MetricasDelPanel'
import { ModalDeRegistros } from '../components/ModalDeRegistros/ModalDeRegistros'
import { ModalDeDetalles } from '../components/ModalDeDetalles/ModalDeDetalles'
import { identidadDe } from '../identidad'
import { FormularioDeCreacion } from '../components/FormularioDeCreacion/FormularioDeCreacion'
import type { ValoresDeFormulario } from '../components/FormularioDeCreacion/FormularioDeCreacion'
import {
  useBorrarQuadlet,
  useDetalleDeQuadlet,
  useEditarQuadlet,
  useVerificarQuadlet,
} from '../hooks/useQuadlets'
import { useAccionDelModelo, useModelo } from '../hooks/useModelo'
import { unidadDeServicio, unidadesDelModelo } from '../lib/unidadDelModelo'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import type { TrabajosEnCurso } from '../hooks/useTrabajosEnVivo'
import { mensajeDeError } from '../api/errores'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { borrarBorrador, guardarBorrador, leerBorrador } from '../lib/borradorDeEdicion'
import { VERBOS } from '../acciones'
import type {
  AccionDeUnidad,
  PeticionDeCreacion,
  QuadletDetalle,
  QuadletUnit,
} from '../types/api'
import type {
  ResultadoDeAccionDelModelo,
  TarjetaDelModelo,
} from '../types/modelo'

/** Duración de las notificaciones de éxito y error. */
const DURACION_DE_AVISO_S = 3

/** Lista vacía estable: evita recalcular la búsqueda en cada render de carga. */
const SIN_UNIDADES: QuadletUnit[] = []

type TipoDeAviso = 'success' | 'error'

/** Valores de arranque del formulario: los que expone, tal cual se leyeron. */
function valoresDeEdicion(definicion: QuadletDetalle): Partial<ValoresDeFormulario> {
  return {
    kind: definicion.kind,
    name: definicion.name,
    image: definicion.image,
    image_tag: definicion.image_tag,
    file: definicion.file,
  }
}

/**
 * Completa el cuerpo del `PATCH` con los campos que el formulario no expone.
 *
 * El `PATCH` reescribe el struct tipado **completo** —no hay fusión campo a
 * campo—, así que editar el nombre o la imagen desde el panel borraría todo lo
 * demás que el fichero tuviera. Se devuelven sin tocar los campos leídos que la
 * UI no muestra (fuera de su alcance por ahora): lo que el formulario sí expone
 * manda, porque va después en el objeto.
 */
function completarConDefinicion(
  peticion: PeticionDeCreacion,
  definicion: QuadletDetalle,
): PeticionDeCreacion {
  return {
    container_name: definicion.container_name,
    publish_ports: definicion.publish_ports,
    volumes: definicion.volumes,
    environments: definicion.environments,
    volume_name: definicion.volume_name,
    network_name: definicion.network_name,
    subnet: definicion.subnet,
    // La etiqueta y las referencias por archivo se conservan: la etiqueta
    // la enseña el formulario ya puesta y manda en la petición; las redes
    // no se exponen y vuelven tal cual se leyeron.
    stack: definicion.stack,
    networks: definicion.networks,
    image_tag: definicion.image_tag,
    file: definicion.file,
    ...peticion,
  }
}

/**
 * Pantalla principal: tarjetas, recursos y externos del modelo de tres
 * verdades y sus acciones individuales. Crear vive en su propia página
 * (`/crear`, con atajos desde cada tarjeta y desde recursos); aquí ya no
 * hay formulario siempre visible. El formulario tipado solo aparece para
 * editar, precargado con la definición leída.
 *
 * Una acción avisa por `notification` con su desenlace y deja que la mutación
 * refresque el listado (el estado lo manda systemd). Mientras corre, los
 * botones de esa unidad se deshabilitan para no encadenar acciones.
 *
 * La vuelta de la página de creación llega con `?creada=<fichero>`: se
 * avisa y la búsqueda del panel arranca precargada con ese fichero, para
 * enseñar lo creado desde el modelo refrescado sin inventar estado.
 *
 * La edición lee primero la definición (`GET`), precarga el formulario con ese
 * tipo y esos campos y guarda con `PATCH` sobre el **nombre de fichero** que
 * publica la API (`unit.file_name`, la identidad real de la quadlet); si la
 * lectura falla se explica y **no** se abre el formulario con valores
 * inventados. El borrado exige confirmación en la propia fila y, antes de enviar
 * el `DELETE` destructivo, verifica con un `GET` que el fichero existe (el
 * listado es una foto y el fichero pudo desaparecer fuera del panel). Los
 * desenlaces avisan igual que la creación: `error.message` al fallar, refresco
 * al acertar.
 *
 * Editar, borrar y reiniciar la unidad propia son delicados: un
 * `reauth_required` salta a reautenticarse con retorno local —con el
 * borrador del formulario en `sessionStorage` si se estaba editando— y al
 * volver nada se reejecuta solo: se confirma de nuevo.
 *
 * Mientras haya **cualquier** operación sobre una unidad en vuelo —acción,
 * lectura de la definición, guardado de la edición o borrado— sus botones de
 * fila se deshabilitan, para no encadenar una operación destructiva sobre una
 * edición a medias.
 */
export default function Unidades() {
  const { notification } = App.useApp()
  /**
   * Avisos breves del desenlace de cada operación. `notification` (no
   * `message`) deja el texto en un recuadro legible también en móvil.
   */
  const avisar = (tipo: TipoDeAviso, texto: string): void => {
    notification[tipo]({ message: texto, duration: DURACION_DE_AVISO_S })
  }
  const modelo = useModelo()
  const unidades = useMemo(
    () => (modelo.data === undefined ? SIN_UNIDADES : unidadesDelModelo(modelo.data)),
    [modelo.data],
  )
  const serviciosComoUnidades = useMemo(
    () => (modelo.data?.services ?? []).map(unidadDeServicio),
    [modelo.data],
  )
  // Canal de trabajos: alimenta el indicador «en curso» por unidad. Es aditivo;
  // la acción sigue por su cauce (API + notificación) y el estado, por el canal
  // del modelo.
  const trabajosEnCurso = useTrabajosEnVivo()
  const accion = useAccionDelModelo()
  const edicion = useEditarQuadlet()
  const verificacion = useVerificarQuadlet()
  const borrado = useBorrarQuadlet()
  const [enEdicion, setEnEdicion] = useState<QuadletUnit | null>(null)
  // Fichero recién creado en `/crear`: precarga la búsqueda del panel una
  // sola vez, al montar. La URL se limpia en el efecto de vuelta y la
  // búsqueda queda en manos del usuario.
  const [busquedaInicial] = useState(
    () => new URLSearchParams(window.location.search).get('creada') ?? '',
  )
  // Borrador restaurado tras reautenticarse editando: manda sobre los
  // valores leídos al precargar el formulario de esa misma Quadlet.
  const [borrador, setBorrador] = useState<{
    file_name: string
    valores: PeticionDeCreacion
  } | null>(null)
  // El retorno de la reautenticación se procesa una sola vez, cuando el
  // listado ya cargó: los refrescos en vivo no deben reabrir la edición.
  const [retornoProcesado, setRetornoProcesado] = useState(false)
  // Unidad cuyos logs se están viendo en el visor, si hay alguno abierto. El
  // nombre de unidad es lo que alimenta el canal SSE (no el de fichero).
  const [enRegistros, setEnRegistros] = useState<QuadletUnit | null>(null)
  // Unidad con un borrado en vuelo (verificación o `DELETE`): la operación va por
  // nombre de fichero, pero la fila a deshabilitar se identifica por unidad.
  const [enBorrado, setEnBorrado] = useState<QuadletUnit | null>(null)
  // Unidad que se inspecciona sin entrar en edición: sus campos se leen con el
  // mismo endpoint, pero el formulario sigue siendo el de `enEdicion`.
  const [enInspeccion, setEnInspeccion] = useState<QuadletUnit | null>(null)
  // La definición se pide al entrar en edición; hasta que llegue, no hay
  // formulario: precargarlo a medias sería enseñar valores que no son.
  const lectura = useDetalleDeQuadlet(enEdicion?.file_name ?? null)
  const inspeccion = useDetalleDeQuadlet(enInspeccion?.file_name ?? null)

  /**
   * Vuelta de una reautenticación delicada. Con `?editar=<fichero>` se
   * reabre la edición de esa Quadlet con el borrador restaurado; con
   * `?reautenticado=1` se avisa de que hay que confirmar de nuevo. La
   * acción delicada **nunca** se reejecuta sola.
   */
  // Abrir la edición es estado derivado de la vuelta y del listado: se
  // ajusta durante el render —el patrón de React para «ajustar estado
  // cuando cambia una prop», como en `useRegistrosDeUnidad`— en vez de en
  // un efecto, que provocaría renders en cascada.
  if (!retornoProcesado && modelo.data !== undefined) {
    setRetornoProcesado(true)
    const editar = new URLSearchParams(window.location.search).get('editar')
    if (editar !== null) {
      const unidad = unidades.find((candidata) => candidata.file_name === editar)
      if (unidad !== undefined) {
        const valores = leerBorrador(editar)
        if (valores !== null) setBorrador({ file_name: editar, valores })
        setEnEdicion(unidad)
      }
    }
  }

  // El aviso y la limpieza de la URL sí son efectos: corren una vez al
  // cargar el listado y la URL limpia impide repetirlos en refrescos.
  useEffect(() => {
    if (modelo.data === undefined) return
    const parametros = new URLSearchParams(window.location.search)
    const editar = parametros.get('editar')
    const creada = parametros.get('creada')
    if (editar === null && creada === null && parametros.get('reautenticado') === null) return
    window.history.replaceState(null, '', window.location.pathname)
    if (creada !== null) {
      avisar('success', `Quadlet «${creada}» creada. No se ha arrancado nada.`)
      return
    }
    const reabreEdicion =
      editar !== null &&
      unidades.some((candidata) => candidata.file_name === editar)
    avisar(
      'success',
      reabreEdicion
        ? 'Reautenticación completada: revisa el borrador y guarda de nuevo.'
        : 'Reautenticación completada: confirma de nuevo la acción delicada.',
    )
    // `avisar` se recrea en cada render; el efecto solo debe correr al
    // cargar el listado, y la URL limpia impide repetirlo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modelo.data, unidades])

  /**
   * Unidad con alguna operación en vuelo, si la hay. Se deriva —nunca se
   * duplica en un `useState` que podría desincronizarse— por orden de gravedad:
   * una acción de control, un borrado (verificación + `DELETE`) y, por último,
   * la edición (lectura de la definición o guardado). Los botones de esa fila se
   * deshabilitan para no encadenar sobre ella una operación destructiva.
   *
   * El orden no es cosmético: una consulta deshabilitada también reporta
   * `isPending`, así que la edición solo cuenta cuando hay una edición abierta.
   */
  const enCurso: string | null = (() => {
    if (accion.isPending) return accion.variables?.id ?? null
    if (verificacion.isPending || borrado.isPending) return enBorrado?.name ?? null
    if (enEdicion !== null && (lectura.isPending || edicion.isPending)) {
      return enEdicion.name
    }
    return null
  })()

  const progresoPorUnidad: TrabajosEnCurso = trabajosEnCurso

  /**
   * Enseña el resultado por elemento sin resumir de más: un parcial o
   * un bloqueo se dice tal cual, con el motivo de cada elemento. Si
   * el bloqueo es reautenticación, a reautenticarse y a confirmar de
   * nuevo al volver, sin reejecutar nada solo.
   */
  const ensenarResultado = (
    resultado: ResultadoDeAccionDelModelo,
    nombre: string,
    tipo: AccionDeUnidad,
  ) => {
    if (resultado.results.some((elemento) => elemento.code === 'reauth_required')) {
      irAReautenticar('/?reautenticado=1')
      return
    }
    if (resultado.outcome === 'ok') {
      avisar('success', `«${nombre}» ${VERBOS[tipo]}.`)
      return
    }
    const detalle = resultado.results
      .map((elemento) =>
        elemento.status === 'ok'
          ? `${elemento.id}: bien`
          : `${elemento.id}: ${elemento.message ?? elemento.status}`,
      )
      .join('; ')
    avisar(
      'error',
      resultado.outcome === 'partial'
        ? `«${nombre}» quedó a medias: ${detalle}.`
        : `«${nombre}» no se accionó: ${detalle}.`,
    )
  }

  const alAccionar = async (unidad: QuadletUnit, tipo: AccionDeUnidad) => {
    try {
      const resultado = await accion.mutateAsync({
        tipo: 'entidad',
        id: unidad.file_name,
        accion: tipo,
      })
      ensenarResultado(resultado, identidadDe(unidad), tipo)
    } catch (error) {
      if (esErrorDeReautenticacion(error)) {
        irAReautenticar('/?reautenticado=1')
        return
      }
      avisar('error', mensajeDeError(error))
    }
  }

  const alAccionarTarjeta = async (tarjeta: TarjetaDelModelo, tipo: AccionDeUnidad) => {
    try {
      const resultado = await accion.mutateAsync({
        tipo: 'tarjeta',
        id: tarjeta.id,
        accion: tipo,
      })
      ensenarResultado(resultado, `Tarjeta ${tarjeta.name}`, tipo)
    } catch (error) {
      if (esErrorDeReautenticacion(error)) {
        irAReautenticar('/?reautenticado=1')
        return
      }
      avisar('error', mensajeDeError(error))
    }
  }

  /** Entra en edición: el fichero a leer es la identidad publicada por la API. */
  const alEditar = (unidad: QuadletUnit) => {
    setEnEdicion(unidad)
  }

  /** Abre el visor de logs de una unidad (nombre de unidad, no de fichero). */
  const alVerRegistros = (unidad: QuadletUnit) => {
    setEnRegistros(unidad)
  }

  const alGuardarEdicion = async (peticion: PeticionDeCreacion): Promise<boolean> => {
    if (enEdicion === null || lectura.data === undefined) return false
    try {
      await edicion.mutateAsync({
        nombre: enEdicion.file_name,
        datos: completarConDefinicion(peticion, lectura.data),
      })
      avisar('success', `Quadlet «${identidadDe(enEdicion)}» editada.`)
      borrarBorrador()
      setBorrador(null)
      setEnEdicion(null)
      return true
    } catch (error) {
      // Sin ventana reciente: el borrador se guarda solo para este salto
      // y se restaura al volver a esta misma Quadlet. Guardar no se
      // reejecuta solo: se revisa y se guarda de nuevo.
      if (esErrorDeReautenticacion(error)) {
        guardarBorrador(enEdicion.file_name, peticion)
        irAReautenticar(`/?editar=${encodeURIComponent(enEdicion.file_name)}`)
        return false
      }
      // Sin salir de la edición: lo escrito se conserva para corregirlo.
      avisar('error', mensajeDeError(error))
      return false
    }
  }

  const alBorrar = async (unidad: QuadletUnit) => {
    setEnBorrado(unidad)
    try {
      // Antes de un borrado destructivo se confirma que el fichero existe: el
      // listado es una foto y el fichero pudo desaparecer o cambiar fuera del
      // panel. Un `404` aquí aborta el `DELETE`.
      await verificacion.mutateAsync(unidad.file_name)
    } catch (error) {
      avisar('error', mensajeDeError(error))
      setEnBorrado(null)
      return
    }
    try {
      await borrado.mutateAsync(unidad.file_name)
      avisar('success', `Quadlet «${identidadDe(unidad)}» borrada.`)
      // Si se estaba editando esa misma quadlet, el formulario ya no tiene sentido.
      setEnEdicion((actual) => (actual?.file_name === unidad.file_name ? null : actual))
    } catch (error) {
      // Sin ventana reciente: a reautenticarse y a confirmar el borrado de
      // nuevo al volver. El borrado no se reejecuta solo.
      if (esErrorDeReautenticacion(error)) {
        irAReautenticar('/?reautenticado=1')
        return
      }
      avisar('error', mensajeDeError(error))
    } finally {
      setEnBorrado(null)
    }
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-de-la-pantalla">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-de-la-pantalla" level={1} style={{ marginTop: 0 }}>
          Quadlets
        </Typography.Title>
        <Link to="/crear" className="podpot-enlace-boton">
          Crear quadlet
        </Link>
      </div>

      <div className="podpot-resumen">
        <MetricasDelPanel unidades={serviciosComoUnidades} />
      </div>

      {modelo.error !== null && (
        <Alert
          type="error"
          showIcon
          message="No se pudieron cargar las quadlets"
          description={mensajeDeError(modelo.error)}
          action={
            <Button size="small" onClick={() => void modelo.refetch()}>
              Reintentar
            </Button>
          }
          style={{ marginBottom: 16 }}
        />
      )}

      {enEdicion !== null && (
        <Card
          title={`Editar quadlet «${identidadDe(enEdicion)}»`}
          size="small"
          style={{ marginBottom: 16 }}
        >
          {lectura.data !== undefined ? (
            <FormularioDeCreacion
              // El remontaje por fichero es lo que recarga los valores iniciales al
              // cambiar de quadlet editada: `initialValues` solo se lee al montar.
              key={enEdicion.file_name}
              valoresIniciales={
                borrador !== null && borrador.file_name === enEdicion.file_name
                  ? {
                      kind: borrador.valores.kind,
                      name: borrador.valores.name,
                      image: borrador.valores.image,
                      image_tag: borrador.valores.image_tag,
                      file: borrador.valores.file,
                    }
                  : valoresDeEdicion(lectura.data)
              }
              stack={
                borrador !== null && borrador.file_name === enEdicion.file_name
                  ? borrador.valores.stack
                  : lectura.data.stack
              }
              etiquetaDeEnvio="Guardar"
              identidadFija
              alCancelar={() => {
                borrarBorrador()
                setBorrador(null)
                setEnEdicion(null)
              }}
              onCrear={alGuardarEdicion}
              creando={edicion.isPending}
            />
          ) : lectura.isError ? (
            // Sin definición no hay formulario: un error nunca se disfraza de
            // valores por defecto.
            <Alert
              type="error"
              showIcon
              message="No se pudo leer la quadlet"
              description={mensajeDeError(lectura.error)}
              action={
                <Space size="small">
                  <Button size="small" onClick={() => void lectura.refetch()}>
                    Reintentar
                  </Button>
                  <Button size="small" onClick={() => setEnEdicion(null)}>
                    Cerrar
                  </Button>
                </Space>
              }
            />
          ) : (
            <Space size="small">
              <Spin size="small" />
              <span role="status">Cargando la quadlet…</span>
            </Space>
          )}
        </Card>
      )}

      <PanelDelModelo
        busquedaInicial={busquedaInicial}
        modelo={modelo.data}
        cargando={modelo.isPending}
        enCurso={enCurso}
        progresoPorUnidad={progresoPorUnidad}
        onAccion={(unidad, tipo) => void alAccionar(unidad, tipo)}
        onAccionTarjeta={(tarjeta, tipo) => void alAccionarTarjeta(tarjeta, tipo)}
        onEditar={alEditar}
        onVerRegistros={alVerRegistros}
        onBorrar={(unidad) => void alBorrar(unidad)}
        onInspeccionar={setEnInspeccion}
      />

      {enRegistros !== null && (
        <ModalDeRegistros
          abierto
          unidad={enRegistros}
          onCerrar={() => setEnRegistros(null)}
        />
      )}

      {enInspeccion !== null && (
        <ModalDeDetalles
          abierto
          unidad={enInspeccion}
          detalle={inspeccion.data ?? null}
          error={inspeccion.error !== null ? mensajeDeError(inspeccion.error) : null}
          onCerrar={() => setEnInspeccion(null)}
        />
      )}
    </section>
  )
}
