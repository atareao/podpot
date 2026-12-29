## ADDED Requirements

### Requirement: Rutas del borrado por capas

El servidor SHALL exponer el plan y la ejecución del borrado
por capas como rutas de negocio de mutación, con CSRF,
Origin y reautenticación reciente también en el plan:
`POST /api/v1/editor/cards/{id}/delete/plan` y
`POST /api/v1/editor/cards/{id}/delete` para la tarjeta, y
`POST /api/v1/editor/entities/{file}/delete/plan` y
`POST /api/v1/editor/entities/{file}/delete` para servicio y
recurso. El plan SHALL devolver la lista exacta de archivos
con su huella, unidades a parar, conservados, objeto real y
bloqueos. Ejecutar SHALL exigir las huellas enseñadas y, en
recurso, la casilla de objeto real y el nombre de volumen
escrito cuando aplique. Un bloqueo de preflight SHALL
responder con la envoltura `{error}` y detalle estructurado;
una ejecución con el preflight superado SHALL responder el
resultado por capas —entero, parcial o fallido— con lo parado,
lo borrado y sus copias, lo conservado y el objeto real.

#### Scenario: Plan exacto antes de confirmar

- **WHEN** se pide el plan de borrado de una tarjeta
- **THEN** la respuesta SHALL listar archivos con huella,
  unidades a parar y recursos conservados, sin tocar nada

#### Scenario: Sin reautenticación reciente nada se toca

- **WHEN** se pide plan o ejecución de borrado con la
  autenticación de más de 15 minutos
- **THEN** la respuesta SHALL ser `reauth_required` y nada
  SHALL pararse ni borrarse

## REMOVED Requirements

### Requirement: Ruta de borrado de quadlets

**Reason**: el `DELETE /api/v1/quadlets/{name}` genérico
borraba solo el archivo sin parar la unidad, sin copia
previa y sin mirar referencias; el borrado por capas lo
sustituye en el PR 5 de la fase 2.
**Migration**: el panel usa las rutas de plan y ejecución
del borrado por capas; la consulta `GET` de la definición se
queda.
