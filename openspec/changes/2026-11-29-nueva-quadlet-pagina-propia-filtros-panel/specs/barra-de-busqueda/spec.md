# barra-de-busqueda Specification

## Purpose
Los controles de busqueda y filtro del dashboard (texto, tipo y estado) comparten la misma linea horizontal, para reducir el espacio vertical y agrupar la busqueda en un solo lugar.

## Requirements

### Requirement: Filtros en la misma linea

El dashboard SHALL renderizar el campo de busqueda de texto, el filtro por tipo (TipoDeQuadlet) y el filtro por estado (ActiveState) en una misma linea horizontal.

#### Scenario: Tres filtros en una linea

- WHEN se renderiza el resumen del dashboard
- THEN el input de busqueda, el Select de tipo y el Select de estado aparecen en la misma linea (Space horizontal)

### Requirement: Aplicacion de los tres filtros

BarraDeBusqueda SHALL aplicar simultaneamente el texto de busqueda (con debounce), el filtro por tipo y el filtro por estado al listado de unidades.

#### Scenario: Filtro por tipo y estado combinados

- WHEN se selecciona un tipo y un estado distintos de ninguno
- THEN el listado resultante solo incluye unidades que coincidan con ambos filtros y con el texto de busqueda

#### Scenario: Sin filtro por tipo ni estado

- WHEN no se selecciona tipo ni estado
- THEN el listado solo se filtra por texto de busqueda (comportamiento actual)
