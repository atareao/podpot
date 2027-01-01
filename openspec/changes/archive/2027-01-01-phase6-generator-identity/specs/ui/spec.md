# ui Specification

## ADDED Requirements

### Requirement: Zona de despliegue en la principal

La pantalla principal SHALL enseñar una zona de despliegue
sin página nueva: generador y ruta con su versión, versión
de Podman y aviso si difieren, identidad propia declarada
o detectada con su conflicto si lo hay, y SELinux con su
modo y diagnóstico. Lo degradado SHALL decirse con su
remedio y nada SHALL venderse como probado en máquina real.

#### Scenario: Zona con conflicto de identidad

- **WHEN** la identidad declarada y la detectada se
  contradicen
- **THEN** la zona SHALL enseñar el conflicto y que se
  protege la unión
