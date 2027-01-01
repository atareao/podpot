# actualizaciones Specification

## ADDED Requirements

### Requirement: Comprobación sin descargar
Comprobar SHALL listar por servicio actualización disponible, al día o no comprobable con motivo y salida, sin descargar capas, sin ejecutar unidades `.image`, sin construir `.build` y sin reiniciar ni levantar nada. La vía de registro SHALL hablar la API v2 directa con cabeceras del manifiesto y caída a GET acotado, digest de cabecera o calculado y comparación contra los digests locales del mismo repositorio; si no casa de forma segura SHALL decirse no comprobable, nunca disponible inventado. Fuentes compartidas SHALL comprobarse una vez, con concurrencia y plazo acotados y errores clasificados por servicio.

#### Scenario: Registro público con digest nuevo
- **WHEN** el registro devuelve un digest distinto del local comparable
- **THEN** el servicio SHALL listarse disponible sin que se descargue nada

#### Scenario: Multi-arquitectura que no casa
- **WHEN** solo hay digest de plataforma o ningún digest local comparable
- **THEN** SHALL decirse no comprobable con el motivo, sin inventar disponible

### Requirement: Credencial de comprobación sin publicar
La credencial SHALL salir solo del `AuthFile=` declarado y alcanzable o del archivo de autenticación del usuario montado, usarse en memoria en el flujo de token y NO SHALL aparecer en registro, errores ni estado. Declarada no alcanzable SHALL ser no comprobable con el montaje exacto o la salida `.image`. Límite de ritmo, credencial rechazada, no encontrado y registro caído SHALL clasificarse con motivo y salida.

#### Scenario: AuthFile no alcanzable
- **WHEN** el servicio declara `AuthFile=` fuera de los montajes
- **THEN** SHALL listarse no comprobable diciendo el montaje que falta o declarar un `.image`

### Requirement: Comparación local sin ejecutar
Para `local`, `.image` y `.build` SHALL compararse la imagen local resuelta con la del contenedor sin descargar ni construir. `.image` SHALL además comprobarse contra su registro distinguiendo descargada sin aplicar de en el registro sin descargar. `.build` sin imagen local nueva SHALL decirse no comprobable sin construir. Servicio parado SHALL comprobarse contra su imagen declarada sin levantarlo.

#### Scenario: Build sin construir
- **WHEN** un `.build` no tiene imagen resultante nueva en disco
- **THEN** SHALL decirse no comprobable sin construir y Build SHALL seguir siendo la acción

### Requirement: En seco sobre políticas efectivas
La comprobación en seco del temporizador SHALL resolverse con el mismo motor acotado a servicios con política efectiva activa, sin invocar CLI de Podman y sin botón muerto. La manual SHALL cubrir todos los servicios y ninguna de las dos SHALL pedir reautenticación reciente.

#### Scenario: En seco con pendiente de aplicar
- **WHEN** un servicio declara política pero su contenedor aún no lleva la etiqueta
- **THEN** la en seco NO SHALL incluirlo, porque el temporizador aplica la etiqueta efectiva

## MODIFIED Requirements

### Requirement: Actualización inmediata como trabajo
Lanzar la inmediata SHALL arrancar el servicio nativo como trabajo esperando su job, con reautenticación reciente y confirmación que dice que es pedirle a Podman lo suyo con su vuelta atrás nativa. Si el comando del servicio incluye poda de imágenes y se puede leer, SHALL enseñarse antes de confirmar; si no se puede leer, SHALL decirse desconocido. La comprobación en seco SHALL resolverse con el motor de comprobación sobre políticas efectivas.

#### Scenario: Inmediata con poda
- **WHEN** el comando del servicio incluye poda y se confirma lanzar
- **THEN** la confirmación SHALL haber dicho la poda y el trabajo SHALL esperar el job nativo
