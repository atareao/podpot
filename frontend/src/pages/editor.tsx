import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { Link, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import { Alert, App, Button, Card, Space, Spin, Typography } from 'antd'
import { useQueryClient } from '@tanstack/react-query'

import {
  abrirContenido,
  abrirReferenciado,
  crearContenido,
  estadoDelGenerador,
  guardarContenido,
  guardarReferenciado,
  restaurarCopia,
} from '../api/editor'
import { ErrorDeApi, esErrorDeReautenticacion } from '../api/envelope'
import { useIdioma } from '../i18n/Idioma'
import { localeDe } from '../i18n/traduccion'
import { irAReautenticar } from '../api/sesion'
import { CopiasPrevias } from '../components/CopiasPrevias/CopiasPrevias'
import { EditorDeTexto } from '../components/EditorDeTexto/EditorDeTexto'
import { claves } from '../hooks/claves'
import { borrarBorrador, guardarBorrador, leerBorrador } from '../lib/borradorDeEdicion'
import { diferenciaPorLineas } from '../lib/diferencia'
import { plantillaDeRecurso, plantillaDeServicio } from '../lib/plantillas'
import { obtenerAjustes } from '../api/ajustes'
import { etiquetaDePolitica } from '../lib/politica'
import type { TipoDeRecurso } from '../lib/plantillas'
import type {
  DetalleConflicto,
  DetalleDemasiadoGrande,
  DetalleNoEditable,
  DetalleRecargaFallida,
  DetalleRechazo,
  DetalleSinCopia,
  DetalleSinGenerador,
  EstadoGenerador,
  Huella,
  IdentidadReferencia,
  ReferenciadoAbierto,
} from '../types/editor'

const { Paragraph, Text, Title } = Typography

type Desenlace =
  | { tipo: 'guardado'; sinCambios: boolean }
  | { tipo: 'rechazado'; salida: string }
  | { tipo: 'conflicto'; detalle: DetalleConflicto }
  | { tipo: 'recarga-fallida'; detalle: DetalleRecargaFallida }
  | { tipo: 'error'; mensaje: string }

type AvisoPolitica =
  | { tipo: 'sin' }
  | { tipo: 'con'; politica: string; etiqueta: string }
  | { tipo: 'sinRespuesta' }

interface Props {
  modo: 'editar' | 'crear' | 'referenciado'
}

function detalleDe<T>(error: unknown): T | null {
  if (error instanceof ErrorDeApi && error.details !== undefined) {
    return error.details as T
  }
  return null
}

function tamanoLegible(bytes: number, locale: string): string {
  if (bytes < 1024) return `${bytes.toLocaleString(locale)} B`
  if (bytes < 1024 * 1024) {
    const kib = new Intl.NumberFormat(locale, {
      minimumFractionDigits: 1,
      maximumFractionDigits: 1,
    })
    return `${kib.format(bytes / 1024)} KiB`
  }
  const mib = new Intl.NumberFormat(locale, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })
  return `${mib.format(bytes / (1024 * 1024))} MiB`
}

/**
 * Página de editor, cargada de forma diferida.
 *
 * Editar abre el contenido con su huella; crear precarga la plantilla
 * del camino elegido y el archivo no existe hasta guardar. Guardar
 * un Quadlet valida con el generador en el servidor: si no valida, el
 * texto se queda y la salida se enseña; si hay conflicto, la
 * diferencia y tres salidas explícitas; sin generador, solo lectura
 * con motivo. El modo referenciado abre por identidad declarada
 * —entidad, clave y valor—, pide reautenticación también al abrir y
 * guarda sin generador ni recarga. Nada se reinicia al guardar:
 * queda pendiente de aplicar.
 */
