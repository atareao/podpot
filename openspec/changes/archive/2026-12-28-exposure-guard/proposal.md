# Proposal

## Why

Hoy podpot arranca en cualquier bind sin autenticación: basta escribir
`BIND_ADDRESS=0.0.0.0:8080` sin variables OIDC para exponer el panel entero
—crear, editar y borrar Quadlets, parar unidades— a quien alcance el puerto.
Y con OIDC encendido entra cualquier identidad que el proveedor autentique,
porque no hay lista permitida ni siquiera en configuración. Es el agujero que
la fase 0 existe para cerrar, y se cierra en la configuración antes de tocar
el flujo OIDC: una configuración insegura no arranca.

Este es el PR 3 de la fase 0 del plan `plans/PLAN-032.md`.

## What Changes

- Cerradura de exposición al leer la configuración: loopback seguro es solo
  `127.0.0.0/8` y `::1`. Fuera de loopback —incluidos `0.0.0.0`, `::`, LAN y
  VPN— el arranque exige OIDC completo, lista permitida no vacía, hosts
  permitidos, redirect HTTPS con host permitido y secretos por archivo.
- Sin OIDC solo se arranca en loopback. Con OIDC se exige lista permitida
  también en loopback: encender OIDC sin lista no significa que entre
  cualquiera.
- Variables nuevas: `PODPOT_ALLOWED_USERS`, `PODPOT_ALLOWED_GROUPS`,
  `PODPOT_ALLOWED_HOSTS`, `PODPOT_OIDC_CLIENT_SECRET_FILE` y
  `PODPOT_SECRET_FILE`. Secretos por entorno solo en loopback; una variable
  de secreto y su variante `_FILE` a la vez es error.
- Issuer y redirect se validan como URL absolutas sin credenciales ni
  fragmento; HTTPS salvo issuer loopback de prueba y redirect HTTP loopback
  con bind loopback.
- Una cerradura a medias —lista, hosts, redirect o secreto de sesión sin
  OIDC completo— es error de arranque que nombra la variable, sin publicar
  valores.
- El volcado de arranque publica modo, bind, hosts y conteos de la lista;
  nunca usuarios, grupos ni secretos.

## Capabilities

### New Capabilities

(ninguna)

### Modified Capabilities

- `config`: variables de lista permitida, hosts y secretos por archivo, con
  validación cruzada contra el bind.
- `autenticacion`: el modo `disabled` solo existe en loopback; el modo
  `oidc` exige lista permitida en configuración.
- `deploy`: escuchar fuera de loopback dentro del contenedor exige la
  cerradura completa; no hay variable de confianza que la apague.

## Impact

- Cambio rompiente de despliegue: instalaciones con bind fuera de loopback
  sin OIDC, con secretos por entorno o sin lista permitida dejan de arrancar
  hasta completar la configuración. Va en notas de release; mientras la
  mayor sea 0, sube minor. La receta completa llega con el ejemplo Quadlet
  del PR 7.
- La lista permitida se exige y se parsea aquí, pero aplicarla a identidades
  —callback y revalidación por petición— es el PR 4. Entre este PR y el
  siguiente no se despliega un estado intermedio como fase 0 cerrada.
- Sin cambios de flujo OIDC, sesión, HTTP ni modelo de Quadlets.
