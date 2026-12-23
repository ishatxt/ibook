// Pure helpers extracted from reader/markup.js for the Rust port.
import { withFallback } from './pure-bridge.js'

// JavaScript's \s and trim() use WhiteSpace + LineTerminator, which includes
// U+FEFF but excludes U+0085. Keep that exact set.
const isJSWhitespace = c =>
    c === '\t' || c === '\n' || c === '\v' || c === '\f' || c === '\r'
    || c === ' ' || c === '\u00a0' || c === '\u1680'
    || (c >= '\u2000' && c <= '\u200a')
    || c === '\u2028' || c === '\u2029' || c === '\u202f'
    || c === '\u205f' || c === '\u3000' || c === '\ufeff'

const trimJS = str => {
    const chars = Array.from(str)
    let start = 0
    let end = chars.length
    while (start < end && isJSWhitespace(chars[start])) start++
    while (end > start && isJSWhitespace(chars[end - 1])) end--
    return chars.slice(start, end).join('')
}

/**
 * Collapse source HTML whitespace before handing it to DOMParser.
 * @param {string} html
 * @returns {string}
 */
export const prepareHTML = html => withFallback('reader-markup', 'prepareHTML', [html], () => {
    const compact = trimJS(html)
    const chars = Array.from(compact)
    const noNewlines = []
    for (let i = 0; i < chars.length; i++) {
        const c = chars[i]
        if (c === '\r' && chars[i + 1] === '\n') {
            noNewlines.push(' ')
            i++
        } else if (c === '\n') noNewlines.push(' ')
        else noNewlines.push(c)
    }
    const result = []
    for (let i = 0; i < noNewlines.length;) {
        if (!isJSWhitespace(noNewlines[i])) {
            result.push(noNewlines[i++])
            continue
        }
        let j = i + 1
        while (j < noNewlines.length && isJSWhitespace(noNewlines[j])) j++
        result.push(j - i >= 2 ? ' ' : noNewlines[i])
        i = j
    }
    return result.join('')
})

/**
 * Collapse blank lines and protect existing GMarkup entities before unescape.
 * @param {string} html
 * @returns {string}
 */
export const finalizePangoMarkup = html => withFallback(
    'reader-markup', 'finalizePangoMarkup', [html], () => {
        const compact = trimJS(html).replace(/\n{3,}/g, '\n\n')
        let result = ''
        for (let i = 0; i < compact.length; i++) {
            if (compact[i] === '&'
                && (compact.startsWith('lt;', i + 1)
                    || compact.startsWith('gt;', i + 1)
                    || compact.startsWith('amp;', i + 1))) {
                result += '&amp;'
            } else result += compact[i]
        }
        return result
    })
