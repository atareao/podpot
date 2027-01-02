import type { Diccionario } from '../tipos'
import type { cleanup as cleanupEs } from '../es/cleanup'

/** Protected cleanup: exact plan, selection and confirmation. */
export const cleanup: Diccionario<typeof cleanupEs> = {
  'cleanup.intro':
    'Only real orphans: anything a Quadlet references stays out, running or not. Each category shows its exact list; there is no clean-everything.',
  'cleanup.reauthDone':
    'Re-authentication done: review the list and confirm again; nothing ran on its own.',
  'cleanup.failed': 'The cleanup could not be completed',
  'cleanup.reauthenticate': 'Re-authenticate',
  'cleanup.loadingPlan': 'Loading the exact plan…',
  'cleanup.blocked': 'Cleanup is blocked by an incomplete snapshot',
  'cleanup.imagesNotOffered': 'Images not offered',
  'cleanup.blocker.podmanArgNotAllowed':
    '{file} declares PodmanArgs= with {argument}, which is not on the closed allowlist of reference-free arguments: cleanup blocks, stated as such.',
  'cleanup.blocker.podmanArgPositional':
    '{file} declares PodmanArgs= with a positional argument, which is not on the closed allowlist of reference-free arguments: cleanup blocks, stated as such.',
  'cleanup.blocker.podmanArgInvalidValue':
    '{file} declares PodmanArgs= with {argument} carrying a value that does not fit the closed allowlist: cleanup blocks, stated as such.',
  'cleanup.blocker.podmanArgsAmbiguous':
    '{file} declares PodmanArgs= with a value that cannot be tokenized without guessing: cleanup blocks, stated as such.',
  'cleanup.warning.sysAdminTitle': 'Broad capability declared',
  'cleanup.warning.sysAdmin':
    '{file} declares PodmanArgs= with --cap-add=SYS_ADMIN: a broad capability shown as a warning, without blocking cleanup.',
  'cleanup.category.containers': 'Stopped containers',
  'cleanup.category.images': 'Unreferenced images',
  'cleanup.category.build_cache': 'Build cache',
  'cleanup.category.networks': 'Networks',
  'cleanup.category.volumes': 'Volumes',
  'cleanup.offered': {
    one: '{count} orphan offered',
    other: '{count} orphans offered',
  },
  'cleanup.protected': {
    one: '{count} protected',
    other: '{count} protected',
  },
  'cleanup.estimatedMib': '{size} MiB estimated',
  'cleanup.unknownSpaceCount': {
    one: '{count} with unknown space',
    other: '{count} with unknown space',
  },
  'cleanup.emptyCategory': 'No orphans in this category.',
  'cleanup.spaceUnknown': 'unknown space',
  'cleanup.spaceNotApplicable': 'space not applicable',
  'cleanup.volumeDataLoss': 'Deleting the volume {name} loses its data.',
  'cleanup.typeVolumeName': 'Type the name of the volume {name}',
  'cleanup.resultLabel': 'Cleanup result',
  'cleanup.resultTitle': 'Result per item',
  'cleanup.refreshPlan': 'Refresh the plan',
  'cleanup.cleanSelected': 'Clean the selection',
  'cleanup.confirmTitle': 'Confirm the cleanup',
  'cleanup.deleteSelected': 'Delete the selection',
  'cleanup.cancel': 'Cancel',
  'cleanup.confirmDelete': {
    one: '{count} item will be deleted',
    other: '{count} items will be deleted',
  },
  'cleanup.confirmEstimated': ', with {size} MiB estimated',
  'cleanup.confirmProtected': {
    one: '. {count} protected or ineligible object is kept. Nothing referenced by a Quadlet is touched.',
    other:
      '. {count} protected or ineligible objects are kept. Nothing referenced by a Quadlet is touched.',
  },
}
