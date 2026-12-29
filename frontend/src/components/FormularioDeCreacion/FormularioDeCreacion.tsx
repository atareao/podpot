import { useRef } from 'react'
import { Button, Form, Input, Select, Space } from 'antd'
import type { PeticionDeCreacion, TipoDeQuadlet } from '../../types/api'

/**
 * Etiquetas del selector de tipo, con su extensión a la vista.
 *
 * Se declara como `Record<TipoDeQuadlet, string>`: si se añade una variante al
 * tipo, TypeScript exige aquí su etiqueta en vez de dejar el desplegable cojo.
 * El orden de las claves es el de inserción, que es el que verá el usuario.
 */
const ETIQUETAS: Record<TipoDeQuadlet, string> = {
  container: 'Contenedor (.container)',
  volume: 'Volumen (.volume)',
  network: 'Red (.network)',
  image: 'Imagen (.image)',
  build: 'Construcción (.build)',
}

/** Los cinco tipos gobernados, en el orden del selector. */
const TODOS_LOS_TIPOS = Object.keys(ETIQUETAS) as TipoDeQuadlet[]

/**
 * Imagen de ejemplo de las plantillas mínimas de `.container` y `.image`.
 * Es un punto de partida editable, no una elección del panel por el usuario.
 */
export const IMAGEN_DE_EJEMPLO = 'docker.io/library/nginx:latest'

/** Archivo de construcción de la plantilla mínima de `.build`. */
export const ARCHIVO_DE_CONSTRUCCION = 'Containerfile'

/** Valores tal y como los recoge el formulario (planos, sin anidar). */
export interface ValoresDeFormulario {
  kind: TipoDeQuadlet
  name: string
  image?: string
  image_tag?: string
  file?: string
}

export interface FormularioDeCreacionProps {
  /**
   * Crea o guarda la quadlet con la API. Devuelve `true` si salió bien: solo
   * entonces se limpia el formulario, para no perder lo escrito si hubo un error.
   */
  onCrear: (peticion: PeticionDeCreacion) => Promise<boolean> | boolean
  /** Mientras hay una operación en curso: el botón se bloquea. */
  creando?: boolean
  /**
   * Valores de arranque del formulario: la plantilla mínima precargada al
   * crear, o el tipo y los campos leídos al editar. Sin ellos, un
   * `.container` vacío.
   */
  valoresIniciales?: Partial<ValoresDeFormulario>
  /** Etiqueta del botón de envío (`Crear` por defecto; `Guardar` al editar). */
  etiquetaDeEnvio?: string
  /**
   * Bloquea tipo y nombre: al editar, la identidad de la quadlet no se toca
   * —renombrarla es `InvalidName` en la API— y el tipo decide qué campos se piden.
   */
  identidadFija?: boolean
  /** Acción de cancelar; solo se pinta si se pasa (modo edición). */
  alCancelar?: () => void
  /**
   * Tipos que el selector ofrece. La página de creación acota por camino
   * (servicio: solo `.container`; recurso: los otros cuatro); con un solo
   * tipo el selector se desactiva, que no hay nada que elegir.
   */
  tiposDisponibles?: TipoDeQuadlet[]
  /** Etiqueta del campo de nombre (`Nombre` por defecto). */
  etiquetaDeNombre?: string
  /**
   * Tarjeta a la que pertenecerá el servicio: viaja como `stack` del
   * borrador y se enseña ya puesta como `Label=podpot.stack=<nombre>`, sin
   * editarla a mano libre. La decide el camino de creación (el nombre de la
   * tarjeta nueva o la tarjeta existente elegida) o la definición leída al
   * editar; un recurso no la lleva.
   */
  stack?: string
  /**
   * Enseña la etiqueta de tarjeta aunque aún no tenga valor (tarjeta nueva
   * sin nombre todavía): el hueco se ve y se rellena al escribir el nombre.
   */
  mostrarEtiqueta?: boolean
  /**
   * Bloquea el envío sin fingir una operación en curso: falta algo que el
   * formulario no recoge (el nombre de la tarjeta, la tarjeta elegida) y
   * quien lo usa ya lo explica junto al formulario.
   */
  envioDeshabilitado?: boolean
}

