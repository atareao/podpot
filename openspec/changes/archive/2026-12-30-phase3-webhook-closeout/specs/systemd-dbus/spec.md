# systemd-dbus Specification

## REMOVED Requirements

### Requirement: Eventos de progreso de job

**Reason**: desde el PR 2 de la fase 3 el progreso vigente
son los trabajos de acción y este puerto quedó interno y
sin consumidor; su retirada completa es el PR 7 de cierre
de la fase.

**Migration**: quien necesite progreso usa los trabajos de
acción y su canal; la espera del fin del job propio al
accionar una unidad no cambia.
