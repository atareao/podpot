# Proposal

## Why

La vuelta atrás manual ya reetiqueta la imagen anterior sin tocar el Quadlet, pero exige una persona delante. Este PR 7 de la fase 5 observa la ventana tras actualizar y, si la imagen nueva rompe el servicio con una señal exacta, vuelve sola y avisa.

## What Changes

- Observación persistida por servicio actualizado por podpot —tarjeta, global y ficha que aplica— con ventana de Ajustes, 10 minutos por defecto y entre 1 y 60, desde que el contenedor nuevo arranca; la observación abierta se dice abierta al cerrar el trabajo.
- Señales exactas: unidad fallida, bucle con dos o más reinicios del contenedor dentro de la ventana, o healthcheck *unhealthy* tras su periodo de arranque declarado. Sin señal no hay vuelta: lo lento sin healthcheck no vuelve por tardar.
- Vigilancia acotada: avisos del vigilante systemd y lecturas de inspección solo de los servicios en ventana, con apagado al cerrar; fuera de ventana no se sondea nada.
- Parar o reiniciar a mano durante la ventana cancela la observación, dicho en ficha y registro.
- Vuelta automática con el mecanismo del PR 6 como trabajo sin persona: reetiquetar la anterior, reiniciar lo que corría, marca de revertida y bloqueo de la candidata durante el plazo, sin duplicar si la manual llegó antes.
- Cobertura por origen dicha: actualizaciones de podpot siempre; del temporizador nativo solo en lo observable si podpot conocía la imagen anterior, y sin anterior guardada no se inventa ninguna.
- Webhook de vuelta atrás con claves exactas y registro con actor podpot, sin logs, contenido ni secretos.
- Panel con estado de observación en tarjeta y ficha y textos de Ajustes mandando en la ventana; guía de vuelta atrás automática.

## Capabilities

### Modified Capabilities

- `actualizaciones`: observación, señales, cancelación manual y vuelta automática.
- `ajustes`: ventana y observación en el estado persistente.
- `alertas`: evento de vuelta atrás en el webhook.
- `modelo`: estado de observación por servicio y tarjeta.
- `registros`: observación, cancelación y vuelta automática registradas.
- `ui`: observación en tarjeta y ficha y ventana en Ajustes.

## Impact

Backend: puerto de inspección acotada, vigilancia que duerme fuera de ventana, armado al actualizar y al observar el nativo, ejecución automática reutilizando la manual. Frontend: marcas y textos. Sin dependencias nuevas y sin tocar workflows. Puerta de release abierta: vuelta automática contra el Podman y systemd reales de Lorenzo y ligereza con vigilancia en ventana.