/**
 * Compone el cuerpo plano de la petición desde los valores del formulario.
 *
 * El cliente **nunca** manda contenido de fichero ni nada anidado: solo los
 * campos del contrato de cada tipo. Un campo de más lo rechazaría el
 * `deny_unknown_fields` del backend con un `400`. La etiqueta de tarjeta
 * solo viaja en `.container`: un recurso nace sin ella.
 */
function construirPeticion(
  valores: ValoresDeFormulario,
  stack: string | undefined,
): PeticionDeCreacion {
  const peticion: PeticionDeCreacion = { name: valores.name.trim(), kind: valores.kind }
  if (valores.kind === 'container') {
    peticion.image = valores.image?.trim()
    const tarjeta = stack?.trim()
    if (tarjeta !== undefined && tarjeta !== '') peticion.stack = tarjeta
  } else if (valores.kind === 'image') {
    peticion.image = valores.image?.trim()
  } else if (valores.kind === 'build') {
    peticion.image_tag = valores.image_tag?.trim()
    peticion.file = valores.file?.trim()
  }
  return peticion
}

/** Etiqueta resultante que la plantilla de `.build` deriva del nombre. */
function etiquetaDerivada(nombre: string): string {
  return `localhost/${nombre.trim()}:latest`
}

/**
 * Formulario tipado provisional para crear una quadlet —y, con
 * `valoresIniciales`/`identidadFija`, para editar una existente—.
 *
 * No es el editor: el editor seguro llega en la fase 2, y la página de
 * creación lo dice. Aquí solo viven los campos mínimos de cada tipo, con
 * su plantilla precargada: `.container` y `.image` piden imagen, `.build`
 * pide archivo y etiqueta resultante, y `volume` y `network` se conforman
 * con el nombre. Al cambiar de tipo, la plantilla del tipo nuevo rellena
 * los campos vacíos sin pisar lo escrito.
 *
 * Presentacional respecto a React Query: quien lo usa conecta la mutación,
 * avisa del resultado y refresca el modelo.
 */
