import type { Diccionario } from '../tipos'
import type { updates as updatesEs } from '../es/updates'

/** Updates: native timer, time of day, checking and podpot version. */
export const updates: Diccionario<typeof updatesEs> = {
  'updates.unknownDate': 'no known date',
  'updates.unknown': 'unknown',
  'updates.doesNotExist': 'does not exist',
  'updates.timerNotInUserManager': 'does not exist in the user manager',
  'updates.prunesYes':
    'Your distribution service prunes images after updating: read from its command',
  'updates.prunesNo': 'The service does not prune images: read from its command',
  'updates.prunesUnknown':
    'The service command could not be read: whether it prunes images is unknown',
  'updates.checkEmpty':
    'No check has been recorded yet: press Check for updates and the list will stay here without downloading anything.',
  'updates.group.available': 'Update available',
  'updates.group.upToDate': 'Up to date',
  'updates.group.notCheckable': 'Not checkable',
  'updates.groupHeading': '{title} ({count})',
  'updates.selectService': 'Select {id}',
  'updates.previousImageSaved': 'previous image saved',
  'updates.updateReverted': 'update rolled back',
  'updates.wayOut': 'Way out: {remedy}.',
  'updates.podpotNewVersion': 'New podpot version: {version}',
  'updates.podpotNewDigest': 'New podpot digest',
  'updates.podpotUpToDate': 'Podpot {version} is up to date',
  'updates.podpotNotCheckable': 'Podpot version not checkable',
  'updates.currentVersion': 'Current version: {version}',
  'updates.declaredImageSuffix': ' · declared image: {image}',
  'updates.runningDigestLabel': 'Running digest:',
  'updates.latestDigestLabel': 'latest digest:',
  'updates.noConfirmedPlan': 'no confirmed plan',
  'updates.enableTimer': 'Enable the timer',
  'updates.stopTimer': 'Stop the timer',
  'updates.confirmImmediateTitle': 'Run the immediate update',
  'updates.confirmTimeTitle': 'Change the timer time of day',
  'updates.removeOwnTime': 'Remove the own time of day',
  'updates.noCalendarRead': 'no calendar read',
  'updates.confirmEnable':
    'podman-auto-update.timer will be enabled and started with its calendar ({calendar}). Podman will update only the containers with an active policy and restart those whose image changes.',
  'updates.confirmStop':
    'podman-auto-update.timer will be stopped and disabled. Active policies will stay declared but will not apply on their own until it is enabled again.',
  'updates.confirmImmediate':
    'Podman will be asked to run its automatic update now, with its native rollback. {pruning}. The per-container detail will come from the model, the journal and the next snapshot.',
  'updates.confirmTimeRestart':
    'The own drop-in will be written with the daily time {time}, systemd will be reloaded, the timer will be restarted, and the calendar and next firing will be verified before calling it done.',
  'updates.confirmTimeNoRestart':
    'The own drop-in will be written with the daily time {time}, systemd will be reloaded, and the calendar and next firing will be verified before calling it done.',
  'updates.confirmRemoveTime':
    'Only the own podpot drop-in will be deleted and the timer will go back to the package schedule systemd declares.',
  'updates.intro':
    'The native Podman timer applies each service policy. Podpot governs it without reinventing it: enabling, stopping, setting its time and running it immediately all mean asking Podman for its own thing.',
  'updates.reauthDone':
    'Re-authentication done: confirm again; nothing ran on its own.',
  'updates.operationError': 'The timer operation could not be completed',
  'updates.reauthenticate': 'Re-authenticate',
  'updates.loadingTimer': 'Loading the timer…',
  'updates.policyWithoutTimer': 'Active policy without a timer',
  'updates.remedy': 'Remedy: {remedy}',
  'updates.timerStateLabel': 'Timer state',
  'updates.nativeTimer': 'Native timer',
  'updates.timerStateLine': 'podman-auto-update.timer: {state}.',
  'updates.calendarLine':
    'Calendar declared by systemd: {calendars}. Next run: {next}. Last firing: {last}.',
  'updates.noCalendarDeclared': 'none read',
  'updates.fragmentLine': 'Fragment: {path}{dropIns}.',
  'updates.dropInsSuffix': '; drop-ins: {paths}',
  'updates.noDropInsSuffix': '; no drop-ins declared',
  'updates.serviceLine':
    'podman-auto-update.service service: {state}. {pruning}.',
  'updates.updateNow': 'Update now',
  'updates.refresh': 'Refresh',
  'updates.timeSectionLabel': 'Timer time of day',
  'updates.dailyTime': 'Daily time',
  'updates.ownTimeLine':
    'Own podpot time: {time} every day, with its 50-podpot.conf drop-in.',
  'updates.noOwnTime':
    'No own time: the package schedule systemd declares rules.',
  'updates.readOnlyTimeTitle': 'The time is shown read-only',
  'updates.readOnlyTimeHint':
    'The drop-in directory mount is missing in the podpot Quadlet: {mount}. Create the directory on the host if it does not exist and restart podpot.',
  'updates.dailyTimeInputLabel': 'Daily timer time',
  'updates.changeTime': 'Change the time',
  'updates.invalidTime':
    'The time must be a daily time in HH:MM format, from 00:00 to 23:59.',
  'updates.activePolicies': 'Active policies',
  'updates.noActivePolicies':
    'No service declares an active policy: the timer has nothing to apply.',
  'updates.pendingSuffix': ' (not yet applied)',
  'updates.podpotVersion': 'Podpot version',
  'updates.podpotVersionIntro':
    'This is only podpot, not your services: when pressed, the registry of its declared image is asked for the latest digest and the tags, without downloading anything and with no automatic notice. Without pressing, nothing is asked. Updating podpot is manual, following the procedure in the publishing guide, and the panel drops when it restarts.',
  'updates.checkPodpotVersion': 'Check podpot version',
  'updates.updateProcedureLink': 'Update and rollback procedure',
  'updates.askingRegistry': 'Asking the registry…',
  'updates.podpotVersionCheckError':
    'The podpot version could not be checked',
  'updates.checkLabel': 'Check',
  'updates.checkHeading': 'Check without downloading',
  'updates.checkIntro':
    'It asks each registry for the digest of its tag and compares the rest locally: it downloads no layers, runs no .image units, builds no .build, and restarts nothing. From this list, the selected services or everything available can be updated with a confirmed exact plan; podpot itself only joins if expressly selected, and stopped services stay stopped.',
  'updates.checkUpdates': 'Check for updates',
  'updates.refreshList': 'Refresh the list',
  'updates.updateSelected': 'Update selected',
  'updates.updateAllAvailable': 'Update everything available',
  'updates.lastCheck': 'Last {origin} check on {date}:',
  'updates.originDryRun': 'dry-run',
  'updates.originPeriodic': 'periodic',
  'updates.originManual': 'manual',
  'updates.availableCount': {
    one: '{formatted} available',
    other: '{formatted} available',
  },
  'updates.upToDateCount': {
    one: '{formatted} up to date',
    other: '{formatted} up to date',
  },
  'updates.notCheckableCount': {
    one: '{formatted} not checkable',
    other: '{formatted} not checkable',
  },
  'updates.skippedByTimerSuffix': {
    one: ', {formatted} skipped because of the native timer',
    other: ', {formatted} skipped because of the native timer',
  },
  'updates.notAnnotatedTitle': 'The check could not be recorded in the state',
  'updates.notAnnotatedHint':
    '{error}{mount} Without recording, there is no mark on the cards.',
  'updates.missingMountSuffix': ' Missing mount: {mount}.',
  'updates.periodicLine':
    'Periodic check: {frequency} at {time} ({timezone}); next {next}.',
  'updates.notScheduled': 'not scheduled',
  'updates.periodicSkippedSuffix':
    ' Skipped because of the native timer: {services}.',
  'updates.previousImagesLabel': 'Saved previous images',
  'updates.candidateSuffix': 'candidate {id}',
  'updates.protectedUntil': 'protected from cleanup until {date}',
  'updates.dryRun': 'Dry-run check',
  'updates.jobResultLabel': 'Job result',
  'updates.jobSummary': 'Job summary',
  'updates.confirmUpdate': 'Confirm update',
  'updates.cancel': 'Cancel',
  'updates.confirm': 'Confirm',
  'updates.planSummary':
    'Exact plan: {services} and {sources}; before downloading, the previous image of each service is recorded and stays protected from cleanup.',
  'updates.planServicesCount': {
    one: '{formatted} service',
    other: '{formatted} services',
  },
  'updates.planSourcesCount': {
    one: '{formatted} source',
    other: '{formatted} sources',
  },
  'updates.runningSuffix': ' running',
  'updates.stoppedStaysSuffix': ' stopped, stays stopped',
  'updates.blockedSuffix': ' — blocked: {message}',
  'updates.previousImageSavedSuffix': ' — previous image saved',
  'updates.planSourcesLabel': 'Plan sources',
  'updates.sharedBySuffix': ' — shared by {cards}',
  'updates.planExcludedLabel': 'Excluded from the plan',
}
