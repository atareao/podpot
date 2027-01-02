import { useMemo, useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import { Alert, Button, Card, Input, Radio, Select, Space, Spin, Typography } from 'antd'

import { useIdioma } from '../i18n/Idioma'
import { useModelo } from '../hooks/useModelo'
import { TIPOS_DE_RECURSO, nombreValido } from '../lib/plantillas'
import type { TipoDeRecurso } from '../lib/plantillas'

/** Los tres caminos de creación de la especificación. */
type Camino = 'tarjeta' | 'servicio' | 'recurso'

const CAMINOS: Camino[] = ['tarjeta', 'servicio', 'recurso']

function caminoValido(valor: string | null): Camino {
  return CAMINOS.includes(valor as Camino) ? (valor as Camino) : 'tarjeta'
}

function tipoDeRecursoValido(valor: string | null): TipoDeRecurso {
  return TIPOS_DE_RECURSO.includes(valor as TipoDeRecurso)
    ? (valor as TipoDeRecurso)
    : 'volume'
}

/**
 * Página propia de creación, con los tres caminos: tarjeta nueva
 * (nombre de tarjeta y del primer servicio), servicio en una tarjeta
 * existente elegida de las descubiertas por etiqueta en el modelo, y
 * recurso sin etiqueta.
 *
 * Cada camino termina en el editor con la plantilla mínima precargada
 * como texto y la etiqueta ya puesta donde toca. El archivo no existe
 * hasta guardar en el editor, nada se arranca al crear y la plantilla
 * lleva la política por defecto de Ajustes, enseñada en el editor antes de guardar.
 *
 * Los atajos del panel llegan por la URL: `?camino=servicio&tarjeta=<nombre>`
 * desde una tarjeta y `?camino=recurso` desde la zona de recursos (con
 * `&tipo=` opcional).
 */
export default function Crear() {
  const { t, mensajeError } = useIdioma()
  const [parametros] = useSearchParams()
  const navegar = useNavigate()
  const modelo = useModelo()

  const [camino, setCamino] = useState<Camino>(() => caminoValido(parametros.get('camino')))
  const [nombreTarjeta, setNombreTarjeta] = useState('')
  const [nombreServicio, setNombreServicio] = useState('')
  const [nombreRecurso, setNombreRecurso] = useState('')
  const [tipoRecurso, setTipoRecurso] = useState<TipoDeRecurso>(() =>
    tipoDeRecursoValido(parametros.get('tipo')),
  )
  // La tarjeta preseleccionada por el atajo solo vale si el modelo la
  // descubre por etiqueta; hasta que el modelo carga no se descarta.
  const [tarjetaElegida, setTarjetaElegida] = useState<string | null>(() =>
    parametros.get('tarjeta'),
  )

  // Solo tarjetas por etiqueta: una propia sin etiqueta no es destino de un
  // servicio nuevo, que nacería etiquetado y la convertiría en otra cosa.
  const tarjetasEtiquetadas = useMemo(
    () => (modelo.data?.cards ?? []).filter((tarjeta) => !tarjeta.own_card),
    [modelo.data],
  )
  // Una «tarjeta nueva» con nombre ya descubierto no crea tarjeta: el
  // servicio entraría en la existente. Se avisa, no se bloquea.
  const tarjetaYaExiste =
    nombreTarjeta.trim() !== '' &&
    tarjetasEtiquetadas.some((tarjeta) => tarjeta.name === nombreTarjeta.trim())
  const tarjetaValida =
    tarjetaElegida !== null &&
    tarjetasEtiquetadas.some((tarjeta) => tarjeta.name === tarjetaElegida)
      ? tarjetaElegida
      : null

  const tarjetaNuevaValida = nombreValido(nombreTarjeta.trim())
  const servicioValido = nombreValido(nombreServicio.trim())
  const recursoValido = nombreValido(nombreRecurso.trim())

  function abrirEditor(consulta: URLSearchParams) {
    navegar(`/crear/editor?${consulta.toString()}`)
  }

  function crearTarjetaNueva() {
    abrirEditor(
      new URLSearchParams({
        archivo: `${nombreServicio.trim()}.container`,
        tarjeta: nombreTarjeta.trim(),
      }),
    )
  }

  function crearServicio() {
    if (tarjetaValida === null) return
    abrirEditor(
      new URLSearchParams({
        archivo: `${nombreServicio.trim()}.container`,
        tarjeta: tarjetaValida,
      }),
    )
  }

  function crearRecurso() {
    abrirEditor(
      new URLSearchParams({
        archivo: `${nombreRecurso.trim()}.${tipoRecurso}`,
        tipo: tipoRecurso,
      }),
    )
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-de-creacion">
      <Typography.Title id="titulo-de-creacion" level={1} style={{ marginTop: 0 }}>
        {t('editor.create.title')}
      </Typography.Title>

      <Alert
        type="info"
        showIcon
        message={t('editor.create.introTitle')}
        description={t('editor.create.introBody')}
        style={{ marginBottom: 16 }}
      />

      <Radio.Group
        aria-label={t('editor.create.pathLabel')}
        value={camino}
        onChange={(evento) => setCamino(evento.target.value as Camino)}
        style={{ marginBottom: 16 }}
      >
        <Radio value="tarjeta">{t('editor.create.pathNewCard')}</Radio>
        <Radio value="servicio">{t('editor.create.pathExistingCard')}</Radio>
        <Radio value="recurso">{t('editor.create.pathNewResource')}</Radio>
      </Radio.Group>

      {camino === 'tarjeta' && (
        <Card title={t('editor.create.pathNewCard')} size="small" style={{ marginBottom: 16 }}>
          <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
            <div>
              <label htmlFor="nombre-de-la-tarjeta">{t('editor.create.cardName')}</label>
              <Input
                id="nombre-de-la-tarjeta"
                style={{ width: 220, display: 'block', marginTop: 8 }}
                placeholder="atareao"
                autoComplete="off"
                value={nombreTarjeta}
                onChange={(evento) => setNombreTarjeta(evento.target.value)}
              />
              <Typography.Text type="secondary">
                {t('editor.create.cardNameHint')}
              </Typography.Text>
              {tarjetaYaExiste && (
                <Alert
                  type="warning"
                  showIcon
                  message={t('editor.create.cardExistsTitle')}
                  description={t('editor.create.cardExistsBody')}
                  style={{ marginTop: 8 }}
                />
              )}
            </div>
            <div>
              <label htmlFor="nombre-del-primer-servicio">
                {t('editor.create.firstServiceName')}
              </label>
              <Input
                id="nombre-del-primer-servicio"
                style={{ width: 220, display: 'block', marginTop: 8 }}
                placeholder="web"
                autoComplete="off"
                value={nombreServicio}
                onChange={(evento) => setNombreServicio(evento.target.value)}
              />
            </div>
            <div>
              <Button
                type="primary"
                disabled={!tarjetaNuevaValida || !servicioValido}
                onClick={crearTarjetaNueva}
              >
                {t('editor.create.openInEditor')}
              </Button>
            </div>
          </Space>
        </Card>
      )}

      {camino === 'servicio' && (
        <Card title={t('editor.create.pathExistingCard')} size="small" style={{ marginBottom: 16 }}>
          <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
            {modelo.isPending && modelo.data === undefined ? (
              <Space size="small">
                <Spin size="small" aria-hidden="true" />
                <span role="status">{t('editor.create.loadingCards')}</span>
              </Space>
            ) : modelo.error !== null && modelo.data === undefined ? (
              <Alert
                type="error"
                showIcon
                message={t('editor.create.loadCardsFailed')}
                description={mensajeError(modelo.error)}
              />
            ) : tarjetasEtiquetadas.length === 0 ? (
              <Alert
                type="warning"
                showIcon
                message={t('editor.create.noLabelledCardsTitle')}
                description={t('editor.create.noLabelledCardsBody')}
              />
            ) : (
              <div>
                <label htmlFor="tarjeta-existente">{t('editor.create.existingCard')}</label>
                <Select<string>
                  id="tarjeta-existente"
                  aria-label={t('editor.create.existingCard')}
                  style={{ width: 260, display: 'block', marginTop: 8 }}
                  placeholder={t('editor.create.chooseCard')}
                  value={tarjetaValida ?? undefined}
                  options={tarjetasEtiquetadas.map((tarjeta) => ({
                    value: tarjeta.name,
                    label: tarjeta.name,
                  }))}
                  onChange={(valor) => setTarjetaElegida(valor)}
                />
              </div>
            )}
            <div>
              <label htmlFor="nombre-del-servicio">{t('editor.create.serviceName')}</label>
              <Input
                id="nombre-del-servicio"
                style={{ width: 220, display: 'block', marginTop: 8 }}
                placeholder="web"
                autoComplete="off"
                value={nombreServicio}
                onChange={(evento) => setNombreServicio(evento.target.value)}
              />
            </div>
            <div>
              <Button
                type="primary"
                disabled={tarjetaValida === null || !servicioValido}
                onClick={crearServicio}
              >
                {t('editor.create.openInEditor')}
              </Button>
            </div>
          </Space>
        </Card>
      )}

      {camino === 'recurso' && (
        <Card title={t('editor.create.pathNewResource')} size="small" style={{ marginBottom: 16 }}>
          <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
            <Typography.Paragraph type="secondary" style={{ margin: 0 }}>
              {t('editor.create.resourceHint')}
            </Typography.Paragraph>
            <div>
              <label htmlFor="tipo-del-recurso">{t('editor.create.resourceType')}</label>
              <Select<TipoDeRecurso>
                id="tipo-del-recurso"
                aria-label={t('editor.create.resourceType')}
                style={{ width: 220, display: 'block', marginTop: 8 }}
                value={tipoRecurso}
                options={TIPOS_DE_RECURSO.map((tipo) => ({ value: tipo, label: tipo }))}
                onChange={(valor) => setTipoRecurso(valor)}
              />
            </div>
            <div>
              <label htmlFor="nombre-del-recurso">{t('editor.create.resourceName')}</label>
              <Input
                id="nombre-del-recurso"
                style={{ width: 220, display: 'block', marginTop: 8 }}
                placeholder="web-data"
                autoComplete="off"
                value={nombreRecurso}
                onChange={(evento) => setNombreRecurso(evento.target.value)}
              />
            </div>
            <div>
              <Button type="primary" disabled={!recursoValido} onClick={crearRecurso}>
                {t('editor.create.openInEditor')}
              </Button>
            </div>
          </Space>
        </Card>
      )}

      <Link to="/">{t('editor.create.backToPanel')}</Link>
    </section>
  )
}