export function FormularioDeCreacion({
  onCrear,
  creando = false,
  valoresIniciales,
  etiquetaDeEnvio = 'Crear',
  identidadFija = false,
  alCancelar,
  tiposDisponibles = TODOS_LOS_TIPOS,
  etiquetaDeNombre = 'Nombre',
  stack,
  mostrarEtiqueta = false,
  envioDeshabilitado = false,
}: FormularioDeCreacionProps) {
  const [formulario] = Form.useForm<ValoresDeFormulario>()
  // El tipo manda en los campos visibles: se observa y el resto del formulario
  // se adapta sin duplicar el estado en un `useState` que podría desincronizarse.
  const kind = Form.useWatch('kind', formulario) ?? valoresIniciales?.kind ?? 'container'
  // Última etiqueta resultante derivada del nombre: mientras el campo siga
  // llevando ese valor (o esté vacío), renombrar vuelve a derivarla; en
  // cuanto el usuario escribe la suya, deja de tocarse.
  const etiquetaDerivadaAnterior = useRef<string | null>(null)

  const opciones = tiposDisponibles.map((tipo) => ({ value: tipo, label: ETIQUETAS[tipo] }))

  /**
   * Plantilla mínima al cambiar de tipo o de nombre, en el propio evento:
   * rellena solo campos vacíos —o la etiqueta derivada, que sigue al
   * nombre— y nunca pisa lo que el usuario escribió.
   */
  const alCambiarValores = (
    cambiados: Partial<ValoresDeFormulario>,
    todos: ValoresDeFormulario,
  ) => {
    if (identidadFija) return
    const relleno: Partial<ValoresDeFormulario> = {}
    if (
      (todos.kind === 'container' || todos.kind === 'image') &&
      cambiados.kind !== undefined &&
      (todos.image === undefined || todos.image.trim() === '')
    ) {
      relleno.image = IMAGEN_DE_EJEMPLO
    }
    if (todos.kind === 'build') {
      // Solo al llegar al tipo: si se rellenara también al vaciar el campo,
      // no se podría borrar para escribir otro valor.
      if (
        cambiados.kind !== undefined &&
        (todos.file === undefined || todos.file.trim() === '')
      ) {
        relleno.file = ARCHIVO_DE_CONSTRUCCION
      }
      const nombre = todos.name?.trim() ?? ''
      const actual = todos.image_tag?.trim() ?? ''
      if (
        (cambiados.kind !== undefined || cambiados.name !== undefined) &&
        nombre !== '' &&
        (actual === '' || actual === etiquetaDerivadaAnterior.current)
      ) {
        const derivada = etiquetaDerivada(nombre)
        relleno.image_tag = derivada
        etiquetaDerivadaAnterior.current = derivada
      }
    }
    if (Object.keys(relleno).length > 0) formulario.setFieldsValue(relleno)
  }

  const alEnviar = async (valores: ValoresDeFormulario) => {
    const guardada = await onCrear(construirPeticion(valores, stack))
    if (guardada) {
      etiquetaDerivadaAnterior.current = null
      formulario.resetFields()
    }
  }

  const tarjeta = stack?.trim() ?? ''

  return (
    <Form<ValoresDeFormulario>
      form={formulario}
      layout="vertical"
      initialValues={{ kind: tiposDisponibles[0] ?? 'container', ...valoresIniciales }}
      onFinish={(valores) => void alEnviar(valores)}
      onValuesChange={alCambiarValores}
    >
      <Space size="middle" wrap align="start">
        <Form.Item name="kind" label="Tipo de quadlet">
          <Select
            style={{ width: 220 }}
            options={opciones}
            disabled={identidadFija || tiposDisponibles.length === 1}
          />
        </Form.Item>

        <Form.Item
          name="name"
          label={etiquetaDeNombre}
          rules={[{ required: true, whitespace: true, message: 'Introduce un nombre' }]}
        >
          <Input
            style={{ width: 220 }}
            placeholder="web"
            autoComplete="off"
            disabled={identidadFija}
          />
        </Form.Item>

        {(kind === 'container' || kind === 'image') && (
          <Form.Item
            name="image"
            label="Imagen"
            rules={[{ required: true, whitespace: true, message: 'Introduce una imagen' }]}
          >
            <Input
              style={{ width: 320 }}
              placeholder={IMAGEN_DE_EJEMPLO}
              autoComplete="off"
            />
          </Form.Item>
        )}

        {kind === 'build' && (
          <>
            <Form.Item
              name="file"
              label="Archivo de construcción (File)"
              rules={[
                {
                  required: true,
                  whitespace: true,
                  message: 'Introduce el archivo de construcción',
                },
              ]}
            >
              <Input
                style={{ width: 220 }}
                placeholder={ARCHIVO_DE_CONSTRUCCION}
                autoComplete="off"
              />
            </Form.Item>

            <Form.Item
              name="image_tag"
              label="Etiqueta de la imagen resultante (ImageTag)"
              rules={[
                {
                  required: true,
                  whitespace: true,
                  message: 'Introduce la etiqueta de la imagen resultante',
                },
              ]}
            >
              <Input
                style={{ width: 320 }}
                placeholder="localhost/web:latest"
                autoComplete="off"
              />
            </Form.Item>
          </>
        )}

        {kind === 'container' && (mostrarEtiqueta || tarjeta !== '') && (
          <Form.Item label="Etiqueta de tarjeta">
            <Input
              style={{ width: 320 }}
              aria-label="Etiqueta de tarjeta"
              value={
                tarjeta !== '' ? `Label=podpot.stack=${tarjeta}` : 'Label=podpot.stack=…'
              }
              disabled
            />
          </Form.Item>
        )}
      </Space>

      <Form.Item style={{ marginBottom: 0 }}>
        <Space size="small">
          <Button
            type="primary"
            htmlType="submit"
            loading={creando}
            disabled={envioDeshabilitado}
          >
            {etiquetaDeEnvio}
          </Button>
          {alCancelar !== undefined && (
            <Button htmlType="button" onClick={alCancelar} disabled={creando}>
              Cancelar
            </Button>
          )}
        </Space>
      </Form.Item>
    </Form>
  )
}
