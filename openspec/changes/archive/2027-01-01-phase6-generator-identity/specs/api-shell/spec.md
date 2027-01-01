# api-shell Specification

## ADDED Requirements

### Requirement: Lectura de despliegue tras el gate

`GET /api/v1/deployment` SHALL servir tras el gate el
estado del generador con su versión, la versión de Podman
si el socket la da, el aviso si difieren, la identidad
propia resuelta con su fuente y conflicto, y el modo
SELinux con su diagnóstico, en la envoltura habitual y sin
secretos ni salidas nuevas.

#### Scenario: Despliegue degradado dicho

- **WHEN** falta el generador o no hay identidad
- **THEN** la lectura SHALL decirlo con su remedio, sin
  fingir capacidad
