## MODIFIED Requirements

### Requirement: Visor de logs de una quadlet

El panel SHALL permitir abrir un único visor de logs por tarjeta, desde la tarjeta, su ficha o un servicio —filtrado a ese servicio al abrir—, en un modal. El visor SHALL ofrecer filtro por servicio con opción de todos, búsqueda sobre lo cargado, descarga de lo visible generada en el cliente y autodesplazamiento condicional. Al abrirlo SHALL suscribirse al canal SSE de logs de la tarjeta y mostrar las líneas con hora, servicio y origen. SHALL mantenerse al día con las líneas nuevas mientras esté abierto, sin duplicar al reconectar, y un evento de reinicio SHALL vaciar lo cargado antes de pintar la cola fresca. Al cerrarlo SHALL darse de baja del canal. El estado degradado del journal SHALL enseñarse con motivo y montaje exacto, y cada servicio con `LogDriver=` no journald SHALL enseñar su marca, sin romper el resto del panel.

#### Scenario: Abrir el visor de tarjeta

- **WHEN** el usuario abre los logs de una tarjeta
- **THEN** SHALL mostrarse en un modal las líneas de sus servicios recibidas por el canal de la tarjeta

#### Scenario: Abrir desde un servicio

- **WHEN** el usuario abre los logs de un servicio
- **THEN** SHALL abrirse el visor de su tarjeta filtrado a ese servicio

#### Scenario: Filtrar por servicio

- **WHEN** el usuario elige un servicio en el filtro del visor
- **THEN** SHALL mostrarse solo las líneas de ese servicio y las de acción de la tarjeta

#### Scenario: Líneas nuevas en vivo

- **WHEN** llega una línea nueva mientras el visor está abierto
- **THEN** SHALL añadirse a lo mostrado

#### Scenario: Cerrar el visor

- **WHEN** el usuario cierra el visor
- **THEN** SHALL darse de baja del canal

#### Scenario: Journal degradado

- **WHEN** el flujo anuncia el journal degradado
- **THEN** el visor SHALL mostrar el motivo y el montaje exacto sin afectar al resto del panel

#### Scenario: Búsqueda y descarga de lo visible

- **WHEN** el usuario escribe un término en el buscador y pulsa descargar
- **THEN** SHALL mostrarse solo las líneas que lo contienen y la descarga SHALL llevar lo visible
