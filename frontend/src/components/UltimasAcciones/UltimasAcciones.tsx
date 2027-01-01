import { Alert, Button, Spin, Tag, Typography } from 'antd'
import { useQuery } from '@tanstack/react-query'
import { obtenerUltimasAcciones } from '../../api/acciones'
import { claves } from '../../hooks/claves'
import { useIdioma } from '../../i18n/Idioma'
import type { Clave } from '../../i18n/tipos'

/** Acciones conocidas: su etiqueta llana vive en el diccionario. */
const ACCIONES = new Set([
  'start',
  'stop',
  'restart',
  'down',
  'down-plan',
  'build',
  'build-plan',
  'update',
  'update-plan',
  'create-content',
  'edit-content',
  'restore-content',
  'open-reference',
  'list-reference-backups',
  'edit-reference',
  'restore-reference',
  'move-card-plan',
  'move-card',
  'rename-card-plan',
  'rename-card',
  'delete-card-plan',
  'delete-entity-plan',
  'delete-card',
  'delete-entity',
  'delete-stop',
  'delete-file',
  'delete-reload',
  'delete-real-object',
  'cancel-job',
  'login',
  'reauth',
  'logout',
  'webhook',
  'terminal',
  'cleanup',
  'cleanup-plan',
  'settings-save',
  'auto-update-plan',
  'auto-update',
  'auto-update-default-apply-plan',
  'auto-update-default-apply',
  'timer-enable',
  'timer-disable',
  'timer-schedule',
  'timer-schedule-remove',
  'timer-run',
  'update-check',
  'update-check-dry-run',
  'update-check-periodic',
  'self-version-check',
  'update-global-plan',
  'update-global',
  'rollback-plan',
  'rollback',
  'rollback-discard-plan',
  'rollback-discard',
  'rollback-auto',
  'rollback-observation-cancel',
  'rollback-observation-expired',
  'rollback-observation-armed',
  'settings-language',
])

/** Resultados conocidos: su etiqueta llana vive en el diccionario. */
const RESULTADOS = new Set([
  'ok',
  'error',
  'blocked',
  'denied',
  'accepted',
  'partial',
  'cancelled',
  'already-absent',
  'available',
  'up_to_date',
  'not_checkable',
])

/**
 * La zona de últimas acciones de la pantalla principal: hora,
 * actor, acción, objetivo y resultado, con la fuente dicha.
 * Sin journal alcanzable enseña solo desde el arranque y lo
 * dice con el motivo y el montaje que falta, sin fingir
 * historia completa. Se refresca a mano y al terminar
 * acciones de la sesión —la página invalida su clave—, sin
 * sondeo: cada lectura lee el journal en el servidor.
 */
export function UltimasAcciones() {
  const { t, mensajeError, formatoFechaHora } = useIdioma()
  const consulta = useQuery({
    queryKey: claves.acciones,
    queryFn: ({ signal }) => obtenerUltimasAcciones(signal),
  })
  const datos = consulta.data

  return (
    <section aria-labelledby="titulo-ultimas-acciones" style={{ marginTop: 24 }}>
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title
          id="titulo-ultimas-acciones"
          level={2}
          style={{ marginTop: 0 }}
        >
          {t('home.lastActions')}
        </Typography.Title>
        <Button
          size="small"
          loading={consulta.isFetching}
          onClick={() => void consulta.refetch()}
        >
          {t('shell.refresh')}
        </Button>
      </div>

      {consulta.isPending && <Spin tip={t('home.lastActionsLoading')} />}

      {consulta.error !== null && (
        <Alert
          type="error"
          showIcon
          message={t('home.lastActionsError')}
          description={mensajeError(consulta.error)}
          action={
            <Button size="small" onClick={() => void consulta.refetch()}>
              {t('shell.retry')}
            </Button>
          }
        />
      )}

      {datos !== undefined && (
        <>
          <Typography.Paragraph type="secondary">
            {datos.source === 'journal'
              ? t('home.lastActionsFromJournal')
              : t('home.lastActionsFromBoot')}
          </Typography.Paragraph>

          {datos.journal.state === 'degraded' && (
            <Alert
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
              message={t('home.journalUnreachable')}
              description={
                <>
                  {datos.journal.reason !== undefined && (
                    <div>{datos.journal.reason}</div>
                  )}
                  {datos.journal.missing_mount !== undefined && (
                    <pre style={{ whiteSpace: 'pre-wrap', margin: '8px 0 0' }}>
                      {datos.journal.missing_mount}
                    </pre>
                  )}
                </>
              }
            />
          )}

          {datos.actions.length === 0 ? (
            <Typography.Paragraph>
              {t('home.lastActionsEmpty')}
            </Typography.Paragraph>
          ) : (
            <ul style={{ listStyle: 'none', margin: 0, padding: 0 }}>
              {datos.actions.map((accion) => (
                <li
                  key={accion.id}
                  style={{
                    display: 'flex',
                    flexWrap: 'wrap',
                    gap: '4px 12px',
                    alignItems: 'baseline',
                    padding: '8px 0',
                    borderBottom: '1px solid var(--ant-color-border-secondary)',
                  }}
                >
                  <Typography.Text type="secondary">
                    {formatoFechaHora(accion.timestamp_ms)}
                  </Typography.Text>
                  <Typography.Text strong>
                    {ACCIONES.has(accion.action) ? t(`home.action.${accion.action}` as Clave) : accion.action}
                  </Typography.Text>
                  <Typography.Text style={{ wordBreak: 'break-all' }}>
                    {accion.target}
                  </Typography.Text>
                  <Typography.Text type="secondary">
                    {accion.actor === 'sin-sesion' ? t('home.noSession') : accion.actor}
                  </Typography.Text>
                  <Tag
                    color={
                      accion.result === 'ok'
                        ? 'success'
                        : accion.result === 'denied' || accion.result === 'error'
                          ? 'error'
                          : 'default'
                    }
                  >
                    {RESULTADOS.has(accion.result) ? t(`home.result.${accion.result}` as Clave) : accion.result}
                  </Tag>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  )
}
