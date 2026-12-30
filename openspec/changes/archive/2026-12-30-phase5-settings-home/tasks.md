# Tasks

## 1. Ajustes y estado en HOME

- [x] 1.1 Rutas resueltas al arrancar: XDG absoluto,
      relativo ignorado y dicho, defecto de HOME y
      sin ruta degradado sin impedir arrancar.
- [x] 1.2 Módulo de ajustes: lectura con origen por
      clave, validación por clave, guardado atómico
      `0600` en directorio `0700`, claves desconocidas
      conservadas, corrupto sin sobrescribir sin copia
      previa y conflicto por huella.
- [x] 1.3 Estado de actualizaciones separado, vacío y
      versionado, con el mismo guardado serializado y
      conflicto si cambió fuera.
- [x] 1.4 Foto viva en el estado compartido y
      aplicación en caliente sin reiniciar.

## 2. Webhook mudado y API

- [x] 2.1 Precedencia Ajustes sobre variable semilla,
      avisador reconstruido al guardar y fan-out que
      siembra o suelta la foto sin avisar del inicial
      y sin comparar apagado.
- [x] 2.2 `GET` y `PUT /api/v1/settings` tras la
      cerradura, reautenticación solo al cambiar la
      URL, errores por clave sin publicar la URL y
      registro del cambio sin contenido.
- [x] 2.3 Tests backend: atómico y permisos, corrupto
      con copia, desconocida conservada, inválido
      entero rechazado, precedencia heredada,
      aplicación en caliente, degradado sin montaje y
      reautenticación solo con URL.

## 3. Página de Ajustes

- [x] 3.1 Tipos y API de ajustes, clave de consulta y
      ruta diferida `/ajustes` con enlace desde la
      pantalla principal.
- [x] 3.2 Página con origen enseñado, cada preferencia
      diciendo cuándo manda, degradado de solo
      lectura con montaje, error por clave,
      reautenticación guiada sin guardar sola y aviso
      de guardado.
- [x] 3.3 Etiqueta en llano en últimas acciones y
      tests de frontend con texto exacto y consultas
      acotadas.

## 4. Documentación y cierre

- [x] 4.1 Guía `docs/ajustes.md` en estado hecho, con
      montajes, mudanza del webhook y puerta de
      release abierta; ejemplo con montajes mínimos.
- [x] 4.2 README EN/ES, `AGENTS.md`,
      `plans/PLAN-037.md` y guías que nombran Ajustes
      como futuro actualizados sin vender el resto de
      la fase.
- [x] 4.3 Specs fundidas en `ajustes`, `api-shell`,
      `ui`, `registros`, `alertas`, `deploy` y
      `config`, y change archivado.
- [ ] 4.4 `openspec validate --strict` —sin marcar:
      la herramienta no existe en esta máquina—.
