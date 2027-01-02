import type { Texto } from '../tipos'

/** Limpieza protegida: plan exacto, selección y confirmación. */
export const cleanup = {
  'cleanup.intro':
    'Solo huérfanos reales: lo que un Quadlet referencia queda fuera corra o no corra. Cada categoría enseña su lista exacta; no hay limpiar todo.',
  'cleanup.reauthDone':
    'Reautenticación hecha: revisa la lista y confirma de nuevo; nada se ejecutó solo.',
  'cleanup.failed': 'No se pudo completar la limpieza',
  'cleanup.reauthenticate': 'Reautenticarse',
  'cleanup.loadingPlan': 'Cargando el plan exacto…',
  'cleanup.blocked': 'La limpieza está bloqueada por foto incompleta',
  'cleanup.imagesNotOffered': 'Imágenes no ofrecidas',
  'cleanup.blocker.podmanArgNotAllowed':
    '{file} declara PodmanArgs= con {argument}, que no está en la lista cerrada de permitidos sin referencia: la limpieza bloquea dicho.',
  'cleanup.blocker.podmanArgPositional':
    '{file} declara PodmanArgs= con un argumento posicional, que no está en la lista cerrada de permitidos sin referencia: la limpieza bloquea dicho.',
  'cleanup.blocker.podmanArgInvalidValue':
    '{file} declara PodmanArgs= con {argument} de valor no válido para la lista cerrada de permitidos: la limpieza bloquea dicho.',
  'cleanup.blocker.podmanArgsAmbiguous':
    '{file} declara PodmanArgs= con un valor que no se puede tokenizar sin adivinar: la limpieza bloquea dicho.',
  'cleanup.warning.sysAdminTitle': 'Capacidad amplia declarada',
  'cleanup.warning.sysAdmin':
    '{file} declara PodmanArgs= con --cap-add=SYS_ADMIN: capacidad amplia enseñada como aviso, sin bloquear la limpieza.',
  'cleanup.category.containers': 'Contenedores parados',
  'cleanup.category.images': 'Imágenes sin referencia',
  'cleanup.category.build_cache': 'Caché de construcción',
  'cleanup.category.networks': 'Redes',
  'cleanup.category.volumes': 'Volúmenes',
  'cleanup.offered': {
    one: '{count} huérfano ofrecido',
    other: '{count} huérfanos ofrecidos',
  },
  'cleanup.protected': {
    one: '{count} respetado',
    other: '{count} respetados',
  },
  'cleanup.estimatedMib': '{size} MiB estimados',
  'cleanup.unknownSpaceCount': {
    one: '{count} con espacio desconocido',
    other: '{count} con espacio desconocido',
  },
  'cleanup.emptyCategory': 'Sin huérfanos en esta categoría.',
  'cleanup.spaceUnknown': 'espacio desconocido',
  'cleanup.spaceNotApplicable': 'espacio no aplicable',
  'cleanup.volumeDataLoss': 'Borrar el volumen {name} pierde sus datos.',
  'cleanup.typeVolumeName': 'Escribe el nombre del volumen {name}',
  'cleanup.resultLabel': 'Resultado de la limpieza',
  'cleanup.resultTitle': 'Resultado por elemento',
  'cleanup.refreshPlan': 'Refrescar el plan',
  'cleanup.cleanSelected': 'Limpiar lo seleccionado',
  'cleanup.confirmTitle': 'Confirmar la limpieza',
  'cleanup.deleteSelected': 'Borrar lo seleccionado',
  'cleanup.cancel': 'Cancelar',
  'cleanup.confirmDelete': {
    one: 'Se borrará {count} elemento',
    other: 'Se borrarán {count} elementos',
  },
  'cleanup.confirmEstimated': ', con {size} MiB estimados',
  'cleanup.confirmProtected': {
    one: '. Se respeta {count} objeto protegido o no elegible. Nada referenciado por un Quadlet se toca.',
    other:
      '. Se respetan {count} objetos protegidos o no elegibles. Nada referenciado por un Quadlet se toca.',
  },
} satisfies Record<string, Texto>
