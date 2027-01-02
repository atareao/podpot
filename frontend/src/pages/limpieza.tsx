import { useEffect, useMemo, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { Alert, Button, Checkbox, Input, Modal, Space, Tag, Typography } from 'antd'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { ejecutarLimpieza, planLimpieza } from '../api/limpieza'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import { useIdioma } from '../i18n/Idioma'
import type { Clave, Idioma } from '../i18n/tipos'
import { localeDe } from '../i18n/traduccion'
import type { Traductor } from '../i18n/traduccion'
import { trabajoTerminado } from '../types/modelo'
import type {
  AvisoDeLimpieza,
  BloqueoDeLimpieza,
  ElementoDeLimpieza,
  PlanDeLimpieza,
} from '../types/limpieza'

const CATEGORIAS = new Set(['containers', 'images', 'build_cache', 'networks', 'volumes'])

/** Título de categoría conocido, o su identificador tal cual. */
function tituloDeCategoria(t: Traductor, categoria: string): string {
  return CATEGORIAS.has(categoria) ? t(`cleanup.category.${categoria}` as Clave) : categoria
}

/** MiB con un decimal y el separador del idioma vigente. */
function mib(bytes: number, idioma: Idioma): string {
  return new Intl.NumberFormat(localeDe(idioma), {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  }).format(bytes / 1024 / 1024)
}

function espacio(t: Traductor, idioma: Idioma, elemento: ElementoDeLimpieza): string {
  if (elemento.space.kind === 'estimated' && elemento.space.bytes !== undefined) {
    return t('cleanup.estimatedMib', { size: mib(elemento.space.bytes, idioma) })
  }
  if (elemento.space.kind === 'unknown') return t('cleanup.spaceUnknown')
  return t('cleanup.spaceNotApplicable')
}

/** Motivo de bloqueo traducido por código, con el mensaje
 * del servidor como respaldo para el resto. */
function textoBloqueo(t: Traductor, bloqueo: BloqueoDeLimpieza): string {
  if (bloqueo.code !== 'unmodelled_podman_arg' || bloqueo.file_name === undefined) {
    return bloqueo.message
  }
  const file = bloqueo.file_name
  switch (bloqueo.reason) {
    case 'argument_not_allowed':
      return bloqueo.argument === undefined
        ? t('cleanup.blocker.podmanArgPositional', { file })
        : t('cleanup.blocker.podmanArgNotAllowed', { file, argument: bloqueo.argument })
    case 'invalid_argument_value':
      return bloqueo.argument === undefined
        ? bloqueo.message
        : t('cleanup.blocker.podmanArgInvalidValue', { file, argument: bloqueo.argument })
    case 'ambiguous_tokenization':
      return t('cleanup.blocker.podmanArgsAmbiguous', { file })
    default:
      return bloqueo.message
  }
}

/** Aviso traducido por código, con respaldo del servidor. */
function textoAviso(t: Traductor, aviso: AvisoDeLimpieza): string {
  return aviso.code === 'podman_args_sys_admin'
    ? t('cleanup.warning.sysAdmin', { file: aviso.file_name })
    : aviso.message
}

function clave(elemento: ElementoDeLimpieza): string {
  return `${elemento.category}:${elemento.id}`
}

/**
 * Limpieza protegida: lista exacta por categoría, selección
 * por elemento sin limpiar todo, confirmación con lo
 * seleccionado y lo que se respeta, volúmenes con nombre
 * escrito y resultado por elemento esperando el trabajo.
 * El plan se pide bajo demanda, sin sondeo.
 */
export default function Limpieza() {
  const { t, mensajeError, idioma } = useIdioma()
  const queryClient = useQueryClient()
  const [parametros] = useSearchParams()
  const [seleccionGuardada, setSeleccionGuardada] = useState<{
    trabajoCerradoId: string | null
    mapa: Record<string, boolean>
  }>({ trabajoCerradoId: null, mapa: {} })
  const [nombresGuardados, setNombresGuardados] = useState<{
    trabajoCerradoId: string | null
    mapa: Record<string, string>
  }>({ trabajoCerradoId: null, mapa: {} })
  const [confirmando, setConfirmando] = useState(false)
  const [trabajoId, setTrabajoId] = useState<string | null>(null)
  const trabajos = useTrabajosEnVivo()
  const trabajo = trabajoId === null ? undefined : trabajos.trabajos.find((t) => t.id === trabajoId)
  const trabajoCerradoId =
    trabajo !== undefined && trabajoTerminado(trabajo) ? trabajo.id : null
  // La selección se deriva: la guardada antes de que el trabajo
  // cerrara deja de contar en cuanto este termina, sin limpiar
  // estado desde un efecto. Lo seleccionado después lleva la
  // identidad de ese trabajo cerrado y sí cuenta.
  const seleccion =
    trabajoCerradoId !== null && seleccionGuardada.trabajoCerradoId !== trabajoCerradoId
      ? {}
      : seleccionGuardada.mapa
  const nombres =
    trabajoCerradoId !== null && nombresGuardados.trabajoCerradoId !== trabajoCerradoId
      ? {}
      : nombresGuardados.mapa

  const consulta = useQuery({
    queryKey: ['limpieza', 'plan'],
    queryFn: () => planLimpieza(),
    refetchOnWindowFocus: false,
  })
  const plan: PlanDeLimpieza | undefined = consulta.data

  const seleccionados = useMemo(() => {
    if (plan === undefined) return []
    return plan.categories.flatMap((categoria) =>
      categoria.items.filter((item) => seleccion[clave(item)]),
    )
  }, [plan, seleccion])

  const volumenesSinNombre = seleccionados.filter(
    (item) => item.requires_typed_name && nombres[clave(item)] !== item.id,
  )

  const ejecutar = useMutation({
    mutationFn: () =>
      ejecutarLimpieza(
        seleccionados.map((item) => ({
          category: item.category,
          id: item.id,
          typed_name: item.requires_typed_name ? nombres[clave(item)] : undefined,
        })),
      ),
    onSuccess: (creado) => {
      setTrabajoId(creado.id)
      setConfirmando(false)
    },
  })

  useEffect(() => {
    if (trabajoCerradoId !== null) {
      void queryClient.invalidateQueries({ queryKey: ['limpieza', 'plan'] })
    }
  }, [trabajoCerradoId, queryClient])

  const error = consulta.error ?? ejecutar.error
  const necesitaReauth = error !== null && error !== undefined && esErrorDeReautenticacion(error)
  const totalEstimado = seleccionados.reduce(
    (suma, item) => suma + (item.space.kind === 'estimated' ? (item.space.bytes ?? 0) : 0),
    0,
  )
  const respetados = plan?.categories.reduce((suma, c) => suma + c.protected_count, 0) ?? 0

  return (
    <section className="podpot-pagina" aria-labelledby="titulo-limpieza">
      <div className="podpot-cabecera-de-pagina">
        <Typography.Title id="titulo-limpieza" level={1} style={{ marginTop: 0 }}>
          {t('shell.protectedCleanup')}
        </Typography.Title>
        <Link to="/" className="podpot-enlace-boton">
          {t('shell.backToQuadlets')}
        </Link>
      </div>
      <Typography.Paragraph type="secondary">
        {t('cleanup.intro')}
      </Typography.Paragraph>
      {parametros.get('reautenticado') !== null && (
        <Alert
          type="info"
          showIcon
          message={t('cleanup.reauthDone')}
          style={{ marginBottom: 16 }}
        />
      )}
      {error !== null && error !== undefined && (
        <Alert
          type="error"
          showIcon
          message={t('cleanup.failed')}
          description={mensajeError(error)}
          action={
            necesitaReauth ? (
              <Button
                size="small"
                onClick={() => irAReautenticar('/limpieza?reautenticado=1')}
              >
                {t('cleanup.reauthenticate')}
              </Button>
            ) : (
              <Button size="small" onClick={() => void consulta.refetch()}>
                {t('shell.retry')}
              </Button>
            )
          }
          style={{ marginBottom: 16 }}
        />
      )}
      {consulta.isPending && (
        <Typography.Paragraph>{t('cleanup.loadingPlan')}</Typography.Paragraph>
      )}
      {plan !== undefined && !plan.executable && (
        <Alert
          type="warning"
          showIcon
          message={t('cleanup.blocked')}
          description={plan.blockers.map((b) => textoBloqueo(t, b)).join(' ')}
        />
      )}
      {(plan?.image_blockers?.length ?? 0) > 0 && (
        <Alert
          type="warning"
          showIcon
          message={t('cleanup.imagesNotOffered')}
          description={plan?.image_blockers?.map((b) => b.message).join(' ')}
          style={{ marginBottom: 16 }}
        />
      )}
      {(plan?.warnings?.length ?? 0) > 0 && (
        <Alert
          type="warning"
          showIcon
          message={t('cleanup.warning.sysAdminTitle')}
          description={plan?.warnings?.map((a) => textoAviso(t, a)).join(' ')}
          style={{ marginBottom: 16 }}
        />
      )}
      {plan?.categories.map((categoria) => (
        <section
          key={categoria.id}
          aria-label={tituloDeCategoria(t, categoria.id)}
          style={{ marginBottom: 24 }}
        >
          <Typography.Title level={2}>{tituloDeCategoria(t, categoria.id)}</Typography.Title>
          <Typography.Paragraph type="secondary">
            {t('cleanup.offered', { count: categoria.items.length })};{' '}
            {t('cleanup.protected', { count: categoria.protected_count })}
            {categoria.estimated_bytes !== undefined
              ? `; ${t('cleanup.estimatedMib', { size: mib(categoria.estimated_bytes, idioma) })}`
              : ''}
            {categoria.unknown_count > 0
              ? `; ${t('cleanup.unknownSpaceCount', { count: categoria.unknown_count })}`
              : ''}
            .
          </Typography.Paragraph>
          {categoria.items.length === 0 ? (
            <Typography.Paragraph>{t('cleanup.emptyCategory')}</Typography.Paragraph>
          ) : (
            <Space direction="vertical" style={{ width: '100%' }}>
              {categoria.items.map((item) => (
                <div key={clave(item)}>
                  <Checkbox
                    checked={seleccion[clave(item)] ?? false}
                    disabled={!plan.executable}
                    onChange={(evento) =>
                      setSeleccionGuardada({
                        trabajoCerradoId,
                        mapa: { ...seleccion, [clave(item)]: evento.target.checked },
                      })
                    }
                  >
                    {item.name}
                  </Checkbox>{' '}
                  <Tag>{espacio(t, idioma, item)}</Tag>
                  <Typography.Text type="secondary"> {item.reason}</Typography.Text>
                  {item.requires_typed_name && seleccion[clave(item)] && (
                    <div style={{ marginTop: 8 }}>
                      <Alert
                        type="warning"
                        showIcon
                        message={t('cleanup.volumeDataLoss', { name: item.name })}
                        style={{ marginBottom: 8 }}
                      />
                      <Input
                        aria-label={t('cleanup.typeVolumeName', { name: item.name })}
                        placeholder={item.name}
                        value={nombres[clave(item)] ?? ''}
                        onChange={(evento) =>
                          setNombresGuardados({
                            trabajoCerradoId,
                            mapa: { ...nombres, [clave(item)]: evento.target.value },
                          })
                        }
                      />
                    </div>
                  )}
                </div>
              ))}
            </Space>
          )}
        </section>
      ))}
      {trabajo !== undefined && (
        <section aria-label={t('cleanup.resultLabel')} style={{ marginBottom: 24 }}>
          <Typography.Title level={2}>{t('cleanup.resultTitle')}</Typography.Title>
          <ul>
            {trabajo.elements.map((elemento) => (
              <li key={elemento.id}>
                {elemento.unit}: {elemento.status}
                {elemento.message !== undefined ? ` — ${elemento.message}` : ''}
              </li>
            ))}
          </ul>
        </section>
      )}
      <Space>
        <Button onClick={() => void consulta.refetch()}>{t('cleanup.refreshPlan')}</Button>
        <Button
          type="primary"
          danger
          disabled={seleccionados.length === 0 || volumenesSinNombre.length > 0 || ejecutar.isPending}
          onClick={() => setConfirmando(true)}
        >
          {t('cleanup.cleanSelected')}
        </Button>
      </Space>
      <Modal
        title={t('cleanup.confirmTitle')}
        open={confirmando}
        onCancel={() => setConfirmando(false)}
        onOk={() => ejecutar.mutate()}
        okText={t('cleanup.deleteSelected')}
        cancelText={t('cleanup.cancel')}
        confirmLoading={ejecutar.isPending}
      >
        <Typography.Paragraph>
          {t('cleanup.confirmDelete', { count: seleccionados.length })}
          {totalEstimado > 0
            ? t('cleanup.confirmEstimated', { size: mib(totalEstimado, idioma) })
            : ''}
          {t('cleanup.confirmProtected', { count: respetados })}
        </Typography.Paragraph>
        <ul>
          {seleccionados.map((item) => (
            <li key={clave(item)}>
              {tituloDeCategoria(t, item.category)}: {item.name}
            </li>
          ))}
        </ul>
      </Modal>
    </section>
  )
}
