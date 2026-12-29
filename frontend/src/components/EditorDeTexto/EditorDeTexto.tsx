import { useMemo, useRef } from 'react'
import type { ReactNode } from 'react'

/**
 * Área de texto con resaltado INI propio y números de línea.
 *
 * Sin dependencia nueva: una capa de resaltado detrás de un área de
 * texto transparente, sincronizadas al desplazar. Resalta secciones,
 * claves y comentarios; el resto va como texto. Tab inserta dos
 * espacios en vez de salir del editor.
 */

interface Props {
  valor: string
  alCambiar: (valor: string) => void
  soloLectura?: boolean
  etiqueta: string
}

function resaltarLinea(linea: string, clave: number): ReactNode {
  const recortada = linea.trimStart()
  if (recortada.startsWith('#') || recortada.startsWith(';')) {
    return (
      <span key={clave} className="podpot-editor__comentario">
        {linea}
        {'\n'}
      </span>
    )
  }
  if (recortada.startsWith('[') && recortada.includes(']')) {
    return (
      <span key={clave} className="podpot-editor__seccion">
        {linea}
        {'\n'}
      </span>
    )
  }
  const igual = linea.indexOf('=')
  if (igual > 0) {
    return (
      <span key={clave}>
        <span className="podpot-editor__clave">{linea.slice(0, igual)}</span>
        <span className="podpot-editor__signo">=</span>
        {linea.slice(igual + 1)}
        {'\n'}
      </span>
    )
  }
  return (
    <span key={clave}>
      {linea}
      {'\n'}
    </span>
  )
}

export function EditorDeTexto({ valor, alCambiar, soloLectura, etiqueta }: Props) {
  const areaRef = useRef<HTMLTextAreaElement>(null)
  const capaRef = useRef<HTMLPreElement>(null)
  const numerosRef = useRef<HTMLDivElement>(null)

  const lineas = useMemo(() => valor.split('\n'), [valor])
  const resaltado = useMemo(
    () => lineas.map((linea, indice) => resaltarLinea(linea, indice)),
    [lineas],
  )

  function sincronizar() {
    const area = areaRef.current
    if (!area) return
    if (capaRef.current) {
      capaRef.current.scrollTop = area.scrollTop
      capaRef.current.scrollLeft = area.scrollLeft
    }
    if (numerosRef.current) {
      numerosRef.current.scrollTop = area.scrollTop
    }
  }

  function alPulsarTecla(evento: React.KeyboardEvent<HTMLTextAreaElement>) {
    if (evento.key !== 'Tab' || soloLectura) return
    evento.preventDefault()
    const area = evento.currentTarget
    const inicio = area.selectionStart
    const fin = area.selectionEnd
    const nuevo = `${valor.slice(0, inicio)}  ${valor.slice(fin)}`
    alCambiar(nuevo)
    requestAnimationFrame(() => {
      area.selectionStart = inicio + 2
      area.selectionEnd = inicio + 2
    })
  }

  return (
    <div className="podpot-editor">
      <div ref={numerosRef} className="podpot-editor__numeros" aria-hidden="true">
        {lineas.map((_, indice) => (
          <div key={indice}>{indice + 1}</div>
        ))}
      </div>
      <div className="podpot-editor__lienzo">
        <pre ref={capaRef} className="podpot-editor__resaltado" aria-hidden="true">
          {resaltado}
        </pre>
        <textarea
          ref={areaRef}
          className="podpot-editor__area"
          aria-label={etiqueta}
          value={valor}
          readOnly={soloLectura}
          spellCheck={false}
          wrap="off"
          onChange={(evento) => alCambiar(evento.target.value)}
          onScroll={sincronizar}
          onKeyDown={alPulsarTecla}
        />
      </div>
    </div>
  )
}
