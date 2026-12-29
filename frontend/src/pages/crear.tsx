import { useMemo, useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import { Alert, Card, Input, Radio, Select, Space, Spin, Typography } from 'antd'
import {
  ARCHIVO_DE_CONSTRUCCION,
  FormularioDeCreacion,
  IMAGEN_DE_EJEMPLO,
} from '../components/FormularioDeCreacion/FormularioDeCreacion'
import { mensajeDeError } from '../api/errores'
import { useCrearQuadlet } from '../hooks/useQuadlets'
import { useModelo } from '../hooks/useModelo'
import type { PeticionDeCreacion, TipoDeQuadlet } from '../types/api'

/** Los tres caminos de creación de la especificación. */
type Camino = 'tarjeta' | 'servicio' | 'recurso'

const CAMINOS: Camino[] = ['tarjeta', 'servicio', 'recurso']

/** Tipos de recurso: todo lo gobernado que no es un servicio. */
const TIPOS_DE_RECURSO: TipoDeQuadlet[] = ['volume', 'network', 'image', 'build']

function caminoValido(valor: string | null): Camino {
  return CAMINOS.includes(valor as Camino) ? (valor as Camino) : 'tarjeta'
}

function tipoDeRecursoValido(valor: string | null): TipoDeQuadlet {
  return TIPOS_DE_RECURSO.includes(valor as TipoDeQuadlet)
    ? (valor as TipoDeQuadlet)
    : 'volume'
}

/**
 * Plantilla mínima precargada del recurso según su tipo de arranque:
 * `volume` y `network` no tienen campos obligatorios, `.image` trae la
 * imagen de ejemplo y `.build` el archivo de construcción (su etiqueta
 * resultante se deriva del nombre al escribirlo).
 */
function plantillaDeRecurso(tipo: TipoDeQuadlet) {
  if (tipo === 'image') return { kind: tipo, image: IMAGEN_DE_EJEMPLO }
  if (tipo === 'build') return { kind: tipo, file: ARCHIVO_DE_CONSTRUCCION }
  return { kind: tipo }
}

/**
 * Página propia de creación, con los tres caminos: tarjeta nueva (nombre de
 * tarjeta y del primer servicio), servicio en una tarjeta existente elegida
 * de las descubiertas por etiqueta en el modelo, y recurso sin etiqueta.
 *
 * La forma es provisional y se dice: cada camino termina en el formulario
 * tipado con su plantilla mínima precargada porque el editor seguro es la
 * fase 2. La etiqueta `podpot.stack` va ya puesta en los dos primeros
 * caminos —sale del nombre de la tarjeta o de la elegida, no se escribe a
 * mano libre— y el recurso nace sin ella. Crear no arranca nada y la
 * plantilla no escribe `AutoUpdate=` hasta la fase 5.
 *
 * Los atajos del panel llegan por la URL: `?camino=servicio&tarjeta=<nombre>`
 * desde una tarjeta y `?camino=recurso` desde la zona de recursos (con
 * `&tipo=` opcional). Al crear con éxito, la mutación invalida el modelo y
 * se vuelve al panel con `?creada=<fichero>`: la principal precarga la
 * búsqueda con ese fichero y avisa, enseñando lo creado desde el modelo
 * refrescado, sin inventar estado. Al fallar se enseña el `error.message`
 * de la API —el 409 de nombre en uso incluido— y no se da nada por creado.
 */
export default function Crear() {
  const [parametros] = useSearchParams()
  const navegar = useNavigate()
  const modelo = useModelo()
  const creacion = useCrearQuadlet()

  const [camino, setCamino] = useState<Camino>(() => caminoValido(parametros.get('camino')))
  const [nombreTarjeta, setNombreTarjeta] = useState('')
  // La tarjeta preseleccionada por el atajo solo vale si el modelo la
  // descubre por etiqueta; hasta que el modelo carga no se descarta.
  const [tarjetaElegida, setTarjetaElegida] = useState<string | null>(() =>
    parametros.get('tarjeta'),
  )
  const [error, setError] = useState<string | null>(null)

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

  const alCrear = async (peticion: PeticionDeCreacion): Promise<boolean> => {
    setError(null)
    try {
      const creada = await creacion.mutateAsync(peticion)
      navegar(`/?creada=${encodeURIComponent(creada.file_name)}`)
      return true
    } catch (fallo) {
      // El mensaje de la API tal cual: un conflicto de nombre se enseña
      // igual que cualquier otro error y la creación no se da por buena.
      setError(mensajeDeError(fallo))
      return false
    }
  }

  const cambiarCamino = (nuevo: Camino) => {
    setCamino(nuevo)
    setError(null)
  }

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-de-creacion">
      <Typography.Title id="titulo-de-creacion" level={1} style={{ marginTop: 0 }}>
        Crear quadlet
      </Typography.Title>

      <Alert
        type="info"
        showIcon
        message="Formulario tipado provisional, no el editor"
        description="Esto es el formulario tipado provisional con plantillas mínimas: el editor seguro llega en la fase 2. Crear no arranca nada: guardar escribe el archivo y recarga systemd, y arrancar sigue siendo decisión tuya. La plantilla no escribe AutoUpdate= hasta la fase 5."
        style={{ marginBottom: 16 }}
      />

      {error !== null && (
        <Alert
          type="error"
          showIcon
          message="No se pudo crear la quadlet"
          description={error}
          style={{ marginBottom: 16 }}
        />
      )}

      <Radio.Group
        aria-label="Camino de creación"
        value={camino}
        onChange={(evento) => cambiarCamino(evento.target.value as Camino)}
        style={{ marginBottom: 16 }}
      >
        <Radio value="tarjeta">Tarjeta nueva</Radio>
        <Radio value="servicio">Servicio en tarjeta existente</Radio>
        <Radio value="recurso">Recurso nuevo</Radio>
      </Radio.Group>

      {camino === 'tarjeta' && (
        <Card title="Tarjeta nueva" size="small" style={{ marginBottom: 16 }}>
          <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
            <div>
              <label htmlFor="nombre-de-la-tarjeta">Nombre de la tarjeta</label>
              <Input
                id="nombre-de-la-tarjeta"
                style={{ width: 220, display: 'block', marginTop: 8 }}
                placeholder="atareao"
                autoComplete="off"
                value={nombreTarjeta}
                onChange={(evento) => setNombreTarjeta(evento.target.value)}
              />
              <Typography.Text type="secondary">
                El primer servicio nacerá con la etiqueta de esta tarjeta.
              </Typography.Text>
              {tarjetaYaExiste && (
                <Alert
                  type="warning"
                  showIcon
                  message="Esa tarjeta ya existe"
                  description="El servicio entrará en la tarjeta descubierta con ese nombre, no en una nueva."
                  style={{ marginTop: 8 }}
                />
              )}
            </div>
            <FormularioDeCreacion
              key="tarjeta"
              tiposDisponibles={['container']}
              etiquetaDeNombre="Nombre del primer servicio"
              valoresIniciales={{ kind: 'container', image: IMAGEN_DE_EJEMPLO }}
              stack={nombreTarjeta.trim() === '' ? undefined : nombreTarjeta}
              mostrarEtiqueta
              envioDeshabilitado={nombreTarjeta.trim() === ''}
              onCrear={alCrear}
              creando={creacion.isPending}
            />
          </Space>
        </Card>
      )}

      {camino === 'servicio' && (
        <Card title="Servicio en tarjeta existente" size="small" style={{ marginBottom: 16 }}>
          <Space direction="vertical" size="middle" style={{ display: 'flex' }}>
            {modelo.isPending && modelo.data === undefined ? (
              <Space size="small">
                <Spin size="small" aria-hidden="true" />
                <span role="status">Cargando las tarjetas descubiertas…</span>
              </Space>
            ) : modelo.error !== null && modelo.data === undefined ? (
              <Alert
                type="error"
                showIcon
                message="No se pudieron cargar las tarjetas descubiertas"
                description={mensajeDeError(modelo.error)}
              />
            ) : tarjetasEtiquetadas.length === 0 ? (
              <Alert
                type="warning"
                showIcon
                message="No hay tarjetas por etiqueta todavía"
                description="Un servicio nuevo solo puede entrar en una tarjeta descubierta por su etiqueta podpot.stack. Crea primero una tarjeta nueva."
              />
            ) : (
              <div>
                <label htmlFor="tarjeta-existente">Tarjeta existente</label>
                <Select<string>
                  id="tarjeta-existente"
                  aria-label="Tarjeta existente"
                  style={{ width: 260, display: 'block', marginTop: 8 }}
                  placeholder="Elige una tarjeta"
                  value={tarjetaValida ?? undefined}
                  options={tarjetasEtiquetadas.map((tarjeta) => ({
                    value: tarjeta.name,
                    label: tarjeta.name,
                  }))}
                  onChange={(valor) => setTarjetaElegida(valor)}
                />
              </div>
            )}
            <FormularioDeCreacion
              key="servicio"
              tiposDisponibles={['container']}
              etiquetaDeNombre="Nombre del servicio"
              valoresIniciales={{ kind: 'container', image: IMAGEN_DE_EJEMPLO }}
              stack={tarjetaValida ?? undefined}
              mostrarEtiqueta
              envioDeshabilitado={tarjetaValida === null}
              onCrear={alCrear}
              creando={creacion.isPending}
            />
          </Space>
        </Card>
      )}

      {camino === 'recurso' && (
        <Card title="Recurso nuevo" size="small" style={{ marginBottom: 16 }}>
          <Typography.Paragraph type="secondary">
            Un recurso nace sin etiqueta de tarjeta: lo referencia quien lo use.
          </Typography.Paragraph>
          <FormularioDeCreacion
            key="recurso"
            tiposDisponibles={TIPOS_DE_RECURSO}
            etiquetaDeNombre="Nombre del recurso"
            valoresIniciales={plantillaDeRecurso(tipoDeRecursoValido(parametros.get('tipo')))}
            onCrear={alCrear}
            creando={creacion.isPending}
          />
        </Card>
      )}

      <Link to="/">Volver al panel</Link>
    </section>
  )
}
