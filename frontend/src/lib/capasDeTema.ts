import { theme } from 'antd'

export type ModoDeTema = 'light' | 'dark'

export interface CapasDeTema {
  pagina: string
  tarjeta: string
  elemento: string
}

/**
 * Tokens de Ant Design para los tres niveles de fondo del panel.
 *
 * En oscuro se sigue el orden `colorBgLayout < colorBgContainer <
 * colorBgElevated`, de modo que la jerarquía se vea sin depender de colores
 * escritos a mano. En claro se conserva el aspecto anterior: la página y el
 * contenedor de la tarjeta comparten el fondo de layout y la tarjeta usa el de
 * container, que es lo que ya se veía antes de publicar las variables.
 */
export function capasDeTema(modo: ModoDeTema): CapasDeTema {
  const tokens = theme.getDesignToken({
    algorithm: modo === 'dark' ? theme.darkAlgorithm : theme.defaultAlgorithm,
  })

  return modo === 'dark'
    ? {
        pagina: tokens.colorBgLayout,
        tarjeta: tokens.colorBgContainer,
        elemento: tokens.colorBgElevated,
      }
    : {
        pagina: tokens.colorBgLayout,
        tarjeta: tokens.colorBgLayout,
        elemento: tokens.colorBgContainer,
      }
}
