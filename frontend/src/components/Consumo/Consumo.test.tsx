import type { ReactElement } from 'react'
import { render as renderBase, screen, within } from '@testing-library/react'
import { ConIdioma } from '../../../tests/idioma'
import { Consumo } from './Consumo'

/** Monta en español fijo, como afirma la suite de la casa. */
function render(ui: ReactElement) {
  return renderBase(<ConIdioma>{ui}</ConIdioma>)
}

describe('Consumo', () => {
  it('enseña cifras, parcial con conteo y gráfica con resumen', () => {
    render(
      <Consumo
        contexto="la tarjeta web"
        cpuPercent={12.34}
        memoryBytes={26 * 1024 * 1024}
        memoryLimitBytes={512 * 1024 * 1024}
        parcial={{ enMarcha: 3, conMuestra: 2, conCpu: 2 }}
        historia={[
          { cpu_percent: 10, memory_bytes: 20 * 1024 * 1024 },
          { cpu_percent: 20, memory_bytes: 26 * 1024 * 1024 },
          {},
          { cpu_percent: 5, memory_bytes: 22 * 1024 * 1024 },
        ]}
        conGrafica
      />,
    )

    const grupo = screen.getByRole('group', {
      name: 'Consumo de la tarjeta web',
    })
    expect(within(grupo).getByText('12,3 %')).toBeInTheDocument()
    expect(within(grupo).getByText('26,0 MiB')).toBeInTheDocument()
    expect(within(grupo).getByText(/de 512,0 MiB/)).toBeInTheDocument()
    expect(
      within(grupo).getByText(
        'Parcial: 2 de 3 servicios con muestra, 2 con CPU',
      ),
    ).toBeInTheDocument()
    const grafica = within(grupo).getByRole('img', {
      name: /Consumo de la tarjeta web en los últimos 2 minutos/,
    })
    expect(grafica.getAttribute('aria-label')).toContain(
      'máximo de CPU 20,0 %',
    )
    expect(grafica.getAttribute('aria-label')).toContain(
      'parcial, 2 de 3 servicios con muestra, 2 con CPU',
    )
    // El hueco corta: dos tramos de CPU y el punto suelto marcado.
    expect(grafica.querySelectorAll('polyline')).toHaveLength(2)
    expect(grafica.querySelectorAll('circle')).toHaveLength(2)
  })

  it('ausencia con guion y motivo, nunca cero', () => {
    render(
      <Consumo
        contexto="db.container"
        motivo="contenedor parado: no hay consumo que medir"
      />,
    )

    const grupo = screen.getByRole('group', {
      name: 'Consumo de db.container',
    })
    expect(within(grupo).getAllByText('—')).toHaveLength(2)
    expect(
      within(grupo).getByText(
        'contenedor parado: no hay consumo que medir',
      ),
    ).toBeInTheDocument()
    expect(within(grupo).queryByText('0,0 %')).not.toBeInTheDocument()
  })

  it('primera muestra: memoria ya y CPU pendiente dicha', () => {
    render(
      <Consumo
        contexto="web.container"
        memoryBytes={1024 * 1024}
        motivo="primera muestra: la CPU llega con la siguiente"
      />,
    )

    const grupo = screen.getByRole('group', {
      name: 'Consumo de web.container',
    })
    expect(within(grupo).getByText('1,0 MiB')).toBeInTheDocument()
    expect(within(grupo).getByText(/pendiente/)).toBeInTheDocument()
    expect(
      within(grupo).getByText(
        'primera muestra: la CPU llega con la siguiente',
      ),
    ).toBeInTheDocument()
  })

  it('esperando la primera lectura no enseña cifras viejas', () => {
    render(<Consumo contexto="la tarjeta web" esperando conGrafica />)

    const grupo = screen.getByRole('group', {
      name: 'Consumo de la tarjeta web',
    })
    expect(
      within(grupo).getByText('Esperando la primera lectura de consumo…'),
    ).toBeInTheDocument()
    expect(within(grupo).queryByRole('img')).not.toBeInTheDocument()
  })

  it('en inglés: cifras con punto decimal, parcial y resumen', () => {
    renderBase(
      <ConIdioma idioma="en">
        <Consumo
          contexto="the web card"
          cpuPercent={12.34}
          memoryBytes={26 * 1024 * 1024}
          memoryLimitBytes={512 * 1024 * 1024}
          parcial={{ enMarcha: 3, conMuestra: 2, conCpu: 2 }}
          historia={[
            { cpu_percent: 10, memory_bytes: 20 * 1024 * 1024 },
            { cpu_percent: 20, memory_bytes: 26 * 1024 * 1024 },
          ]}
          conGrafica
        />
      </ConIdioma>,
    )

    const grupo = screen.getByRole('group', {
      name: 'Usage for the web card',
    })
    expect(within(grupo).getByText('12.3 %')).toBeInTheDocument()
    expect(within(grupo).getByText('26.0 MiB')).toBeInTheDocument()
    expect(within(grupo).getByText(/of 512\.0 MiB/)).toBeInTheDocument()
    expect(
      within(grupo).getByText(
        'Partial: 2 of 3 running services with a sample, 2 with CPU',
      ),
    ).toBeInTheDocument()
    expect(
      within(grupo).getByText(
        'Last 2 minutes · CPU max. 20.0 % · Memory max. 26.0 MiB',
      ),
    ).toBeInTheDocument()
    const grafica = within(grupo).getByRole('img', {
      name: 'Usage for the web card over the last 2 minutes: CPU now 12.3 %; CPU maximum 20.0 %; memory now 26.0 MiB; memory maximum 26.0 MiB; partial, 2 of 3 running services with a sample, 2 with CPU',
    })
    expect(grafica).toBeInTheDocument()
  })
})
