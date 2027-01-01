import type { Diccionario } from '../tipos'
import type { editor as editorEs } from '../es/editor'

/** Editor, creation, previous copies and quadlet details. */
export const editor: Diccionario<typeof editorEs> = {
  'editor.missingIdentity': 'The referenced file identity is missing from the route.',
  'editor.policyNone':
    'The default policy in Settings is no auto-update: the template does not write AutoUpdate=.',
  'editor.policyTemplate':
    'The template carries AutoUpdate={policy}, the default policy from Settings ({label}). Edit it or remove it before saving if you do not want it.',
  'editor.policySettingsDown':
    'Settings did not answer: the template starts without an auto-update policy, without pretending the default.',
  'editor.discardTitle': 'Discard the unsaved changes',
  'editor.discardCreateBody':
    'The file does not exist yet: leaving writes nothing.',
  'editor.discardEditBody': 'The file on disk has not been touched.',
  'editor.discard': 'Discard',
  'editor.keepEditing': 'Keep editing',
  'editor.keepOnDiskTitle': 'Keep editing on top of the version on disk',
  'editor.keepOnDiskBody':
    'Your text is kept and the base fingerprint becomes the one on disk: the next save will overwrite the change now in the file. The overwritten version will stay in previous copies.',
  'editor.keepOnDisk': 'Keep going on the new fingerprint',
  'editor.cancel': 'Cancel',
  'editor.createTitle': 'Create {file}',
  'editor.editTitle': 'Edit {file}',
  'editor.referencedFile': 'referenced file',
  'editor.back': 'Back',
  'editor.createIntro':
    'Minimal template preloaded: edit it and save to create the file. Nothing is started on creation and leaving without saving writes nothing.',
  'editor.referencedTitle': 'Referenced file',
  'editor.referencedBody':
    'Declared by {entity} with {key}={value}. Saving does not validate with the generator, does not reload systemd and restarts nothing: it will be pending application{cards}.',
  'editor.referencedCards': ' on {cards}',
  'editor.referencedSymlink':
    'It is a symbolic link: its target, {path}, is edited and the link stays as it is.',
  'editor.ownTitle': 'This is the podpot Quadlet',
  'editor.ownBody':
    'It is edited and validated like the others, but it is not applied until the next restart: saving does not cut the panel off.',
  'editor.generatorValidates': 'Validated by the host generator {source}',
  'editor.generatorDeclared': 'declared in the deployment',
  'editor.generatorDetected': 'detected at a known path',
  'editor.generatorAt': 'at',
  'editor.generatorVersion': ', version {version}.',
  'editor.generatorUnknownVersion': 'unknown',
  'editor.noGeneratorTitle': 'No generator reachable: read-only',
  'editor.noGeneratorFallback':
    'The Quadlet generator cannot be found: opening yes, saving no.',
  'editor.searchedIn': 'Searched in: {paths}',
  'editor.mountGeneratorBefore':
    'Mount the host generator in the podpot container and declare its path with',
  'editor.mountGeneratorAfter': ', as in the example Quadlet.',
  'editor.opening': 'Opening the file…',
  'editor.openFailed': 'It could not be opened',
  'editor.openReauthTitle': 'Opening this file requires recent reauthentication',
  'editor.openReauthBody':
    'It may contain secrets: without recent authentication its content is not shown.',
  'editor.reauthenticate': 'Reauthenticate',
  'editor.notEditableTitle':
    'This referenced file cannot be edited from the panel',
  'editor.resolvedPath': 'Resolved path: {path}',
  'editor.missingMountLabel': 'Missing mount:',
  'editor.missingMountSuffix': ' Missing mount: {mount}',
  'editor.tooLargeTitle': 'File too large to edit in the panel',
  'editor.tooLargeBody':
    'It is {size} and the editing limit is {limit}. Edit it outside the panel.',
  'editor.contentLabel': 'Content of {file}',
  'editor.saveReauthTitle': 'Saving requires recent reauthentication',
  'editor.saveReauthBody':
    'Your text is kept in this tab and restored when you return. It will not save itself: you will have to press Save again.',
  'editor.draftTooBigTitle': 'The draft does not fit in the tab storage',
  'editor.draftTooBigBody':
    'If you jump to reauthenticate you will lose the edited text. Copy it first or jump accepting the loss.',
  'editor.jumpLosingText': 'Jump and lose the text',
  'editor.savedNoChanges': 'No changes: the content was already what was there',
  'editor.savedPending': 'Saved and pending application',
  'editor.savedNoChangesBody': 'Nothing was copied or reloaded.',
  'editor.savedReferencedBody':
    'Without validation or reload: nothing has been restarted. It is pending application{cards}.',
  'editor.savedOwnBody': 'It will not be applied until podpot next restarts.',
  'editor.savedBody':
    'Nothing has been restarted: apply the change from the card whenever you want.',
  'editor.generatorRejectedTitle':
    'The generator does not validate this content: it has not been saved',
  'editor.reloadFailedTitle': 'Saved, but the systemd reload failed',
  'editor.reloadFailedBody':
    'The file was written and the previous version is in previous copies.',
  'editor.restorePrevious': 'Restore the previous version',
  'editor.conflictTitle': 'The file changed on disk since you opened it',
  'editor.conflictBody':
    'Nothing has been saved. Difference between what is on disk and what you were trying to save:',
  'editor.conflictBodyTrimmed':
    'Nothing has been saved. Difference between what is on disk and what you were trying to save (trimmed for size: the middle goes as a block):',
  'editor.reloadFromDisk': 'Reload from disk',
  'editor.keepEditingNewFingerprint': 'Keep editing on the new fingerprint',
  'editor.copyMyText': 'Copy my text',
  'editor.create': 'Create',
  'editor.save': 'Save',
  'editor.unsavedChanges': 'Unsaved changes',
  'editor.create.title': 'Create quadlet',
  'editor.create.introTitle': 'Every path ends in the editor',
  'editor.create.introBody':
    'The minimal template is preloaded as text, with the label already in place where it belongs. Saving in the editor validates with the generator, writes the file and reloads systemd without starting anything: starting is still your decision. The service template carries the default policy from Settings, shown in the editor before saving.',
  'editor.create.pathLabel': 'Creation path',
  'editor.create.pathNewCard': 'New card',
  'editor.create.pathExistingCard': 'Service in an existing card',
  'editor.create.pathNewResource': 'New resource',
  'editor.create.cardName': 'Card name',
  'editor.create.cardNameHint':
    'The first service will be born with this card label.',
  'editor.create.cardExistsTitle': 'That card already exists',
  'editor.create.cardExistsBody':
    'The service will join the card discovered under that name, not a new one.',
  'editor.create.firstServiceName': 'First service name',
  'editor.create.openInEditor': 'Open in the editor',
  'editor.create.loadingCards': 'Loading the discovered cards…',
  'editor.create.loadCardsFailed': 'The discovered cards could not be loaded',
  'editor.create.noLabelledCardsTitle': 'There are no labelled cards yet',
  'editor.create.noLabelledCardsBody':
    'A new service can only join a card discovered by its podpot.stack label. Create a new card first.',
  'editor.create.existingCard': 'Existing card',
  'editor.create.chooseCard': 'Choose a card',
  'editor.create.serviceName': 'Service name',
  'editor.create.resourceHint':
    'A resource is born without a card label: whoever uses it references it.',
  'editor.create.resourceType': 'Resource type',
  'editor.create.resourceName': 'Resource name',
  'editor.create.backToPanel': 'Back to the panel',
  'editor.backups.title': 'Previous copies',
  'editor.backups.listFailed': 'the copies could not be listed',
  'editor.backups.restoreConfirmTitle': 'Restore the copy from {date}',
  'editor.backups.restoreConfirmBody':
    'The current content of {file} will be replaced by that copy. What is replaced will also be copied first, so you can go back. Nothing is restarted: it will be pending application.',
  'editor.backups.restore': 'Restore',
  'editor.backups.restored':
    'Copy restored. It is pending application: nothing has been restarted.',
  'editor.backups.conflict':
    'The file changed on disk while it was being restored. Try again to restore over what is there now.',
  'editor.backups.restoreFailed': 'the copy could not be restored',
  'editor.backups.reauthTitle': 'Restoring requires recent reauthentication',
  'editor.backups.loading': 'Loading copies…',
  'editor.backups.empty': 'There are no previous copies of this file yet.',
  'editor.backups.savedBy': '{date} · saved by {actor}',
  'editor.details.title': 'Details of {file}',
  'editor.details.close': 'Close',
  'editor.details.empty': 'No definition is available for this quadlet.',
  'editor.details.image': 'Image',
  'editor.details.containerName': 'Container name',
  'editor.details.publishPorts': 'Published ports',
  'editor.details.volumes': 'Volumes',
  'editor.details.environments': 'Environments',
  'editor.details.volumeName': 'Volume name',
  'editor.details.connection': 'Connection',
  'editor.details.card': 'Card (Label=podpot.stack)',
  'editor.details.referencedNetworks': 'Referenced networks',
  'editor.details.imageTag': 'Resulting image tag',
  'editor.details.buildFile': 'Build file',
}
