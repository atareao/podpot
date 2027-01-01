import type { Diccionario } from '../tipos'
import type { settings as settingsEs } from '../es/settings'

/** The whole Settings page. */
export const settings: Diccionario<typeof settingsEs> = {
  'settings.title': 'Settings',
  'settings.intro':
    'Preferences saved in HOME and applied without restarting. The port, the allowed hosts and OIDC stay in the Quadlet and are not touched from here.',
  'settings.reauthDone':
    'Re-authentication done: review the settings and save again; nothing was saved on its own and the previous draft did not survive the jump.',
  'settings.saveError': 'The settings could not be saved',
  'settings.reauthenticate': 'Re-authenticate',
  'settings.reload': 'Reload',
  'settings.loading': 'Loading settings…',
  'settings.readOnly': 'Settings are read-only',
  'settings.readOnlyHint': '{reason}. Mount {mount} in the podpot Quadlet to be able to save.',
  'settings.fileUnreadable': 'The settings file could not be read',
  'settings.fileUnreadableHint':
    '{error}. On save, a copy of the corrupt file will be kept next to it.',
  'settings.unknownKeys': 'Unknown keys kept: {keys}',
  'settings.unknownKeysHint': 'podpot does not know them and does not delete them on save.',
  'settings.origin.default': 'safe default value',
  'settings.origin.file': 'Settings file',
  'settings.origin.legacy_env': 'legacy Quadlet variable',
  'settings.languageCard': 'Language',
  'settings.language': 'Panel language',
  'settings.languageHint':
    'Automatic follows the browser only as a starting point; explicit Spanish or English rules from the moment it is saved, instantly and without restarting. The rest of the panel stays in Spanish until the next PR.',
  'settings.languageError': 'The language could not be saved: {error}',
  'settings.updatesCard': 'Updates',
  'settings.defaultPolicy': 'Default policy for new services',
  'settings.policyNone': 'No auto-update',
  'settings.policyRegistry': 'Registry (AutoUpdate=registry)',
  'settings.policyLocal': 'Local (AutoUpdate=local)',
  'settings.defaultPolicyHint':
    'It rules the template of each new service, shown in the editor before saving. Existing ones only get it through the button, with the exact list and confirmation; nothing is restarted or downloaded.',
  'settings.applyToExisting': 'Apply to existing',
  'settings.applySavedFirst':
    'Save the new policy first: the button applies the saved one, not the draft.',
  'settings.checkFrequency': 'Periodic check',
  'settings.frequencyOff': 'Off',
  'settings.frequencyHourly': 'Every hour',
  'settings.frequencyEvery6': 'Every 6 hours',
  'settings.frequencyDaily': 'Daily',
  'settings.frequencyWeekly': 'Weekly (Monday)',
  'settings.checkFrequencyHint':
    'It rules on save, without restarting: the next check is recalculated and the updates page shows when it falls.',
  'settings.checkTime': 'Check time',
  'settings.checkTimeHint': 'For the daily check and the Monday weekly one, in local time.',
  'settings.webhookAvailable': 'Notify by webhook when an update is available',
  'settings.webhookAvailableHint':
    'Off by default; it notifies once per new digest, without repeating on every check.',
  'settings.webhookCard': 'Webhook',
  'settings.webhookUrl': 'Webhook URL',
  'settings.webhookUrlHint':
    'Empty turns the webhook off. It rules on save, without restarting: it notifies on failed units and recoveries. Changing it requires recent re-authentication.',
  'settings.webhookLegacy':
    'The legacy Quadlet variable rules today; the first save from here writes the value or the off state and the variable stops ruling.',
  'settings.webhookLegacyTapped': 'The legacy Quadlet variable is covered by Settings.',
  'settings.rollbackCard': 'Rollback',
  'settings.rollbackWindow': 'Rollback window (minutes)',
  'settings.rollbackWindowHint':
    'Between 1 and 60. It rules when the observation is armed after updating: if the new image breaks the service inside the window, podpot rolls back on its own. Changing it does not rewrite open windows.',
  'settings.rollbackRetention': 'Previous-image protection period (days)',
  'settings.rollbackRetentionHint':
    'Between 1 and 90. It rules the protection of the previous image and the block on the rolled-back candidate.',
  'settings.fileState': {
    one: 'File: {path}. Update state: {statePath}, {count} service recorded{error}.',
    other: 'File: {path}. Update state: {statePath}, {count} services recorded{error}.',
  },
  'settings.unresolved': 'unresolved',
  'settings.save': 'Save settings',
  'settings.saved': 'Settings saved and applied without restarting.',
  'settings.existingName': 'the existing ones',
  'settings.policyNoChanges': 'Default policy: no changes to the existing ones.',
  'settings.policyApplied': {
    one: 'Default policy applied to {count} file, reloaded and nothing restarted: pending until each container is recreated.',
    other:
      'Default policy applied to {count} files, reloaded and nothing restarted: pending until each container is recreated.',
  },
  'settings.error.default_auto_update': 'Expected none, registry or local.',
  'settings.error.check_frequency': 'Expected off, hourly, every_6_hours, daily or weekly.',
  'settings.error.check_time': 'Expected a 24-hour HH:MM time.',
  'settings.error.webhook_update_available': 'Expected true or false.',
  'settings.error.webhook_url': 'Expected an http or https URL with a host, or empty to turn it off.',
  'settings.error.rollback_window_minutes': 'Expected an integer between 1 and 60.',
  'settings.error.rollback_retention_days': 'Expected an integer between 1 and 90.',
  'settings.error.language': 'Expected auto, es or en.',
  'settings.error.fingerprint': 'Unrecognised fingerprint: reload Settings.',
}
