# Design

## Contexto

El producto actual ya exige la cerradura completa fuera de loopback, pero
nadie puede copiar una receta de despliegue que la respete: el ejemplo
compose se retiró en el PR 1 y la receta `run` del justfile levanta un
contenedor que escucha en `0.0.0.0:8080` sin OIDC, así que el proceso ni
arranca. El ejemplo tiene que ser coherente con el spike validado
(`keep-id`, bus de usuario montado, linger) y con el contrato de
configuración cerrado en la fase 0, sin adelantar el despliegue final de
la fase 6.

## Decisiones

- **Especificadores de systemd para rutas del usuario.** El ejemplo usa
  `%h` para el HOME y `%t` para el directorio de ejecución en `Volume=` y
  en `Environment=`, en vez de marcadores de usuario y UID que cada quien
  deba sustituir a mano. Quadlet no resuelve rutas relativas que empiezan
  por `%` precisamente para dejar pasar los especificadores de systemd a
  la unidad generada. Queda como riesgo anotado: el ejemplo se prueba en
  la máquina de Lorenzo antes de release, y si alguna distribución no los
  expande como se espera, el ejemplo pasa a marcadores explícitos. No se
  publica como universal sin esa prueba.
- **Montajes mínimos del producto actual.** Solo el directorio de
  Quadlets en la misma ruta —podpot lee y escribe ahí con las rutas del
  anfitrión— y el directorio de ejecución completo, que trae el bus de
  systemd y el socket de Podman. Nada de HOME completo: los archivos
  referenciados fuera del directorio de Quadlets son fase 2 y el montaje
  final, fase 6. El README dice sin eufemismos que el socket de Podman
  montado equivale en la práctica a actuar como el usuario rootless.
- **Secretos como archivos de Podman.** `Secret=` monta cada secreto en
  `/run/secrets/` dentro del contenedor y las variables `_FILE` apuntan
  ahí. Ninguna variable de secreto en claro en el ejemplo, y la
  comprobación de publicación falla si aparece una.
- **Valores de ejemplo que no arrancan por accidente.** Issuer, client ID,
  redirect, lista permitida y hosts llevan valores de ejemplo evidentes
  que hay que sustituir; con ellos tal cual, el login no puede completarse
  contra ningún proveedor real. La cerradura no se apaga para que el
  ejemplo parezca funcionar.
- **La receta `run` deja de levantar.** En vez de mantener un atajo que el
  propio proceso rechaza, imprime la vía Quadlet y sale. El desarrollo
  local sigue siendo `just dev` en loopback más el panel con Vite.
- **Medición sin cifras inventadas.** El script mide un contenedor ya
  desplegado por nombre con estadísticas de Podman repetidas y tamaño de
  imagen, y deja la salida lista para pegar en la tabla con condiciones:
  commit, digest, versión de Podman, máquina, unidades listadas,
  navegador y logs abiertos o no. La tabla nace con el método y la línea
  base pendiente de la máquina de Lorenzo; es puerta de release, no
  excusa para rellenar números.
- **Sin tocar workflows.** CI ya incluye publicación, imagen sin push y
  suites; release ya guarda versión coherente, tag inexistente y
  sincronización de `development` visible si falla. Tocarlos no aporta y
  la subida de workflows va por otra vía.
