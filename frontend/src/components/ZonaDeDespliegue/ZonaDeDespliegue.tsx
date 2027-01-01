import { Alert, Button, Spin, Tag, Typography } from 'antd'
import { useQuery } from '@tanstack/react-query'
import { obtenerDespliegue } from '../../api/despliegue'
import { mensajeDeError } from '../../api/errores'
import { claves } from '../../hooks/claves'

/** El origen del generador en lenguaje llano. */
const ORIGEN_GENERADOR: Record<string, string> = {
  declared: 'declarado en el despliegue',
  detected: 'detectado en una ruta conocida',
  none: 'sin generador alcanzable',
}

/** Quién manda la identidad propia, en lenguaje llano. */
const ORIGEN_IDENTIDAD: Record<string, string> = {
  declared: 'manda la declarada',
  detected: 'manda la detectada',
  both: 'declarada y detectada coinciden',
  conflict: 'conflicto: se protege la unión',
  none: 'sin identificar',
}

/** El modo SELinux en lenguaje llano. */
const MODO_SELINUX: Record<string, string> = {
  enforcing: 'enforcing',
  permissive: 'permissive',
  absent: 'no se ve desde el contenedor',
  unknown: 'desconocido',
}

/**
 * La zona de despliegue de la pantalla principal: el
 * generador que juzga al guardar con su origen y versión,
 * la versión del servidor Podman con aviso si difieren, la
 * identidad propia resuelta diciendo quién manda y el modo
 * SELinux con su diagnóstico. Sin sondeo: se pide al montar
 * y al refrescar a mano, porque cada lectura resuelve la
 * identidad contra una foto fresca en el servidor.
 */
export function ZonaDeDespliegue() {
  const consulta = useQuery({
    queryKey: claves.despliegue,
    queryFn: ({ signal }) => obtenerDespliegue(signal),
  })
  const datos = consulta.data
  const generador = datos?.generator
  const identidad = datos?.self_identity

  return (
    <section aria-labelledby="titulo-despliegue" style={{ marginTop: 24 }}>
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title
          id="titulo-despliegue"
          level={2}
          style={{ marginTop: 0 }}
        >
          Despliegue
        </Typography.Title>
        <Button
          size="small"
          loading={consulta.isFetching}
          onClick={() => void consulta.refetch()}
        >
          Actualizar
        </Button>
      </div>

      {consulta.isPending && <Spin tip="Cargando el despliegue…" />}

      {consulta.error !== null && (
        <Alert
          type="error"
          showIcon
          message="No se pudo cargar el despliegue"
          description={mensajeDeError(consulta.error)}
          action={
            <Button size="small" onClick={() => void consulta.refetch()}>
              Reintentar
            </Button>
          }
        />
      )}

      {datos !== undefined && generador !== undefined && identidad !== undefined && (
        <>
          <Typography.Paragraph>
            Generador Quadlet:{' '}
            {generador.available ? (
              <>
                <Typography.Text code>{generador.path}</Typography.Text>{' '}
                <Tag>{ORIGEN_GENERADOR[generador.source] ?? generador.source}</Tag>{' '}
                versión {generador.version ?? 'desconocida'}
              </>
            ) : (
              <Tag color="warning">sin generador alcanzable: solo lectura</Tag>
            )}
          </Typography.Paragraph>
          {!generador.available && generador.message !== undefined && (
            <Alert
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
              message="El editor queda en solo lectura"
              description={generador.message}
            />
          )}
          <Typography.Paragraph>
            Podman del servidor: versión {datos.podman_version ?? 'desconocida'}
          </Typography.Paragraph>
          {datos.version_warning !== undefined && (
            <Alert
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
              message="El generador y el servidor difieren de versión"
              description={datos.version_warning}
            />
          )}
          <Typography.Paragraph>
            Identidad propia:{' '}
            <Tag
              color={
                identidad.status === 'conflict' || identidad.status === 'ambiguous'
                  ? 'warning'
                  : identidad.status === 'none'
                    ? 'error'
                    : 'success'
              }
            >
              {ORIGEN_IDENTIDAD[identidad.source] ?? identidad.source}
            </Tag>{' '}
            {identidad.message}
          </Typography.Paragraph>
          <Typography.Paragraph>
            SELinux: {MODO_SELINUX[datos.selinux.status] ?? datos.selinux.status}.{' '}
            {datos.selinux.message}
          </Typography.Paragraph>
        </>
      )}
    </section>
  )
}
