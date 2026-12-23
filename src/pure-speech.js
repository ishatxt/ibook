// Pure helpers extracted from speech.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Split one SSIP response line using the original UTF-16 slices.
 * @param {string} line
 * @returns {{code: string, end: boolean, text: string}}
 */
export const parseSSIPLine = line => withFallback(
    'speech', 'parseSSIPLine', [line], () => {
        const code = line.slice(0, 3)
        const end = line.slice(3, 4) === ' '
        const text = line.slice(4, -1)
        return { code, end, text }
    })

/**
 * Escape the first SSIP end-of-data marker and append the terminator.
 * @param {string} str
 * @returns {string}
 */
export const formatSpeakPayload = str => withFallback(
    'speech', 'formatSpeakPayload', [str], () =>
        str.replace('\r\n.', '\r\n..') + '\r\n.')

/**
 * Split a tab-separated SSIP voice row into its three fields.
 * @param {string} row
 * @returns {{name: string, lang?: string, variant?: string}}
 */
export const parseVoiceRow = row => withFallback(
    'speech', 'parseVoiceRow', [row], () => {
        const [name, lang, variant] = row.split('\t')
        return { name, lang, variant }
    })
