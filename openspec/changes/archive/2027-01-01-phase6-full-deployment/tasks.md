# Tasks

## 1. Change

- [x] 1.1 Change de OpenSpec antes que el ejemplo, con
  delta de `deploy` para el despliegue completo y la
  retirada de los montajes mínimos como requisito.

## 2. Ejemplo y degradados

- [x] 2.1 Ejemplo reescrito: HOME completo y ejecución
  en la misma ruta, journal, generador y zona horaria
  comentados, fuera los mínimos de dentro de HOME, cada
  montaje explicado con su riesgo y cerradura intacta.
- [x] 2.2 Degradados de ajustes, estado y hora
  nombrando el montaje de HOME completo, con tests.
- [x] 2.3 Tarjeta propia protegida verificada contra el
  ejemplo completo.

## 3. Guía y estado hecho

- [x] 3.1 Guía `docs/despliegue.md` como puerta, con
  SELinux sin reetiquetado por defecto dicho, referencia
  fuera de HOME y degradado por pieza; migración de la
  fase 0 como histórico enlazado.
- [x] 3.2 README EN/ES, `AGENTS.md` y guías que nombraban
  montajes mínimos movidos a estado hecho de este PR
  sin vender SELinux probado, bilingüismo ni release.
- [x] 3.3 Plan del repo `plans/PLAN-038.md` con el PR 1
  hecho en local y el resto pendiente.

## 4. Guardas y cierre del PR

- [x] 4.1 Guardas de publicación del ejemplo completo
  con prueba negativa, invirtiendo las que prohibían
  HOME completo o exigían mínimos.
- [x] 4.2 Specs fundidas y change archivado.
- [ ] 4.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

## 5. Verificación

- [x] 5.1 Formato, clippy y tests de librería sin el
  bloque lento si se toca backend; `git diff --check`;
  publicación en verde con prueba negativa hecha y
  revertida; frontend y resto en CI.
