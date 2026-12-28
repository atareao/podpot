## ADDED Requirements

### Requirement: Reautenticación delicada

Borrar una Quadlet, editar una Quadlet y reiniciar la unidad propia declarada SHALL exigir una autenticación reciente: `auth_time` de hace 15 minutos o menos. Si `auth_time` falta o es más viejo, la API SHALL responder `403` con código `reauth_required` y NO SHALL ejecutar la acción ni tocar ningún fichero. Crear una Quadlet y arrancar, parar o reiniciar unidades ordinarias NO SHALL pedir reautenticación. En modo `disabled` —solo loopback, sin proveedor— NO SHALL exigirse, porque no hay proveedor al que volver.

El login de reautenticación SHALL pedirse con `prompt=login` y `max_age=0` en la URL del proveedor; el login normal NO SHALL llevar ninguno de los dos. El retorno tras el callback SHALL ser una ruta local validada por el servidor: una sola barra inicial, sin barra invertida, sin caracteres de control y con longitud acotada; un retorno externo o inválido SHALL caer a la raíz. El callback de step-up SHALL exigir ID token válido, lista permitida, el mismo `sub` que la sesión existente si la había y `auth_time` presente y fresco dentro del margen de reloj ya usado para los ID tokens; si el proveedor devuelve otro usuario o no devuelve `auth_time` fresco, SHALL fallar cerrado sin emitir cookie nueva ni sustituir la sesión. Tras un step-up correcto SHALL emitirse cookie nueva con el `auth_time` actualizado conservando el `jti` si es la misma sesión, y SHALL volverse a la ruta local guardada sin reejecutar la acción delicada.

#### Scenario: Borrar con autenticación vieja

- **WHEN** se borra una Quadlet con `auth_time` de hace 16 minutos
- **THEN** SHALL responder `403` con código `reauth_required` y el fichero SHALL quedar intacto

#### Scenario: Editar con autenticación reciente

- **WHEN** se edita una Quadlet canónica con `auth_time` de hace 14 minutos
- **THEN** la edición SHALL ejecutarse con normalidad

#### Scenario: URL de step-up

- **WHEN** se pide el login de reautenticación
- **THEN** la URL del proveedor SHALL llevar `prompt=login` y `max_age=0`; la del login normal NO SHALL llevar ninguno

#### Scenario: Retorno externo

- **WHEN** el retorno pedido es externo, lleva doble barra inicial o barra invertida
- **THEN** tras el callback SHALL volverse a la raíz; un retorno local válido SHALL respetarse

#### Scenario: Step-up con otro usuario

- **WHEN** el callback de step-up trae un ID token de otro `sub` que el de la sesión existente
- **THEN** NO SHALL emitirse cookie nueva ni sustituirse la sesión en silencio

#### Scenario: Step-up sin auth_time fresco

- **WHEN** el ID token del step-up no trae `auth_time` o trae uno anterior al inicio del login
- **THEN** NO SHALL actualizarse la ventana reciente ni emitirse cookie nueva
