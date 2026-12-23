// Pure helper extracted from book-info.js for the Rust port.
/**
 * Pick the display string from a metadata language map.
 * @param {string | Record<string, string> | null | undefined} value
 * @returns {string | undefined}
 */
export const formatLanguageMap = value => {
    if (!value) return ''
    if (typeof value === 'string') return value
    const keys = Object.keys(value)
    return value[keys[0]]
}
