## ADDED Requirements

### Requirement: Mutaciones con cabecera CSRF

Las mutaciones de la superficie autenticada y el logout SHALL exigir la cabecera `x-podpot-request: 1` además de la sesión: la cookie sola NO SHALL bastar para mutar. Sin la cabecera, la respuesta SHALL ser `403` con código `csrf_rejected`, distinto del `401` sin sesión y del `403` `forbidden` de lista permitida, y el logout sin cabecera NO SHALL borrar ni invalidar la sesión. Un `Origin` ajeno o un `Sec-Fetch-Site` cruzado en una mutación SHALL rechazarse igual, sin ejecutar nada.

#### Scenario: Logout sin cabecera CSRF

- **WHEN** se pide `POST /api/v1/auth/logout` con sesión pero sin `x-podpot-request: 1`
- **THEN** SHALL responder `403` con código `csrf_rejected` y la sesión SHALL seguir viva

#### Scenario: Mutación con sesión y sin cabecera

- **WHEN** una identidad permitida pide una mutación con sesión válida pero sin la cabecera
- **THEN** SHALL responder `403` con código `csrf_rejected`, sin confundirse con pérdida de sesión
