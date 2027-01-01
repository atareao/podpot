import { Alert, Button, Spin, Tag, Typography } from 'antd'
import { useQuery } from '@tanstack/react-query'
import { obtenerDespliegue } from '../../api/despliegue'
import { claves } from '../../hooks/claves'
import { useIdioma } from '../../i18n/Idioma'
import type { Clave } from '../../i18n/tipos'

/** Orígenes y modos conocidos: su texto llano vive en el diccionario. */
const ORIGEN_GENERADOR = new Set(['declared', 'detected', 'none'])
const ORIGEN_IDENTIDAD = new Set(['declared', 'detected', 'both', 'conflict', 'none'])
const MODO_SELINUX = new Set(['absent', 'unknown'])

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
  const { t, mensajeError } = useIdioma()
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
          {t('home.deployment')}
        </Typography.Title>
        <Button
          size="small"
          loading={consulta.isFetching}
          onClick={() => void consulta.refetch()}
        >
          {t('shell.refresh')}
        </Button>
      </div>

      {consulta.isPending && <Spin tip={t('home.deploymentLoading')} />}

      {consulta.error !== null && (
        <Alert
          type="error"
          showIcon
          message={t('home.deploymentError')}
          description={mensajeError(consulta.error)}
          action={
            <Button size="small" onClick={() => void consulta.refetch()}>
              {t('shell.retry')}
            </Button>
          }
        />
      )}

      {datos !== undefined && generador !== undefined && identidad !== undefined && (
        <>
          <Typography.Paragraph>
            {t('home.generator')}{' '}
            {generador.available ? (
              <>
                <Typography.Text code>{generador.path}</Typography.Text>{' '}
                <Tag>{ORIGEN_GENERADOR.has(generador.source) ? t(`home.generatorOrigin.${generador.source}` as Clave) : generador.source}</Tag>{' '}
                {t('home.generatorVersion', { version: generador.version ?? t('home.unknownVersion') })}
              </>
            ) : (
              <Tag color="warning">{t('home.generatorUnavailable')}</Tag>
            )}
          </Typography.Paragraph>
          {!generador.available && generador.message !== undefined && (
            <Alert
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
              message={t('home.editorReadOnly')}
              description={generador.message}
            />
          )}
          <Typography.Paragraph>
            {t('home.podmanVersion', { version: datos.podman_version ?? t('home.unknownVersion') })}
          </Typography.Paragraph>
          {datos.version_warning !== undefined && (
            <Alert
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
              message={t('home.versionMismatch')}
              description={datos.version_warning}
            />
          )}
          <Typography.Paragraph>
            {t('home.selfIdentity')}{' '}
            <Tag
              color={
                identidad.status === 'conflict' || identidad.status === 'ambiguous'
                  ? 'warning'
                  : identidad.status === 'none'
                    ? 'error'
                    : 'success'
              }
            >
              {ORIGEN_IDENTIDAD.has(identidad.source) ? t(`home.identityOrigin.${identidad.source}` as Clave) : identidad.source}
            </Tag>{' '}
            {identidad.message}
          </Typography.Paragraph>
          <Typography.Paragraph>
            {t('home.selinux', { mode: MODO_SELINUX.has(datos.selinux.status) ? t(`home.selinuxMode.${datos.selinux.status}` as Clave) : datos.selinux.status })}{' '}
            {datos.selinux.message}
          </Typography.Paragraph>
        </>
      )}
    </section>
  )
}
