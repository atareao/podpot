## MODIFIED Requirements

### Requirement: Socket de Podman

La configuración SHALL reconocer `PODPOT_PODMAN_SOCKET`, que indica la ruta del socket de la API de Podman para el inventario y el borrado de objetos. Cuando no esté definida SHALL usar por defecto el socket rootless del usuario (`$XDG_RUNTIME_DIR/podman/podman.sock`).

#### Scenario: Valor por defecto

- **WHEN** `PODPOT_PODMAN_SOCKET` no está definida
- **THEN** la ruta del socket SHALL ser `$XDG_RUNTIME_DIR/podman/podman.sock`

#### Scenario: Valor explícito

- **WHEN** `PODPOT_PODMAN_SOCKET` apunta a un socket
- **THEN** la aplicación SHALL usarlo para la API de Podman

## ADDED Requirements

### Requirement: Journal de logs

La configuración SHALL reconocer `PODPOT_JOURNALCTL` con la ruta absoluta del binario que lee journald y `PODPOT_JOURNAL_DIRS` con directorios absolutos de journal separados por dos puntos. Sin declarar SHALL usarse el `journalctl` del `PATH` y los directorios conocidos `/run/log/journal` y `/var/log/journal`. Declarada vacía, relativa o con entrada vacía SHALL ser error de arranque que nombra la variable sin publicar su valor. Sin binario o sin directorio existente el proceso SHALL arrancar igual y los logs SHALL nacer degradados y dichos.

#### Scenario: Valores por defecto

- **WHEN** ninguna de las dos variables está definida
- **THEN** SHALL usarse el `journalctl` del `PATH` y los directorios conocidos que existan

#### Scenario: Valor relativo

- **WHEN** `PODPOT_JOURNALCTL` o una entrada de `PODPOT_JOURNAL_DIRS` es relativa o vacía
- **THEN** el arranque SHALL fallar nombrando la variable sin publicar su valor

#### Scenario: Sin journal alcanzable

- **WHEN** ningún directorio configurado existe
- **THEN** el proceso SHALL arrancar y el flujo de logs SHALL nacer degradado y dicho
