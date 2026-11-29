import { useState } from 'react'
import { notification } from 'antd'
import { Card } from 'antd'
import { FormularioDeCreacion } from '../components/FormularioDeCreacion/FormularioDeCreacion'
import { useCrearQuadlet } from '../hooks/useUnits'
import { mensajeDeError } from '../api/errores'
import type { PeticionDeCreacion, QuadletUnit } from '../types/api'

const DURACION_DE_AVISO_S = 3

/**
 * Página propia para crear una nueva quadlet.
 *
 * Muestra el formulario de creación (`FormularioDeCreacion` en modo create).
 * Al crear con éxito, avisa por notificación y desactiva el estado `enEdicion`.
 */
export default function NuevaQuadlet() {
  const [enEdicion, setEnEdicion] = useState<QuadletUnit | null>(null)
  const creacion = useCrearQuadlet()

  const avisar = (texto: string): void => {
    notification.success({ message: texto, duration: DURACION_DE_AVISO_S })
  }

  const alCrear = async (peticion: PeticionDeCreacion): Promise<boolean> => {
    try {
      await creacion.mutateAsync(peticion)
      avisar(`Quadlet «${peticion.name.trim()}» creada.`)
      setEnEdicion(null)
      return true
    } catch (error) {
      notification.error({ message: mensajeDeError(error), duration: DURACION_DE_AVISO_S })
      return false
    }
  }

  if (!enEdicion) {
    return (
      <Card title="Nueva quadlet" size="small" style={{ marginBottom: 16 }}>
        <FormularioDeCreacion onCrear={alCrear} creando={creacion.isPending} />
      </Card>
    )
  }
}
