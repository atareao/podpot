/**
 * Contrato que fijan estos tests para GREEN:
 * - `GrupoDeUnidades({ stack, unidades, onAccion?, onEditar?, onVerRegistros?, onBorrar? })`.
 * - La cabecera del grupo es un botón con `aria-expanded`, abierto por defecto.
 * - Dentro hay una tarjeta por unidad, con `file_name` visible, estado propio y
 *   acciones accesibles por `aria-label` (`Arrancar <file_name>`, `Editar …`, …).
 * - Orden determinista: principales (`container`/`pod`) antes que auxiliares
 *   (`volume`/`network`/`null`) y, dentro, por nombre.
 */

import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { unidad } from '../../../tests/fixtures'
import { GrupoDeUnidades } from './GrupoDeUnidades'

function montar(unidades: Parameters<typeof GrupoDeUnidades>[0]['unidades']) {
  const props = {
    stack: 'web',
    unidades,
    onAccion: vi.fn(),
    onEditar: vi.fn(),
    onVerRegistros: vi.fn(),
    onBorrar: vi.fn(),
  }
  return { ...props, ...render(<GrupoDeUnidades {...props} />) }
}

function ordenDeAcciones(): string[] {
  return screen
    .getAllByRole('button', { name: /^Arrancar .+\.(container|volume|network|pod)$/ })
    .map((boton) => boton.getAttribute('aria-label') ?? '')
}

/** Un stack `db` con cinco unidades, cuatro en marcha y una parada. */
function unidadesDelStack(estados: string[] = ['active', 'active', 'active', 'active', 'inactive']) {
  return estados.map((active_state, indice) =>
    unidad({
      name: `db-${indice}.service`,
      file_name: `db-${indice}.container`,
      stack: 'db',
      active_state: active_state as Parameters<typeof unidad>[0]['active_state'],
    }),
  )
}

function montarConBulk(
  estados?: string[],
  props: { enCurso?: string | null } = {},
) {
  const unidades = unidadesDelStack(estados)
  const onAccionEnLote = vi.fn()
  const vista = render(
    <GrupoDeUnidades stack="db" unidades={unidades} onAccionEnLote={onAccionEnLote} {...props} />,
  )
  return { unidades, onAccionEnLote, ...vista }
}

