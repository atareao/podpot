# ui Specification

## ADDED Requirements

### Requirement: Consumo en tarjeta, servicio y externo

El panel SHALL enseñar las cifras de consumo donde se
mira cada pieza: agregado y gráfica de 2 minutos en la
tarjeta, cifras en la fila de cada servicio, cifras y
gráfica en la ficha de servicio y cifras en el externo
contenedor, sin acciones nuevas en externos y sin
consumo en recursos. El parcial de tarjeta SHALL
enseñarse con su conteo, la ausencia con guion y motivo
y la primera CPU como pendiente. La primera carga NO
SHALL ganar librería de gráficas.

#### Scenario: Cifras donde toca

- **WHEN** llega una instantánea de consumo con una
  tarjeta, sus servicios y un externo en marcha
- **THEN** la tarjeta SHALL enseñar su agregado y su
  gráfica, cada servicio sus cifras en su fila, su ficha
  cifras y gráfica, y el externo sus cifras sin botones
  de acción

#### Scenario: Hueco en la gráfica

- **WHEN** la ventana de una tarjeta tiene ciclos sin
  muestra entre ciclos con muestra
- **THEN** la gráfica SHALL cortar la línea en el hueco
  sin atravesarlo fingiendo continuidad

## MODIFIED Requirements

### Requirement: Métricas resumidas del panel

El panel SHALL mostrar cuatro tarjetas de recuentos
calculadas desde los servicios del modelo: total, en
ejecución, paradas y fallidas, tituladas como recuentos
de servicios para no confundirlas con el consumo. Los
recursos NO SHALL contar en esos recuentos. El panel NO
SHALL mostrar una métrica de actualizaciones porque el
backend no expone ese dato en esta fase.

#### Scenario: Conteo desde el modelo

- **WHEN** llega una instantánea con servicios en marcha,
  parados y fallidos
- **THEN** cada tarjeta de recuento SHALL reflejar el
  conteo correspondiente y actualizarse con el siguiente
  evento del canal

### Requirement: Externos y no soportados sin acciones

Los objetos de Podman sin archivo descubierto SHALL
mostrarse en su zona, marcados *sin Quadlet*, con tipo,
nombre, estado, imagen cuando aplique y consumo cuando
es un contenedor, sin acciones de ciclo de vida y con el
aviso de que su salida llega con la limpieza de la
fase 4. Los archivos no soportados o excluidos SHALL
mostrarse con su motivo, sin acciones.

#### Scenario: Externo visible sin acciones

- **WHEN** Podman tiene un contenedor que ningún archivo
  reclama
- **THEN** SHALL aparecer en externos marcado *sin
  Quadlet*, con su consumo si corre y sin botones de
  acción
