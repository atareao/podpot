import type { Texto } from '../tipos'

/** Editor, creación, copias previas y detalles de quadlet. */
export const editor = {
  'editor.missingIdentity': 'Falta la identidad del archivo referenciado en la ruta.',
  'editor.policyNone':
    'La política por defecto de Ajustes es sin autoactualización: la plantilla no escribe AutoUpdate=.',
  'editor.policyTemplate':
    'La plantilla lleva AutoUpdate={policy}, la política por defecto de Ajustes ({label}). Edítala o quítala antes de guardar si no la quieres.',
  'editor.policySettingsDown':
    'Ajustes no respondió: la plantilla nace sin política de autoactualización, sin fingir el defecto.',
  'editor.discardTitle': 'Descartar los cambios sin guardar',
  'editor.discardCreateBody':
    'El archivo todavía no existe: abandonar no deja nada escrito.',
  'editor.discardEditBody': 'El archivo en disco no se ha tocado.',
  'editor.discard': 'Descartar',
  'editor.keepEditing': 'Seguir editando',
  'editor.keepOnDiskTitle': 'Seguir editando sobre la versión de disco',
  'editor.keepOnDiskBody':
    'Tu texto se conserva y la huella base pasa a ser la de disco: el siguiente guardado pisará el cambio que hay ahora en el archivo. La versión pisada quedará en copias previas.',
  'editor.keepOnDisk': 'Seguir sobre la huella nueva',
  'editor.cancel': 'Cancelar',
  'editor.createTitle': 'Crear {file}',
  'editor.editTitle': 'Editar {file}',
  'editor.referencedFile': 'archivo referenciado',
  'editor.back': 'Volver',
  'editor.createIntro':
    'Plantilla mínima precargada: edítala y guarda para crear el archivo. Nada se arranca al crear y abandonar sin guardar no deja nada escrito.',
  'editor.referencedTitle': 'Archivo referenciado',
  'editor.referencedBody':
    'Lo declara {entity} con {key}={value}. Guardar no valida con el generador, no recarga systemd y no reinicia nada: quedará pendiente de aplicar{cards}.',
  'editor.referencedCards': ' en {cards}',
  'editor.referencedSymlink':
    'Es un enlace simbólico: se edita su destino, {path}, y el enlace queda como está.',
  'editor.ownTitle': 'Esta es la Quadlet de podpot',
  'editor.ownBody':
    'Se edita validada como las demás, pero no se aplica hasta el siguiente reinicio: guardar no corta el panel.',
  'editor.generatorValidates': 'Valida el generador del anfitrión {source}',
  'editor.generatorDeclared': 'declarado en el despliegue',
  'editor.generatorDetected': 'detectado en una ruta conocida',
  'editor.generatorAt': 'en',
  'editor.generatorVersion': ', versión {version}.',
  'editor.generatorUnknownVersion': 'desconocida',
  'editor.noGeneratorTitle': 'Sin generador alcanzable: solo lectura',
  'editor.noGeneratorFallback':
    'No se encuentra el generador Quadlet: abrir sí, guardar no.',
  'editor.searchedIn': 'Buscado en: {paths}',
  'editor.mountGeneratorBefore':
    'Monta el generador del anfitrión en el contenedor de podpot y declara su ruta con',
  'editor.mountGeneratorAfter': ', como en el Quadlet de ejemplo.',
  'editor.opening': 'Abriendo el archivo…',
  'editor.openFailed': 'No se pudo abrir',
  'editor.openReauthTitle': 'Abrir este archivo pide reautenticación reciente',
  'editor.openReauthBody':
    'Puede contener secretos: sin autenticación reciente no se enseña su contenido.',
  'editor.reauthenticate': 'Reautenticarse',
  'editor.notEditableTitle':
    'Este archivo referenciado no se puede editar desde el panel',
  'editor.resolvedPath': 'Ruta resuelta: {path}',
  'editor.missingMountLabel': 'Montaje que falta:',
  'editor.missingMountSuffix': ' Montaje que falta: {mount}',
  'editor.tooLargeTitle': 'Archivo demasiado grande para editar en el panel',
  'editor.tooLargeBody':
    'Pesa {size} y el límite de edición es {limit}. Edítalo fuera del panel.',
  'editor.contentLabel': 'Contenido de {file}',
  'editor.saveReauthTitle': 'Guardar pide reautenticación reciente',
  'editor.saveReauthBody':
    'Tu texto se conserva en esta pestaña y se restaura al volver. No se guardará solo: tendrás que pulsar Guardar otra vez.',
  'editor.draftTooBigTitle':
    'El borrador no cabe en el almacenamiento de la pestaña',
  'editor.draftTooBigBody':
    'Si saltas a reautenticarte perderás el texto editado. Cópialo antes o salta asumiendo la pérdida.',
  'editor.jumpLosingText': 'Saltar perdiendo el texto',
  'editor.savedNoChanges': 'Sin cambios: el contenido ya era el que había',
  'editor.savedPending': 'Guardado y pendiente de aplicar',
  'editor.savedNoChangesBody': 'No se copió ni se recargó nada.',
  'editor.savedReferencedBody':
    'Sin validación ni recarga: nada se ha reiniciado. Queda pendiente de aplicar{cards}.',
  'editor.savedOwnBody':
    'No se aplicará hasta el siguiente reinicio de podpot.',
  'editor.savedBody':
    'Nada se ha reiniciado: aplica el cambio desde la tarjeta cuando quieras.',
  'editor.generatorRejectedTitle':
    'El generador no valida este contenido: no se ha guardado',
  'editor.reloadFailedTitle': 'Guardado, pero la recarga de systemd falló',
  'editor.reloadFailedBody':
    'El archivo quedó escrito y la versión anterior está en copias previas.',
  'editor.restorePrevious': 'Restaurar la versión anterior',
  'editor.conflictTitle': 'El archivo cambió en disco desde que lo abriste',
  'editor.conflictBody':
    'No se ha guardado nada. Diferencia entre lo que hay en disco y lo que intentabas guardar:',
  'editor.conflictBodyTrimmed':
    'No se ha guardado nada. Diferencia entre lo que hay en disco y lo que intentabas guardar (acotada por tamaño: el centro va en bloque):',
  'editor.reloadFromDisk': 'Recargar desde disco',
  'editor.keepEditingNewFingerprint': 'Seguir editando sobre la huella nueva',
  'editor.copyMyText': 'Copiar mi texto',
  'editor.create': 'Crear',
  'editor.save': 'Guardar',
  'editor.unsavedChanges': 'Cambios sin guardar',
  'editor.create.title': 'Crear quadlet',
  'editor.create.introTitle': 'Cada camino termina en el editor',
  'editor.create.introBody':
    'La plantilla mínima va precargada como texto, con la etiqueta ya puesta donde toca. Guardar en el editor valida con el generador, escribe el archivo y recarga systemd sin arrancar nada: arrancar sigue siendo decisión tuya. La plantilla de servicio lleva la política por defecto de Ajustes, enseñada en el editor antes de guardar.',
  'editor.create.pathLabel': 'Camino de creación',
  'editor.create.pathNewCard': 'Tarjeta nueva',
  'editor.create.pathExistingCard': 'Servicio en tarjeta existente',
  'editor.create.pathNewResource': 'Recurso nuevo',
  'editor.create.cardName': 'Nombre de la tarjeta',
  'editor.create.cardNameHint':
    'El primer servicio nacerá con la etiqueta de esta tarjeta.',
  'editor.create.cardExistsTitle': 'Esa tarjeta ya existe',
  'editor.create.cardExistsBody':
    'El servicio entrará en la tarjeta descubierta con ese nombre, no en una nueva.',
  'editor.create.firstServiceName': 'Nombre del primer servicio',
  'editor.create.openInEditor': 'Abrir en el editor',
  'editor.create.loadingCards': 'Cargando las tarjetas descubiertas…',
  'editor.create.loadCardsFailed':
    'No se pudieron cargar las tarjetas descubiertas',
  'editor.create.noLabelledCardsTitle': 'No hay tarjetas por etiqueta todavía',
  'editor.create.noLabelledCardsBody':
    'Un servicio nuevo solo puede entrar en una tarjeta descubierta por su etiqueta podpot.stack. Crea primero una tarjeta nueva.',
  'editor.create.existingCard': 'Tarjeta existente',
  'editor.create.chooseCard': 'Elige una tarjeta',
  'editor.create.serviceName': 'Nombre del servicio',
  'editor.create.resourceHint':
    'Un recurso nace sin etiqueta de tarjeta: lo referencia quien lo use.',
  'editor.create.resourceType': 'Tipo de recurso',
  'editor.create.resourceName': 'Nombre del recurso',
  'editor.create.backToPanel': 'Volver al panel',
  'editor.backups.title': 'Copias previas',
  'editor.backups.listFailed': 'no se pudieron listar las copias',
  'editor.backups.restoreConfirmTitle': 'Restaurar la copia del {date}',
  'editor.backups.restoreConfirmBody':
    'Se sustituirá el contenido actual de {file} por el de esa copia. Lo sustituido también se copiará antes, así que se podrá volver. Nada se reinicia: quedará pendiente de aplicar.',
  'editor.backups.restore': 'Restaurar',
  'editor.backups.restored':
    'Copia restaurada. Queda pendiente de aplicar: nada se ha reiniciado.',
  'editor.backups.conflict':
    'El archivo cambió en disco mientras se restauraba. Vuelve a intentarlo para restaurar sobre lo que hay ahora.',
  'editor.backups.restoreFailed': 'no se pudo restaurar la copia',
  'editor.backups.reauthTitle': 'Restaurar pide reautenticación reciente',
  'editor.backups.loading': 'Cargando copias…',
  'editor.backups.empty': 'Todavía no hay copias previas de este archivo.',
  'editor.backups.savedBy': '{date} · guardó {actor}',
  'editor.details.title': 'Detalles de {file}',
  'editor.details.close': 'Cerrar',
  'editor.details.empty': 'No hay definición disponible para esta quadlet.',
  'editor.details.image': 'Imagen',
  'editor.details.containerName': 'Nombre del contenedor',
  'editor.details.publishPorts': 'Puertos publicados',
  'editor.details.volumes': 'Volúmenes',
  'editor.details.environments': 'Entornos',
  'editor.details.volumeName': 'Nombre del volumen',
  'editor.details.connection': 'Conexión',
  'editor.details.card': 'Tarjeta (Label=podpot.stack)',
  'editor.details.referencedNetworks': 'Redes referenciadas',
  'editor.details.imageTag': 'Etiqueta de la imagen resultante',
  'editor.details.buildFile': 'Archivo de construcción',
} satisfies Record<string, Texto>
