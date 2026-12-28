# Proposal

## Why

La auditoría encontró la superficie web sin CSRF, sin hosts permitidos en
la capa HTTP y sin cabeceras de seguridad. Los PR 3 y 4 cerraron la
cerradura de configuración y la lista permitida, pero una página ajena
todavía puede intentar mutar con la cookie de sesión, un `Host` ajeno se
atiende igual y la salud pública publica versión y bind. Este es el PR 5
de la fase 0 del plan `plans/PLAN-032.md`.

## What Changes

- Toda petición exige `Host` permitido: los de `PODPOT_ALLOWED_HOSTS` más
  loopback; en loopback sin hosts configurados, `127.0.0.1`, `localhost`
  y `[::1]` con el puerto de escucha o sin puerto. Host ausente,
  malformado o ajeno: `403` con código `host_not_allowed`, también en
  panel y salud.
- Toda mutación de la API —acciones, creación, edición, borrado y
  logout— exige la cabecera `x-podpot-request: 1`. Sin ella: `403` con
  código `csrf_rejected`, sin ejecutar nada. El cliente del panel la
  manda en POST, PUT, PATCH y DELETE, nunca en GET.
- Si una mutación o un flujo SSE trae `Origin`, su host tiene que estar
  permitido y el esquema ser HTTP o HTTPS; si no, `403` con código
  `origin_not_allowed`. `Sec-Fetch-Site` presente en una mutación y
  distinto de `same-origin` y `none` se rechaza como CSRF.
- Cabeceras de seguridad en toda respuesta: CSP restrictiva compatible
  con Ant Design (estilos inline sí, script inline y eval no),
  `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`,
  `Permissions-Policy` mínima y `frame-ancestors` en la CSP. HSTS solo
  cuando el redirect OIDC configurado es HTTPS.
- El script inline de tema del `index.html` sale a `theme-init.js`
  externo para que la CSP no necesite script inline.
- Cuerpo de petición de la API limitado a 1 MiB: por encima, `413` con
  la envoltura de error.
- `GET /api/v1/health` sigue público pero solo devuelve estado y modo
  de autenticación: fuera versión y bind.
- Sin CORS: el panel sigue siendo mismo origen.
- Cambio rompiente deliberado: clientes API que mutaban solo con cookie
  necesitan la cabecera CSRF, y un proxy que no preserve `Host` deja de
  funcionar hasta corregir proxy o `PODPOT_ALLOWED_HOSTS`.
