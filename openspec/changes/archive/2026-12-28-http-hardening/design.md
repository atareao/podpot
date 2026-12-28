# Design

## Contexto

El router parte la API en pública (salud, login, callback, logout) y de
negocio tras el gate, con `404` y `405` propios con envoltura. Los hosts
permitidos ya viven parseados en `OidcSettings.allowed_hosts`; en modo
`disabled` no hay hosts configurados y el bind es loopback. El panel es
una SPA servida por `ServeDir` con reserva a `index.html`, cuyo único
script inline es el de tema. Los canales SSE son tres GET de negocio.

## Decisiones

- **Módulo `backend/src/api/security.rs`.** Dos capas: una global sobre
  todo el router (Host, cabeceras y límite de cuerpo de la API) y una de
  ruta sobre mutaciones y SSE (CSRF, Origin, Sec-Fetch-Site). La de ruta
  va con `route_layer` sobre las rutas declaradas, como el gate: así no
  alcanza a los fallbacks y el `405`/`404` con envoltura se preservan —
  un POST a `/health` sigue siendo `405`, no un `403` CSRF—.
- **Orden frente al gate.** El gate envuelve la superficie de negocio
  por fuera: sin sesión, una mutación contesta `401` antes que el
  rechazo CSRF. Con sesión y sin cabecera, `403 csrf_rejected`. El
  logout es público y lleva la capa CSRF igual: sin cabecera no borra
  sesión.
- **Host permitido.** Se normaliza con el mismo parser de la cerradura
  (`partir_host_puerto`, ahora `pub(crate)`): minúsculas, sin punto
  final, IPv6 entre corchetes. Vale si casa con `PODPOT_ALLOWED_HOSTS`
  o si es loopback (`localhost` o IP loopback) con el puerto de escucha
  o sin puerto —el healthcheck local pasa aunque el host público sea
  otro—. Una entrada de la lista sin puerto casa con Host sin puerto o
  con 80/443, que es lo que un navegador escribe tras un proxy; una
  entrada con puerto exige ese puerto, u omitido si es 80/443.
- **Origin.** Solo se juzga en mutaciones y SSE, y solo si viene. Tiene
  que ser `http://host[:puerto]` o `https://host[:puerto]` sin
  credenciales ni ruta, con host permitido como arriba, salvo que el
  puerto loopback no se contrasta con el de escucha: en desarrollo el
  panel vive en el puerto de Vite y su Origin es `localhost:5173`
  mientras el proxy reescribe el Host. Un origen loopback ya es local;
  lo que se corta es el origen de internet. `Origin: null` se rechaza.
- **Sec-Fetch-Site.** En mutaciones, si viene y no es `same-origin` ni
  `none`, rechazo CSRF. Las herramientas de línea de comandos no lo
  mandan y siguen operando con cookie, Host permitido y cabecera CSRF.
- **Cabeceras.** CSP: `default-src 'self'; script-src 'self';
  style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:;
  font-src 'self' data:; connect-src 'self'; object-src 'none';
  base-uri 'self'; form-action 'self'; frame-ancestors 'none'`. Ant
  Design inyecta estilos inline, de ahí el `unsafe-inline` solo en
  estilos. Más `nosniff`, `Referrer-Policy: no-referrer` y
  `Permissions-Policy` con cámara, micrófono, geolocalización y pago
  apagados. Se ponen en toda respuesta, incluidos errores de la propia
  capa, `404`, `405`, panel y SSE, sobrescribiendo lo que hubiera.
- **HSTS.** `Strict-Transport-Security: max-age=31536000` solo cuando
  el redirect OIDC configurado es HTTPS: es la señal de que el panel se
  sirve por HTTPS tras el proxy. En loopback HTTP no se envía, para no
  fijar HTTPS donde no lo hay. Sin `includeSubDomains`: el subdominio
  es del operador, no de podpot.
- **Límite de cuerpo.** La capa global, solo bajo `/api/v1`, lee el
  cuerpo con tope de 1 MiB antes de enrutar: por encima, `413` con
  envoltura y código `payload_too_large`, sin tocar negocio. Leerlo en
  la capa —y no fiarse del extractor— es lo que garantiza la envoltura
  también con cuerpo troceado sin `Content-Length`.
- **Salud mínima.** Solo `status` y `auth_mode`. El tipo `Health` del
  panel pierde `version`; nadie más lo consumía.
- **Tema sin inline.** El script de tema sale a
  `frontend/public/theme-init.js` y el `index.html` lo carga como
  archivo propio antes del bundle, con el mismo comportamiento.
- **Panel.** El cliente añade `x-podpot-request: 1` en POST, PUT,
  PATCH y DELETE. Un `403` con código CSRF, host u origen no es pérdida
  de sesión: `esErrorSinAcceso` sigue mirando solo `forbidden` y el
  cliente de consultas no descarta la sesión por ellos.
