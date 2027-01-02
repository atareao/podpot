# FEATURE-003 — phase0-security-publication

*Nota de archivo: documento histórico o interno conservado solo en español. Las guías vivas están en español e inglés; esta no se finge bilingüe.*

> Implementación de la fase 0 del plan `plans/PLAN-032-ARCHIVED.md`, en
> siete PR secuenciales a `development` (#78 a #83 y el PR 7). Estado:
> **entregada en `development`**; la release posterior espera a la puerta
> de release: aprobación expresa, línea base de ligereza medida y ejemplo
> Quadlet probado en el entorno de Lorenzo.

## Qué deja

- **Cerradura de exposición:** sin OIDC podpot solo arranca en loopback;
  fuera de loopback —incluido el `0.0.0.0:8080` de dentro del contenedor,
  aunque el puerto se publique solo en `127.0.0.1`— exige OIDC genérico
  completo, lista permitida no vacía, hosts permitidos, redirect HTTPS y
  secretos montados como archivos. Sin variable de confianza.
- **Lista permitida y sesión:** autenticarse no basta; se entra por `sub`
  exacto, email verificado o grupo, revalidado en cada petición. Sesión
  de 7 días renovable en sus últimas 24 horas, con `auth_time`
  conservado. Sin roles y sin contraseña local de emergencia.
- **Superficie HTTP:** Host permitido en toda petición, CSRF con cabecera
  `x-podpot-request` en mutaciones, Origin juzgado en mutaciones y SSE,
  CSP y cabeceras de seguridad, cuerpo de API acotado a 1 MiB y salud
  pública mínima.
- **Reautenticación y guardas:** editar o borrar una Quadlet y reiniciar
  la unidad propia exigen autenticación de 15 minutos o menos, con
  step-up OIDC y retorno local validado; la edición que perdería claves
  no modeladas se bloquea sin tocar el archivo; la unidad propia
  declarada no se para ni se edita o borra; acciones y logs solo sobre
  Quadlets reconocidas; el fake de systemd no existe en release.
- **Sin SQLite ni compose:** `DATABASE_URL` presente es error de arranque,
  el registro de acciones va al journal y la única vía documentada de
  despliegue es el Quadlet propio de `examples/podpot.container`, con
  guía de migración en `docs/migracion-fase-0.md`.
- **Escaparate honesto:** licencia MIT visible y declarada en backend y
  frontend, versión alineada y comprobada por
  `scripts/check-publication.sh`, README bilingüe con estado real y
  limitaciones, e imagen construida en CI sin push en cada PR.
- **Ligereza medida, no prometida:** método y script en
  `docs/ligereza.md` y `scripts/measure-lightness.sh`; la línea base se
  mide en entorno real antes de release, sin cifras inventadas.

## Lo que no deja

El modelo nuevo sigue siendo trabajo posterior: tarjetas por
`podpot.stack`, recursos sin dueña, externos, editor seguro con
validación del generador, Down, Build, Update, auto-update gobernado,
consumo, terminal, limpieza protegida, ajustes en HOME, despliegue final
con HOME completo y bilingüismo de la interfaz. La fase 1 construye el
modelo sobre esta cerradura sin rehacerla.

## Riesgos residuales conocidos

- Cerrar sesión invalida en servidor mientras el proceso vive; una cookie
  capturada antes del logout podría volver a valer tras reiniciar hasta
  caducar. Resolverlo exige estado en HOME o rotación de secreto.
- La guarda de unidad propia depende de declararla en configuración; la
  identidad automática llega en la fase 6.
- Si el proveedor OIDC no devuelve `auth_time` fresco con `max_age=0`,
  las acciones delicadas quedan bloqueadas: falla cerrado.
- El ejemplo Quadlet usa especificadores de systemd (`%h`, `%t`) y debe
  probarse en el entorno de Lorenzo antes de release; la línea base de
  ligereza también. Sin eso, no hay release posterior a la fase 0.
