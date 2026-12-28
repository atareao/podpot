## ADDED Requirements

### Requirement: Reautenticación y unidad protegida en el panel

El panel SHALL detectar el `403` con código `reauth_required` sin tratarlo como pérdida de sesión ni como acceso denegado, y SHALL guiar a reautenticarse con retorno local a la vista actual. Si la acción era guardar una edición, el panel SHALL guardar el borrador del formulario en `sessionStorage` solo al saltar a reautenticar, SHALL restaurarlo al volver a la misma Quadlet y SHALL borrarlo al guardar o cancelar; NO SHALL guardarse borrador en el servidor. Tras reautenticar, el panel NO SHALL reejecutar solo el borrado, la edición ni el reinicio: el usuario confirma otra vez ya reautenticado.

La unidad propia declarada SHALL enseñarse como protegida: parar, editar y borrar SHALL estar deshabilitados con su aviso, la parada masiva del stack SHALL excluirla y reiniciarla SHALL pedir confirmación avisando de que el panel se cortará mientras podpot reinicia.

#### Scenario: Borrador conservado al reautenticar

- **WHEN** guardar una edición contesta `reauth_required` y el usuario vuelve de reautenticarse
- **THEN** la edición de la misma Quadlet SHALL abrirse con el borrador restaurado, sin guardar nada sola

#### Scenario: Borrado no reejecutado

- **WHEN** borrar contesta `reauth_required` y el usuario vuelve de reautenticarse
- **THEN** la Quadlet NO SHALL borrarse sola: SHALL hacer falta confirmar el borrado otra vez

#### Scenario: Unidad protegida en el listado

- **WHEN** el listado trae la unidad propia con `protected: true`
- **THEN** el panel SHALL marcarla protegida, deshabilitar parar, editar y borrar, y pedir confirmación con aviso de corte para reiniciarla
