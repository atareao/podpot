# Actualización global y comprobación periódica

[English](actualizacion-global-periodica.en.md)

Estado: hecho en el PR 5 de la fase 5, con la vuelta
atrás manual en el PR 6 —ver
`docs/vuelta-atras-manual.md`— y la automática en el
PR 7 —ver `docs/vuelta-atras-automatica.md`—, con la
fase 5 cerrada en `development` al fusionar su cierre.
La puerta de release sigue abierta sin excepción:
nada de esto autoriza fusionar a `main` ni publicar
release hasta probar el ejemplo en la máquina de
Lorenzo —actualización global y vuelta atrás contra su
Podman real, comprobación contra sus registros,
webhook de disponible contra su receptor y ligereza
medida allí en reposo, mirando, con la periódica armada
y durante una comprobación incluidos— y obtener su
aprobación expresa.

La página *Actualizaciones* actúa desde la lista de
comprobación: casillas para seleccionar servicios de
varias tarjetas y botón *Actualizar todo lo disponible*.
Todo lo disponible significa todo lo disponible del plan
confirmado, no todo servicio a ciegas.

## Plan exacto y ejecución

- El plan enseña servicios, fuentes deduplicadas entre
  tarjetas, tarjetas afectadas por una fuente compartida
  y excluidos con motivo.
- Ejecutar devuelve las listas confirmadas de servicios,
  fuentes y excluidos; el servidor re-resuelve contra el
  modelo y, si algo cambió, bloquea sin descargar.
- La propia solo entra seleccionada expresamente, con
  aviso de corte si corre y reautenticación reciente.
  Un todo nunca la arrastra: queda excluida dicha.
- Actualizar seleccionados sin la propia no pide
  reautenticación. La comprobación manual tampoco.
- Lo parado se queda parado: descarga o construye sin
  levantarlo. Solo se reinicia lo que corría y cambió
  de imagen.
- Revertidos con bloqueo vigente, no comprobables y
  bloqueados por `AuthFile=` quedan excluidos o
  bloqueados dichos, sin detener al resto.
- El resumen final es por servicio: sin cambio,
  actualizado y reiniciado, descargado sin reiniciar por
  parado, bloqueado o fallido. Un parcial no se vende
  como éxito cerrado.

## Imagen anterior guardada

Antes de descargar o reiniciar, podpot anota en el
estado persistente la imagen anterior y la candidata de
cada servicio actualizado, también en Update de tarjeta
y en la ficha de un `.image`. La página lo enseña como
*imagen anterior guardada*.

La protección en limpieza se adelantó a este PR: la
imagen anterior y la candidata anotadas no se ofrecen
en limpieza mientras el plazo o el bloqueo de revertida
vigan. Si el estado de actualizaciones es ilegible,
limpieza no ofrece imágenes ni caché y lo dice, dejando
el resto de categorías. El botón de vuelta atrás vive
en la ficha del servicio desde el PR 6.

Sin estado escribible no hay descarga: el plan bloquea
dicho con el montaje que falta, porque descargar sin
anotar la anterior rompería la promesa de la vuelta
atrás.

## Comprobación periódica

Ajustes manda en frecuencia y hora sin reiniciar:
apagada, cada hora, cada 6 horas, diaria o semanal el
lunes, por defecto diaria a las 04:00 en la zona
horaria del sistema. Una sola tarea duerme hasta la
próxima hora debida calculada desde Ajustes y la última
comprobación persistida, sin sondeo corto; cambiar
Ajustes la despierta y recalcula.

Si podpot estuvo caído y la comprobación venció, al
arrancar hay una sola de recuperación con espera corta
y dispersión, no una ráfaga por periodo perdido. Una
hora inexistente por cambio de hora se ejecuta en la
primera hora válida siguiente; una repetida, en su
segunda aparición.

Si el temporizador nativo está activo y su próximo
disparo cae en la misma noche —ventana local de 18:00
a 12:00— que la comprobación debida, los servicios con
política efectiva se excluyen de esa comprobación y se
anota *omitida por temporizador nativo*; los sin
política se comprueban igual. La comprobación manual
nunca se excluye.

El ejemplo Quadlet trae comentado el montaje en solo
lectura de `/etc/localtime`; sin él la zona aplicada
puede ser UTC y la página la enseña tal cual. No es el
despliegue completo de la fase 6.

La marca de disponible caduca al comprobar al día, al
actualizar o al cambiar la imagen declarada. La página
enseña última, próxima, zona horaria y omitidas.

## Webhook de disponible y registro

Si se activa en Ajustes, el webhook avisa una vez por
digest nuevo, no en cada comprobación, con claves
exactas de evento, tarjeta, servicio, unidad, imagen
declarada, digest remoto y hora; sin logs, contenido ni
secretos. La comprobación en seco no avisa.

La periódica se registra con actor `podpot` y una línea
de resumen, sin una línea por servicio al día. La
actualización global se registra con actor, servicio y
resultado.
