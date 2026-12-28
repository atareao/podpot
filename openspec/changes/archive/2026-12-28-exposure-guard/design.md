# Design

## Decisiones

- La cerradura vive en `Config::from_source`: si la configuración no es
  segura, no hay `Config` y `main` no abre listener. Ninguna ruta posterior
  tiene que volver a preguntar si el bind era seguro.
- Loopback seguro es `IpAddr::is_loopback`: `127.0.0.0/8` y `::1`, nada más.
  `0.0.0.0` y `::` son fuera de loopback aunque el puerto se publique solo
  en `127.0.0.1` del anfitrión: el proceso no puede saber cómo se publicó,
  y no se añade variable de confianza que declare segura la publicación.
- La lista permitida y los hosts viajan en `OidcSettings`, ya validados: el
  PR 4 los aplica a identidades y el PR 5 a Host/Origin sin reparsear. El
  `Debug` de `OidcSettings` redacta la lista a conteos, como los secretos.
- Secretos por archivo se leen acotados en `secret.rs`: archivo regular, no
  vacío, máximo 16 KiB, UTF-8, recorte solo del blanco final. El error nombra
  la variable `_FILE`, nunca la ruta ni el contenido. El secreto de sesión
  conserva el mínimo de 32 bytes tras el recorte.
- Issuer y redirect se parsean a mano, sin dependencia nueva: esquema
  `http`/`https`, autoridad sin credenciales, sin fragmento y host válido.
  Issuer HTTPS salvo host loopback de prueba; redirect HTTPS salvo HTTP con
  host loopback y bind loopback. `localhost` cuenta como host loopback para
  estas dos excepciones de desarrollo; el bind sigue exigiendo IP loopback.
- Listas y hosts: separados por comas, espacios recortados, entrada vacía y
  comodín `*` son error, duplicados deduplicados. Hosts sin esquema, ruta,
  credenciales ni comodines; `host` o `host:puerto`, minúsculas, IPv6 entre
  corchetes. Un redirect casa con un host permitido sin puerto solo si usa
  el puerto por defecto de su esquema.
- Orden de validación: bind, completitud OIDC, origen de los secretos,
  secreto de sesión, lista permitida, hosts y URLs. Todo fallo es de
  arranque y nombra la variable que hay que tocar; fuera de loopback, un
  secreto ausente nombra su variante `_FILE`, que es la única vía válida ahí.
- Una variable de secreto definida vacía cuenta como definida para el
  conflicto con su `_FILE`: fallar cerrado antes que adivinar cuál manda.

## Fuera de alcance

- Aplicar la lista permitida en callback y gate, sesión de 7 días: PR 4.
- CSRF, Host/Origin en HTTP, cabeceras y salud mínima: PR 5. Aquí los hosts
  solo se parsean y se contrastan con el redirect.
- Reautenticación, guardas provisionales y ejemplo Quadlet: PR 6 y 7.
