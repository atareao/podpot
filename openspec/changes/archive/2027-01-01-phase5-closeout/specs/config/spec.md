# config Specification

## MODIFIED Requirements

### Requirement: URL del webhook de fallos

La configuración SHALL aceptar `PODPOT_WEBHOOK_URL` como
variable opcional semilla heredada del webhook: si
Ajustes declara URL o apagado expreso, eso manda y la
variable queda tapada diciéndolo; si Ajustes no dice
nada y la variable existe, se usa enseñando su origen
heredado. Su ausencia, sin nada en Ajustes, SHALL apagar
el webhook. Definida vacía o con un valor que no sea una
URL `http` o `https` con host, el arranque SHALL fallar
nombrando la variable sin publicar su valor. El volcado
de arranque SHALL decir solo si el webhook está
activado, nunca la URL.
