import { Component } from 'react'
import type { ErrorInfo, ReactNode } from 'react'

export interface ErrorBoundaryProps {
  children: ReactNode
  /**
   * Textos en el idioma vigente, pasados desde el shell.
   * Sin ellos —montaje fuera del proveedor de idioma— el
   * respaldo es fijo bilingüe es/en: este envoltorio tiene
   * que pintar aunque el proveedor sea lo que falló.
   */
  textos?: { titulo: string; reintentar: string }
}

interface ErrorBoundaryState {
  error: Error | null
}

/** Envoltorio que evita que un fallo de render deje el panel en blanco. */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { error: null }

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error }
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    // React ya registra el error; el detalle queda aquí por si se instrumenta.
    void error
    void info
  }

  private reintentar = (): void => {
    this.setState({ error: null })
  }

  render(): ReactNode {
    if (this.state.error !== null) {
      return (
        <div role="alert" style={{ padding: 24 }}>
          <p>
            {this.props.textos?.titulo ??
              'No se pudo mostrar esta vista. Puede volver a intentarlo. / This view could not be shown. You can try again.'}
          </p>
          <button type="button" onClick={this.reintentar}>
            {this.props.textos?.reintentar ?? 'Reintentar / Retry'}
          </button>
        </div>
      )
    }
    return this.props.children
  }
}
