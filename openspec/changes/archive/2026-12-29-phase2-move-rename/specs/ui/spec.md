## ADDED Requirements

### Requirement: Mover servicio y renombrar tarjeta desde el panel

Cada servicio no protegido SHALL ofrecer moverlo de tarjeta y
cada tarjeta etiquetada no protegida SHALL ofrecer renombrarla.
Mover SHALL dejar elegir una tarjeta existente, una tarjeta
nueva por nombre o la tarjeta propia quitando la etiqueta,
dicho como tal. Antes de confirmar SHALL enseñarse el plan
exacto devuelto por el servidor: archivos que se tocan,
tarjeta origen y destino, si el destino ya existe y los
servicios se unen a él, y el aviso de que no se reinicia nada
y lo que corre quedará pendiente de aplicar. Solo con ese plan
a la vista SHALL poder confirmarse la ejecución. Un nombre
inválido SHALL avisarse sin ejecutar. Los bloqueos —conflicto,
rechazo del generador, sin generador, etiqueta ambigua o
tarjeta propia protegida— SHALL enseñarse con su motivo sin
resumirlos como éxito, y un parcial SHALL avisar con su lista.
La tarjeta propia de podpot NO SHALL ofrecer mover ni
renombrar. Sin autenticación reciente, el panel SHALL guiar a
reautenticarse y al volver nada SHALL reejecutarse solo.

#### Scenario: Mover con plan exacto

- **WHEN** se elige destino para un servicio y se pide el plan
- **THEN** SHALL enseñarse el archivo que se toca, origen y
  destino, y solo entonces podrá confirmarse

#### Scenario: Sacar a tarjeta propia dicho como tal

- **WHEN** se mueve un servicio eligiendo tarjeta propia
- **THEN** SHALL decirse que se quita la etiqueta y quedará en
  tarjeta propia

#### Scenario: Renombrar lista todos los archivos

- **WHEN** se renombra una tarjeta con varios servicios
- **THEN** la confirmación SHALL listar cada archivo que se
  reescribe antes de ejecutar

#### Scenario: Unión a destino existente avisada

- **WHEN** el nombre destino ya es una tarjeta con servicios
- **THEN** SHALL decirse que los servicios se unen a ella antes
  de confirmar
