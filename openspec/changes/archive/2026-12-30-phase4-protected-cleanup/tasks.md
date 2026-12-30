# Tasks

## 1. Inventario detallado y foto para limpieza

- [x] 1.1 Inventario ampliado: uso de volúmenes y
      redes, fecha e infra por contenedor; fecha y
      tamaño de volumen si el listado lo da; fecha,
      interna y contenedores de red; padre, fecha,
      tamaños, etiquetas, uso, *dangling* y solo
      lectura de imagen. Parseo tolerante, sin foto
      de disco y sin recorrer volúmenes.
- [x] 1.2 Parser con claves que pueden referenciar
      objetos sin modelar, capturadas solo para el
      juicio de limpieza.
- [x] 1.3 Foto para limpieza: instantánea, inventario
      de la misma lectura y bloqueos del
      descubrimiento; imagen de `.volume` reclamada,
      `Mount=` en el uso de externos y discrepancia
      de referencia por nombre al día.
- [x] 1.4 Puerto de borrado con clase contenedor, sin
      forzado y sin volúmenes colgando; doble y
      cliente real al día.

## 2. Elegibilidad y API

- [x] 2.1 Elegibilidad pura por categoría con
      conjunto protegido, bloqueo entero ante foto
      incompleta, espacio estimado o desconocido y
      conteos protegidos.
- [x] 2.2 Rutas `POST /api/v1/cleanup/plan` y
      `POST /api/v1/cleanup` en mutaciones, con
      reautenticación en las dos, selección exacta,
      nombres de volumen comprobados en servidor y
      códigos estables propios.
- [x] 2.3 Ejecución como trabajo con re-resolución al
      ejecutar y al arrancar, parcial por elemento,
      negativa sin forzar, serialización global y por
      tarjeta y registro sin contenido.
- [x] 2.4 Tests backend con fechas fijas y esperas
      por condición: referencia por nombre protege,
      ambiguo protege, imagen de tarjeta parada
      protege, imagen vieja de Update ofrecida con su
      etiqueta, volumen referenciado no ofrecido,
      capa degradada bloquea entero, nombre de
      volumen, elemento que deja de ser huérfano y
      negativa de Podman.

## 3. Página de limpieza

- [x] 3.1 Tipos y API de limpieza; ruta diferida
      `/limpieza` y enlaces desde la pantalla
      principal y desde externos como su única salida.
- [x] 3.2 Página con plan bajo demanda, categorías y
      lista exacta, espacio estimado o desconocido,
      selección por elemento sin limpiar todo,
      confirmación con lo seleccionado y lo que se
      respeta, volúmenes con nombre escrito y aviso
      de datos, reautenticación guiada sin ejecutar
      sola y resultado por elemento esperando el
      trabajo.
- [x] 3.3 Etiquetas en llano del trabajo y de
      últimas acciones.
- [x] 3.4 Tests de frontend con texto exacto y
      consultas acotadas: categorías y selección,
      volumen reforzado, bloqueos dichos,
      reautenticación y parcial enseñado.

## 4. Documentación y cierre

- [x] 4.1 Guía `docs/limpieza-protegida.md` en estado
      hecho, con lo que solo se prueba en máquina
      real y la puerta de release abierta.
- [x] 4.2 README EN/ES, `AGENTS.md`,
      `plans/PLAN-036.md` y guías que nombran la
      limpieza como futura actualizados: PR 4
      fusionado en el #107 y PR 5 hecho en local, sin
      vender el cierre de la fase.
- [x] 4.3 Specs fundidas en `limpieza`, `modelo`,
      `ui`, `api-shell`, `registros` y
      `progreso-de-trabajos`, y change archivado.
- [x] 4.4 Verificación local completa: rustfmt,
      clippy, tests de librería sin el bloque lento,
      integración `arranque`, `git diff --check` y
      publicación. Frontend sin ejecutar en local por
      falta de pnpm: su primera prueba es CI.
- [ ] 4.5 `openspec validate --strict` si la
      herramienta existe en la máquina.
