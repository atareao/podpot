import { useEffect, useMemo, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { Alert, App, Button, Typography } from 'antd'
import { useQueryClient } from '@tanstack/react-query'
import { PanelDelModelo } from '../components/PanelDelModelo/PanelDelModelo'
import { descripcionDeEtiqueta } from '../components/PanelDelModelo/DialogoEtiqueta'
import type { ResultadoEtiqueta } from '../types/editor'
import { MetricasDelPanel } from '../components/MetricasDelPanel/MetricasDelPanel'
import { ModalDeRegistros } from '../components/ModalDeRegistros/ModalDeRegistros'
import { ModalDeDetalles } from '../components/ModalDeDetalles/ModalDeDetalles'
import { identidadDe } from '../identidad'
import {
  useBorrarQuadlet,
  useDetalleDeQuadlet,
  useVerificarQuadlet,
} from '../hooks/useQuadlets'
import { useAccionDelModelo, useModelo } from '../hooks/useModelo'
import { claves } from '../hooks/claves'
import { unidadDeServicio } from '../lib/unidadDelModelo'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import type { TrabajosEnCurso } from '../hooks/useTrabajosEnVivo'
import { mensajeDeError } from '../api/errores'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { VERBOS } from '../acciones'
import type { AccionDeUnidad, QuadletUnit } from '../types/api'
import type {
  ResultadoDeAccionDelModelo,
  TarjetaDelModelo,
} from '../types/modelo'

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
 * Una acción avisa por `notification` con su desenlace y deja que la
 * mutación refresque el listado (el estado lo manda systemd). Mientras
 * corre, los botones de esa unidad se deshabilitan para no encadenar
 * acciones.
 *
 * La vuelta de la creación llega con `?creada=<fichero>`: se avisa y la
 * búsqueda del panel arranca precargada con ese fichero, para enseñar
 * lo creado desde el modelo refrescado sin inventar estado.
 *
 * El borrado exige confirmación en la propia fila y, antes de enviar
 * el `DELETE` destructivo, verifica con un `GET` que el fichero existe
 * (el listado es una foto y el fichero pudo desaparecer fuera del
 * panel). Borrar y reiniciar la unidad propia son delicados: un
 * `reauth_required` salta a reautenticarse con retorno local y al
 * volver nada se reejecuta solo: se confirma de nuevo.
 *
 * Aplicar un cambio pendiente reinicia solo los servicios afectados
 * que ya corrían, uno a uno, con el resultado dicho sin resumir de
 * más. Un servicio parado no se levanta por aplicar.
 */
export default function Unidades() {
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
  // Canal de trabajos: alimenta el indicador «en curso» por unidad. Es aditivo;
  // la acción sigue por su cauce (API + notificación) y el estado, por el canal
  // del modelo.
  const trabajosEnCurso = useTrabajosEnVivo()
  const accion = useAccionDelModelo()
  const verificacion = useVerificarQuadlet()
  const borrado = useBorrarQuadlet()
  // Fichero recién creado en el editor: precarga la búsqueda del panel una
  // sola vez, al montar. La URL se limpia en el efecto de vuelta y la
  // búsqueda queda en manos del usuario.
  const [busquedaInicial] = useState(
    () => new URLSearchParams(window.location.search).get('creada') ?? '',
  )
  // Unidad cuyos logs se están viendo en el visor, si hay alguno abierto. El
  // nombre de unidad es lo que alimenta el canal SSE (no el de fichero).
  const [enRegistros, setEnRegistros] = useState<QuadletUnit | null>(null)
  // Unidad con un borrado en vuelo (verificación o `DELETE`): la operación va por
  // nombre de fichero, pero la fila a deshabilitar se identifica por unidad.
  const [enBorrado, setEnBorrado] = useState<QuadletUnit | null>(null)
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
      avisar('success', `Quadlet «${creada}» creada. No se ha arrancado nada.`)
      return
    }
    avisar(
      'success',
      'Reautenticación completada: confirma de nuevo la acción delicada.',
    )
    // `avisar` se recrea en cada render; el efecto solo debe correr al
    // cargar el listado, y la URL limpia impide repetirlo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modelo.data])

  /**
   * Unidad con alguna operación en vuelo, si la hay. Se deriva —nunca se
   * duplica en un `useState` que podría desincronizarse— por orden de
   * gravedad: una acción de control y un borrado (verificación +
   * `DELETE`). Los botones de esa fila se deshabilitan para no encadenar
   * sobre ella una operación destructiva.
   */
  const enCurso: string | null = (() => {
    if (accion.isPending) return accion.variables?.id ?? null
    if (verificacion.isPending || borrado.isPending) return enBorrado?.name ?? null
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
        const resultado = await accion.mutateAsync({
          tipo: 'entidad',
          id: servicio,
          accion: 'restart',
        })
        if (resultado.results.some((elemento) => elemento.code === 'reauth_required')) {
          irAReautenticar('/?reautenticado=1')
          return
        }
        desenlaces.push(
          resultado.outcome === 'ok'
            ? `${servicio}: bien`
            : `${servicio}: ${resultado.results[0]?.message ?? resultado.outcome}`,
        )
      } catch (error) {
        if (esErrorDeReautenticacion(error)) {
          irAReautenticar('/?reautenticado=1')
          return
        }
        desenlaces.push(`${servicio}: ${mensajeDeError(error)}`)
      }
    }
    const todoBien = desenlaces.every((desenlace) => desenlace.endsWith(': bien'))
    avisar(
      todoBien ? 'success' : 'error',
      todoBien
        ? `Cambio pendiente de ${contexto} aplicado: ${desenlaces.join('; ')}.`
        : `Aplicar el cambio pendiente de ${contexto} quedó a medias: ${desenlaces.join('; ')}.`,
    )
  }

  /**
   * Mover o renombrar ejecutado: aviso con el desenlace exacto y
   * modelo refrescado, porque la agrupación nueva sale del archivo.
   * No se reinició nada; la marca pendiente lo dice en el panel.
   */
  const alTerminarEtiqueta = (resultado: ResultadoEtiqueta) => {
    avisar('success', descripcionDeEtiqueta(resultado))
    void queryClient.invalidateQueries({ queryKey: claves.modelo })
  }

  /** Abre el visor de logs de una unidad (nombre de unidad, no de fichero). */
  const alVerRegistros = (unidad: QuadletUnit) => {
    setEnRegistros(unidad)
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

      <PanelDelModelo
        busquedaInicial={busquedaInicial}
        modelo={modelo.data}
        cargando={modelo.isPending}
        enCurso={enCurso}
        progresoPorUnidad={progresoPorUnidad}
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
