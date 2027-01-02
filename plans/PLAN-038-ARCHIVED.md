# PLAN-038 — Fase 6: despliegue especificado completo y bilingüismo

Plan de la fase 6 de podpot: dejar el despliegue tal
como se cerró en el grill —HOME completo y sockets— y
el panel y la documentación en español e inglés, con la
publicación preparada sin ejecutarla. Se ejecuta en PR
secuenciales a `development`, cada uno con su change de
OpenSpec antes que el código y el panel habitable tras
cada fusión. No se fusiona nada a `main` ni se publica
release durante la fase: la puerta sigue abierta
—ejemplo completo probado en la máquina de Lorenzo con
`%h` y `%t` expandiendo HOME entero, referenciados
repartidos editables, generador montado contra su Podman
real, journal montado leído de verdad, consumo y
terminal contra su Podman real, limpieza sin tocar lo
referenciado en su casa, ajustes persistidos en su HOME,
webhook contra su receptor, política con etiqueta
efectiva tras recrear, temporizador contra su systemd
real, comprobación contra sus registros, actualización
global y vuelta atrás contra su Podman real, limpieza
sin ofrecer la anterior protegida, identidad automática
en su despliegue y botón de versión contra GHCR real—,
ligereza medida allí en reposo, mirando, con la
periódica armada, durante una comprobación, con
vigilancia en ventana y con el despliegue completo y
los diccionarios cargados, tabla de `docs/ligereza.md`
rellenada y aprobación expresa.

## PR de la fase

1. **Despliegue completo en el ejemplo.** Fusionado
   como #120: HOME completo en
   escritura y directorio de ejecución en la misma ruta
   dentro y fuera, journal, generador y zona horaria
   comentados en solo lectura, fuera los montajes
   mínimos de dentro de HOME, sin reetiquetado SELinux
   por defecto dicho en ejemplo y guía, referencia fuera
   de HOME con montaje a mano enseñado, degradados de
   ajustes, estado y hora nombrando el montaje de HOME,
   guía `docs/despliegue.md` como puerta con la de
   migración de la fase 0 como histórico enlazado y
   guardas de publicación del ejemplo completo.
2. **Generador gobernado, SELinux e identidad propia
   automática.** Fusionado como #121: detección del
   generador con versión dicha y aviso si difiere,
   SELinux leído con diagnóstico y salidas sin
   desactivarlo, identidad propia automática que falla
   hacia proteger y zona de despliegue en la principal.
3. **Publicación preparada y botón de versión.**
   Fusionado como #122: GHCR y
   versionado semántico con minor por ruptura escritos,
   workflow de release auditado sin ejecutarlo ni
   tocarlo con los cambios para la interfaz web
   listados en la guía, botón de comprobar versión de
   podpot al pulsar sobre el cliente v2 —digest de
   `latest` y etiquetas— y vuelta atrás de podpot
   documentada con digest fijado. Sin publicar nada.
4. **Cimientos de traducción.** Fusionado como #123:
   diccionarios por idioma
   y zona con claves tipadas y paridad en CI, mecanismo
   propio con chunk diferido por idioma y presupuesto
   de 96 KiB medido en CI, preferencia en Ajustes y
   selector en cabecera aplicados al instante sin
   reiniciar ni reautenticar, y shell, principal sin
   tarjetas y Ajustes bilingües; el resto del panel
   sigue en español hasta el PR 5.
5. **Panel entero bilingüe.** Fusionado como #124:
   todas las zonas y errores
   de usuario en español e inglés con paridad tipada,
   salida cruda de herramientas tal cual y barrido de
   textos sin clave; diccionarios de 67,82 kB en
   español y 65,28 kB en inglés en el build de CI,
   contra el presupuesto de 96 KiB por chunk.
6. **Documentación bilingüe.** Fusionado como #125:
   README en
   inglés como puerta con español enlazado, 21 guías
   vivas con gemela en el otro idioma y paridad guardada
   e históricos solo en español con nota de archivo.
7. **Cierre de la fase 6.** Hecho en local en
   `chore/phase6-closeout`, cerrado al fusionarlo:
   estado hecho en README EN/ES y `AGENTS.md`, barrido
   de restos, enlace del panel a la guía de publicación
   por idioma, guardas con prueba negativa doble y este
   plan archivado con la puerta de release anotada
   abierta como único criterio sin marcar.

## Criterios de salida

- [x] Ejemplo de despliegue completo con HOME en la
  misma ruta y sockets, montajes exactos explicados,
  degradados dichos por pieza ausente y referencia fuera
  de HOME con montaje a mano enseñado. Evidencia: PR
  #120 fusionado, ejemplo `examples/podpot.container`
  con `Volume=%h:%h` y `Volume=%t:%t` sin montajes
  mínimos de dentro de HOME, guía `docs/despliegue.md`
  y su gemela, y guardas del ejemplo en la comprobación
  de publicación. Que `%h` y `%t` expandan en la máquina
  de Lorenzo y los referenciados repartidos se editen
  queda en la puerta, no aquí.
- [x] Generador detectado con versión dicha, SELinux
  documentado e identidad propia automática que falla
  hacia proteger. Evidencia: PR #121 fusionado, zona de
  despliegue en la principal, generador del anfitrión
  montado y nunca empaquetado, modo SELinux leído con
  diagnóstico sin desactivarlo y unión protegida en
  conflicto. El generador y SELinux de su distribución
  quedan en la puerta.
- [x] Publicación preparada sin ejecutar: GHCR, semántico
  con minor por ruptura, solo amd64, workflow auditado,
  botón de versión al pulsar y vuelta atrás de podpot
  documentada. Evidencia: PR #122 fusionado y guía
  `docs/publicacion.md` con su gemela, incluidos los
  siete cambios del workflow de release listados para
  la interfaz web sin aplicar —el job de imagen
  construye hoy el commit anterior al bump—. Sin
  release publicada y versión 0.3.1.
- [x] Panel entero en español e inglés con selector y
  preferencia en Ajustes, errores traducidos por código
  y peso de diccionarios medido y guardado. Evidencia:
  PR #123 y #124 fusionados, 962 claves por idioma con
  paridad tipada y diccionarios de 67,82 kB en español
  y 65,28 kB en inglés en el build de CI contra el
  presupuesto de 96 KiB por chunk, con solo el
  diccionario propio en el chunk de idioma.
- [x] README en inglés como puerta con español enlazado
  y guías vivas en ambos idiomas con paridad guardada.
  Evidencia: PR #125 fusionado, 21 guías vivas
  emparejadas con gemela enlazada y mismo número de
  secciones guardado por publicación, y 32 históricos
  e internos solo en español con nota de archivo.
- [x] Documentación en estado hecho con guardas de
  publicación y prueba negativa. Evidencia: este
  cierre, con README EN/ES y `AGENTS.md` en fases 0 a 6
  cerradas al fusionarlo, barrido de restos, enlace
  del panel a la guía de publicación por idioma y
  guardas que fallan si la fase 6 se vende como
  pendiente o la release o la puerta como hechas, con
  prueba negativa doble hecha y revertida.
- [ ] Puerta de release: abierta, sin excepción, hasta
  la prueba entera en la máquina de Lorenzo, la ligereza
  medida con todas sus condiciones, la tabla rellenada y
  su aprobación expresa antes de `main` o release.
