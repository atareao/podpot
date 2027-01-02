# Tasks

## 1. Change

- [x] 1.1 Change de OpenSpec antes que el código, con deltas
  de `editor`, `modelo` y `registros` para los tres
  hallazgos de la pasada del 2027-01-02.

## 2. Generador real

- [x] 2.1 Drenar la salida del generador entera en flujo
  buscando el bloque de cada unidad esperada, con la cola
  enseñada acotada y sin bloquear ni matar al proceso.
- [x] 2.2 Test con un generador de mentira fiel a la salida
  real: raíz grande, bloque del candidato más allá de
  64 KiB, y rechazo acotado si el bloque no aparece.

## 3. Referencias con `%t`

- [x] 3.1 Llevar el directorio de ejecución del despliegue
  al modelo y expandir `%t` al juzgar referencias, sin
  inventarlo cuando no se conoce.
- [x] 3.2 Tests: `Volume=%t:%t` sin discrepancia con
  directorio conocido y no accesible con motivo sin él.

## 4. Journal propio

- [x] 4.1 Cola con `--output-fields` acotados, drenaje
  completo más allá del tope y plazo ajustado, con el
  degradado enseñado como hasta ahora.
- [x] 4.2 Test con un `journalctl` de mentira que emite más
  del tope: la lectura termina y no vence el plazo.

## 5. Cierre

- [x] 5.1 Specs fundidas y change archivado.
- [x] 5.2 Verificación local: formato, clippy, tests de
  librería sin el bloque lento, publicación y
  `git diff --check`.
- [ ] 5.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.
