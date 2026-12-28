# Design

## Contexto

El PR 3 dejó la lista parseada en `OidcSettings` (`allowed_users`,
`allowed_groups`) sin aplicarla. La sesión es un JWT `HS256` en cookie con
claims `sub`, `email`, `jti`, `iat`, `exp` y `logout_epoch`, vida de 8
horas y ventana de renovación de 2. El gate verifica firma y vigencia,
consulta revocaciones por `jti` y renueva de forma deslizante, con refresh
del proveedor si hay `refresh_token` asociado.

## Decisiones

- **Tipo de lista reutilizable en `config.rs`.** `Allowlist` guarda
  usuarios y grupos ya parseados y expone `permite(sub, email,
  email_verified, groups)`. `OidcSettings` la transporta; callback, gate
  y refresh consultan el mismo método, sin duplicar reglas.
- **Comparaciones.** `sub` y grupos exactos, sensibles a mayúsculas: son
  identificadores del proveedor. Email solo si `email_verified` es
  verdadero, comparado sin distinguir mayúsculas y con espacios
  recortados, porque así se escriben los correos en la lista.
- **Claims del ID token.** `email` pasa a opcional (puede no venir; sin
  email solo autorizan `sub` o grupo), `email_verified` opcional con
  defecto falso, `groups` opcional con defecto vacío y `auth_time`
  opcional. Tipos malformados —`groups` que no es lista de textos,
  `email_verified` que no es booleano— rechazan el token: serde no los
  deja pasar y no se inventa pertenencia.
- **Claims de sesión nuevos y obligatorios.** `email_verified`, `groups`
  y `auth_time` entran en el JWT firmados, sin `serde(default)`: una
  cookie antigua sin ellos no deserializa y deja de valer. `auth_time`
  viaja como segundos con `0` = el proveedor no lo envió.
  `deny_unknown_fields` sigue sellando la forma: un claim de rol no cabe.
- **Denegación distinguible.** `AppError::Forbidden` traduce a `403` con
  código `forbidden`. En el callback no se emite cookie; en el gate,
  además, se borra la cookie presentada. El mensaje es genérico y no
  revela la lista; la denegación se registra con `sub` y motivo genérico.
- **Revalidación por petición.** El gate comprueba la lista con los
  claims firmados y la configuración actual antes de renovar. Retirar a
  alguien de la lista y reiniciar podpot mata su cookie de 7 días.
- **Vida y ventana.** `SESSION_LIFETIME` pasa a 7 días y
  `RENEWAL_WINDOW` a 24 horas. Las purgas por TTL de `state.rs` ya se
  miden en `SESSION_LIFETIME`, así que revocaciones y refresh tokens
  acompañan la nueva vida sin tocar constantes. La marca de logout se
  guarda como instante de cierre —igual que la revocación del
  proveedor— y caduca con la sesión; el instante futuro que se guardaba
  antes no se purgaba hasta dos vidas.
- **Renovación.** La local conserva identidad completa, grupos,
  `auth_time`, `jti` y `logout_epoch`. La de proveedor contrasta la
  identidad nueva con la lista: si ya no está permitida, la sesión se
  cierra como revocada. Si el refresh trae otro `sub`, se conserva la
  identidad local sin reetiquetar la cookie, que es el contrato que los
  tests existentes ya fijaban. El `auth_time` original se conserva
  también tras refresh: la reautenticación delicada del PR 6 medirá
  desde la autenticación real, no desde un refresh silencioso.
- **Respuesta de sesión.** Publica `sub`, email, `auth_time` (nulo si el
  proveedor no lo envió) y `recent_auth_until` (`auth_time` + 15
  minutos, nulo en el mismo caso). No publica grupos ni email
  verificado.
- **Panel.** Un `403` de la consulta de sesión es «autenticado no
  permitido»: ni se reintenta ni se confunde con «sin sesión». La guarda
  muestra un mensaje claro —conceder el scope de grupos o pedir acceso—
  sin enseñar la lista. El callback denegado vuelve a la portada con
  `?acceso=denegado` y la portada muestra el mismo aviso: nadie aterriza
  en un JSON crudo tras autenticarse.

## Riesgos

- Grupos en cookie: quien tenga la cookie puede leerlos aunque vaya
  firmada y `HttpOnly`. Es el precio de revalidar sin estado ni llamadas
  al proveedor por petición; se minimiza no publicándolos en API ni en
  registros.
- Logout sin persistencia: la invalidación en servidor vive lo que el
  proceso. Documentado como riesgo residual de fase 0.
