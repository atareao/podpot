# Publicación de podpot: registro, versión y vuelta atrás

[English](publicacion.en.md)

La publicación está preparada, no ejecutada. La puerta de release sigue abierta, sin excepción: ejemplo
completo probado en la máquina de Lorenzo, ligereza
medida allí con todas sus condiciones, tabla de
`docs/ligereza.md` rellenada y aprobación expresa antes
de fusionar a `main` o publicar nada. Hasta entonces la
versión es 0.3.1 y puede que la imagen aún no exista en
el registro: si el botón de versión dice que el
registro no la conoce, es lo esperable, no un fallo de
tu despliegue.

## Registro y etiquetas

La imagen vive en GHCR, el registro de GitHub, porque
el repositorio ya vive ahí y no hay cuenta ni secreto
nuevo que mantener:

- `ghcr.io/atareao/podpot:X.Y.Z`, la versión semántica
  exacta de cada release.
- `ghcr.io/atareao/podpot:latest`, la última release,
  para poder seguirla o volver atrás fijando la
  anterior.
- Solo amd64, por decisión cerrada. No hay manifiesto
  multi-arquitectura ni imagen arm64.
- Actualización manual: podpot no se autoactualiza por
  defecto ni tiene botón de actualizarse a sí mismo.

En producción fija una versión o un digest en el
Quadlet propio y actualiza a mano cuando decidas:

```ini
Image=ghcr.io/atareao/podpot:0.4.0
```

o, con el digest exacto que enseña el botón de versión
o el registro:

```ini
Image=ghcr.io/atareao/podpot@sha256:...
```

`latest` en el ejemplo es solo el punto de partida:
quien lo deja así acepta que un reinicio puede traer
una versión nueva sin haberla elegido. Si pones
`AutoUpdate=registry` a mano en el Quadlet propio, la
tarjeta protegida lo enseña y avisa del corte, pero no
es el camino recomendado: la propia se actualiza a
mano, mirando.

## Versionado

Semántico, con la regla de la casa mientras la mayor
sea 0: un cambio rompiente sube minor en vez de saltar
a 1.0.0, una funcionalidad sube minor y el resto sube
patch, según los commits convencionales desde el
último tag. La 1.0 se decide expresamente cuando la
puerta se cruce y el despliegue completo esté probado,
no por acumulación. La primera release tras la puerta
será la minor siguiente a 0.3.1 por las rupturas
acumuladas de las fases 1 a 5, y el changelog la dirá
como tal. La versión vive alineada en
`backend/Cargo.toml`, `backend/Cargo.lock`,
`frontend/package.json` y `.vampus.yml`; la
comprobación de publicación falla si difieren.

## Comprobar si hay versión nueva

En la página de actualizaciones, la sección *Versión
de podpot* tiene el botón *Comprobar versión de podpot*. Solo al pulsar pregunta al registro de la
imagen declarada de la propia —el digest de `latest` y
las etiquetas para nombrar la última versión
semántica—, sin descargar capas, sin reiniciar, sin
aviso automático y sin credenciales nuevas. Sin pulsar
no hay llamada: cero telemetría, como todo en podpot.

Enseña la versión del binario que corre, el digest que
corre, el digest de `latest` y si hay versión nueva.
Fijar una versión en el Quadlet no ciega el botón:
pregunta por `latest` del mismo repositorio, así que
quien fija sabe igualmente que hay una nueva. Si la
propia no está identificada, su imagen es local o el
registro no responde, lo dice con el motivo y la
salida, sin inventar veredicto. Cada comprobación
queda en últimas acciones con su resultado resumido,
sin digest completo.

## Actualizar podpot a mano

1. Pulsa el botón de versión y anota la versión y el
   digest disponibles, y el digest que corre: es tu
   vuelta atrás.
2. Descarga la imagen nueva sin tocar la que corre:

   ```sh
   podman pull ghcr.io/atareao/podpot:X.Y.Z
   ```

3. Edita el Quadlet propio —desde el editor del panel,
   validado, o por SSH— y fija la versión nueva en
   `Image=`. Guardar no reinicia nada.
4. Reinicia la unidad propia sabiendo que el panel se
   corta unos segundos: desde su tarjeta con aviso de
   corte y reautenticación, o por SSH con
   `systemctl --user restart podpot.service`.
5. Comprueba que vuelve: salud en
   `/api/v1/health`, sesión, la zona de despliegue y el
   botón de versión diciendo al día.
6. No borres la imagen anterior hasta confirmar que la
   nueva vive unos días. La limpieza protegida no
   ofrece lo referenciado, pero una anterior sin
   referenciar puede ofrecerse como huérfana: déjala
   estar hasta pasado tu plazo.

## Volver atrás

