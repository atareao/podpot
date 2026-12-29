# Proposal

## Why

Los PR 1 a 5 de la fase 2 dejaron el editor seguro entero:
guardado validado con el generador, referenciados editables,
mover y renombrar por etiqueta y borrado por capas. Queda el
PR 6 del plan `plans/PLAN-034.md`: que no quede vía provisional
de escritura ni documentación que la prometa, y que la fase se
pueda verificar entera contra sus criterios de salida.

## What Changes

- Retirada de los restos de la vía tipada que convivan: la
  lectura de la definición para la ficha deja de llamarse
  borrador y pierde su cara de escritura —ya no se deserializa
  desde un cuerpo ni resuelve fichero y unidad como si fuera a
  escribirse—; queda como definición leída, solo lectura.
- Búsqueda en el árbol: sin aviso provisional, sin
  `unmodelled_content`, sin escritura por campos modelados y
  sin borrado genérico sin capas en código, specs vigentes,
  README ni `AGENTS.md`. Lo histórico que lo nombra lleva su
  nota de histórico o es guía de su fase.
- `AGENTS.md` con la fase 2 cerrada, las filas de editor,
  acceso a systemd/Podman y autenticación en estado hecho y
  las trampas nuevas escritas.
- README en inglés y español con la fase 2 cerrada y las
  limitaciones con su fase nombrada; guía del editor
  contrastada contra el comportamiento.
- `plans/PLAN-034.md` archivado con checklist cerrado,
  criterios de salida comprobados y puerta de release anotada
  como abierta. Documento de cierre de la fase en el molde de
  la fase 1.
- Comprobación de publicación ampliada con guardas de esta
  fase sin volverse frágil.

## Impact

Sin comportamiento nuevo: la única superficie que cambia es
interna —el nombre y la forma del tipo que lee la definición—
y la respuesta de la ficha no cambia. Cerradura, sesiones,
método de ligereza y puerta de release intactos. No se fusiona
a `main` ni se publica release: la puerta sigue abierta.