export default function Editor({ modo }: Props) {
  // Confirmaciones por la instancia de `App`: el método estático de
  // `Modal` crea su raíz con la API antigua de ReactDOM, retirada en
  // React 19, y el diálogo no llega a pintarse.
  const { modal } = App.useApp()
  const { t, mensajeError, idioma } = useIdioma()
  const { archivo: archivoDeRuta, entidad: entidadDeRuta } = useParams()
  const [parametros] = useSearchParams()
  const navegar = useNavigate()
  const queryClient = useQueryClient()

  const identidad = useMemo<IdentidadReferencia | null>(() => {
    if (modo !== 'referenciado') return null
    const key = parametros.get('key')
    const value = parametros.get('value')
    if (!entidadDeRuta || key === null || value === null) return null
    return { entity_id: entidadDeRuta, key, value }
  }, [modo, entidadDeRuta, parametros])

  // En referenciado, `archivo` es la clave compuesta de la identidad:
  // sirve para el borrador y la caché de copias, nunca como ruta.
  const archivo =
    modo === 'editar'
      ? (archivoDeRuta ?? '')
      : modo === 'referenciado'
        ? identidad !== null
          ? `${identidad.entity_id}\n${identidad.key}\n${identidad.value}`
          : ''
        : (parametros.get('archivo') ?? '')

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
  const [referenciado, setReferenciado] = useState<ReferenciadoAbierto | null>(null)
  const [noEditable, setNoEditable] = useState<DetalleNoEditable | null>(null)
  const [aperturaPideReauth, setAperturaPideReauth] = useState(false)
  const [guardando, setGuardando] = useState(false)
  const [desenlace, setDesenlace] = useState<Desenlace | null>(null)
  const [pendienteReauth, setPendienteReauth] = useState(false)
  const [borradorNoCabe, setBorradorNoCabe] = useState(false)
  const [avisoPolitica, setAvisoPolitica] = useState<AvisoPolitica | null>(null)
  const abiertoPara = useRef<string | null>(null)

  const retorno = useMemo(() => {
    if (modo === 'editar') return `/editar/${encodeURIComponent(archivo)}`
    const consulta = parametros.toString()
    if (modo === 'referenciado') {
      return `/editar-referencia/${encodeURIComponent(identidad?.entity_id ?? '')}${consulta ? `?${consulta}` : ''}`
    }
    return `/crear/editor${consulta ? `?${consulta}` : ''}`
  }, [modo, archivo, parametros, identidad])

  const abrir = useCallback(async () => {
    setCargando(true)
    setErrorDeApertura(null)
    setDemasiadoGrande(null)
    setNoEditable(null)
    setAperturaPideReauth(false)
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
      } else if (modo === 'referenciado') {
        if (identidad === null) {
          setErrorDeApertura(t('editor.missingIdentity'))
          return
        }
        const abierto = await abrirReferenciado(identidad)
        const borrador = leerBorrador(archivo, 'referenciado')
        setReferenciado(abierto)
        setGenerador(null)
        setEsPropia(false)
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
        // La plantilla de servicio lleva la política por
        // defecto de Ajustes, dicha antes de guardar. Si
        // Ajustes no responde se dice y la plantilla nace
        // sin política: no se finge el defecto. Un
        // borrador de creación manda sobre la plantilla.
        let plantillaFinal = plantilla
        const tipo = parametros.get('tipo')
        const esServicio =
          tipo !== 'volume' && tipo !== 'network' && tipo !== 'image' && tipo !== 'build'
        if (esServicio) {
          try {
            const ajustes = await obtenerAjustes()
            plantillaFinal = plantillaDeServicio(
              parametros.get('tarjeta') ?? undefined,
              ajustes.default_auto_update,
            )
            setAvisoPolitica(
              ajustes.default_auto_update === 'none'
                ? { tipo: 'sin' }
                : {
                    tipo: 'con',
                    politica: ajustes.default_auto_update,
                    etiqueta: etiquetaDePolitica(t, ajustes.default_auto_update),
                  },
            )
          } catch {
            setAvisoPolitica({ tipo: 'sinRespuesta' })
          }
        }
        setTexto(borrador ? borrador.texto : plantillaFinal)
        setTextoBase(plantillaFinal)
        setHuellaBase(null)
      }
    } catch (error) {
      const detalle = detalleDe<DetalleDemasiadoGrande>(error)
      if (esErrorDeReautenticacion(error)) {
        setAperturaPideReauth(true)
      } else if (error instanceof ErrorDeApi && error.code === 'content_too_large' && detalle) {
        setDemasiadoGrande(detalle)
      } else if (error instanceof ErrorDeApi && error.code === 'reference_not_editable') {
        const detalleNoEditable = detalleDe<DetalleNoEditable>(error)
        if (detalleNoEditable) setNoEditable(detalleNoEditable)
        else setErrorDeApertura(mensajeError(error))
      } else {
        setErrorDeApertura(mensajeError(error))
      }
    } finally {
      setCargando(false)
    }
  }, [archivo, modo, plantilla, identidad, parametros, t])

  useEffect(() => {
    const clave = `${modo}:${archivo}`
    if (abiertoPara.current === clave) return
    abiertoPara.current = clave
    void abrir()
  }, [abrir, archivo, modo])

  const sinGenerador = modo !== 'referenciado' && generador !== null && !generador.available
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
          : modo === 'referenciado'
            ? await guardarReferenciado(identidad as IdentidadReferencia, texto, huellaBase as Huella)
            : await guardarContenido(archivo, texto, huellaBase as Huella)
      borrarBorrador()
      setHuellaBase(resultado.fingerprint)
      setTextoBase(texto)
      setDesenlace({ tipo: 'guardado', sinCambios: resultado.unchanged })
      void queryClient.invalidateQueries({ queryKey: claves.modelo })
      if (modo === 'referenciado') {
        void queryClient.invalidateQueries({ queryKey: claves.copias(archivo) })
      }
      if (modo === 'crear') {
        navegar(`/?creada=${encodeURIComponent(archivo)}`)
      }
    } catch (error) {
      if (esErrorDeReautenticacion(error)) {
        setPendienteReauth(true)
      } else if (error instanceof ErrorDeApi && error.code === 'generator_rejected') {
        const detalle = detalleDe<DetalleRechazo>(error)
        setDesenlace({ tipo: 'rechazado', salida: detalle?.generator_output ?? error.message })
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
          source: 'none',
        })
      } else if (error instanceof ErrorDeApi && error.code === 'reference_not_editable') {
        const detalle = detalleDe<DetalleNoEditable>(error)
        setDesenlace({
          tipo: 'error',
          mensaje: detalle
            ? `${detalle.reason}${
                detalle.missing_mount
                  ? t('editor.missingMountSuffix', { mount: detalle.missing_mount })
                  : ''
              }`
            : error.message,
        })
      } else if (error instanceof ErrorDeApi && error.code === 'backup_unavailable') {
        const detalle = detalleDe<DetalleSinCopia>(error)
        setDesenlace({ tipo: 'error', mensaje: detalle?.message ?? error.message })
      } else {
        setDesenlace({ tipo: 'error', mensaje: mensajeError(error) })
      }
    } finally {
      setGuardando(false)
    }
  }

  function saltarAReautenticar(forzar: boolean) {
    // Abrir un referenciado pide reautenticación antes de enseñar
    // nada: sin texto editado no hay borrador que conservar, y un
    // borrador vacío pisaría el contenido al volver.
    if (modo === 'referenciado' && !hayCambios) {
      irAReautenticar(retorno)
      return
    }
    const cupo = guardarBorrador({
      file_name: archivo,
      modo,
      texto,
      huella_base: huellaBase ?? undefined,
      identidad: identidad ?? undefined,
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
      title: t('editor.discardTitle'),
      content: t(modo === 'crear' ? 'editor.discardCreateBody' : 'editor.discardEditBody'),
      okText: t('editor.discard'),
      cancelText: t('editor.keepEditing'),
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
      title: t('editor.keepOnDiskTitle'),
      content: t('editor.keepOnDiskBody'),
      okText: t('editor.keepOnDisk'),
      cancelText: t('editor.cancel'),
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
      else setDesenlace({ tipo: 'error', mensaje: mensajeError(error) })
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
            {modo === 'crear'
              ? t('editor.createTitle', { file: archivo })
              : t('editor.editTitle', {
                  file:
                    modo === 'referenciado'
                      ? (referenciado?.path ?? t('editor.referencedFile'))
                      : archivo,
                })}
          </Title>
          <Link to={modo === 'crear' ? '/crear' : '/'}>{t('editor.back')}</Link>
        </div>

        {modo === 'crear' && (
          <Paragraph type="secondary" style={{ margin: 0 }}>
            {t('editor.createIntro')}
            {avisoPolitica !== null && (
              <>
                {' '}
                {avisoPolitica.tipo === 'sin'
                  ? t('editor.policyNone')
                  : avisoPolitica.tipo === 'con'
                    ? t('editor.policyTemplate', {
                        policy: avisoPolitica.politica,
                        label: avisoPolitica.etiqueta,
                      })
                    : t('editor.policySettingsDown')}
              </>
            )}
          </Paragraph>
        )}

        {modo === 'referenciado' && referenciado && (
          <Alert
            type="info"
            showIcon
            message={t('editor.referencedTitle')}
            description={
              <>
                <div>
                  {t('editor.referencedBody', {
                    entity: referenciado.entity_id,
                    key: referenciado.key,
                    value: referenciado.value,
                    cards:
                      referenciado.affected_cards.length > 0
                        ? t('editor.referencedCards', {
                            cards: referenciado.affected_cards.join(', '),
                          })
                        : '',
                  })}
                </div>
                {referenciado.symlink && (
                  <div>
                    {t('editor.referencedSymlink', { path: referenciado.real_path })}
                  </div>
                )}
              </>
            }
          />
        )}

        {esPropia && (
          <Alert
            type="info"
            showIcon
            message={t('editor.ownTitle')}
            description={t('editor.ownBody')}
          />
        )}

        {modo !== 'referenciado' && generador?.available && (
          <Paragraph type="secondary" style={{ margin: 0 }}>
            {t('editor.generatorValidates', {
              source: t(
                generador.source === 'declared'
                  ? 'editor.generatorDeclared'
                  : 'editor.generatorDetected',
              ),
            })}
            {generador.path !== undefined && (
              <>
                {' '}
                {t('editor.generatorAt')} <Text code>{generador.path}</Text>
              </>
            )}
            {t('editor.generatorVersion', {
              version: generador.version ?? t('editor.generatorUnknownVersion'),
            })}
          </Paragraph>
        )}

        {sinGenerador && generador && (
          <Alert
            type="warning"
            showIcon
            message={t('editor.noGeneratorTitle')}
            description={
              <>
                <div>
                  {generador.message ?? t('editor.noGeneratorFallback')}
                </div>
                {generador.searched_paths.length > 0 && (
                  <div>
                    {t('editor.searchedIn', {
                      paths: generador.searched_paths.join(', '),
                    })}
                  </div>
                )}
                <div>
                  {t('editor.mountGeneratorBefore')}{' '}
                  <Text code>PODPOT_QUADLET_GENERATOR</Text>
                  {t('editor.mountGeneratorAfter')}
                </div>
              </>
            }
          />
        )}

        {cargando && <Spin tip={t('editor.opening')} />}

        {errorDeApertura && (
          <Alert
            type="error"
            showIcon
            message={t('editor.openFailed')}
            description={errorDeApertura}
          />
        )}

        {aperturaPideReauth && (
          <Alert
            type="warning"
            showIcon
            message={t('editor.openReauthTitle')}
            description={t('editor.openReauthBody')}
            action={
              <Button size="small" onClick={() => saltarAReautenticar(false)}>
                {t('editor.reauthenticate')}
              </Button>
            }
          />
        )}

        {noEditable && (
          <Alert
            type="warning"
            showIcon
            message={t('editor.notEditableTitle')}
            description={
              <>
                <div>{noEditable.reason}</div>
                {noEditable.path && (
                  <div>{t('editor.resolvedPath', { path: noEditable.path })}</div>
                )}
                {noEditable.missing_mount && (
                  <div>
                    {t('editor.missingMountLabel')}{' '}
                    <Text code>{noEditable.missing_mount}</Text>
                  </div>
                )}
              </>
            }
          />
        )}

        {demasiadoGrande && (
          <Alert
            type="warning"
            showIcon
            message={t('editor.tooLargeTitle')}
            description={t('editor.tooLargeBody', {
              size: tamanoLegible(demasiadoGrande.size, localeDe(idioma)),
              limit: tamanoLegible(demasiadoGrande.limit, localeDe(idioma)),
            })}
          />
        )}

        {!cargando && !errorDeApertura && !demasiadoGrande && !aperturaPideReauth && !noEditable && (
          <>
            <EditorDeTexto
              valor={texto}
              alCambiar={setTexto}
              soloLectura={sinGenerador}
              etiqueta={t('editor.contentLabel', {
                file:
                  modo === 'referenciado'
                    ? (referenciado?.path ?? t('editor.referencedFile'))
                    : archivo,
              })}
            />

            {pendienteReauth && (
              <Alert
                type="warning"
                showIcon
                message={t('editor.saveReauthTitle')}
                description={t('editor.saveReauthBody')}
                action={
                  <Button size="small" onClick={() => saltarAReautenticar(false)}>
                    {t('editor.reauthenticate')}
                  </Button>
                }
              />
            )}

            {borradorNoCabe && (
              <Alert
                type="error"
                showIcon
                message={t('editor.draftTooBigTitle')}
                description={t('editor.draftTooBigBody')}
                action={
                  <Button size="small" danger onClick={() => saltarAReautenticar(true)}>
                    {t('editor.jumpLosingText')}
                  </Button>
                }
              />
            )}

            {desenlace?.tipo === 'guardado' && (
              <Alert
                type="success"
                showIcon
                message={t(
                  desenlace.sinCambios ? 'editor.savedNoChanges' : 'editor.savedPending',
                )}
                description={
                  desenlace.sinCambios
                    ? t('editor.savedNoChangesBody')
                    : modo === 'referenciado'
                      ? t('editor.savedReferencedBody', {
                          cards:
                            referenciado && referenciado.affected_cards.length > 0
                              ? t('editor.referencedCards', {
                                  cards: referenciado.affected_cards.join(', '),
                                })
                              : '',
                        })
                      : esPropia
                        ? t('editor.savedOwnBody')
                        : t('editor.savedBody')
                }
              />
            )}

            {desenlace?.tipo === 'rechazado' && (
              <Alert
                type="error"
                showIcon
                message={t('editor.generatorRejectedTitle')}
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
                message={t('editor.reloadFailedTitle')}
                description={
                  <Space direction="vertical">
                    <span>{desenlace.detalle.message}</span>
                    <span>{t('editor.reloadFailedBody')}</span>
                    {desenlace.detalle.backup_id && (
                      <Button
                        size="small"
                        loading={guardando}
                        onClick={() => void restaurarTrasRecargaFallida(desenlace.detalle)}
                      >
                        {t('editor.restorePrevious')}
                      </Button>
                    )}
                  </Space>
                }
              />
            )}

            {desenlace?.tipo === 'conflicto' && diferencia && (
              <Card title={t('editor.conflictTitle')}>
                <Space direction="vertical" style={{ width: '100%' }}>
                  <Paragraph style={{ margin: 0 }}>
                    {t(
                      diferencia.acotada
                        ? 'editor.conflictBodyTrimmed'
                        : 'editor.conflictBody',
                    )}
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
                      {t('editor.reloadFromDisk')}
                    </Button>
                    <Button onClick={() => seguirSobreHuellaNueva(desenlace.detalle)}>
                      {t('editor.keepEditingNewFingerprint')}
                    </Button>
                    <Button onClick={() => void copiarTextoPropio()}>
                      {t('editor.copyMyText')}
                    </Button>
                  </Space>
                </Space>
              </Card>
            )}

            <Space wrap>
              <Button
                type="primary"
                loading={guardando}
                disabled={sinGenerador || (modo !== 'crear' && huellaBase === null)}
                onClick={() => void guardar()}
              >
                {t(modo === 'crear' ? 'editor.create' : 'editor.save')}
              </Button>
              <Button onClick={cancelar}>{t('editor.cancel')}</Button>
              {hayCambios && (
                <Text type="secondary">{t('editor.unsavedChanges')}</Text>
              )}
            </Space>

            {modo === 'referenciado' && identidad !== null && referenciado && (
              <CopiasPrevias
                archivo={archivo}
                etiqueta={referenciado.path}
                referenciado={identidad}
                alRestaurar={() => {
                  void queryClient.invalidateQueries({ queryKey: claves.modelo })
                  void abrir()
                }}
              />
            )}
          </>
        )}
      </Space>
    </div>
  )
}
