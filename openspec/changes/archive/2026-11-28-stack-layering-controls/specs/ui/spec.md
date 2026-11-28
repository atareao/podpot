# Spec Delta

## ADDED Requirements

### Requirement: Jerarquía visual de fondos del panel

El panel SHALL exponer tres niveles de fondo mediante las variables CSS `--podpot-fondo-pagina`, `--podpot-fondo-stack` y `--podpot-fondo-elemento`. En tema oscuro, la luminancia SHALL cumplir estrictamente `página < contenedor de stack < tarjeta de elemento`, de modo que el fondo de la página sea notablemente más oscuro que el del contenedor del stack. En tema claro SHALL conservarse la apariencia actual sin regresiones.

#### Scenario: Tres niveles en tema oscuro

- **GIVEN** el panel con el tema oscuro activo
- **WHEN** se renderizan la página, el contenedor de un stack y las tarjetas de sus elementos
- **THEN** los fondos aplicados SHALL cumplir `página < stack < elemento` en luminancia y SHALL derivarse de los tokens `colorBgLayout`, `colorBgContainer` y `colorBgElevated` de Ant Design

#### Scenario: Tema claro sin regresión

- **GIVEN** el panel con el tema claro activo
- **WHEN** se renderiza el panel
- **THEN** SHALL conservarse la apariencia previa y las tres variables CSS SHALL estar definidas

### Requirement: Acciones masivas por stack

La cabecera de cada stack SHALL ofrecer un control para arrancar y otro para parar todos sus elementos accionables. Se considera accionable para arrancar un elemento cuyo `active_state` esté en `inactive`, `failed` o `maintenance`, y accionable para parar uno cuyo `active_state` esté en `active`, `activating` o `reloading`. Los elementos ya en el estado destino SHALL omitirse. Los controles SHALL deshabilitarse cuando no exista elemento accionable o cuando haya una operación en curso en el stack. El resultado SHALL notificarse de forma agregada, indicando éxitos y fallos.

#### Scenario: Arrancar un stack mixto

- **GIVEN** un stack con dos elementos parados, dos en ejecución y uno fallido
- **WHEN** el usuario pulsa «Arrancar stack»
- **THEN** SHALL enviarse `start` a los dos elementos parados y al fallido, SHALL omitirse los dos en ejecución y SHALL mostrarse una notificación agregada

#### Scenario: Parar un stack

- **GIVEN** un stack con elementos en ejecución y parados
- **WHEN** el usuario pulsa «Parar stack»
- **THEN** SHALL enviarse `stop` solo a los elementos en ejecución y SHALL deshabilitarse el botón mientras la operación esté en curso

#### Scenario: Fallo parcial

- **GIVEN** una acción masiva en la que una de las unidades devuelve error
- **WHEN** terminan todas las peticiones
- **THEN** SHALL notificarse el número de éxitos y fallos sin interrumpir las demás acciones

### Requirement: Indicador y contador de estado del stack

Cada stack SHALL mostrar un indicador con tres estados —`correcto` (verde), `parcial` (amarillo) y `parado` (rojo)— y un contador con el formato `(funcionando/total)`. Un elemento SHALL contarse como funcionando cuando su `active_state` esté en `active`, `activating` o `reloading`. El indicador SHALL acompañarse de texto o `aria-label` que exprese el mismo significado que el color.

#### Scenario: Todo funcionando

- **GIVEN** un stack de cinco elementos con `active_state = active`
- **WHEN** se renderiza la cabecera del stack
- **THEN** SHALL mostrarse el indicador verde, el contador `(5/5)` y un `aria-label` que indique que los cinco elementos están en marcha

#### Scenario: Estado parcial

- **GIVEN** un stack de cinco elementos de los cuales cuatro están activos y uno parado
- **WHEN** se renderiza la cabecera del stack
- **THEN** SHALL mostrarse el indicador amarillo y el contador `(4/5)`

#### Scenario: Sin elementos en marcha

- **GIVEN** un stack cuyos elementos están parados o fallidos
- **WHEN** se renderiza la cabecera del stack
- **THEN** SHALL mostrarse el indicador rojo y el contador `(0/N)`

#### Scenario: Stack vacío y actualización en vivo

- **GIVEN** un stack sin elementos y, posteriormente, una actualización SSE que inicia una unidad
- **WHEN** llega el evento
- **THEN** el contador SHALL pasar de `(0/0)` a `(1/1)` y el indicador SHALL pasar a verde sin recargar la página
