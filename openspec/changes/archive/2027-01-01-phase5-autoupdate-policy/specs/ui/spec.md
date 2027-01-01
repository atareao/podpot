# ui Specification

## ADDED Requirements

### Requirement: Política de autoactualización en el panel
La tarjeta y la ficha de servicio SHALL enseñar la política declarada y efectiva, la marca pendiente, la mezclada y el aviso de temporizador no gobernado, con botón de política que abre selector y plan exacto con bloqueos y avisos antes de confirmar. La propia SHALL enseñar aviso de corte si lleva política a mano y NO SHALL ofrecer activarla.

#### Scenario: Confirmar con lista exacta
- **WHEN** se elige una política nueva en una tarjeta
- **THEN** el diálogo SHALL listar los archivos exactos que se tocarían antes de confirmar

### Requirement: Defecto aplicado al crear y a existentes desde el panel
La creación SHALL aplicar el defecto de Ajustes a la plantilla de servicio y decirlo antes de guardar, sin el aviso de que no se escribe `AutoUpdate=`. Ajustes SHALL ofrecer aplicar el defecto a existentes con plan exacto, exclusiones dichas y reautenticación guiada sin ejecutar sola al volver, y su texto SHALL decir que la política por defecto ya manda al crear.

#### Scenario: Ajustes ya manda
- **WHEN** se abre Ajustes en este PR
- **THEN** la página SHALL decir que el defecto se aplica a los servicios nuevos y ofrecer aplicarlo a los existentes