describe('GrupoDeUnidades', () => {
  it('pinta una tarjeta por unidad, con su file_name, su estado y sus acciones', () => {
    montar([
      unidad({ name: 'web.service', file_name: 'web.container', active_state: 'active' }),
      unidad({
        name: 'web-volume.service',
        file_name: 'web-volume.volume',
        kind: 'volume',
        active_state: 'failed',
      }),
    ])

    expect(screen.getByText('web.container')).toBeInTheDocument()
    expect(screen.getByText('web-volume.volume')).toBeInTheDocument()
    expect(screen.getByText('En ejecución')).toBeInTheDocument()
    expect(screen.getByText('Fallida')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Editar web.container' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Logs web.container' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Borrar web.container' })).toBeInTheDocument()
  })

  it('ordena las principales antes que las auxiliares, y luego por nombre', () => {
    montar([
      unidad({ name: 'zeta.service', file_name: 'zeta.container', stack: 'web' }),
      unidad({
        name: 'alpha-volume.service',
        file_name: 'alpha-volume.volume',
        kind: 'volume',
        stack: 'web',
      }),
      unidad({ name: 'beta.service', file_name: 'beta.container', stack: 'web' }),
    ])

    expect(ordenDeAcciones()).toEqual([
      'Arrancar beta.container',
      'Arrancar zeta.container',
      'Arrancar alpha-volume.volume',
    ])
  })

  it('expande y colapsa con el ratón, reflejando aria-expanded', async () => {
    const usuario = userEvent.setup()
    montar([unidad({ name: 'web.service', file_name: 'web.container', stack: 'web' })])

    const cabecera = screen.getByRole('button', { name: /web/i, expanded: true })
    expect(cabecera).toHaveAttribute('aria-expanded', 'true')
    expect(screen.getByRole('button', { name: 'Arrancar web.container' })).toBeInTheDocument()

    await usuario.click(cabecera)

    expect(cabecera).toHaveAttribute('aria-expanded', 'false')
    expect(screen.queryByRole('button', { name: 'Arrancar web.container' })).not.toBeInTheDocument()

    await usuario.click(cabecera)

    expect(cabecera).toHaveAttribute('aria-expanded', 'true')
    expect(screen.getByRole('button', { name: 'Arrancar web.container' })).toBeInTheDocument()
  })

  it('expande y colapsa con el teclado (Enter y Espacio)', async () => {
    const usuario = userEvent.setup()
    montar([unidad({ name: 'web.service', file_name: 'web.container', stack: 'web' })])
    const cabecera = screen.getByRole('button', { name: /web/i, expanded: true })

    cabecera.focus()
    await usuario.keyboard('{Enter}')
    expect(cabecera).toHaveAttribute('aria-expanded', 'false')

    await usuario.keyboard(' ')
    expect(cabecera).toHaveAttribute('aria-expanded', 'true')
  })

  it('mantiene la tarjeta en su sitio cuando solo cambia el estado por SSE', () => {
    const vista = montar([
      unidad({ name: 'web.service', file_name: 'web.container', active_state: 'active' }),
      unidad({
        name: 'web-volume.service',
        file_name: 'web-volume.volume',
        kind: 'volume',
        active_state: 'inactive',
      }),
    ])

    vista.rerender(
      <GrupoDeUnidades
        stack="web"
        unidades={[
          unidad({ name: 'web.service', file_name: 'web.container', active_state: 'failed' }),
          unidad({
            name: 'web-volume.service',
            file_name: 'web-volume.volume',
            kind: 'volume',
            active_state: 'inactive',
          }),
        ]}
        onAccion={vista.onAccion}
        onEditar={vista.onEditar}
        onVerRegistros={vista.onVerRegistros}
        onBorrar={vista.onBorrar}
      />,
    )

    expect(ordenDeAcciones()).toEqual([
      'Arrancar web.container',
      'Arrancar web-volume.volume',
    ])
    expect(screen.getByText('Fallida')).toBeInTheDocument()
  })

  it('deja las tarjetas como hijos accesibles directos del listado', () => {
    render(
      <div role="list" aria-label="Quadlets">
        <GrupoDeUnidades
          stack="web"
          unidades={[unidad({ name: 'web.service', file_name: 'web.container' })]}
          onAccion={vi.fn()}
        />
      </div>,
    )

    const lista = screen.getByRole('list', { name: 'Quadlets' })
    const tarjeta = screen.getByRole('listitem', { name: 'Unidad web.container' })
    const intermedios: Element[] = []
    for (
      let nodo: Element | null = tarjeta.parentElement;
      nodo !== null && nodo !== lista;
      nodo = nodo.parentElement
    ) {
      intermedios.push(nodo)
    }

    expect(intermedios.length).toBeGreaterThan(0)
    expect(intermedios.every((nodo) => nodo.getAttribute('role') === 'presentation')).toBe(true)
  })
})

describe('GrupoDeUnidades — cabecera de stack', () => {
  it('muestra el contador (4/5) y un indicador accesible con el estado parcial', () => {
    montarConBulk()

    expect(screen.getByText('(4/5)')).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveAttribute(
      'aria-label',
      'Stack db: 4 de 5 elementos en marcha, estado parcial',
    )
  })

  it('ofrece botones accesibles para arrancar y parar todo el stack', () => {
    montarConBulk()

    expect(
      screen.getByRole('button', { name: 'Arrancar todo en el stack db' }),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Parar todo en el stack db' })).toBeInTheDocument()
  })

  it('pasa todas las unidades del stack al handler en lote, con start o stop', async () => {
    const usuario = userEvent.setup()
    const { unidades, onAccionEnLote } = montarConBulk()

    await usuario.click(screen.getByRole('button', { name: 'Arrancar todo en el stack db' }))
    expect(onAccionEnLote).toHaveBeenCalledTimes(1)
    expect(onAccionEnLote).toHaveBeenCalledWith(unidades, 'start')

    await usuario.click(screen.getByRole('button', { name: 'Parar todo en el stack db' }))
    expect(onAccionEnLote).toHaveBeenCalledTimes(2)
    expect(onAccionEnLote).toHaveBeenLastCalledWith(unidades, 'stop')
  })

  it('deshabilita ambos controles mientras hay una operación en curso', () => {
    montarConBulk(undefined, { enCurso: 'db-0.service' })

    expect(screen.getByRole('button', { name: 'Arrancar todo en el stack db' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Parar todo en el stack db' })).toBeDisabled()
  })

  it('no deshabilita los controles por una acción en curso en otro stack', () => {
    montarConBulk(undefined, { enCurso: 'otro.service' })

    expect(screen.getByRole('button', { name: 'Arrancar todo en el stack db' })).toBeEnabled()
    expect(screen.getByRole('button', { name: 'Parar todo en el stack db' })).toBeEnabled()
  })

  it('pasa de (0/0) a (1/1) cuando el stack recibe su primera unidad', () => {
    const vista = montarConBulk([])
    expect(screen.getByText('(0/0)')).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveAttribute(
      'aria-label',
      'Stack db: 0 de 0 elementos en marcha, estado parado',
    )

    vista.rerender(
      <GrupoDeUnidades
        stack="db"
        unidades={[unidad({ name: 'db-0.service', file_name: 'db-0.container', stack: 'db' })]}
        onAccionEnLote={vista.onAccionEnLote}
      />,
    )

    expect(screen.getByText('(1/1)')).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveAttribute(
      'aria-label',
      'Stack db: 1 de 1 elementos en marcha, estado correcto',
    )
  })

  it('describe el indicador como correcto cuando todas están en marcha', () => {
    montarConBulk(['active', 'active', 'active', 'active', 'active'])

    expect(screen.getByRole('status')).toHaveAttribute(
      'aria-label',
      'Stack db: 5 de 5 elementos en marcha, estado correcto',
    )
    expect(screen.getByText('(5/5)')).toBeInTheDocument()
  })

  it('describe el indicador como parado cuando ninguna está en marcha', () => {
    montarConBulk(['inactive', 'failed', 'maintenance', 'inactive', 'deactivating'])

    expect(screen.getByRole('status')).toHaveAttribute(
      'aria-label',
      'Stack db: 0 de 5 elementos en marcha, estado parado',
    )
    expect(screen.getByText('(0/5)')).toBeInTheDocument()
  })

  it('la unidad protegida se marca y no se puede parar, editar ni borrar', async () => {
    const usuario = userEvent.setup()
    const { onAccion } = montar([
      unidad({
        name: 'podpot.service',
        file_name: 'podpot.container',
        stack: 'podpot',
        protected: true,
      }),
    ])

    expect(screen.getByText(/Unidad de podpot · protegida/)).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Parar podpot.container' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Editar podpot.container' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Borrar podpot.container' })).toBeDisabled()

    // Reiniciar pide confirmación avisando del corte del panel, y solo
    // entonces acciona.
    await usuario.click(screen.getByRole('button', { name: 'Reiniciar podpot.container' }))
    expect(await screen.findByText(/El panel se cortará/)).toBeInTheDocument()
    expect(onAccion).not.toHaveBeenCalled()
    await usuario.click(screen.getByRole('button', { name: 'Sí, reiniciar' }))
    expect(onAccion).toHaveBeenCalledWith(
      expect.objectContaining({ name: 'podpot.service' }),
      'restart',
    )
  })

  it('«Parar todo» no se habilita solo por la unidad protegida', () => {
    render(
      <GrupoDeUnidades
        stack="podpot"
        unidades={[
          unidad({
            name: 'podpot.service',
            file_name: 'podpot.container',
            stack: 'podpot',
            protected: true,
          }),
        ]}
        onAccionEnLote={vi.fn()}
      />,
    )

    expect(screen.getByRole('button', { name: 'Parar todo en el stack podpot' })).toBeDisabled()
  })
})