Si la nueva falla, la vuelta es fijar lo anterior y
reiniciar; un panel caído no puede revertirse a sí
mismo, así que el procedimiento es por SSH:

1. Edita el Quadlet propio y fija la versión anterior
   o su digest exacto, el que anotaste antes de
   actualizar:

   ```ini
   Image=ghcr.io/atareao/podpot@sha256:...
   ```

2. Si la imagen anterior ya no está en disco,
   descárgala: `podman pull` de esa versión o digest.
3. Recarga y reinicia:

   ```sh
   systemctl --user daemon-reload
   systemctl --user restart podpot.service
   ```

4. Comprueba salud, sesión y versión al volver, y deja
   la imagen que falló en disco hasta entender por qué:
   borrarla borra la evidencia.

Ajustes, estado, copias y Quadlets viven en HOME y no
los toca la imagen: volver atrás de versión no vuelve
atrás de datos. Si una release futura migrara un
formato, su changelog tendría que decirlo antes de
que la instales.

## El workflow de release, auditado sin ejecutarlo

`.github/workflows/release.yml` existe desde antes de
la fase 6 y nunca se ha ejecutado contra la puerta.
Auditado en seco en el PR 3 de la fase 6; tocarlo
exige la interfaz web de GitHub con la sesión de
Lorenzo, porque la app de GitHub no tiene permiso de
workflows. Nada de lo de abajo entra hasta que él lo
aplique ahí, y el workflow no se da por probado hasta
su primera ejecución tras la puerta, con él delante.

Qué hace hoy: dispara solo al empujar a `main`, con la
guarda del commit `chore: release` contra el bucle;
comprueba la línea base de publicación antes de
bumpear; decide el bump por commits convencionales con
la regla de minor por ruptura en 0.x —sin tag previo el
rango es todo el historial y la primera release sale
minor—; sube la versión con vampus en Cargo y frontend
y refresca solo la entrada de podpot en el lock;
comprueba que el tag destino no existe; genera el
changelog con git-cliff; commitea, etiqueta anotado y
empuja `main` y el tag; construye la imagen y la
publica en GHCR con versión y `latest`; abre la GitHub
Release; y resincroniza `development` avisando sin
tumbar la release si hay conflicto. Nunca se dispara
desde `development`, nunca actualiza podpot en ninguna
máquina y nunca salta la puerta: fusionar a `main` es
la decisión expresa que lo dispara.

Lo que la auditoría pide cambiar, en orden de gravedad:

1. **El job de imagen construye el commit equivocado.**
   Su descarga sin `ref` trae el commit que disparó el
   workflow, anterior al bump que `prepare` empuja a
   `main`: la imagen llevaría el binario con la versión
   vieja etiquetada como nueva. Arreglo exacto, en el
   job `image`:

   ```yaml
       - uses: actions/checkout@v4
         with:
           ref: ${{ needs.prepare.outputs.tag }}
   ```

2. **La arquitectura no está fijada.** Solo amd64 es
   decisión cerrada y hoy lo cumple el runner por
   accidente. En el paso de construcción:

   ```yaml
           platforms: linux/amd64
   ```

3. **Permisos anchos para todos los jobs.** El bloque
   superior da escritura de contenidos y paquetes a
   los tres. Mínimos por job: `prepare` con
   `contents: write`, `image` con `contents: read` y
   `packages: write`, `release` con `contents: write`,
   y fuera el bloque superior. El token de
   administrador que `prepare` usa para empujar a
   `main` sigue haciendo falta con ruleset en repo
   personal; que sea de alcance mínimo y solo de este
   repo queda en manos de Lorenzo.
4. **Herramientas sin fijar.** Acciones por etiqueta
   mayor, la toolchain desde `master`, vampus desde el
   HEAD de su repo y git-cliff en su última versión:
   una release debería construirse con lo mismo que se
   auditó. Fijar por SHA o versión exacta antes de la
   primera ejecución.
5. **`git add -A` en el commit de release** puede
   barrer cualquier archivo que un paso deje en el
   árbol. Limitar a los archivos de versión, el lock y
   el changelog.
6. **Sin puerta de tests en el workflow.** Confía en el
   CI del PR que fusiona a `main`; un empuje directo a
   `main` publicaría sin tests. O protección de rama
   que exija CI verde, o un job de tests antes de
   `prepare`.
7. **Sin firma ni atestación.** No se pide en esta
   fase y no se vende como hecho: la integridad de
   quien despliega es fijar versión o digest, y el
   botón enseña el digest. La atestación de
   procedencia queda como mejora posterior con sus
   permisos propios.

## Ligereza por versión

Cada release publica su ligereza medida, no prometida:
método y condiciones en `docs/ligereza.md`, con las
cifras de esa versión y su digest. Sin medición no hay
cifra, y la primera release espera a la línea base en
la máquina de Lorenzo como el resto de la puerta.
