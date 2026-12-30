# bundle Specification

## ADDED Requirements

### Requirement: Chunk diferido de terminal con presupuesto

La librería de terminal (`@xterm/xterm` y
`@xterm/addon-fit`) SHALL viajar en un chunk propio
`vendor-terminal`, cargado solo al abrir el diálogo de
terminal, con tamaño raw menor que `400 * 1024` bytes.
Ningún chunk de la entrada SHALL importarlo de forma
estática: la primera carga del panel NO SHALL incluir
xterm.js ni su CSS. El presupuesto SHALL aplicarse al
chunk individual y el test SHALL fallar con el nombre
y el tamaño en kB si se pasa.

#### Scenario: Primera carga sin terminal

- **WHEN** se ejecuta el build de producción con
  `write: false`
- **THEN** SHALL existir un chunk `vendor-terminal`
  por debajo del presupuesto y ningún chunk alcanzado
  estáticamente desde la entrada SHALL importarlo

#### Scenario: Chunk de terminal que excede el presupuesto

- **GIVEN** un build en el que `vendor-terminal` pesa
  `>= 400 * 1024` bytes
- **WHEN** se ejecuta el test de presupuesto
- **THEN** el test SHALL fallar con un mensaje que
  incluya el nombre del chunk y su tamaño en kB
