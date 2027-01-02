# ui Specification

## MODIFIED Requirements

### Requirement: Panel entero bilingüe

El panel entero SHALL enseñarse en español e inglés
según la preferencia guardada, con selector en la
cabecera: shell, principal con tarjetas y ficha,
editor, crear, limpieza, actualizaciones, ajustes,
terminal y diálogos. Ningún texto del escaparate SHALL
vender la documentación bilingüe ni el cierre de la
fase antes de su PR.

### Requirement: Página de Ajustes diferida

El panel SHALL tener página de Ajustes en ruta diferida `/ajustes`, enlazada desde la pantalla principal, con origen de cada valor enseñado, cada preferencia diciendo cuándo empieza a mandar, degradado de solo lectura con el montaje que falta y reautenticación guiada sin guardar sola al volver. La política por defecto SHALL decir que se aplica a los servicios nuevos y ofrecer aplicarla a los existentes con lista exacta. SHALL llevar el campo de idioma sobre la misma preferencia que el selector de la cabecera, y NO SHALL llevar campos de arranque u OIDC.

#### Scenario: Política por defecto aplicada

- **WHEN** se abre Ajustes
- **THEN** la página SHALL decir que la política por defecto se aplica a los servicios nuevos y ofrecer aplicarla a los existentes
