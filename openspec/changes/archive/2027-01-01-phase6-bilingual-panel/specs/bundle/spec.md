# bundle Specification

## MODIFIED Requirements

### Requirement: Chunk diferido por idioma con presupuesto

Cada diccionario propio SHALL viajar en un chunk
propio `locale-es` o `locale-en`, cargado solo para el
idioma efectivo y fuera de la primera carga, con
tamaño raw menor que `96 * 1024` bytes con los
diccionarios enteros del panel. Solo el diccionario
propio SHALL ir al chunk de idioma; el locale de Ant
Design SHALL viajar con su vendor, porque compartir
chunk con el locale por defecto de Ant Design arrastra
el idioma no elegido a la primera carga. El test de
bundle SHALL fallar con el nombre y el tamaño en kB si
un chunk de idioma se pasa o entra en la primera
carga. Si la cifra real obliga a mover el presupuesto,
el cambio SHALL llevar la cifra y el motivo escritos.
