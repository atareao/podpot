# Design

## Decisiones

- La referencia a reetiquetar es la efectiva de la fuente resuelta —registro o local, o la resultante de `.image` o `.build`—, no el nombre del archivo del recurso ni el `Image=` crudo cuando apunta a un recurso. Referencia fijada por digest bloquea dicho.
- Compartida significa compartir la referencia efectiva normalizada. El plan lista todos y bloquea si alguno no entra: sin anotación, anterior o candidata distintas, imagen declarada cambiada, bloqueado en el modelo, ya revertido en otro estado o la propia entrando solo por compartir.
- Orden del trabajo: reetiquetar una vez, anotar el estado y reiniciar solo lo que corría en secuencia con resultado por servicio. Reetiquetado fallido no anota ni reinicia; reinicio fallido deja la marca y dice el parcial.
- Protección en limpieza hasta el bloqueo puesto si está revertida y hasta la actualización anotada más el plazo vigente si no. Cambiar el plazo mueve lo no revertido y no reescribe bloqueos puestos.
- Descarte reetiqueta la candidata como declarada si sigue en disco antes de limpiar la anotación, sin reiniciar; si no está se dice y se descarta igual; si reetiquetar falla no se descarta nada. Conserva el digest avisado.
- La descarga desde la ficha de un `.image` también reetiqueta la declarada con la candidata, así que exige la misma confirmación expresa que el Update de tarjeta sobre un revertido.
- Una actualización nueva de tarjeta o global sustituye la revertida anterior; una descarga de ficha `.image` la conserva porque no aplica nada a los contenedores.
- Sin webhook de vuelta manual: quien la pide está delante. El evento de vuelta atrás es del PR 7 automático.
- La marca del modelo se deriva del estado, el plazo, la hora y el inventario de la misma foto, sin pedir una segunda foto a Podman.

## Riesgos

- Reetiquetar toca el almacén compartido de imágenes; la prueba real en la máquina de Lorenzo es puerta de release.
- La canonización de nombres cortos al reetiquetar debe casar con cómo Quadlet y Podman resuelven al arrancar; se verifica contra su Podman real.
- El bloqueo no gobierna el temporizador nativo; el aviso honesto con salida es obligatorio en ficha y plan.
