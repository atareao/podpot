import { Suspense, lazy } from 'react'
import type { CSSProperties } from 'react'
import { Route, Routes } from 'react-router-dom'
import { Button, ConfigProvider, Space, Spin, theme, Typography } from 'antd'
import { MoonOutlined, SunOutlined } from '@ant-design/icons'
import { ErrorBoundary } from './components/ErrorBoundary/ErrorBoundary'
import { SoloConSesion } from './components/SoloConSesion/SoloConSesion'
import { useCerrarSesion, useSesion } from './hooks/useSesion'
import { useTema } from './hooks/useTema'
import { capasDeTema } from './lib/capasDeTema'
import Unidades from './pages/unidades'
import Crear from './pages/crear'

/**
 * El editor va en ruta diferida: su código no entra en la primera
 * carga del panel y solo baja al abrirlo, como el terminal de dockrs.
 */
const Editor = lazy(() => import('./pages/editor'))
const Limpieza = lazy(() => import('./pages/limpieza'))
const Ajustes = lazy(() => import('./pages/ajustes'))
const Actualizaciones = lazy(() => import('./pages/actualizaciones'))

/**
 * Las rutas del panel, tras una cabecera fija con la marca, el usuario y el
 * control de salida. No hay barra lateral: el panel es la vista principal y
 * la creación vive en su propia ruta (`/crear`) y el editor en la suya
 * diferida (`/editar/<archivo>` y `/crear/editor`), sin formulario
 * siempre visible en la principal. El `BrowserRouter` vive en `main.tsx`; aquí solo
 * se dibuja la estructura y se envuelve todo en `ErrorBoundary` y en el
 * tema elegido.
 */
export default function App() {
  const { sesion } = useSesion()
  const cerrarSesion = useCerrarSesion()
  const { tema, alternarTema } = useTema()
  const capas = capasDeTema(tema)
  const variablesDeFondo = {
    '--podpot-fondo-pagina': capas.pagina,
    '--podpot-fondo-tarjeta': capas.tarjeta,
    '--podpot-fondo-elemento': capas.elemento,
  } as CSSProperties

  return (
    <ConfigProvider
      theme={{ algorithm: tema === 'dark' ? theme.darkAlgorithm : theme.defaultAlgorithm, cssVar: true }}
    >
      <div className="podpot-raiz" data-podpot-tema={tema} style={variablesDeFondo}>
      <header className="podpot-cabecera">
        <div className="podpot-cabecera__contenido">
          <Typography.Text strong className="podpot-marca">
            podpot
          </Typography.Text>
          <Space size="small" wrap className="podpot-cabecera__acciones">
            {sesion !== null && (
              <Typography.Text type="secondary" className="podpot-usuario">
                {sesion.email !== '' ? sesion.email : sesion.sub}
              </Typography.Text>
            )}
            <Button
              type="text"
              size="small"
              aria-label={tema === 'dark' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'}
              icon={tema === 'dark' ? <SunOutlined /> : <MoonOutlined />}
              onClick={alternarTema}
            />
            <Button size="small" onClick={() => cerrarSesion.mutate()}>
              Cerrar sesión
            </Button>
          </Space>
        </div>
      </header>

      <main className="podpot-contenido">
        <ErrorBoundary>
          <Routes>
            <Route
              path="/"
              element={
                <SoloConSesion>
                  <Unidades />
                </SoloConSesion>
              }
            />
            <Route
              path="/crear"
              element={
                <SoloConSesion>
                  <Crear />
                </SoloConSesion>
              }
            />
            <Route
              path="/editar/:archivo"
              element={
                <SoloConSesion>
                  <Suspense fallback={<Spin tip="Cargando el editor…" />}>
                    <Editor modo="editar" />
                  </Suspense>
                </SoloConSesion>
              }
            />
            <Route
              path="/editar-referencia/:entidad"
              element={
                <SoloConSesion>
                  <Suspense fallback={<Spin tip="Cargando el editor…" />}>
                    <Editor modo="referenciado" />
                  </Suspense>
                </SoloConSesion>
              }
            />
            <Route
              path="/crear/editor"
              element={
                <SoloConSesion>
                  <Suspense fallback={<Spin tip="Cargando el editor…" />}>
                    <Editor modo="crear" />
                  </Suspense>
                </SoloConSesion>
              }
            />
            <Route
              path="/limpieza"
              element={
                <SoloConSesion>
                  <Suspense fallback={<Spin tip="Cargando la limpieza…" />}>
                    <Limpieza />
                  </Suspense>
                </SoloConSesion>
              }
            />
            <Route
              path="/ajustes"
              element={
                <SoloConSesion>
                  <Suspense fallback={<Spin tip="Cargando los ajustes…" />}>
                    <Ajustes />
                  </Suspense>
                </SoloConSesion>
              }
            />
            <Route
              path="/actualizaciones"
              element={
                <SoloConSesion>
                  <Suspense fallback={<Spin tip="Cargando las actualizaciones…" />}>
                    <Actualizaciones />
                  </Suspense>
                </SoloConSesion>
              }
            />
            <Route
              path="*"
              element={
                <SoloConSesion>
                  <Unidades />
                </SoloConSesion>
              }
            />
          </Routes>
        </ErrorBoundary>
      </main>
      </div>
    </ConfigProvider>
  )
}
