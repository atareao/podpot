# ui Specification

## ADDED Requirements

### Requirement: Down desde el panel con lista exacta

El panel SHALL ofrecer Down en la tarjeta y en su ficha, con
confirmación previa de lista exacta: servicios que se paran y
ya parados, redes que se retiran, redes respetadas con su
motivo y con quién se comparten, y volúmenes, imágenes y
archivos conservados. La confirmación SHALL decir que la red
retirada vuelve sola al arrancar la tarjeta. Con bloqueos, el
diálogo SHALL enseñarlos sin ofrecer ejecutar. La tarjeta
propia protegida SHALL NOT ofrecer Down ejecutable y el motivo
SHALL leerse en el botón. Al ejecutar, el panel SHALL esperar
el trabajo lanzado en la sesión y enseñar el resultado por
elemento sin resumir el parcial.

#### Scenario: Confirmación con la lista exacta

- **WHEN** se abre Down en una tarjeta con red propia y otra
  compartida
- **THEN** el diálogo lista qué se para, qué red se retira,
  cuál se respeta y con quién, y lo conservado, antes de
  actuar

#### Scenario: Tarjeta propia sin Down ejecutable

- **WHEN** la tarjeta es la propia de podpot
- **THEN** el botón Down nace desactivado y su motivo se lee
  en el propio botón

#### Scenario: Down cancelado

- **WHEN** se cierra el diálogo sin confirmar
- **THEN** nada se para ni se retira
