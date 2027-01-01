# actualizaciones Specification

## ADDED Requirements

### Requirement: Versión de podpot solo al pulsar

Comprobar si hay versión nueva de podpot SHALL ocurrir
solo al pulsar su botón: sin llamada al arrancar, sin
aviso automático, sin marca persistente y sin anotar el
resultado como actual al recargar. La propia SHALL
resolverse contra la foto del modelo; sin ninguna
protegida o con varias en conflicto NO SHALL adivinarse
ni llamarse a ningún registro. Con una sola, SHALL
preguntarse sin descargar capas al repositorio de su
imagen declarada —digest de `latest` y etiquetas para
nombrar la última versión semántica— sin credenciales
nuevas, y enseñarse versión actual del binario, digest
que corre o desconocido dicho, digest disponible y si
hay versión nueva. Sin digest que corre conocido NO
SHALL darse veredicto de al día o disponible. Errores
de registro SHALL clasificarse como en la comprobación
de servicios, sin reintentar solo. NO SHALL existir
botón de actualizar podpot ni autoactualización por
defecto.

#### Scenario: Hay versión nueva

- **WHEN** se pulsa el botón y el digest de `latest`
  difiere del que corre, con una etiqueta semántica
  mayor que la del binario
- **THEN** SHALL enseñarse la versión disponible, ambos
  digests y el procedimiento manual, sin descargar nada

#### Scenario: Sin pulsar no hay llamada

- **WHEN** nadie pulsa el botón
- **THEN** podpot NO SHALL preguntar a ningún registro
  por su propia versión

#### Scenario: Propia no resuelta

- **WHEN** no hay servicio protegido o hay varios en
  conflicto
- **THEN** el resultado SHALL ser no comprobable dicho,
  sin llamar a ningún registro
