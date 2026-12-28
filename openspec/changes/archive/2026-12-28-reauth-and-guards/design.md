# Design

## Contexto

La sesión ya lleva `auth_time` firmado y la respuesta de sesión publica
`recent_auth_until`, pero nadie lo exige. El login no acepta parámetros,
el callback emite siempre sesión nueva con `jti` nuevo y el `PendingLogin`
solo guarda `nonce` e instante. La edición reescribe desde el struct
tipado sin mirar el fichero actual, las acciones llaman a systemd sin
comprobar que la unidad sea Quadlet y los logs ni siquiera preguntan. La
configuración no conoce la identidad propia y el fake compila siempre.

## Decisiones

- **Ayudante de exigencia reciente.** `session::autenticacion_reciente`
  decide si un `auth_time` está dentro de los 15 minutos (borde incluido,
  futuro solo dentro del margen de reloj de 60 segundos ya usado con el
  ID token) y `middleware::exigir_autenticacion_reciente` lo aplica a la
  identidad de la petición. Sin identidad —modo `disabled`, solo
  loopback— no hay reautenticación que pedir: no hay proveedor al que
  volver y el modo ya es desarrollo local. En modo `oidc` el gate
  garantiza identidad, así que la ausencia no abre nada.
- **Orden de guardas.** En editar y borrar, primero `protected_unit`
  —es absoluto, ni reautenticando se puede— y después
  `reauth_required`. En unidades, parar la propia es `protected_unit` y
  reiniciarla pide step-up antes de tocar systemd. Arrancar la propia es
  ordinario. El registro de acción apunta también los rechazos.
- **Login con parámetros.** `GET /api/v1/auth/login` acepta
  `reauth=1` y `return_to=<ruta local>`. El retorno se valida en el
  servidor: empieza por una sola barra, sin barra invertida, sin
  caracteres de control y con longitud acotada a 512 caracteres;
  cualquier otra cosa cae a `/`. La validación no confía en el panel.
- **PendingLogin completo.** Guarda destino local, marca de
  reautenticación, instante de emisión (monótono para el TTL y época para
  juzgar la frescura) y, si había sesión válida y permitida al pedir el
  login, el `sub` esperado y su `jti`. Una sesión revocada o fuera de
  lista no cuenta como sesión existente: el step-up no resucita un `jti`
  cerrado por logout.
- **Callback de step-up.** Además de lo de siempre —state, canje, ID
  token, lista—, exige mismo `sub` que el esperado si lo había y
  `auth_time` presente, no futuro más allá del margen de reloj y no
  anterior al inicio del login menos ese margen: la autenticación tiene
  que haber ocurrido para este step-up, no ser una vieja dentro de la
  ventana. Si algo falla, `401` con la envoltura y sin cookie nueva: la
  sesión anterior queda como estaba, ni sustituida ni rejuvenecida. Si
  sale bien, cookie nueva con el `auth_time` del ID token, mismo `jti`
  si era la misma sesión (y el `refresh_token` nuevo, si viene, se guarda
  bajo ese `jti`), y `302` a la ruta local guardada.
- **URL de autorización.** `build_authorization_url` recibe si es
  reautenticación y añade `prompt=login` y `max_age=0` solo entonces.
- **Edición canónica.** El servicio lee el fichero actual, lo parsea a
  los campos modelados y renderiza ese parseo: si el render difiere del
  contenido exacto —o ni siquiera renderiza, por ejemplo un contenedor
  sin `Image=`—, la edición se bloquea con `unmodelled_content` sin
  tocar el fichero ni recargar. La validación del borrador nuevo va
  antes, para que un valor inválido siga siendo `invalid_value`. Es
  conservador a propósito hasta el editor seguro de la fase 2.
- **Identidad propia.** `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET` se
  parsean juntas: una sin la otra es error de arranque que nombra la que
  falta; la unidad se valida como nombre de unidad y el fichero como
  basename con extensión de Quadlet y stem válido. El listado y el
  stream publican `protected: true` en la unidad propia para que el
  panel deshabilite parar, editar y borrar, enseñe el aviso y pida
  confirmación de reinicio avisando del corte; el lote de parada la
  excluye. La guarda de verdad sigue en la API: el flag es presentación.
- **Solo Quadlets.** La capa systemd comprueba antes de actuar: el
  cliente D-Bus lee el estado y, si la unidad no es Quadlet reconocida,
  contesta `UnitNotFound` sin llamar a `StartUnit`/`StopUnit`/
  `RestartUnit`; el fake hace lo mismo sin mutar y cuenta las acciones
  ejecutadas para que los tests midan que no se ejecutó ninguna. Los
  logs preguntan el estado antes de seguir el contenedor y contestan
  `unit_not_found` si no es Quadlet.
- **Fake fuera de release.** El módulo fake solo compila con
  `cfg(any(test, debug_assertions))` y la configuración rechaza
  `PODPOT_SYSTEMD=fake` cuando no hay debug assertions, nombrando la
  variable. Tests y desarrollo debug lo conservan.
- **Panel.** `esErrorDeReautenticacion` detecta el `403
  reauth_required` sin confundirlo con sesión perdida ni con lista. Al
  guardar una edición, el borrador del formulario se guarda en
  `sessionStorage` solo en ese salto, con retorno `/?editar=<fichero>`;
  al volver, la página abre la edición de esa Quadlet con el borrador
  restaurado y lo borra al guardar o cancelar. Al borrar o reiniciar la
  propia, el retorno es `/?reautenticado=1` y la página avisa de que hay
  que confirmar otra vez: nada se reejecuta solo.
