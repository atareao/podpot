# Spec Delta

## MODIFIED Requirements

### Requirement: Sin ejemplos de despliegue inseguros

El repositorio NO SHALL incluir ejemplos de despliegue que expongan el panel
fuera de loopback sin autenticación. La única vía documentada de despliegue
SHALL ser el ejemplo Quadlet propio con OIDC completo; compose NO SHALL
presentarse como vía vigente ni soportada.

#### Scenario: Ejemplo inseguro reintroducido

- **WHEN** reaparece `compose.yaml` o un directorio literal `$HOME` en el
  árbol
- **THEN** la comprobación de publicación SHALL fallar

## ADDED Requirements

### Requirement: Ejemplo Quadlet como única vía documentada

El repositorio SHALL incluir `examples/podpot.container` como ejemplo
mínimo del producto actual: imagen publicada, `UserNS=keep-id`, puerto
publicado solo en loopback por defecto, escucha fuera de loopback dentro
del contenedor con OIDC completo, lista permitida, hosts permitidos y
secretos montados como archivos, directorio de Quadlets y directorio de
ejecución del usuario montados en la misma ruta dentro y fuera, e
identidad propia declarada. El ejemplo NO SHALL llevar secretos en claro,
modo privilegiado, red del anfitrión ni HOME completo.

#### Scenario: Ejemplo degradado

- **WHEN** el ejemplo pierde OIDC, lista permitida, hosts, secretos por
  archivo, `keep-id` o identidad propia, o gana un secreto en claro
- **THEN** la comprobación de publicación SHALL fallar antes de fusionar

#### Scenario: Publicación en loopback con cerradura

- **WHEN** el operador copia el ejemplo tal cual y solo sustituye los
  valores de ejemplo por los de su proveedor
- **THEN** el panel SHALL exigir login OIDC aunque el puerto se publique
  solo en `127.0.0.1`, porque dentro del contenedor escucha en `0.0.0.0`

### Requirement: Guía de migración de la fase 0

La documentación SHALL incluir la migración desde compose, SQLite y OIDC
opcional: parar el despliegue viejo, retirar `DATABASE_URL` sin borrar el
volumen en automático, crear secretos de Podman sin escribirlos en el
Quadlet, registrar el redirect HTTPS exacto, rellenar lista permitida y
hosts, preservar Host tras proxy inverso, esperar nuevo login y cabecera
CSRF en clientes API.

#### Scenario: Despliegue viejo actualizado sin migrar

- **WHEN** un despliegue anterior conserva `DATABASE_URL`, secretos por
  entorno fuera de loopback u OIDC sin lista permitida
- **THEN** el proceso NO SHALL arrancar y la guía SHALL dar la receta
  completa para corregirlo

### Requirement: Método de ligereza publicado

La documentación SHALL definir el método de medición de ligereza con sus
condiciones —commit, digest y tamaño de imagen, versión de Podman,
máquina, unidades listadas, navegador y logs abiertos o no, memoria y CPU
en reposo y mirando— y un script repetible que mida un contenedor ya
desplegado sin imprimir secretos ni variables de entorno. La línea base
SHALL medirse en entorno real antes de la primera release posterior a la
fase 0; sin medición NO SHALL publicarse cifra alguna ni presupuesto.

#### Scenario: Release sin línea base

- **WHEN** se prepara la primera release posterior a la fase 0 sin línea
  base medida con condiciones
- **THEN** la release SHALL esperar a la medición en vez de inventar la
  cifra
