# bundle Specification

## ADDED Requirements

### Requirement: Chunk diferido por idioma con presupuesto

Cada diccionario con su locale de Ant Design SHALL
viajar en un chunk propio `locale-es` o `locale-en`,
cargado solo para el idioma efectivo y fuera de la
primera carga, con tamaño raw menor que `96 * 1024`
bytes. El test de bundle SHALL fallar con el nombre y
el tamaño en kB si un chunk de idioma se pasa o entra
en la primera carga.
