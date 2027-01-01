import { Alert, Button, Spin, Tag, Typography } from 'antd'
import { useQuery } from '@tanstack/react-query'
import { obtenerUltimasAcciones } from '../../api/acciones'
import { mensajeDeError } from '../../api/errores'
import { claves } from '../../hooks/claves'

/** La acción en lenguaje llano; lo desconocido se dice crudo. */
const ACCIONES: Record<string, string> = {
  start: 'Arranque',
  stop: 'Parada',
  restart: 'Reinicio',
  down: 'Down',
  'down-plan': 'Plan de Down',
  build: 'Build',
  'build-plan': 'Plan de Build',
  update: 'Update',
  'update-plan': 'Plan de Update',
  'create-content': 'Crear',
  'edit-content': 'Editar',
  'restore-content': 'Restaurar',
  'open-reference': 'Abrir referenciado',
  'list-reference-backups': 'Copias de referenciado',
  'edit-reference': 'Editar referenciado',
  'restore-reference': 'Restaurar referenciado',
  'move-card-plan': 'Plan de mover',
  'move-card': 'Mover servicio',
  'rename-card-plan': 'Plan de renombrar',
  'rename-card': 'Renombrar tarjeta',
  'delete-card-plan': 'Plan de borrado',
  'delete-entity-plan': 'Plan de borrado',
  'delete-card': 'Borrar tarjeta',
  'delete-entity': 'Borrar',
  'delete-stop': 'Parar para borrar',
  'delete-file': 'Borrar archivo',
  'delete-reload': 'Recarga tras borrar',
  'delete-real-object': 'Borrar objeto real',
  'cancel-job': 'Cancelar trabajo',
  login: 'Inicio de sesión',
  reauth: 'Reautenticación',
  logout: 'Cierre de sesión',
  webhook: 'Aviso webhook',
  terminal: 'Terminal',
  cleanup: 'Limpieza',
  'cleanup-plan': 'Plan de limpieza',
  'settings-save': 'Guardar ajustes',
  'auto-update-plan': 'Plan de política',
  'auto-update': 'Cambiar política',
  'auto-update-default-apply-plan': 'Plan de aplicar el defecto',
  'auto-update-default-apply': 'Aplicar el defecto',
  'timer-enable': 'Activar el temporizador',
  'timer-disable': 'Parar el temporizador',
  'timer-schedule': 'Cambiar la hora del temporizador',
  'timer-schedule-remove': 'Quitar la hora propia',
  'timer-run': 'Actualización inmediata',
  'update-check': 'Comprobar actualizaciones',
  'update-check-dry-run': 'Comprobación en seco',
  'update-check-periodic': 'Comprobación periódica',
  'self-version-check': 'Comprobar versión de podpot',
  'update-global-plan': 'Plan de actualización global',
  'update-global': 'Actualización global',
  'rollback-plan': 'Plan de vuelta atrás',
  rollback: 'Vuelta atrás',
  'rollback-discard-plan': 'Plan de descartar la vuelta atrás',
  'rollback-discard': 'Descartar la vuelta atrás',
  'rollback-auto': 'Vuelta atrás automática',
  'rollback-observation-cancel': 'Observación cancelada a mano',
  'rollback-observation-expired': 'Observación cerrada sin señal',
  'rollback-observation-armed': 'Observación armada',
}

/** El resultado en lenguaje llano; lo desconocido, crudo. */
const RESULTADOS: Record<string, string> = {
  ok: 'bien',
  error: 'error',
  blocked: 'bloqueada',
  denied: 'denegada',
  accepted: 'aceptada',
  partial: 'parcial',
  cancelled: 'cancelada',
  'already-absent': 'ya no estaba',
  available: 'disponible',
  up_to_date: 'al día',
  not_checkable: 'no comprobable',
}

function hora(timestampMs: number): string {
  return new Date(timestampMs).toLocaleString('es-ES', { hour12: false })
}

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
          Últimas acciones
        </Typography.Title>
        <Button
          size="small"
          loading={consulta.isFetching}
          onClick={() => void consulta.refetch()}
        >
          Actualizar
        </Button>
      </div>

      {consulta.isPending && <Spin tip="Cargando últimas acciones…" />}

      {consulta.error !== null && (
        <Alert
          type="error"
          showIcon
          message="No se pudieron cargar las últimas acciones"
          description={mensajeDeError(consulta.error)}
          action={
            <Button size="small" onClick={() => void consulta.refetch()}>
              Reintentar
            </Button>
          }
        />
      )}

      {datos !== undefined && (
        <>
          <Typography.Paragraph type="secondary">
            {datos.source === 'journal'
              ? 'Desde el journal de podpot.'
              : 'Solo desde el arranque de podpot: el journal no se alcanza.'}
          </Typography.Paragraph>

          {datos.journal.state === 'degraded' && (
            <Alert
              type="warning"
              showIcon
              style={{ marginBottom: 16 }}
              message="Journal no alcanzable"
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
              Sin acciones registradas en esta ventana. Antes del arranque
              puede haber historia que aquí no se ve.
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
                    {hora(accion.timestamp_ms)}
                  </Typography.Text>
                  <Typography.Text strong>
                    {ACCIONES[accion.action] ?? accion.action}
                  </Typography.Text>
                  <Typography.Text style={{ wordBreak: 'break-all' }}>
                    {accion.target}
                  </Typography.Text>
                  <Typography.Text type="secondary">
                    {accion.actor === 'sin-sesion' ? 'sin sesión' : accion.actor}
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
                    {RESULTADOS[accion.result] ?? accion.result}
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
