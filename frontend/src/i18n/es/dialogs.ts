import type { Texto } from '../tipos'

/** Diálogos del panel del modelo: planes exactos y confirmaciones. */
export const dialogs = {
  'dialogs.cancel': 'Cancelar',
  'dialogs.close': 'Cerrar',
  'dialogs.requestingExactPlan': 'Pidiendo el plan exacto…',
  'dialogs.requestingPlan': 'Pidiendo el plan…',
  'dialogs.usedBy': 'Lo usan: {users}.',
  'dialogs.preservedHeading': 'Se conserva:',
  'dialogs.preservedShared': '(compartido con {cards})',
  'dialogs.blockedSuffix': ' — bloqueado: {message}',

  'dialogs.deleteCardTitle': 'Borrar la tarjeta {name}',
  'dialogs.deleteEntityTitle': 'Borrar «{name}»',
  'dialogs.deleteConfirm': 'Sí, borrar',
  'dialogs.deleteResultCard': 'Tarjeta {name}: {message}',
  'dialogs.deleteResultEntity': '«{name}»: {message}',
  'dialogs.deleteStopFirstHeading': 'Se pararán primero:',
  'dialogs.deleteUnitsToStopLabel': 'Unidades que se paran',
  'dialogs.deleteFilesHeading': 'Archivos que se borran:',
  'dialogs.deleteFilesLabel': 'Archivos que se borran',
  'dialogs.deleteFilesNote':
    'Cada archivo deja copia previa restaurable y se pide una sola recarga de systemd.',
  'dialogs.deletePreservedLabel': 'Recursos que se conservan',
  'dialogs.deletePreservedNote':
    'El borrado normal conserva volúmenes, redes e imágenes aunque el archivo se vaya.',
  'dialogs.deleteRealObject': 'Objeto real: {name}{state}.',
  'dialogs.deleteRealObjectNotCreated': ' (todavía no creado)',
  'dialogs.deleteRealObjectUnknown':
    ' (no se sabe si existe: la capa Podman no respondió)',
  'dialogs.deleteRealObjectCheckbox': 'Borrar también el objeto real{withData}',
  'dialogs.deleteRealObjectWithData': ', con sus datos',
  'dialogs.deleteAmbiguousImage':
    'La imagen coincide con varias del inventario: el objeto real no se borra hasta resolver cuál es.',
  'dialogs.deleteRealObjectKeptNote':
    'Sin marcar, solo se borra el archivo y el objeto real se conserva.',
  'dialogs.deleteVolumeNoWayBack': 'Los datos del volumen no tienen vuelta atrás.',
  'dialogs.deleteTypeVolumeName': 'Escribe el nombre exacto del volumen: {name}',
  'dialogs.deleteRealObjectInUseNote':
    'Si algo lo usa todavía, Podman se negará y se dirá parcial, sin forzar.',

  'dialogs.buildCardTitle': 'Build de la tarjeta {name}',
  'dialogs.buildTitle': 'Construir {name}',
  'dialogs.buildConfirm': 'Sí, construir',
  'dialogs.buildListHeading': 'Se construirán:',
  'dialogs.buildListLabel': 'Builds que se construyen',
  'dialogs.buildShared':
    ' — compartido con {cards}: la imagen nueva afectará a esas tarjetas en su próximo reinicio',
  'dialogs.buildAffected':
    ' — lo usarán en su próximo reinicio: {services}',
  'dialogs.buildNote':
    'Construir no reinicia ningún contenedor y la salida se lee en el flujo de logs de la tarjeta. Para aplicar la imagen nueva, Update o Restart.',

  'dialogs.downCardTitle': 'Down de la tarjeta {name}',
  'dialogs.downConfirm': 'Sí, hacer Down',
  'dialogs.downStopHeading': 'Se pararán:',
  'dialogs.downStopLabel': 'Servicios que se paran',
  'dialogs.downStoppedHeading': 'Ya están parados:',
  'dialogs.downStoppedLabel': 'Servicios ya parados',
  'dialogs.downNetworksRemoveHeading': 'Redes que se retiran con todo parado:',
  'dialogs.downNetworksRemoveLabel': 'Redes que se retiran',
  'dialogs.downNetworkGone': ' — ya no existe',
  'dialogs.downNetworkByName': ' — nombrada por nombre crudo',
  'dialogs.downNetworksNote':
    'La red retirada vuelve sola al arrancar la tarjeta, porque su archivo no se toca. Si algo ajeno la retiene, Podman se negará y se dirá parcial, sin forzar.',
  'dialogs.downNetworksPreservedHeading': 'Redes que se respetan:',
  'dialogs.downNetworksPreservedLabel': 'Redes que se respetan',
  'dialogs.downPreservedLabel': 'Volúmenes e imágenes que se conservan',
  'dialogs.downPreservedNote':
    'Down nunca borra volúmenes, imágenes ni archivos Quadlet: se conservan {files}.',

  'dialogs.labelResultUnchanged':
    'Ya estaba en la tarjeta destino: no se tocó ningún archivo.',
  'dialogs.labelResultJoined': ' Se unió a la tarjeta que ya existía.',
  'dialogs.labelResultOwn':
    '«{files}» quedó en tarjeta propia sin etiqueta. No se reinició nada.',
  'dialogs.labelResultMoved':
    '«{files}» movido a la tarjeta {card}.{joined} No se reinició nada; lo que corre queda pendiente de aplicar.',
  'dialogs.labelResultRenamed': {
    one: 'Tarjeta {source} renombrada a {card}: {count} archivo reescrito ({files}).{joined} No se reinició nada; lo que corre queda pendiente de aplicar.',
    other:
      'Tarjeta {source} renombrada a {card}: {count} archivos reescritos ({files}).{joined} No se reinició nada; lo que corre queda pendiente de aplicar.',
  },
  'dialogs.labelPartialRestored': ' Restaurados: {files}.',
  'dialogs.labelPartialNotRestored':
    ' Sin restaurar: {files}; sus copias previas quedaron listadas en la ficha.',
  'dialogs.labelGeneratorRejectedFile': ' Archivo rechazado: {file}.',
  'dialogs.labelGeneratorOutput': ' Salida del generador: {output}',
  'dialogs.labelMoveTitle': 'Mover «{id}» de tarjeta',
  'dialogs.labelRenameTitle': 'Renombrar la tarjeta {name}',
  'dialogs.labelConfirmOwn': 'Sí, sacar a tarjeta propia',
  'dialogs.labelConfirmMove': 'Sí, mover',
  'dialogs.labelConfirmRename': 'Sí, renombrar',
  'dialogs.labelViewExactPlan': 'Ver el plan exacto',
  'dialogs.labelCurrent':
    'Ahora está en {where}. Mover reescribe solo su línea de etiqueta.',
  'dialogs.labelCurrentOwnCard': 'tarjeta propia sin etiqueta',
  'dialogs.labelCurrentCard': 'la tarjeta {name}',
  'dialogs.labelDestinationLabel': 'Destino del servicio',
  'dialogs.labelExistingCard': 'Tarjeta existente',
  'dialogs.labelNewCard': 'Tarjeta nueva',
  'dialogs.labelOwnCard': 'Tarjeta propia sin etiqueta',
  'dialogs.labelExistingDestination': 'Tarjeta destino existente',
  'dialogs.labelNewCardName': 'Nombre de la tarjeta nueva',
  'dialogs.labelOwnNote':
    'Se quita la etiqueta y el servicio quedará en tarjeta propia.',
  'dialogs.labelRenameNote':
    'Renombrar reescribe la etiqueta de todos sus servicios de una vez. Los archivos y las unidades no cambian de nombre.',
  'dialogs.labelNewName': 'Nombre nuevo de la tarjeta',
  'dialogs.labelInvalidName':
    'El nombre de tarjeta no es válido: empieza por letra o dígito y sigue con letras, dígitos, guión, guión bajo o punto, hasta 200 caracteres.',
  'dialogs.labelExactPlan': 'Plan exacto',
  'dialogs.labelPlanRoute': '{from} {to}',
  'dialogs.labelPlanFromCard': 'De la tarjeta {card}',
  'dialogs.labelPlanFromOwn': 'De tarjeta propia',
  'dialogs.labelPlanToCard': 'a la tarjeta {card}.',
  'dialogs.labelPlanToOwn': 'a tarjeta propia, quitando la etiqueta.',
  'dialogs.labelPlanUnchanged':
    'Ya está en la tarjeta destino: no se tocaría ningún archivo.',
  'dialogs.labelDestinationExists':
    'La tarjeta destino ya existe con estos servicios: {services}. Los servicios se unen a ella.',
  'dialogs.labelFilesTouchedHeading': 'Archivos que se tocan:',
  'dialogs.labelFilesTouchedLabel': 'Archivos que se tocan',
  'dialogs.labelPlanNote':
    'Solo se reescribe la línea de etiqueta de cada archivo, con copia previa, validación de todos antes de escribir ninguno y una sola recarga. No se reinicia ningún contenedor; lo que corre quedará pendiente de aplicar.',
  'dialogs.labelGeneratorUnavailable':
    'Sin generador alcanzable no se puede ejecutar: montar el del anfitrión para poder guardar.',

  'dialogs.policyApplyDefaultTitle':
    'Aplicar la política por defecto a los existentes',
  'dialogs.policyCardTitle': 'Política de la tarjeta {name}',
  'dialogs.policyTitle': 'Política de {name}',
  'dialogs.policyConfirm': 'Sí, aplicar la política',
  'dialogs.policyHeading': 'Política de autoactualización:',
  'dialogs.policyLabel': 'Política de autoactualización',
  'dialogs.policyNone': 'Sin autoactualización',
  'dialogs.policyRegistry': 'Registro (AutoUpdate=registry)',
  'dialogs.policyLocal': 'Local (AutoUpdate=local)',
  'dialogs.policyProtectedNote':
    'podpot no se activa la autoactualización a sí mismo desde el panel: solo se puede quitar la declarada a mano, con reautenticación reciente.',
  'dialogs.policyUnsupportedNote':
    'La política declarada hoy no es soportada: elige una de las tres para arreglarla.',
  'dialogs.policyMixedNote':
    'La tarjeta mezcla políticas por servicio: aplicar una la deja igual en todos.',
  'dialogs.policyExcluded': 'Excluido: {message}',
  'dialogs.policyRequiresReauth': 'Esta operación pide reautenticación reciente.',
  'dialogs.policyUnchanged': 'Nada cambiaría: ya está en la política {policy}.',
  'dialogs.policyFilesHeading': 'Archivos que se tocarían:',
  'dialogs.policyFilesLabel': 'Archivos del plan de política',
  'dialogs.policyFileChange': '{file} — de {from} a {to}{unchanged}',
  'dialogs.policyFileUnchanged': ' (sin cambio)',
  'dialogs.policyAlreadyDefault':
    'Ya están en la política por defecto y no se tocan: {services}.',
  'dialogs.policyNote':
    'Se reescribe solo la línea AutoUpdate= validando con el generador, con copia previa de cada archivo y una recarga de systemd. Nada se reinicia ni se descarga: la política queda pendiente de aplicar hasta recrear cada contenedor.',
  'dialogs.policyPartial':
    'Aplicado con parcial: algún elemento falló y el resto se aplicó.',
  'dialogs.policyResultLabel': 'Resultado por archivo',
  'dialogs.policyResultLine': '{file} — {status}',
  'dialogs.policyResultChanged': 'cambiado',
  'dialogs.policyResultUnchanged': 'sin cambio',
  'dialogs.policyResultFailed': 'falló: {message}',
  'dialogs.policyResultNoReason': 'sin motivo',

  'dialogs.updateViaRegistry': 'descarga de registro',
  'dialogs.updateViaImage': 'descarga por su .image',
  'dialogs.updateViaBuild': 'construcción por su .build',
  'dialogs.updateViaLocal': 'imagen local ya en disco',
  'dialogs.updateCardTitle': 'Update de la tarjeta {name}',
  'dialogs.updateDownloadTitle': 'Descargar {name}',
  'dialogs.updateConfirm': 'Sí, actualizar',
  'dialogs.updateDownloadConfirm': 'Sí, descargar',
  'dialogs.updateSelfReauth':
    'Actualizar la propia pide reautenticación reciente: si la imagen cambió, el panel se cortará unos segundos al reiniciarla.',
  'dialogs.updateServicesCardHeading': 'Servicios de la tarjeta:',
  'dialogs.updateServicesImageHeading': 'Servicios que usan esta imagen:',
  'dialogs.updateServicesLabel': 'Servicios del plan de Update',
  'dialogs.updateServiceRunning':
    ' — en marcha: se reinicia solo si la imagen cambió',
  'dialogs.updateServiceStopped': ' — parado: se queda parado',
  'dialogs.updateSourcesHeading': 'Fuentes, una vez cada una:',
  'dialogs.updateSourcesLabel': 'Fuentes del plan de Update',
  'dialogs.updateSourceShared':
    ' — compartido con {cards}: la imagen nueva afectará a esas tarjetas en su próximo reinicio si no se actualizan',
  'dialogs.updateSourceBlocked': ' — bloqueada: {message}',
  'dialogs.updateNoteCard':
    'Primero se descarga y se construye; después se reinicia solo lo que corría y cambió de digest. Si nada cambió, nada se reinicia, y la imagen vieja queda en disco como huérfana para la limpieza. La salida se lee en el flujo de logs de la tarjeta.',
  'dialogs.updateNoteImage':
    'Descargar no reinicia ningún servicio: aplicar la imagen nueva es Update de la tarjeta o Restart. La salida se lee en el flujo de logs de las tarjetas afectadas.',

  'dialogs.rollbackTitle': 'Vuelta atrás de {name}',
  'dialogs.rollbackDiscardTitle': 'Descartar la vuelta atrás de {name}',
  'dialogs.rollbackConfirm': 'Sí, volver atrás',
  'dialogs.rollbackDiscardConfirm': 'Sí, descartar',
  'dialogs.rollbackReference': 'Referencia que se reetiqueta: {reference}{candidate}',
  'dialogs.rollbackCandidate': ' — candidata {digest}',
  'dialogs.rollbackServicesHeading': 'Servicios que comparten la referencia:',
  'dialogs.rollbackServicesLabel': 'Servicios del plan de vuelta atrás',
  'dialogs.rollbackServiceCard': '{id} ({unit}) en la tarjeta {card}',
  'dialogs.rollbackRunning':
    ' — en marcha: se reinicia con la imagen anterior',
  'dialogs.rollbackStopped':
    ' — parado: queda pendiente de arranque, sin levantarlo',
  'dialogs.rollbackNoRestart': ' — sin reiniciar',
  'dialogs.rollbackNote':
    'Se reetiqueta la imagen anterior con la referencia declarada, sin editar el Quadlet. La candidata queda bloqueada en comprobación y actualización global durante el plazo de Ajustes; el temporizador nativo no obedece ese bloqueo. La salida se lee en el flujo de logs de cada tarjeta afectada.',
  'dialogs.rollbackDiscardNote':
    'Descartar libera la protección en limpieza y, si la candidata sigue en disco, la reetiqueta como declarada sin reiniciar nada.',
} satisfies Record<string, Texto>
