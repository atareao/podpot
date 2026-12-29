# config Specification

## ADDED Requirements

### Requirement: Generador Quadlet y directorio de copias

La configuración SHALL leer `PODPOT_QUADLET_GENERATOR` como ruta
absoluta declarada del binario generador y `PODPOT_BACKUP_DIR` como
ruta absoluta declarada del directorio de copias previas. Una
variable definida vacía o con ruta relativa SHALL ser error de
arranque que nombra la variable sin publicar su valor. Sin
`PODPOT_QUADLET_GENERATOR`, la implementación real SHALL buscar las
rutas conocidas del generador de usuario y declarar el generador no
alcanzable si ninguna existe, sin impedir arrancar. Una ruta
declarada que no existe SHALL ser generador no alcanzable, no error
de arranque. Sin `PODPOT_BACKUP_DIR`, el directorio SHALL ser
`$XDG_STATE_HOME/podpot/backups` o
`~/.local/state/podpot/backups`; sin ninguno de los tres SHALL
quedar sin resolver y guardar se bloqueará con motivo, sin impedir
arrancar. Un directorio de copias dentro de la raíz descubierta
SHALL ser error de arranque. El volcado de arranque SHALL publicar
el generador declarado o su búsqueda y el directorio de copias o su
ausencia, sin secretos.

#### Scenario: Generador declarado

- **WHEN** `PODPOT_QUADLET_GENERATOR` declara una ruta absoluta
- **THEN** esa SHALL ser la ruta que valida, exista o no todavía

#### Scenario: Generador sin declarar

- **WHEN** no se declara el generador
- **THEN** se SHALL buscar en las rutas conocidas y declararse no
  alcanzable si ninguna existe, sin impedir arrancar

#### Scenario: Copias por defecto

- **WHEN** no se declara `PODPOT_BACKUP_DIR`
- **THEN** el directorio SHALL colgar del estado del usuario, fuera
  de la raíz descubierta

#### Scenario: Copias dentro de la raíz

- **WHEN** `PODPOT_BACKUP_DIR` apunta dentro del directorio de
  Quadlets
- **THEN** el arranque SHALL fallar nombrando la variable
