import { useEffect, useMemo, useState } from 'react'
import { Alert, App, Button, Card, Space, Spin, Typography } from 'antd'
import { TablaDeUnidades } from '../components/TablaDeUnidades/TablaDeUnidades'
import { MetricasDelPanel } from '../components/MetricasDelPanel/MetricasDelPanel'
import { BarraDeBusqueda } from '../components/BarraDeBusqueda/BarraDeBusqueda'
import { ModalDeRegistros } from '../components/ModalDeRegistros/ModalDeRegistros'
import { ModalDeDetalles } from '../components/ModalDeDetalles/ModalDeDetalles'
import { identidadDe } from '../identidad'
import { FormularioDeCreacion } from '../components/FormularioDeCreacion/FormularioDeCreacion'
import type { ValoresDeFormulario } from '../components/FormularioDeCreacion/FormularioDeCreacion'
import {
  useAccionDeUnidad,
  useBorrarQuadlet,
  useCrearQuadlet,
  useDetalleDeQuadlet,
  useEditarQuadlet,
  useUnits,
  useVerificarQuadlet,
} from '../hooks/useUnits'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import type { TrabajosEnCurso } from '../hooks/useTrabajosEnVivo'
import { mensajeDeError } from '../api/errores'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { borrarBorrador, guardarBorrador, leerBorrador } from '../lib/borradorDeEdicion'
import { VERBOS } from '../acciones'
import {
  ACCIONABLES_PARA_START,
  ACCIONABLES_PARA_STOP,
} from '../lib/estadoDelStack'
import type {
  AccionDeUnidad,
  PeticionDeCreacion,
  QuadletDetalle,
  QuadletUnit,
} from '../types/api'

/** Duración de las notificaciones de éxito y error. */
const DURACION_DE_AVISO_S = 3

/** Lista vacía estable: evita recalcular la búsqueda en cada render de carga. */
const SIN_UNIDADES: QuadletUnit[] = []

type TipoDeAviso = 'success' | 'error'

/** Valores de arranque del formulario: los que expone, tal cual se leyeron. */
function valoresDeEdicion(definicion: QuadletDetalle): Partial<ValoresDeFormulario> {
  return { kind: definicion.kind, name: definicion.name, image: definicion.image }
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
    pod_name: definicion.pod_name,
    ...peticion,
  }
}

