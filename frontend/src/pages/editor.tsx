import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import { Alert, App, Button, Card, Space, Spin, Typography } from 'antd'
import { useQueryClient } from '@tanstack/react-query'

import {
  abrirContenido,
  crearContenido,
  estadoDelGenerador,
  guardarContenido,
  restaurarCopia,
} from '../api/editor'
import { ErrorDeApi, esErrorDeReautenticacion } from '../api/envelope'
import { mensajeDeError } from '../api/errores'
import { irAReautenticar } from '../api/sesion'
import { EditorDeTexto } from '../components/EditorDeTexto/EditorDeTexto'
import { claves } from '../hooks/claves'
import { borrarBorrador, guardarBorrador, leerBorrador } from '../lib/borradorDeEdicion'
import { diferenciaPorLineas } from '../lib/diferencia'
import { plantillaDeRecurso, plantillaDeServicio } from '../lib/plantillas'
import type { TipoDeRecurso } from '../lib/plantillas'
import type {
  DetalleConflicto,
  DetalleDemasiadoGrande,
  DetalleRecargaFallida,
  DetalleRechazo,
  DetalleSinCopia,
  DetalleSinGenerador,
  EstadoGenerador,
  Huella,
} from '../types/editor'

const { Paragraph, Text, Title } = Typography

type Desenlace =
  | { tipo: 'guardado'; sinCambios: boolean }
  | { tipo: 'rechazado'; salida: string }
  | { tipo: 'conflicto'; detalle: DetalleConflicto }
  | { tipo: 'recarga-fallida'; detalle: DetalleRecargaFallida }
  | { tipo: 'error'; mensaje: string }

interface Props {
  modo: 'editar' | 'crear'
}

function detalleDe<T>(error: unknown): T | null {
  if (error instanceof ErrorDeApi && error.details !== undefined) {
    return error.details as T
  }
  return null
}

