# progreso-de-trabajos Specification

## ADDED Requirements

### Requirement: Trabajo de limpieza sin tarjeta dueña

La limpieza SHALL ejecutarse como trabajo de acción sin tarjeta
dueña, con tipo `cleanup`, objetivo de limpieza y sin tarjetas
afectadas fingidas. SHALL serializarse con clave global de
limpieza y con una clave por tarjeta del modelo, para no correr
a la vez que acciones de tarjeta que puedan crear o usar
objetos. Su salida SHALL vivir en el trabajo, sin mezclarse en
el flujo de logs de ninguna tarjeta. Solo lo encolado SHALL
poder cancelarse, como el resto.

#### Scenario: Limpieza espera a una tarjeta accionando

- **WHEN** una tarjeta tiene un trabajo en curso y se confirma
  una limpieza
- **THEN** el trabajo de limpieza SHALL esperar en cola dicho
  como en cola

#### Scenario: Parcial por elemento

- **WHEN** un elemento seleccionado deja de ser huérfano o
  Podman lo retiene y los demás se borran
- **THEN** el trabajo SHALL terminar parcial con el motivo por
  elemento
