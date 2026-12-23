// Pure helpers extracted from format.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Normalize an ISO-like date string the same way format.date() prepares it
 * for the JavaScript Date parser.
 * @param {string} str
 * @returns {{date: string, isBCE: boolean, yearOnly: boolean, yearMonthOnly: boolean}}
 */
export const normalizeDateInput = str => withFallback(
    'format', 'normalizeDateInput', [str], () => {
        const isBCE = str.startsWith('-')
        const split = str.split('-').filter(x => x)
        const yearOnly = split.length === 1
        const yearMonthOnly = split.length === 2
        const [year, ...rest] = split
        return {
            date: (isBCE ? '-' : '+')
                + year.replace(/^0+/, '').padStart(6, '0')
                + (rest.length ? '-' + rest.join('-') : ''),
            isBCE,
            yearOnly,
            yearMonthOnly,
        }
    })

/**
 * Turn a two-letter region code into its regional-indicator emoji.
 * @param {string} code
 * @returns {string}
 */
export const getRegionEmoji = code => withFallback('format', 'getRegionEmoji', [code], () => {
    if (!code || code.length !== 2) return ''
    return String.fromCodePoint(
        ...Array.from(code.toUpperCase()).map(x => 127397 + x.charCodeAt(0)))
})
