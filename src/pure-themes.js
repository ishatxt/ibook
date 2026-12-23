// Pure helper extracted from themes.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Normalize a custom theme JSON object into the shape used by themes[].
 * @param {string} fileName
 * @param {{label?: string, light: {fg: string, bg: string, link: string}, dark: {fg: string, bg: string, link: string}}} theme
 * @returns {{name: string, label: string, light: {fg: string, bg: string, link: string}, dark: {fg: string, bg: string, link: string}}}
 */
export const themeFromJSON = (fileName, theme) => withFallback(
    'themes', 'themeFromJSON', [fileName, theme], () => ({
        name: fileName,
        label: theme.label ?? fileName.replace(/\.json$/, ''),
        light: {
            fg: theme.light.fg,
            bg: theme.light.bg,
            link: theme.light.link,
        },
        dark: {
            fg: theme.dark.fg,
            bg: theme.dark.bg,
            link: theme.dark.link,
        },
    }))
