# Proposal

## Why

El PR 3 puso la cerradura en la configuración: OIDC exige lista permitida
para arrancar. Pero la lista todavía no se aplica a identidades: cualquier
persona que el proveedor autentique entra, esté o no en
`PODPOT_ALLOWED_USERS` / `PODPOT_ALLOWED_GROUPS`. Y la sesión dura 8 horas,
no los 7 días cerrados en el grill. Autenticarse no puede bastar.

Este es el PR 4 de la fase 0 del plan `plans/PLAN-032.md`.

## What Changes

- Scope OIDC `openid email groups`. La identidad verificada lleva `sub`,
  email, email verificado, grupos y `auth_time` si el proveedor lo envía.
  Claims malformados se rechazan; sin claim `groups` no se inventa
  pertenencia a ningún grupo.
- Lista permitida aplicada en el callback, antes de emitir cookie:
  coincide por `sub` exacto, por email verificado o por grupo. Email sin
  verificar no autoriza. Autenticado fuera de lista: vuelta a la portada con
  acceso denegado, sin cookie y sin revelar la lista; en el gate, `403`
  con código `forbidden`.
- La cookie de sesión firma también email verificado, grupos y
  `auth_time`. El gate revalida la lista en cada petición contra la
  configuración actual: salir de la lista invalida la sesión viva, con
  `403` y cookie borrada.
- Sesión de 7 días (`Max-Age` 604800), renovación deslizante dentro de
  las últimas 24 horas conservando identidad, grupos, `jti`,
  `logout_epoch` y `auth_time`: renovar no convierte una autenticación
  vieja en reciente.
- Refresh del proveedor contrastado con la lista: identidad ya no
  permitida cierra la sesión. Un refresh con otro `sub` no cambia la
  identidad local.
- Logout invalida en el servidor mientras el proceso vive y borra la
  cookie siempre. Sin base de datos, una cookie capturada antes del
  logout podría revivir tras reiniciar podpot si aún no caducó: riesgo
  residual documentado, sin persistencia nueva en fase 0.
- `GET /api/v1/auth/session` publica `sub`, email, `auth_time` y
  `recent_auth_until`; no publica grupos. Sin roles: todos los
  permitidos pueden todo.
- El panel distingue «sin sesión» de «autenticado pero no permitido» sin
  bucle de reintentos y sin enseñar la lista.

## Capabilities

### New Capabilities

(ninguna)

### Modified Capabilities

- `autenticacion`: lista permitida aplicada, sesión de 7 días,
  revalidación por petición y `auth_time` conservado.
- `api-shell`: `403` distinguible para identidad no permitida y respuesta
  de sesión con ventana de autenticación reciente.
- `ui`: mensaje claro cuando el proveedor autentica pero podpot deniega
  por lista.

## Impact

- Cambio rompiente de sesión: la forma de los claims cambia y las
  sesiones existentes dejan de valer; al desplegar, todo el mundo entra
  de nuevo. Mientras la mayor sea 0, sube minor.
- Si el proveedor permite desmarcar el scope `groups` y la lista es solo
  de grupos, quien lo desmarque no entra: hay que conceder el scope o
  usar lista por usuario. Va en la documentación.
- Una sesión de 7 días aumenta el valor de una cookie robada; lo
  compensan lista permitida, `HttpOnly`, `SameSite=Strict`, `Secure` en
  HTTPS, logout en servidor y la reautenticación delicada del PR 6.
- Sin CSRF/Host/Origin ni cabeceras (PR 5) y sin reautenticación
  delicada (PR 6); `auth_time` queda listo para el 6.
