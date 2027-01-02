import type { Diccionario } from '../tipos'
import type { dialogs as dialogsEs } from '../es/dialogs'

/** Model panel dialogs: exact plans and confirmations. */
export const dialogs: Diccionario<typeof dialogsEs> = {
  'dialogs.cancel': 'Cancel',
  'dialogs.close': 'Close',
  'dialogs.requestingExactPlan': 'Requesting the exact plan…',
  'dialogs.requestingPlan': 'Requesting the plan…',
  'dialogs.usedBy': 'Used by: {users}.',
  'dialogs.preservedHeading': 'Kept:',
  'dialogs.preservedShared': '(shared with {cards})',
  'dialogs.blockedSuffix': ' — blocked: {message}',

  'dialogs.deleteCardTitle': 'Delete card {name}',
  'dialogs.deleteEntityTitle': 'Delete ‘{name}’',
  'dialogs.deleteConfirm': 'Yes, delete',
  'dialogs.deleteResultCard': 'Card {name}: {message}',
  'dialogs.deleteResultEntity': '‘{name}’: {message}',
  'dialogs.deleteStopFirstHeading': 'These will be stopped first:',
  'dialogs.deleteUnitsToStopLabel': 'Units to stop',
  'dialogs.deleteFilesHeading': 'Files to delete:',
  'dialogs.deleteFilesLabel': 'Files to delete',
  'dialogs.deleteFilesNote':
    'Each file leaves a restorable backup copy and a single systemd reload is requested.',
  'dialogs.deletePreservedLabel': 'Resources kept',
  'dialogs.deletePreservedNote':
    'Normal deletion keeps volumes, networks and images even though the file goes away.',
  'dialogs.deleteRealObject': 'Real object: {name}{state}.',
  'dialogs.deleteRealObjectNotCreated': ' (not created yet)',
  'dialogs.deleteRealObjectUnknown':
    ' (unknown whether it exists: the Podman layer did not respond)',
  'dialogs.deleteRealObjectCheckbox': 'Also delete the real object{withData}',
  'dialogs.deleteRealObjectWithData': ', including its data',
  'dialogs.deleteAmbiguousImage':
    'The image matches several in the inventory: the real object will not be deleted until it is clear which one it is.',
  'dialogs.deleteRealObjectKeptNote':
    'Unchecked, only the file is deleted and the real object is kept.',
  'dialogs.deleteVolumeNoWayBack': 'The volume data cannot be recovered.',
  'dialogs.deleteTypeVolumeName': 'Type the exact volume name: {name}',
  'dialogs.deleteRealObjectInUseNote':
    'If something still uses it, Podman will refuse and the result will be reported as partial, without forcing it.',

  'dialogs.buildCardTitle': 'Build for card {name}',
  'dialogs.buildTitle': 'Build {name}',
  'dialogs.buildConfirm': 'Yes, build',
  'dialogs.buildListHeading': 'These will be built:',
  'dialogs.buildListLabel': 'Builds to build',
  'dialogs.buildShared':
    ' — shared with {cards}: the new image will affect those cards on their next restart',
  'dialogs.buildAffected': ' — these will use it on their next restart: {services}',
  'dialogs.buildNote':
    'Building does not restart any container and the output is read in the card log stream. To apply the new image, use Update or Restart.',

  'dialogs.downCardTitle': 'Down for card {name}',
  'dialogs.downConfirm': 'Yes, run Down',
  'dialogs.downStopHeading': 'These will be stopped:',
  'dialogs.downStopLabel': 'Services to stop',
  'dialogs.downStoppedHeading': 'Already stopped:',
  'dialogs.downStoppedLabel': 'Services already stopped',
  'dialogs.downNetworksRemoveHeading':
    'Networks removed once everything is stopped:',
  'dialogs.downNetworksRemoveLabel': 'Networks to remove',
  'dialogs.downNetworkGone': ' — no longer exists',
  'dialogs.downNetworkByName': ' — referenced by raw name',
  'dialogs.downNetworksNote':
    'A removed network comes back on its own when the card starts, because its file is untouched. If something outside the card holds it, Podman will refuse and the result will be reported as partial, without forcing it.',
  'dialogs.downNetworksPreservedHeading': 'Networks left alone:',
  'dialogs.downNetworksPreservedLabel': 'Networks left alone',
  'dialogs.downPreservedLabel': 'Volumes and images kept',
  'dialogs.downPreservedNote':
    'Down never deletes volumes, images or Quadlet files; kept: {files}.',

  'dialogs.labelResultUnchanged':
    'It was already on the destination card: no file was touched.',
  'dialogs.labelResultJoined': ' It joined the card that already existed.',
  'dialogs.labelResultOwn':
    '‘{files}’ ended up on its own card with no label. Nothing was restarted.',
  'dialogs.labelResultMoved':
    '‘{files}’ moved to card {card}.{joined} Nothing was restarted; whatever is running stays pending until applied.',
  'dialogs.labelResultRenamed': {
    one: 'Card {source} renamed to {card}: {count} file rewritten ({files}).{joined} Nothing was restarted; whatever is running stays pending until applied.',
    other:
      'Card {source} renamed to {card}: {count} files rewritten ({files}).{joined} Nothing was restarted; whatever is running stays pending until applied.',
  },
  'dialogs.labelPartialRestored': ' Restored: {files}.',
  'dialogs.labelPartialNotRestored':
    ' Not restored: {files}; their backup copies are listed on the detail page.',
  'dialogs.labelGeneratorRejectedFile': ' Rejected file: {file}.',
  'dialogs.labelGeneratorOutput': ' Generator output: {output}',
  'dialogs.labelMoveTitle': 'Move ‘{id}’ to another card',
  'dialogs.labelRenameTitle': 'Rename card {name}',
  'dialogs.labelConfirmOwn': 'Yes, move to its own card',
  'dialogs.labelConfirmMove': 'Yes, move',
  'dialogs.labelConfirmRename': 'Yes, rename',
  'dialogs.labelViewExactPlan': 'View the exact plan',
  'dialogs.labelCurrent':
    'It is currently on {where}. Moving only rewrites its label line.',
  'dialogs.labelCurrentOwnCard': 'its own card with no label',
  'dialogs.labelCurrentCard': 'card {name}',
  'dialogs.labelDestinationLabel': 'Service destination',
  'dialogs.labelExistingCard': 'Existing card',
  'dialogs.labelNewCard': 'New card',
  'dialogs.labelOwnCard': 'Own card with no label',
  'dialogs.labelExistingDestination': 'Existing destination card',
  'dialogs.labelNewCardName': 'New card name',
  'dialogs.labelOwnNote':
    'The label is removed and the service will end up on its own card.',
  'dialogs.labelRenameNote':
    'Renaming rewrites the label of all its services at once. Files and units do not change name.',
  'dialogs.labelNewName': 'New card name',
  'dialogs.labelInvalidName':
    'The card name is not valid: it starts with a letter or digit and continues with letters, digits, hyphens, underscores or dots, up to 200 characters.',
  'dialogs.labelExactPlan': 'Exact plan',
  'dialogs.labelPlanRoute': '{from} {to}',
  'dialogs.labelPlanFromCard': 'From card {card}',
  'dialogs.labelPlanFromOwn': 'From its own card',
  'dialogs.labelPlanToCard': 'to card {card}.',
  'dialogs.labelPlanToOwn': 'to its own card, removing the label.',
  'dialogs.labelPlanUnchanged':
    'It is already on the destination card: no file would be touched.',
  'dialogs.labelDestinationExists':
    'The destination card already exists with these services: {services}. The services will join it.',
  'dialogs.labelFilesTouchedHeading': 'Files to touch:',
  'dialogs.labelFilesTouchedLabel': 'Files to touch',
  'dialogs.labelPlanNote':
    'Only the label line of each file is rewritten, with a backup copy, validation of all of them before writing any, and a single reload. No container is restarted; whatever is running will stay pending until applied.',
  'dialogs.labelGeneratorUnavailable':
    'With no generator reachable this cannot run: mount the host generator to be able to save.',

  'dialogs.policyApplyDefaultTitle':
    'Apply the default policy to existing services',
  'dialogs.policyCardTitle': 'Policy for card {name}',
  'dialogs.policyTitle': 'Policy for {name}',
  'dialogs.policyConfirm': 'Yes, apply the policy',
  'dialogs.policyHeading': 'Auto-update policy:',
  'dialogs.policyLabel': 'Auto-update policy',
  'dialogs.policyNone': 'No auto-update',
  'dialogs.policyRegistry': 'Registry (AutoUpdate=registry)',
  'dialogs.policyLocal': 'Local (AutoUpdate=local)',
  'dialogs.policyProtectedNote':
    'podpot does not enable auto-update for itself from the panel: you can only remove the one declared by hand, with recent reauthentication.',
  'dialogs.policyUnsupportedNote':
    'The policy declared today is not supported: choose one of the three to fix it.',
  'dialogs.policyMixedNote':
    'The card mixes policies per service: applying one makes it the same on all of them.',
  'dialogs.policyExcluded': 'Excluded: {message}',
  'dialogs.policyRequiresReauth':
    'This operation requires recent reauthentication.',
  'dialogs.policyUnchanged': 'Nothing would change: the policy is already {policy}.',
  'dialogs.policyFilesHeading': 'Files that would be touched:',
  'dialogs.policyFilesLabel': 'Files in the policy plan',
  'dialogs.policyFileChange': '{file} — from {from} to {to}{unchanged}',
  'dialogs.policyFileUnchanged': ' (no change)',
  'dialogs.policyAlreadyDefault':
    'These are already on the default policy and are not touched: {services}.',
  'dialogs.policyNote':
    'Only the AutoUpdate= line is rewritten, validating with the generator, with a backup copy of each file and one systemd reload. Nothing is restarted or downloaded: the policy stays pending until each container is recreated.',
  'dialogs.policyPartial':
    'Applied partially: some items failed and the rest were applied.',
  'dialogs.policyResultLabel': 'Result by file',
  'dialogs.policyResultLine': '{file} — {status}',
  'dialogs.policyResultChanged': 'changed',
  'dialogs.policyResultUnchanged': 'no change',
  'dialogs.policyResultFailed': 'failed: {message}',
  'dialogs.policyResultNoReason': 'no reason given',

  'dialogs.updateViaRegistry': 'registry download',
  'dialogs.updateViaImage': 'download via its .image',
  'dialogs.updateViaBuild': 'build via its .build',
  'dialogs.updateViaLocal': 'local image already on disk',
  'dialogs.updateCardTitle': 'Update for card {name}',
  'dialogs.updateDownloadTitle': 'Download {name}',
  'dialogs.updateConfirm': 'Yes, update',
  'dialogs.updateDownloadConfirm': 'Yes, download',
  'dialogs.updateSelfReauth':
    'Updating podpot itself requires recent reauthentication: if the image changed, the panel will drop for a few seconds while it restarts.',
  'dialogs.updateServicesCardHeading': 'Services on the card:',
  'dialogs.updateServicesImageHeading': 'Services using this image:',
  'dialogs.updateServicesLabel': 'Services in the Update plan',
  'dialogs.updateServiceRunning':
    ' — running: restarted only if the image changed',
  'dialogs.updateServiceStopped': ' — stopped: stays stopped',
  'dialogs.updateSourcesHeading': 'Sources, once each:',
  'dialogs.updateSourcesLabel': 'Sources in the Update plan',
  'dialogs.updateSourceShared':
    ' — shared with {cards}: the new image will affect those cards on their next restart if they are not updated',
  'dialogs.updateSourceBlocked': ' — blocked: {message}',
  'dialogs.updateNoteCard':
    'First it downloads and builds; then only what was running and changed digest is restarted. If nothing changed, nothing is restarted, and the old image stays on disk as an orphan for cleanup. Output is read in the card log stream.',
  'dialogs.updateNoteImage':
    'Downloading does not restart any service: applying the new image is a card Update or a Restart. Output is read in the log stream of the affected cards.',

  'dialogs.rollbackTitle': 'Rollback for {name}',
  'dialogs.rollbackDiscardTitle': 'Discard rollback for {name}',
  'dialogs.rollbackConfirm': 'Yes, roll back',
  'dialogs.rollbackDiscardConfirm': 'Yes, discard',
  'dialogs.rollbackReference': 'Reference to retag: {reference}{candidate}',
  'dialogs.rollbackCandidate': ' — candidate {digest}',
  'dialogs.rollbackServicesHeading': 'Services sharing the reference:',
  'dialogs.rollbackServicesLabel': 'Services in the rollback plan',
  'dialogs.rollbackServiceCard': '{id} ({unit}) on card {card}',
  'dialogs.rollbackRunning': ' — running: restarted with the previous image',
  'dialogs.rollbackStopped':
    ' — stopped: left pending start, without starting it',
  'dialogs.rollbackNoRestart': ' — not restarted',
  'dialogs.rollbackNote':
    'The previous image is retagged with the declared reference, without editing the Quadlet. The candidate stays blocked in checks and global updates for the period set in Settings; the native timer does not obey that block. Output is read in the log stream of each affected card.',
  'dialogs.rollbackDiscardNote':
    'Discarding releases the cleanup protection and, if the candidate is still on disk, retags it as declared without restarting anything.',
}
