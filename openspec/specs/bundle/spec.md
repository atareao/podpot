# bundle Specification

## Purpose
TBD - created by archiving change antd-bundle-budget. Update Purpose after archive.

## Requirements

### Requirement: Presupuesto individual por chunk de Ant Design
Todo chunk de producción cuyo nombre empiece por `vendor-antd` SHALL tener un tamaño raw menor que `500 * 1024` bytes. El presupuesto SHALL aplicarse por chunk individual; la suma de chunks NO SHALL utilizarse como criterio de este requisito.

#### Scenario: Build de producción dentro del presupuesto
- **GIVEN** una configuración de Vite en modo `production` con `manualChunks` que separa `antd` y sus dependencias `rc-*`
- **WHEN** se ejecuta un build con `write: false`
- **THEN** SHALL existir al menos un chunk `vendor-antd*`
- **AND** cada chunk `vendor-antd*` SHALL tener `code.length < 500 * 1024`

#### Scenario: Chunk que excede el presupuesto
- **GIVEN** un build de producción en el que un chunk `vendor-antd*` pesa `>= 500 * 1024` bytes
- **WHEN** se ejecuta el test de presupuesto
- **THEN** el test SHALL fallar con un mensaje que incluya el nombre del chunk y su tamaño en kB

### Requirement: Ant Design permanece en la aplicación
La optimización SHALL conservar la dependencia `antd`, `@ant-design/icons` y los componentes usados por el panel. NO SHALL eliminarse ni sustituirse por otra librería.

#### Scenario: Dependencia presente tras la optimización
- **GIVEN** el build de producción resultante
- **WHEN** se inspeccionan `package.json` y el código de la aplicación
- **THEN** `antd` SHALL seguir declarado como dependencia
- **AND** los componentes SHALL seguir importándose desde `antd`

### Requirement: Test de presupuesto tipado
El test de presupuesto SHALL compilar sin errores de TypeScript bajo la configuración estricta del proyecto.

#### Scenario: Salida de build tipada
- **GIVEN** `build()` de Vite devuelve `RollupOutput | RollupOutput[]`
- **WHEN** TypeScript comprueba `frontend/tests/tamanoDelBundle.test.ts`
- **THEN** NO SHALL haber errores `TS2339` ni `TS7006`
- **AND** el filtrado de chunks SHALL usar el discriminante `type === 'chunk'`

#### Scenario: Aislamiento del test
- **GIVEN** un entorno de ejecución Node y `testTimeout: 60000`
- **WHEN** se ejecuta `npx vitest run tests/tamanoDelBundle.test.ts`
- **THEN** el test SHALL ejecutarse sin escribir ficheros en disco (`write: false`)

### Requirement: Chunk diferido de terminal con presupuesto

La librería de terminal (`@xterm/xterm` y
`@xterm/addon-fit`) SHALL viajar en un chunk propio
`vendor-terminal`, cargado solo al abrir el diálogo de
terminal, con tamaño raw menor que `400 * 1024` bytes.
Ningún chunk de la entrada SHALL importarlo de forma
estática: la primera carga del panel NO SHALL incluir
xterm.js ni su CSS. El presupuesto SHALL aplicarse al
chunk individual y el test SHALL fallar con el nombre
y el tamaño en kB si se pasa.

#### Scenario: Primera carga sin terminal

- **WHEN** se ejecuta el build de producción con
  `write: false`
- **THEN** SHALL existir un chunk `vendor-terminal`
  por debajo del presupuesto y ningún chunk alcanzado
  estáticamente desde la entrada SHALL importarlo

#### Scenario: Chunk de terminal que excede el presupuesto

- **GIVEN** un build en el que `vendor-terminal` pesa
  `>= 400 * 1024` bytes
- **WHEN** se ejecuta el test de presupuesto
- **THEN** el test SHALL fallar con un mensaje que
  incluya el nombre del chunk y su tamaño en kB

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