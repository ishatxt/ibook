// Pure helper extracted from book-info.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Pick the display string from a metadata language map.
 * @param {string | Record<string, string> | null | undefined} value
 * @returns {string | undefined}
 */
export const formatLanguageMap = value => withFallback(
    'language-map', 'formatLanguageMap', [value], () => {
        if (!value) return ''
        if (typeof value === 'string') return value
        const keys = Object.keys(value)
        return value[keys[0]]
    })
