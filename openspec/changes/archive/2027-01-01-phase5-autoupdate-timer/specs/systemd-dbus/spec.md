# systemd-dbus Specification

## ADDED Requirements

### Requirement: Puerto acotado al temporizador nativo
El cliente systemd SHALL exponer el gobierno de `podman-auto-update.timer` y `podman-auto-update.service` con los nombres fijos en el código, sin unidades arbitrarias del cliente y sin pasar por la guarda de Quadlets: leer existencia, estado de archivo, activo y subestado, calendario, próxima y último disparo, fragmento, drop-ins y comando del servicio si D-Bus lo da; habilitar y arrancar, parar y deshabilitar el temporizador; y lanzar el servicio esperando su job. El doble SHALL ejercer los mismos desenlaces sin bus.

#### Scenario: Nombre del cliente no entra
- **WHEN** una petición intenta nombrar otra unidad
- **THEN** NO SHALL existir vía para accionarla por este puerto
