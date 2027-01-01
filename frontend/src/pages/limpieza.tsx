import { useEffect, useMemo, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { Alert, Button, Checkbox, Input, Modal, Space, Tag, Typography } from 'antd'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { ejecutarLimpieza, planLimpieza } from '../api/limpieza'
import { mensajeDeError } from '../api/errores'
import { esErrorDeReautenticacion } from '../api/envelope'
import { irAReautenticar } from '../api/sesion'
import { useTrabajosEnVivo } from '../hooks/useTrabajosEnVivo'
import { trabajoTerminado } from '../types/modelo'
import type { ElementoDeLimpieza, PlanDeLimpieza } from '../types/limpieza'

const TITULOS: Record<string, string> = {
  containers: 'Contenedores parados',
  images: 'Imágenes sin referencia',
  build_cache: 'Caché de construcción',
  networks: 'Redes',
  volumes: 'Volúmenes',
}

function espacio(elemento: ElementoDeLimpieza): string {
  if (elemento.space.kind === 'estimated' && elemento.space.bytes !== undefined) {
    return `${(elemento.space.bytes / 1024 / 1024).toFixed(1).replace('.', ',')} MiB estimados`
  }
  if (elemento.space.kind === 'unknown') return 'espacio desconocido'
  return 'espacio no aplicable'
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
          Limpieza protegida
        </Typography.Title>
        <Link to="/" className="podpot-enlace-boton">
          Volver a Quadlets
        </Link>
      </div>
      <Typography.Paragraph type="secondary">
        Solo huérfanos reales: lo que un Quadlet referencia queda fuera corra o
        no corra. Cada categoría enseña su lista exacta; no hay limpiar todo.
      </Typography.Paragraph>
      {parametros.get('reautenticado') !== null && (
        <Alert
          type="info"
          showIcon
          message="Reautenticación hecha: revisa la lista y confirma de nuevo; nada se ejecutó solo."
          style={{ marginBottom: 16 }}
        />
      )}
      {error !== null && error !== undefined && (
        <Alert
          type="error"
          showIcon
          message="No se pudo completar la limpieza"
          description={mensajeDeError(error)}
          action={
            necesitaReauth ? (
              <Button
                size="small"
                onClick={() => irAReautenticar('/limpieza?reautenticado=1')}
              >
                Reautenticarse
              </Button>
            ) : (
              <Button size="small" onClick={() => void consulta.refetch()}>
                Reintentar
              </Button>
            )
          }
          style={{ marginBottom: 16 }}
        />
      )}
      {consulta.isPending && <Typography.Paragraph>Cargando el plan exacto…</Typography.Paragraph>}
      {plan !== undefined && !plan.executable && (
        <Alert
          type="warning"
          showIcon
          message="La limpieza está bloqueada por foto incompleta"
          description={plan.blockers.map((b) => b.message).join(' ')}
        />
      )}
      {(plan?.image_blockers?.length ?? 0) > 0 && (
        <Alert
          type="warning"
          showIcon
          message="Imágenes no ofrecidas"
          description={plan?.image_blockers?.map((b) => b.message).join(' ')}
          style={{ marginBottom: 16 }}
        />
      )}
      {plan?.categories.map((categoria) => (
        <section key={categoria.id} aria-label={TITULOS[categoria.id] ?? categoria.id} style={{ marginBottom: 24 }}>
          <Typography.Title level={2}>{TITULOS[categoria.id] ?? categoria.id}</Typography.Title>
          <Typography.Paragraph type="secondary">
            {categoria.items.length} huérfano(s) ofrecido(s); {categoria.protected_count} respetado(s)
            {categoria.estimated_bytes !== undefined
              ? `; ${(categoria.estimated_bytes / 1024 / 1024).toFixed(1).replace('.', ',')} MiB estimados`
              : ''}
            {categoria.unknown_count > 0 ? `; ${categoria.unknown_count} con espacio desconocido` : ''}.
          </Typography.Paragraph>
          {categoria.items.length === 0 ? (
            <Typography.Paragraph>Sin huérfanos en esta categoría.</Typography.Paragraph>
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
                  <Tag>{espacio(item)}</Tag>
                  <Typography.Text type="secondary"> {item.reason}</Typography.Text>
                  {item.requires_typed_name && seleccion[clave(item)] && (
                    <div style={{ marginTop: 8 }}>
                      <Alert
                        type="warning"
                        showIcon
                        message={`Borrar el volumen ${item.name} pierde sus datos.`}
                        style={{ marginBottom: 8 }}
                      />
                      <Input
                        aria-label={`Escribe el nombre del volumen ${item.name}`}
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
        <section aria-label="Resultado de la limpieza" style={{ marginBottom: 24 }}>
          <Typography.Title level={2}>Resultado por elemento</Typography.Title>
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
        <Button onClick={() => void consulta.refetch()}>Refrescar el plan</Button>
        <Button
          type="primary"
          danger
          disabled={seleccionados.length === 0 || volumenesSinNombre.length > 0 || ejecutar.isPending}
          onClick={() => setConfirmando(true)}
        >
          Limpiar lo seleccionado
        </Button>
      </Space>
      <Modal
        title="Confirmar la limpieza"
        open={confirmando}
        onCancel={() => setConfirmando(false)}
        onOk={() => ejecutar.mutate()}
        okText="Borrar lo seleccionado"
        cancelText="Cancelar"
        confirmLoading={ejecutar.isPending}
      >
        <Typography.Paragraph>
          Se borrarán {seleccionados.length} elemento(s)
          {totalEstimado > 0
            ? `, con ${(totalEstimado / 1024 / 1024).toFixed(1).replace('.', ',')} MiB estimados`
            : ''}
          . Se respetan {respetados} objeto(s) protegidos o no elegibles. Nada
          referenciado por un Quadlet se toca.
        </Typography.Paragraph>
        <ul>
          {seleccionados.map((item) => (
            <li key={clave(item)}>
              {TITULOS[item.category] ?? item.category}: {item.name}
            </li>
          ))}
        </ul>
      </Modal>
    </section>
  )
}
