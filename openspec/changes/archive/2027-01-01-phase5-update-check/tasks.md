# Tasks

## 1. Cliente de registro y comparación

- [x] 1.1 Puerto de comprobación con doble y cliente v2: HEAD con caída a GET acotado, digest de cabecera o calculado, redirecciones seguras y plazo por fuente.
- [x] 1.2 Token con credencial de `AuthFile=` alcanzable o archivo del usuario montado, en memoria y nunca en registro, errores ni estado.
- [x] 1.3 Comparación local para `local`, `.image` y `.build` sin ejecutar nada, y errores clasificados por servicio.

## 2. Motor, API y estado

- [x] 2.1 Fuentes deduplicadas, concurrencia acotada con serialización por registro y resultado por servicio.
- [x] 2.2 Comprobación manual y en seco como trabajo, sin reautenticación, y lectura de la última comprobación.
- [x] 2.3 Última comprobación y resultado en el estado persistente, degradado dicho si no se puede anotar, y marca que caduca en la instantánea.
- [x] 2.4 Registro con resumen y tests backend contra registro de mentira.

## 3. Panel

- [x] 3.1 Tipos y API de comprobación y sección en la página con lista por grupos, motivos y salidas, sin botón de actualizar.
- [x] 3.2 Botón en seco sobre políticas efectivas y marca en tarjeta y servicio.
- [x] 3.3 Etiquetas en últimas acciones y tests de frontend con texto exacto y consultas acotadas.

## 4. Documentación y cierre

- [x] 4.1 Guía de comprobación en estado hecho, con puerta de release abierta.
- [x] 4.2 README EN/ES, `AGENTS.md`, `plans/PLAN-037.md` y guías de política y temporizador actualizados sin vender el resto de la fase.
- [x] 4.3 Specs fundidas y change archivado.
- [ ] 4.4 `openspec validate --strict`.
