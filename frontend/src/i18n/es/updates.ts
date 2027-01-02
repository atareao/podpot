import type { Texto } from '../tipos'

/** Actualizaciones: temporizador nativo, hora, comprobación y versión de podpot. */
export const updates = {
  'updates.unknownDate': 'sin fecha conocida',
  'updates.unknown': 'desconocido',
  'updates.doesNotExist': 'no existe',
  'updates.timerNotInUserManager': 'no existe en el gestor de usuario',
  'updates.prunesYes':
    'el servicio de tu distribución poda imágenes tras actualizar: se leyó de su comando',
  'updates.prunesNo': 'el servicio no poda imágenes: se leyó de su comando',
  'updates.prunesUnknown':
    'no se pudo leer el comando del servicio: si poda imágenes es desconocido',
  'updates.checkEmpty':
    'Todavía no hay comprobación anotada: pulsa Comprobar actualizaciones y la lista quedará aquí sin descargar nada.',
  'updates.group.available': 'Actualización disponible',
  'updates.group.upToDate': 'Al día',
  'updates.group.notCheckable': 'No comprobable',
  'updates.groupHeading': '{title} ({count})',
  'updates.selectService': 'Seleccionar {id}',
  'updates.previousImageSaved': 'imagen anterior guardada',
  'updates.updateReverted': 'actualización revertida',
  'updates.wayOut': 'Salida: {remedy}.',
  'updates.podpotNewVersion': 'Versión nueva de podpot: {version}',
  'updates.podpotNewDigest': 'Digest nuevo de podpot',
  'updates.podpotUpToDate': 'Podpot {version} está al día',
  'updates.podpotNotCheckable': 'Versión de podpot no comprobable',
  'updates.currentVersion': 'Versión actual: {version}',
  'updates.declaredImageSuffix': ' · imagen declarada: {image}',
  'updates.runningDigestLabel': 'Digest que corre:',
  'updates.latestDigestLabel': 'digest de latest:',
  'updates.noConfirmedPlan': 'sin plan confirmado',
  'updates.enableTimer': 'Activar el temporizador',
  'updates.stopTimer': 'Parar el temporizador',
  'updates.confirmImmediateTitle': 'Lanzar la actualización inmediata',
  'updates.confirmTimeTitle': 'Cambiar la hora del temporizador',
  'updates.removeOwnTime': 'Quitar la hora propia',
  'updates.noCalendarRead': 'sin calendario leído',
  'updates.confirmEnable':
    'Se habilitará y arrancará podman-auto-update.timer con su calendario ({calendar}). Podman actualizará solo los contenedores con política activa y reiniciará los que cambien de imagen.',
  'updates.confirmStop':
    'Se parará y deshabilitará podman-auto-update.timer. Las políticas activas quedarán declaradas pero no se aplicarán solas hasta volver a activarlo.',
  'updates.confirmImmediate':
    'Se pedirá a Podman su actualización automática ahora, con su vuelta atrás nativa. {pruning}. El detalle por contenedor saldrá del modelo, el journal y la siguiente foto.',
  'updates.confirmTimeRestart':
    'Se escribirá el drop-in propio con la hora diaria {time}, se recargará systemd, se reiniciará el temporizador y se verificará el calendario y el próximo disparo antes de decir hecho.',
  'updates.confirmTimeNoRestart':
    'Se escribirá el drop-in propio con la hora diaria {time}, se recargará systemd y se verificará el calendario y el próximo disparo antes de decir hecho.',
  'updates.confirmRemoveTime':
    'Se borrará solo el drop-in propio de podpot y el temporizador volverá al horario de paquete que declare systemd.',
  'updates.intro':
    'El temporizador nativo de Podman aplica la política de cada servicio. Podpot lo gobierna sin reinventarlo: activar, parar, su hora y lanzar la inmediata es pedirle a Podman lo suyo.',
  'updates.reauthDone':
    'Reautenticación hecha: confirma de nuevo; nada se ejecutó solo.',
  'updates.operationError': 'No se pudo completar la operación del temporizador',
  'updates.reauthenticate': 'Reautenticarse',
  'updates.loadingTimer': 'Cargando el temporizador…',
  'updates.policyWithoutTimer': 'Política activa sin temporizador',
  'updates.remedy': 'Remedio: {remedy}',
  'updates.timerStateLabel': 'Estado del temporizador',
  'updates.nativeTimer': 'Temporizador nativo',
  'updates.timerStateLine': 'podman-auto-update.timer: {state}.',
  'updates.calendarLine':
    'Calendario declarado por systemd: {calendars}. Próxima ejecución: {next}. Último disparo: {last}.',
  'updates.noCalendarDeclared': 'ninguno leído',
  'updates.fragmentLine': 'Fragmento: {path}{dropIns}.',
  'updates.dropInsSuffix': '; drop-ins: {paths}',
  'updates.noDropInsSuffix': '; sin drop-ins declarados',
  'updates.serviceLine':
    'Servicio podman-auto-update.service: {state}. {pruning}.',
  'updates.updateNow': 'Actualizar ahora',
  'updates.refresh': 'Refrescar',
  'updates.timeSectionLabel': 'Hora del temporizador',
  'updates.dailyTime': 'Hora diaria',
  'updates.ownTimeLine':
    'Hora propia de podpot: {time} cada día, con su drop-in 50-podpot.conf.',
  'updates.noOwnTime':
    'Sin hora propia: manda el horario de paquete que declara systemd.',
  'updates.readOnlyTimeTitle': 'La hora se enseña en solo lectura',
  'updates.readOnlyTimeHint':
    'Falta el montaje del directorio de drop-ins en el Quadlet de podpot: {mount}. Crea el directorio en el anfitrión si no existe y reinicia podpot.',
  'updates.dailyTimeInputLabel': 'Hora diaria del temporizador',
  'updates.changeTime': 'Cambiar la hora',
  'updates.invalidTime':
    'La hora tiene que ser diaria en formato HH:MM, de 00:00 a 23:59.',
  'updates.activePolicies': 'Políticas activas',
  'updates.noActivePolicies':
    'Ningún servicio declara política activa: el temporizador no tiene nada que aplicar.',
  'updates.pendingSuffix': ' (pendiente de aplicar)',
  'updates.podpotVersion': 'Versión de podpot',
  'updates.podpotVersionIntro':
    'Esto es solo podpot, no tus servicios: al pulsar se pregunta al registro de su imagen declarada por el digest de latest y por las etiquetas, sin descargar nada y sin aviso automático. Sin pulsar no se pregunta nada. Actualizar podpot es a mano, con el procedimiento de la guía de publicación, y el panel se corta al reiniciar.',
  'updates.checkPodpotVersion': 'Comprobar versión de podpot',
  'updates.updateProcedureLink':
    'Procedimiento de actualización y vuelta atrás',
  'updates.askingRegistry': 'Preguntando al registro…',
  'updates.podpotVersionCheckError':
    'No se pudo comprobar la versión de podpot',
  'updates.checkLabel': 'Comprobación',
  'updates.checkHeading': 'Comprobación sin descargar',
  'updates.checkIntro':
    'Pregunta a cada registro por el digest de su etiqueta y compara en local lo demás: no descarga capas, no ejecuta unidades .image ni construye .build, y no reinicia nada. Desde esta lista se actualiza lo seleccionado o todo lo disponible, con plan exacto confirmado; la propia solo entra si se selecciona expresamente y lo parado se queda parado.',
  'updates.checkUpdates': 'Comprobar actualizaciones',
  'updates.refreshList': 'Refrescar la lista',
  'updates.updateSelected': 'Actualizar seleccionados',
  'updates.updateAllAvailable': 'Actualizar todo lo disponible',
  'updates.lastCheck': 'Última comprobación {origin} el {date}:',
  'updates.originDryRun': 'en seco',
  'updates.originPeriodic': 'periódica',
  'updates.originManual': 'manual',
  'updates.availableCount': {
    one: '{formatted} disponible',
    other: '{formatted} disponibles',
  },
  'updates.upToDateCount': {
    one: '{formatted} al día',
    other: '{formatted} al día',
  },
  'updates.notCheckableCount': {
    one: '{formatted} no comprobable',
    other: '{formatted} no comprobables',
  },
  'updates.skippedByTimerSuffix': {
    one: ', {formatted} omitida por temporizador nativo',
    other: ', {formatted} omitidas por temporizador nativo',
  },
  'updates.notAnnotatedTitle':
    'La comprobación no se pudo anotar en el estado',
  'updates.notAnnotatedHint':
    '{error}{mount} Sin anotar no hay marca en las tarjetas.',
  'updates.missingMountSuffix': ' Montaje que falta: {mount}.',
  'updates.periodicLine':
    'Comprobación periódica: {frequency} a las {time} ({timezone}); próxima {next}.',
  'updates.notScheduled': 'sin programar',
  'updates.periodicSkippedSuffix':
    ' Omitidas por temporizador nativo: {services}.',
  'updates.previousImagesLabel': 'Imágenes anteriores guardadas',
  'updates.candidateSuffix': 'candidata {id}',
  'updates.protectedUntil': 'protegida en limpieza hasta {date}',
  'updates.dryRun': 'Comprobación en seco',
  'updates.jobResultLabel': 'Resultado del trabajo',
  'updates.jobSummary': 'Resumen del trabajo',
  'updates.confirmUpdate': 'Confirmar actualización',
  'updates.cancel': 'Cancelar',
  'updates.confirm': 'Confirmar',
  'updates.planSummary':
    'Plan exacto: {services} y {sources}; antes de descargar se anota la imagen anterior de cada servicio y queda protegida en limpieza.',
  'updates.planServicesCount': {
    one: '{formatted} servicio',
    other: '{formatted} servicios',
  },
  'updates.planSourcesCount': {
    one: '{formatted} fuente',
    other: '{formatted} fuentes',
  },
  'updates.runningSuffix': ' en marcha',
  'updates.stoppedStaysSuffix': ' parado, se queda parado',
  'updates.blockedSuffix': ' — bloqueado: {message}',
  'updates.previousImageSavedSuffix': ' — imagen anterior guardada',
  'updates.planSourcesLabel': 'Fuentes del plan',
  'updates.sharedBySuffix': ' — compartida por {cards}',
  'updates.planExcludedLabel': 'Excluidos del plan',
} satisfies Record<string, Texto>
