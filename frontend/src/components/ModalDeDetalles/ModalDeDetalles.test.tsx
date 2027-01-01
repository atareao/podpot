/**
 * Contrato que fijan estos tests para GREEN:
 * - `ModalDeDetalles({ abierto, unidad, detalle, cargando?, error?, onCerrar })`.
 * - Solo se muestran campos reales de `GET /api/v1/quadlets/{name}`: imagen,
 *   `container_name`, puertos, volúmenes, entornos, red/subred, tarjeta
 *   (`stack`), redes referenciadas y campos de `.build`.
 * - Con `error`, el modal sigue siendo cerrable y el panel de detrás sigue vivo.
 */

import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { unidad } from '../../../tests/fixtures'
import { ConIdioma } from '../../../tests/idioma'
import type { Idioma } from '../../i18n/tipos'
import { ModalDeDetalles } from './ModalDeDetalles'
import type { QuadletDetalle } from '../../types/api'

const detalle: QuadletDetalle = {
  name: 'web',
  kind: 'container',
  image: 'docker.io/library/nginx:1.27',
  container_name: 'web-container',
  publish_ports: ['8080:80', '8443:443'],
  volumes: ['datos:/var/lib/web'],
  environments: ['MODO=produccion'],
  network_name: 'web-red',
  subnet: '10.8.0.0/24',
  stack: 'atareao',
  networks: ['web.network'],
}

function montar(conError = false, idioma: Idioma = 'es') {
  const onCerrar = vi.fn()
  render(
    <ConIdioma idioma={idioma}>
      <button type="button">Panel de quadlets</button>
      <ModalDeDetalles
        abierto
        unidad={unidad({ name: 'web.service', file_name: 'web.container' })}
        detalle={conError ? null : detalle}
        error={conError ? 'No se pudo leer la definición de la quadlet' : null}
        onCerrar={onCerrar}
      />
    </ConIdioma>,
  )
  return { onCerrar }
}

describe('ModalDeDetalles', () => {
  it('muestra únicamente los campos que devuelve la API de detalle', () => {
    montar()
    const dialog = screen.getByRole('dialog')

    for (const valor of [
      'docker.io/library/nginx:1.27',
      'web-container',
      '8080:80',
      '8443:443',
      'datos:/var/lib/web',
      'MODO=produccion',
      'web-red',
      '10.8.0.0/24',
      'atareao',
      'web.network',
    ]) {
      expect(within(dialog).getByText(valor)).toBeInTheDocument()
    }

    // Etiquetas exactas: una regex suelta como /red/i casa a la vez con el
    // valor «web-red» y con la etiqueta «Redes referenciadas» del PR 5.
    expect(within(dialog).getByText('Imagen')).toBeInTheDocument()
    expect(within(dialog).getByText('Conexión')).toBeInTheDocument()
    expect(within(dialog).getByText('Redes referenciadas')).toBeInTheDocument()
    expect(within(dialog).getByText('Tarjeta (Label=podpot.stack)')).toBeInTheDocument()
  })

  it('muestra los campos mínimos de una .build', () => {
    render(
      <ConIdioma>
        <ModalDeDetalles
          abierto
          unidad={unidad({ name: 'app-build.service', file_name: 'app.build', kind: 'build' })}
          detalle={{
            name: 'app',
            kind: 'build',
            image_tag: 'localhost/app:2',
            file: 'Containerfile.web',
          }}
          error={null}
          onCerrar={vi.fn()}
        />
      </ConIdioma>,
    )

    const dialog = screen.getByRole('dialog')
    expect(within(dialog).getByText('Etiqueta de la imagen resultante')).toBeInTheDocument()
    expect(within(dialog).getByText('localhost/app:2')).toBeInTheDocument()
    expect(within(dialog).getByText('Archivo de construcción')).toBeInTheDocument()
    expect(within(dialog).getByText('Containerfile.web')).toBeInTheDocument()
  })

  it('usa el token de texto secundario con fallback accesible en las etiquetas de campo', () => {
    montar()

    const etiqueta = screen.getByText('Imagen')
    expect(etiqueta.getAttribute('style')).toContain('var(--ant-color-text-secondary, #595959)')
    expect(etiqueta.getAttribute('style')).not.toContain('#8c8c8c')
  })

  it('no presenta datos que el endpoint no expone', () => {
    montar()

    // queryAllByText y no queryByText: si un día casaran varios elementos,
    // la aserción debe fallar diciendo cuántos, no explotar por ambigua.
    expect(
      screen.queryAllByText(/health|healthcheck|estado de salud|labels|etiquetas|actualizaciones|updates/i),
    ).toHaveLength(0)
  })

  it('muestra el error de carga y permite cerrar sin romper el panel', async () => {
    const usuario = userEvent.setup()
    const { onCerrar } = montar(true)

    expect(screen.getByText('No se pudo leer la definición de la quadlet')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Panel de quadlets' })).toBeInTheDocument()

    const botonesDeCierre = screen.getAllByRole('button', { name: /cerrar|close/i })
    await usuario.click(botonesDeCierre[0]!)

    expect(onCerrar).toHaveBeenCalled()
    expect(screen.getByRole('button', { name: 'Panel de quadlets' })).toBeInTheDocument()
  })

  it('in English: title, field labels and close inside the dialog', () => {
    montar(false, 'en')
    const dialog = screen.getByRole('dialog')

    expect(
      within(dialog).getByText('Details of web.container'),
    ).toBeInTheDocument()
    expect(within(dialog).getByText('Image')).toBeInTheDocument()
    expect(within(dialog).getByText('Container name')).toBeInTheDocument()
    expect(within(dialog).getByText('Published ports')).toBeInTheDocument()
    expect(within(dialog).getByText('Connection')).toBeInTheDocument()
    expect(within(dialog).getByText('Card (Label=podpot.stack)')).toBeInTheDocument()
    expect(within(dialog).getByText('Referenced networks')).toBeInTheDocument()
    // La X de antd y el botón del pie se llaman igual en inglés:
    // se exige el del pie por su texto visible, no por el nombre.
    const cierres = within(dialog).getAllByRole('button', { name: 'Close' })
    expect(cierres.some((boton) => boton.textContent === 'Close')).toBe(true)
  })
})
