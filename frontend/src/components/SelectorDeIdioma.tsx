import { Select } from 'antd'
import { useIdioma } from '../i18n/Idioma'
import type { PreferenciaIdioma } from '../i18n/tipos'

/**
 * Selector de idioma de la cabecera: misma preferencia
 * que Ajustes, guardada al instante en HOME. Sin sesión
 * o en solo lectura se enseña desactivado con el motivo;
 * manda el navegador o lo guardado, sin cookie aparte.
 */
export function SelectorDeIdioma() {
  const { t, preferencia, cambiarPreferencia, puedeCambiar, guardandoIdioma } =
    useIdioma()
  return (
    <span
      title={puedeCambiar ? t('shell.language') : t('shell.languageUnavailable')}
    >
      <Select<PreferenciaIdioma>
        size="small"
        value={preferencia}
        aria-label={t('shell.language')}
        disabled={!puedeCambiar || guardandoIdioma}
        loading={guardandoIdioma}
        style={{ width: 132 }}
        onChange={cambiarPreferencia}
        options={[
          { value: 'auto', label: t('shell.languageAuto') },
          { value: 'es', label: t('shell.languageSpanish') },
          { value: 'en', label: t('shell.languageEnglish') },
        ]}
      />
    </span>
  )
}