/**
 * Pantalla principal: el listado de quadlets, sus acciones de control y el
 * formulario de creación —que se reutiliza, precargado, para editar—.
 *
 * Una acción avisa por `notification` con su desenlace y deja que la mutación
 * refresque el listado (el estado lo manda systemd). Mientras corre, los
 * botones de esa unidad se deshabilitan para no encadenar acciones.
 *
 * La creación sigue el mismo patrón: al crear con éxito la mutación invalida el
 * listado —la quadlet solo aparece cuando systemd la conoce—; al fallar se
 * muestra el `error.message` de la API (colisión incluida) y **no** se refresca.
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
  const unidades = useUnits()
  // Canal de trabajos: alimenta el indicador «en curso» por unidad. Es aditivo;
  // la acción sigue por su cauce (API + notificación) y el estado, por el canal
  // de unidades. Se declara tras `useUnits` para no alterar el orden del resto.
  const trabajosEnCurso = useTrabajosEnVivo()
  const accion = useAccionDeUnidad()
  const creacion = useCrearQuadlet()
  const edicion = useEditarQuadlet()
  const verificacion = useVerificarQuadlet()
  const borrado = useBorrarQuadlet()
  const [enEdicion, setEnEdicion] = useState<QuadletUnit | null>(null)
  // Borrador restaurado tras reautenticarse editando: manda sobre los
  // valores leídos al precargar el formulario de esa misma Quadlet.
  const [borrador, setBorrador] = useState<{
    file_name: string
    valores: PeticionDeCreacion
  } | null>(null)
  // El retorno de la reautenticación se procesa una sola vez, cuando el
  // listado ya cargó: los refrescos en vivo no deben reabrir la edición.
  const [retornoProcesado, setRetornoProcesado] = useState(false)
  // Unidades y acción de una operación masiva en vuelo: bloquea los controles
  // del stack y añade el aviso de progreso mientras llegan las peticiones.
  const [enLote, setEnLote] = useState<{
    unidades: string[]
    accion: 'start' | 'stop'
  } | null>(null)
  // Unidad cuyos logs se están viendo en el visor, si hay alguno abierto. El
  // nombre de unidad es lo que alimenta el canal SSE (no el de fichero).
  const [enRegistros, setEnRegistros] = useState<QuadletUnit | null>(null)
  // Unidad con un borrado en vuelo (verificación o `DELETE`): la operación va por
  // nombre de fichero, pero la fila a deshabilitar se identifica por unidad.
  const [enBorrado, setEnBorrado] = useState<QuadletUnit | null>(null)
  // Resultado de la búsqueda: `BarraDeBusqueda` lo publica y el listado lo
  // consume. Es estado porque el cuadro de texto vive en ese componente.
  const [unidadesFiltradas, setUnidadesFiltradas] = useState<QuadletUnit[]>([])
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
  if (!retornoProcesado && unidades.data !== undefined) {
    setRetornoProcesado(true)
    const editar = new URLSearchParams(window.location.search).get('editar')
    if (editar !== null) {
      const unidad = unidades.data.find((candidata) => candidata.file_name === editar)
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
    if (unidades.data === undefined) return
    const parametros = new URLSearchParams(window.location.search)
    const editar = parametros.get('editar')
    if (editar === null && parametros.get('reautenticado') === null) return
    window.history.replaceState(null, '', window.location.pathname)
    const reabreEdicion =
      editar !== null &&
      unidades.data.some((candidata) => candidata.file_name === editar)
    avisar(
      'success',
      reabreEdicion
        ? 'Reautenticación completada: revisa el borrador y guarda de nuevo.'
        : 'Reautenticación completada: confirma de nuevo la acción delicada.',
    )
    // `avisar` se recrea en cada render; el efecto solo debe correr al
    // cargar el listado, y la URL limpia impide repetirlo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [unidades.data])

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
    if (accion.isPending) return accion.variables?.name ?? null
    if (enLote !== null) return enLote.unidades[0] ?? null
    if (verificacion.isPending || borrado.isPending) return enBorrado?.name ?? null
    if (enEdicion !== null && (lectura.isPending || edicion.isPending)) {
      return enEdicion.name
    }
    return null
  })()

  /** Progreso del canal SSE más el de las acciones masivas en vuelo. */
  const progresoPorUnidad = useMemo<TrabajosEnCurso>(() => {
    if (enLote === null) return trabajosEnCurso
    const resultado: TrabajosEnCurso = { ...trabajosEnCurso }
    for (const nombre of enLote.unidades) {
      resultado[nombre] = [...(resultado[nombre] ?? []), enLote.accion]
    }
    return resultado
  }, [trabajosEnCurso, enLote])

  const alAccionar = async (unidad: QuadletUnit, tipo: AccionDeUnidad) => {
    try {
      const resultado = await accion.mutateAsync({ name: unidad.name, accion: tipo })
      avisar('success', `Quadlet «${identidadDe(unidad)}» ${VERBOS[tipo]} (${resultado.active_state}).`)
    } catch (error) {
      // Reiniciar la unidad propia sin ventana reciente: a reautenticarse
      // y a confirmar de nuevo al volver, sin reejecutar nada solo.
      if (esErrorDeReautenticacion(error)) {
        irAReautenticar('/?reautenticado=1')
        return
      }
      avisar('error', mensajeDeError(error))
    }
  }

  /**
   * Acción masiva de un stack: se envía solo a las unidades que no están ya en
   * el estado destino. `allSettled` garantiza que un fallo no cancele las demás
   * peticiones; al terminar se emite una única notificación agregada.
   */
  const alAccionarEnLote = async (
    unidades: QuadletUnit[],
    tipo: 'start' | 'stop',
  ): Promise<void> => {
    const destino = tipo === 'start' ? ACCIONABLES_PARA_START : ACCIONABLES_PARA_STOP
    const objetivo = unidades.filter(
      (unidad) =>
        destino.has(unidad.active_state) && !(tipo === 'stop' && unidad.protected),
    )
    if (objetivo.length === 0) return

    setEnLote({ unidades: objetivo.map((unidad) => unidad.name), accion: tipo })
    try {
      const resultados = await Promise.allSettled(
        objetivo.map((unidad) => accion.mutateAsync({ name: unidad.name, accion: tipo })),
      )
      const exitosos = resultados.filter((resultado) => resultado.status === 'fulfilled').length
      const fallidos = resultados.length - exitosos
      const participio = `${VERBOS[tipo]}s`
      avisar(
        fallidos === 0 ? 'success' : 'error',
        `Stack ${unidades[0]?.stack ?? ''}: ${exitosos} ${participio}, ${fallidos} fallo${fallidos === 1 ? '' : 's'}`,
      )
    } finally {
      setEnLote(null)
    }
  }

  const alCrear = async (peticion: PeticionDeCreacion): Promise<boolean> => {
    try {
      const creada = await creacion.mutateAsync(peticion)
      avisar('success', `Quadlet «${creada.file_name}» creada.`)
      return true
    } catch (error) {
      avisar('error', mensajeDeError(error))
      return false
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
      <Typography.Title id="titulo-de-la-pantalla" level={1} style={{ marginTop: 0 }}>
        Quadlets
      </Typography.Title>

      <div className="podpot-resumen">
        <MetricasDelPanel unidades={unidades.data ?? SIN_UNIDADES} />
        <BarraDeBusqueda
          unidades={unidades.data ?? SIN_UNIDADES}
          onResultados={setUnidadesFiltradas}
        />
      </div>

      {unidades.error !== null && (
        <Alert
          type="error"
          showIcon
          message="No se pudieron cargar las quadlets"
          description={mensajeDeError(unidades.error)}
          action={
            <Button size="small" onClick={() => void unidades.refetch()}>
              Reintentar
            </Button>
          }
          style={{ marginBottom: 16 }}
        />
      )}

      {enEdicion === null ? (
        <Card title="Nueva quadlet" size="small" style={{ marginBottom: 16 }}>
          <FormularioDeCreacion onCrear={alCrear} creando={creacion.isPending} />
        </Card>
      ) : (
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
                    }
                  : valoresDeEdicion(lectura.data)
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

      <TablaDeUnidades
        unidades={unidadesFiltradas}
        instantanea={unidades.data ?? SIN_UNIDADES}
        cargando={unidades.isPending}
        enCurso={enCurso}
        progresoPorUnidad={progresoPorUnidad}
        onAccion={(unidad, tipo) => void alAccionar(unidad, tipo)}
        onAccionEnLote={(unidades, tipo) => void alAccionarEnLote(unidades, tipo)}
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
