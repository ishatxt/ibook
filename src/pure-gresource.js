// Pure helpers extracted from generate-gresource.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Check whether a file name is excluded or has an included suffix.
 * @param {string} name
 * @param {string[]} excludes
 * @param {string[]} endsWith
 * @returns {boolean | undefined}
 */
export const matchesFilter = (name, excludes, endsWith) => withFallback(
    'gresource', 'matchesFilter', [name, excludes, endsWith], () => {
        for (const x of excludes) if (name === x) return
        for (const x of endsWith) if (name.endsWith(x)) return true
    })

/**
 * Format one GResource file element.
 * @param {string} path
 * @param {boolean} compressed
 * @returns {string}
 */
export const formatFile = (path, compressed) => withFallback(
    'gresource', 'formatFile', [path, compressed], () => compressed
        ? `<file compressed="true">${path}</file>`
        : `<file>${path}</file>`)

/**
 * Wrap manifest entries in the GResource XML template.
 * @param {string[]} lines
 * @returns {string}
 */
export const renderGResource = lines => withFallback(
    'gresource', 'renderGResource', [lines], () => `<?xml version="1.0" encoding="UTF-8"?>
<gresources>
  <gresource prefix="/com/github/johnfactotum/Foliate">
${lines.map(x => '    ' + x).join('\n')}
  </gresource>
</gresources>
`)
