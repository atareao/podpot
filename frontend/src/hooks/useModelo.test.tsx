import type { ReactNode } from 'react'
import { act, renderHook } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { modeloDelPanel, servicioDelModelo } from '../../tests/fixtures'
import { claves } from './claves'
import { useModeloEnVivo } from './useModelo'

function montarConCaché() {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const envoltorio = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
  )
  const vista = renderHook(() => useModeloEnVivo(), { wrapper: envoltorio })
  return { cliente, ...vista }
}

beforeEach(() => {
  EventSourceFalso.reset()
})

describe('useModeloEnVivo', () => {
  it('abre una suscripción al canal del modelo', () => {
    const { unmount } = montarConCaché()
    expect(EventSourceFalso.instancias[0]!.url).toBe('/api/v1/model/stream')
    unmount()
  })

  it('al recibir un evento `model` reemplaza la instantánea en caché', () => {
    const { cliente, unmount } = montarConCaché()
    const instantanea = modeloDelPanel({
      services: [servicioDelModelo({ id: 'web.container' })],
    })

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('model', { data: instantanea })
    })

    expect(cliente.getQueryData(claves.modelo)).toEqual(instantanea)
    unmount()
  })

  it('ignora un evento sin envoltura y el evento por defecto', () => {
    const { cliente, unmount } = montarConCaché()

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('model', { inesperado: true })
      EventSourceFalso.instancias[0]!.emitir('message', { data: modeloDelPanel() })
    })

    expect(cliente.getQueryData(claves.modelo)).toBeUndefined()
    unmount()
  })

  it('cierra la suscripción al desmontar', () => {
    const { unmount } = montarConCaché()
    const fuente = EventSourceFalso.instancias[0]!
    expect(fuente.cerrado).toBe(false)
    unmount()
    expect(fuente.cerrado).toBe(true)
  })
})
