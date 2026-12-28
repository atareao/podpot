import { Alert, Button, Flex, Typography } from 'antd'

/**
 * Portada pública: la primera pantalla que ve quien no tiene sesión.
 *
 * No hace peticiones propias. Solo se pinta cuando la guarda (`SoloConSesion`)
 * decide que hay proveedor de identidad y no hay sesión. El botón es un **enlace
 * real** a `/api/v1/auth/login`: el `302` al proveedor lo hace el servidor, no el
 * panel —no es un `fetch`, es una navegación del navegador—.
 */
export interface PortadaProps {
  /** El proveedor autenticó, pero la identidad no está en la lista permitida. */
  accesoDenegado?: boolean
}

export default function Portada({ accesoDenegado = false }: PortadaProps) {
  // La vuelta del callback denegado llega con `?acceso=denegado`: el aviso se
  // enseña igual que cuando la consulta de sesión contesta `403`.
  const denegado =
    accesoDenegado ||
    new URLSearchParams(window.location.search).get('acceso') === 'denegado'
  return (
    <Flex
      vertical
      align="center"
      justify="center"
      gap={16}
      style={{ minHeight: '60vh', textAlign: 'center' }}
    >
      <Typography.Title level={1} style={{ margin: 0 }}>
        podpot
      </Typography.Title>
      {denegado && (
        <Alert
          type="warning"
          showIcon
          message="Esta identidad no tiene acceso a podpot"
          description="Te has autenticado, pero tu usuario o tu grupo no está en la lista permitida. Si entras por grupo, concede el permiso de grupos al iniciar sesión; si no, pide acceso a quien administra podpot."
          style={{ maxWidth: 480, textAlign: 'left' }}
        />
      )}
      <Typography.Paragraph style={{ maxWidth: 480, margin: 0 }}>
        Gestiona tus quadlets de Podman: consulta el estado de tus contenedores y créalos desde el
        panel. Entra con tu proveedor de identidad para continuar.
      </Typography.Paragraph>
      <Button type="primary" size="large" href="/api/v1/auth/login">
        Entrar
      </Button>
    </Flex>
  )
}
