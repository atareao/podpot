// Fija el esquema antes del bundle: evita el flash blanco con tema oscuro.
// Archivo propio, no script inline: la CSP del panel prohíbe el inline.
try {
  var elegido = localStorage.getItem('podpot-tema')
  var oscuro =
    elegido === 'dark' ||
    (elegido !== 'light' && matchMedia('(prefers-color-scheme: dark)').matches)
  document.documentElement.style.cssText = oscuro
    ? 'color-scheme:dark;background:#141414;color:rgba(255,255,255,0.88)'
    : 'color-scheme:light;background:#fff;color:rgba(0,0,0,0.88)'
} catch (error) {
  document.documentElement.style.cssText =
    'color-scheme:light;background:#fff;color:rgba(0,0,0,0.88)'
}