function tamanoLegible(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`
}

/**
 * Página de editor, cargada de forma diferida.
 *
 * Editar abre el contenido con su huella; crear precarga la plantilla
 * del camino elegido y el archivo no existe hasta guardar. Guardar
 * valida con el generador en el servidor: si no valida, el texto se
 * queda y la salida se enseña; si hay conflicto, la diferencia y tres
 * salidas explícitas; sin generador, solo lectura con motivo. Nada
 * se reinicia al guardar: queda pendiente de aplicar.
 */
export default function Editor({ modo }: Props) {
  // Confirmaciones por la instancia de `App`: el método estático de
  // `Modal` crea su raíz con la API antigua de ReactDOM, retirada en
  // React 19, y el diálogo no llega a pintarse.
  const { modal } = App.useApp()
  const { archivo: archivoDeRuta } = useParams()
  const [parametros] = useSearchParams()
  const navegar = useNavigate()
  const queryClient = useQueryClient()

  const archivo =
    modo === 'editar' ? (archivoDeRuta ?? '') : (parametros.get('archivo') ?? '')

  const plantilla = useMemo(() => {
    if (modo !== 'crear') return ''
    const tarjeta = parametros.get('tarjeta') ?? undefined
    const tipo = parametros.get('tipo')
    if (tipo === 'volume' || tipo === 'network' || tipo === 'image' || tipo === 'build') {
      const nombre = archivo.replace(/\.[^.]+$/, '')
      return plantillaDeRecurso(tipo as TipoDeRecurso, nombre)
    }
    return plantillaDeServicio(tarjeta)
  }, [modo, parametros, archivo])

  const [cargando, setCargando] = useState(true)
  const [errorDeApertura, setErrorDeApertura] = useState<string | null>(null)
  const [demasiadoGrande, setDemasiadoGrande] = useState<DetalleDemasiadoGrande | null>(null)
  const [texto, setTexto] = useState('')
  const [textoBase, setTextoBase] = useState('')
  const [huellaBase, setHuellaBase] = useState<Huella | null>(null)
  const [generador, setGenerador] = useState<EstadoGenerador | null>(null)
  const [esPropia, setEsPropia] = useState(false)
  const [guardando, setGuardando] = useState(false)
  const [desenlace, setDesenlace] = useState<Desenlace | null>(null)
  const [pendienteReauth, setPendienteReauth] = useState(false)
  const [borradorNoCabe, setBorradorNoCabe] = useState(false)
  const abiertoPara = useRef<string | null>(null)

  const retorno = useMemo(() => {
    if (modo === 'editar') return `/editar/${encodeURIComponent(archivo)}`
    const consulta = parametros.toString()
    return `/crear/editor${consulta ? `?${consulta}` : ''}`
  }, [modo, archivo, parametros])

  const abrir = useCallback(async () => {
    setCargando(true)
    setErrorDeApertura(null)
    setDemasiadoGrande(null)
    try {
      if (modo === 'editar') {
        const abierto = await abrirContenido(archivo)
        const borrador = leerBorrador(archivo, 'editar')
        setGenerador(abierto.generator)
        setEsPropia(abierto.protected)
        if (borrador) {
          setTexto(borrador.texto)
          setHuellaBase(borrador.huella_base ?? abierto.fingerprint)
          setTextoBase(abierto.content)
        } else {
          setTexto(abierto.content)
          setTextoBase(abierto.content)
          setHuellaBase(abierto.fingerprint)
        }
      } else {
        const estado = await estadoDelGenerador()
        const borrador = leerBorrador(archivo, 'crear')
        setGenerador(estado)
        setTexto(borrador ? borrador.texto : plantilla)
        setTextoBase(plantilla)
        setHuellaBase(null)
      }
    } catch (error) {
      const detalle = detalleDe<DetalleDemasiadoGrande>(error)
      if (error instanceof ErrorDeApi && error.code === 'content_too_large' && detalle) {
        setDemasiadoGrande(detalle)
      } else {
        setErrorDeApertura(mensajeDeError(error))
      }
    } finally {
      setCargando(false)
    }
  }, [archivo, modo, plantilla])

  useEffect(() => {
    const clave = `${modo}:${archivo}`
    if (abiertoPara.current === clave) return
    abiertoPara.current = clave
    void abrir()
  }, [abrir, archivo, modo])

  const sinGenerador = generador !== null && !generador.available
  const hayCambios = texto !== textoBase

  async function guardar() {
    if (sinGenerador || guardando) return
    setGuardando(true)
    setDesenlace(null)
    setPendienteReauth(false)
    try {
      const resultado =
        modo === 'crear'
          ? await crearContenido(archivo, texto)
          : await guardarContenido(archivo, texto, huellaBase as Huella)
      borrarBorrador()
      setHuellaBase(resultado.fingerprint)
      setTextoBase(texto)
      setDesenlace({ tipo: 'guardado', sinCambios: resultado.unchanged })
      void queryClient.invalidateQueries({ queryKey: claves.modelo })
      if (modo === 'crear') {
        navegar(`/?creada=${encodeURIComponent(archivo)}`)
      }
    } catch (error) {
      if (esErrorDeReautenticacion(error)) {
        setPendienteReauth(true)
      } else if (error instanceof ErrorDeApi && error.code === 'generator_rejected') {
        const detalle = detalleDe<DetalleRechazo>(error)
        setDesenlace({ tipo: 'rechazado', salida: detalle?.output ?? error.message })
      } else if (error instanceof ErrorDeApi && error.code === 'content_conflict') {
        const detalle = detalleDe<DetalleConflicto>(error)
        if (detalle) setDesenlace({ tipo: 'conflicto', detalle })
        else setDesenlace({ tipo: 'error', mensaje: error.message })
      } else if (error instanceof ErrorDeApi && error.code === 'reload_failed_after_save') {
        const detalle = detalleDe<DetalleRecargaFallida>(error)
        if (detalle) {
          setHuellaBase(detalle.fingerprint)
          setTextoBase(texto)
          setDesenlace({ tipo: 'recarga-fallida', detalle })
          void queryClient.invalidateQueries({ queryKey: claves.modelo })
        } else {
          setDesenlace({ tipo: 'error', mensaje: error.message })
        }
      } else if (error instanceof ErrorDeApi && error.code === 'generator_unavailable') {
        const detalle = detalleDe<DetalleSinGenerador>(error)
        setGenerador({
          available: false,
          message: detalle?.message ?? error.message,
          searched_paths: detalle?.searched_paths ?? [],
        })
      } else if (error instanceof ErrorDeApi && error.code === 'backup_unavailable') {
        const detalle = detalleDe<DetalleSinCopia>(error)
        setDesenlace({ tipo: 'error', mensaje: detalle?.message ?? error.message })
      } else {
        setDesenlace({ tipo: 'error', mensaje: mensajeDeError(error) })
      }
    } finally {
      setGuardando(false)
    }
  }

  function saltarAReautenticar(forzar: boolean) {
    const cupo = guardarBorrador({
      file_name: archivo,
      modo,
      texto,
      huella_base: huellaBase ?? undefined,
    })
    if (!cupo && !forzar) {
      setBorradorNoCabe(true)
      return
    }
    irAReautenticar(retorno)
  }

  function cancelar() {
    if (!hayCambios) {
      borrarBorrador()
      navegar(modo === 'crear' ? '/crear' : '/')
      return
    }
    modal.confirm({
      title: 'Descartar los cambios sin guardar',
      content:
        modo === 'crear'
          ? 'El archivo todavía no existe: abandonar no deja nada escrito.'
          : 'El archivo en disco no se ha tocado.',
      okText: 'Descartar',
      cancelText: 'Seguir editando',
      onOk: () => {
        borrarBorrador()
        navegar(modo === 'crear' ? '/crear' : '/')
      },
    })
  }

  function recargarDesdeDisco(detalle: DetalleConflicto) {
    setTexto(detalle.current_content)
    setTextoBase(detalle.current_content)
    setHuellaBase(detalle.current_fingerprint)
    setDesenlace(null)
  }

  function seguirSobreHuellaNueva(detalle: DetalleConflicto) {
    modal.confirm({
      title: 'Seguir editando sobre la versión de disco',
      content:
        'Tu texto se conserva y la huella base pasa a ser la de disco: el siguiente guardado pisará el cambio que hay ahora en el archivo. La versión pisada quedará en copias previas.',
      okText: 'Seguir sobre la huella nueva',
      cancelText: 'Cancelar',
      onOk: () => {
        setHuellaBase(detalle.current_fingerprint)
        setTextoBase(detalle.current_content)
        setDesenlace(null)
      },
    })
  }

  async function copiarTextoPropio() {
    try {
      await navigator.clipboard.writeText(texto)
    } catch {
      // Sin portapapeles: el texto sigue en el editor para copiarlo a mano.
    }
  }

  async function restaurarTrasRecargaFallida(detalle: DetalleRecargaFallida) {
    if (!detalle.backup_id) return
    setGuardando(true)
    try {
      const resultado = await restaurarCopia(archivo, detalle.backup_id, detalle.fingerprint)
      setHuellaBase(resultado.fingerprint)
      setDesenlace({ tipo: 'guardado', sinCambios: false })
      void queryClient.invalidateQueries({ queryKey: claves.modelo })
      void abrir()
    } catch (error) {
      if (esErrorDeReautenticacion(error)) setPendienteReauth(true)
      else setDesenlace({ tipo: 'error', mensaje: mensajeDeError(error) })
    } finally {
      setGuardando(false)
    }
  }

  const diferencia =
    desenlace?.tipo === 'conflicto'
      ? diferenciaPorLineas(desenlace.detalle.current_content, texto)
      : null

  return (
    <div className="podpot-pagina">
      <Space direction="vertical" size="middle" style={{ width: '100%' }}>
        <div className="podpot-cabecera-de-pagina">
          <Title level={3} style={{ margin: 0 }}>
            {modo === 'crear' ? `Crear ${archivo}` : `Editar ${archivo}`}
          </Title>
          <Link to={modo === 'crear' ? '/crear' : '/'}>Volver</Link>
        </div>

        {modo === 'crear' && (
          <Paragraph type="secondary" style={{ margin: 0 }}>
            Plantilla mínima precargada: edítala y guarda para crear el archivo. Nada se
            arranca al crear y abandonar sin guardar no deja nada escrito. La plantilla no
            escribe <Text code>AutoUpdate=</Text>: la política de actualización llega en la
            fase 5.
          </Paragraph>
        )}

        {esPropia && (
          <Alert
            type="info"
            showIcon
            message="Esta es la Quadlet de podpot"
            description="Se edita validada como las demás, pero no se aplica hasta el siguiente reinicio: guardar no corta el panel."
          />
        )}

        {sinGenerador && generador && (
          <Alert
            type="warning"
            showIcon
            message="Sin generador alcanzable: solo lectura"
            description={
              <>
                <div>
                  {generador.message ??
                    'No se encuentra el generador Quadlet: abrir sí, guardar no.'}
                </div>
                {generador.searched_paths.length > 0 && (
                  <div>Buscado en: {generador.searched_paths.join(', ')}</div>
                )}
                <div>
                  Monta el generador del anfitrión en el contenedor de podpot y declara su
                  ruta con <Text code>PODPOT_QUADLET_GENERATOR</Text>, como en el Quadlet de
                  ejemplo.
                </div>
              </>
            }
          />
        )}

        {cargando && <Spin tip="Abriendo el archivo…" />}

        {errorDeApertura && (
          <Alert type="error" showIcon message="No se pudo abrir" description={errorDeApertura} />
        )}

        {demasiadoGrande && (
          <Alert
            type="warning"
            showIcon
            message="Archivo demasiado grande para editar en el panel"
            description={`Pesa ${tamanoLegible(demasiadoGrande.size)} y el límite de edición es ${tamanoLegible(demasiadoGrande.limit)}. Edítalo fuera del panel.`}
          />
        )}

        {!cargando && !errorDeApertura && !demasiadoGrande && (
          <>
            <EditorDeTexto
              valor={texto}
              alCambiar={setTexto}
              soloLectura={sinGenerador}
              etiqueta={`Contenido de ${archivo}`}
            />

            {pendienteReauth && (
              <Alert
                type="warning"
                showIcon
                message="Guardar pide reautenticación reciente"
                description="Tu texto se conserva en esta pestaña y se restaura al volver. No se guardará solo: tendrás que pulsar Guardar otra vez."
                action={
                  <Button size="small" onClick={() => saltarAReautenticar(false)}>
                    Reautenticarse
                  </Button>
                }
              />
            )}

            {borradorNoCabe && (
              <Alert
                type="error"
                showIcon
                message="El borrador no cabe en el almacenamiento de la pestaña"
                description="Si saltas a reautenticarte perderás el texto editado. Cópialo antes o salta asumiendo la pérdida."
                action={
                  <Button size="small" danger onClick={() => saltarAReautenticar(true)}>
                    Saltar perdiendo el texto
                  </Button>
                }
              />
            )}

            {desenlace?.tipo === 'guardado' && (
              <Alert
                type="success"
                showIcon
                message={
                  desenlace.sinCambios
                    ? 'Sin cambios: el contenido ya era el que había'
                    : 'Guardado y pendiente de aplicar'
                }
                description={
                  desenlace.sinCambios
                    ? 'No se copió ni se recargó nada.'
                    : esPropia
                      ? 'No se aplicará hasta el siguiente reinicio de podpot.'
                      : 'Nada se ha reiniciado: aplica el cambio desde la tarjeta cuando quieras.'
                }
              />
            )}

            {desenlace?.tipo === 'rechazado' && (
              <Alert
                type="error"
                showIcon
                message="El generador no valida este contenido: no se ha guardado"
                description={
                  <pre className="podpot-salida-generador">{desenlace.salida}</pre>
                }
              />
            )}

            {desenlace?.tipo === 'error' && (
              <Alert type="error" showIcon message={desenlace.mensaje} />
            )}

            {desenlace?.tipo === 'recarga-fallida' && (
              <Alert
                type="error"
                showIcon
                message="Guardado, pero la recarga de systemd falló"
                description={
                  <Space direction="vertical">
                    <span>{desenlace.detalle.message}</span>
                    <span>
                      El archivo quedó escrito y la versión anterior está en copias previas.
                    </span>
                    {desenlace.detalle.backup_id && (
                      <Button
                        size="small"
                        loading={guardando}
                        onClick={() => void restaurarTrasRecargaFallida(desenlace.detalle)}
                      >
                        Restaurar la versión anterior
                      </Button>
                    )}
                  </Space>
                }
              />
            )}

            {desenlace?.tipo === 'conflicto' && diferencia && (
              <Card title="El archivo cambió en disco desde que lo abriste">
                <Space direction="vertical" style={{ width: '100%' }}>
                  <Paragraph style={{ margin: 0 }}>
                    No se ha guardado nada. Diferencia entre lo que hay en disco y lo que
                    intentabas guardar
                    {diferencia.acotada ? ' (acotada por tamaño: el centro va en bloque)' : ''}:
                  </Paragraph>
                  <pre className="podpot-diferencia">
                    {diferencia.lineas.map((linea, indice) => (
                      <div
                        key={indice}
                        className={
                          linea.tipo === 'quitada'
                            ? 'podpot-diferencia__quitada'
                            : linea.tipo === 'añadida'
                              ? 'podpot-diferencia__añadida'
                              : undefined
                        }
                      >
                        {linea.tipo === 'quitada' ? '- ' : linea.tipo === 'añadida' ? '+ ' : '  '}
                        {linea.texto}
                      </div>
                    ))}
                  </pre>
                  <Space wrap>
                    <Button onClick={() => recargarDesdeDisco(desenlace.detalle)}>
                      Recargar desde disco
                    </Button>
                    <Button onClick={() => seguirSobreHuellaNueva(desenlace.detalle)}>
                      Seguir editando sobre la huella nueva
                    </Button>
                    <Button onClick={() => void copiarTextoPropio()}>
                      Copiar mi texto
                    </Button>
                  </Space>
                </Space>
              </Card>
            )}

            <Space wrap>
              <Button
                type="primary"
                loading={guardando}
                disabled={sinGenerador || (modo === 'editar' && huellaBase === null)}
                onClick={() => void guardar()}
              >
                {modo === 'crear' ? 'Crear' : 'Guardar'}
              </Button>
              <Button onClick={cancelar}>Cancelar</Button>
              {hayCambios && <Text type="secondary">Cambios sin guardar</Text>}
            </Space>
          </>
        )}
      </Space>
    </div>
  )
}
