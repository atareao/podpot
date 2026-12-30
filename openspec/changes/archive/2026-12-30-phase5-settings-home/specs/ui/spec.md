# ui Specification

## ADDED Requirements

### Requirement: Página de Ajustes diferida
El panel SHALL tener página de Ajustes en ruta diferida `/ajustes`, enlazada desde la pantalla principal, con origen de cada valor enseñado, cada preferencia diciendo cuándo empieza a mandar, degradado de solo lectura con el montaje que falta y reautenticación guiada sin guardar sola al volver. NO SHALL llevar selector de idioma ni campos de arranque u OIDC.

#### Scenario: Política por defecto aún no aplicada
- **WHEN** se abre Ajustes en este PR
- **THEN** la página SHALL decir que la política por defecto se guarda pero aún no se aplica a ningún servicio
