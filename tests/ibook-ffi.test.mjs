// Runtime smoke test for the GJS -> GI typelib -> Rust cdylib bridge.
import { getBridgeStatus } from '../src/pure-bridge.js'
import { camel } from '../src/pure-utils.js'
import { normalizeDateInput, getRegionEmoji } from '../src/pure-format.js'
import { matchesFilter, formatFile, renderGResource } from '../src/pure-gresource.js'
import { applyZoom, applyRotation, actionAvailability } from '../src/pure-image-viewer.js'
import { formatLanguageMap } from '../src/pure-language-map.js'
import { prepareHTML, finalizePangoMarkup } from '../src/pure-reader-markup.js'
import { formatExcerpt } from '../src/pure-search.js'
import { parseSSIPLine, formatSpeakPayload, parseVoiceRow } from '../src/pure-speech.js'
import { themeFromJSON } from '../src/pure-themes.js'
import { tocParentIds } from '../src/pure-toc.js'

const status = getBridgeStatus()
if (!status.available) throw new Error(`native bridge unavailable: ${status.reason}`)

const assertEqual = (label, actual, expected) => {
    const a = JSON.stringify(actual)
    const e = JSON.stringify(expected)
    if (a !== e) throw new Error(`${label}: expected ${e}, got ${a}`)
}
const assert = (label, condition) => {
    if (!condition) throw new Error(`${label}: assertion failed`)
}

assertEqual('utils.camel', camel('foo-bar:BAZ'), 'fooBarBaz')
assertEqual('format.normalizeDateInput', normalizeDateInput('-0044-03'), {
    date: '-000044-03', isBCE: true, yearOnly: false, yearMonthOnly: true,
})
assertEqual('format.getRegionEmoji', getRegionEmoji('cn'), '🇨🇳')
assertEqual('gresource.matchesFilter true', matchesFilter('中文.js', [], ['.js']), true)
assertEqual('gresource.matchesFilter undefined', matchesFilter('a.js', ['a.js'], ['.js']), undefined)
assertEqual('gresource.formatFile', formatFile('中文/a.js', true),
    '<file compressed="true">中文/a.js</file>')
assert('gresource.renderGResource layout',
    renderGResource(['<file>a.js</file>']).includes('\n    <file>a.js</file>\n'))
assertEqual('image.applyZoom reset', applyZoom(2.5, undefined), 1)
assertEqual('image.applyZoom step', applyZoom(2, 0.5), 2.5)
assertEqual('image.applyRotation', applyRotation(350, 20), 10)
assertEqual('image.actionAvailability', actionAvailability(1),
    { zoomIn: true, zoomOut: true, zoomRestore: false })
assertEqual('language-map.formatLanguageMap',
    formatLanguageMap({ ja: '日本語', en: 'English' }), '日本語')
assertEqual('reader.prepareHTML', prepareHTML('  中文\r\n段落  '), '中文 段落')
assertEqual('reader.finalizePangoMarkup',
    finalizePangoMarkup('&amp;\n\n\n&lt;'), '&amp;amp;\n\n&amp;lt;')
assertEqual('search.formatExcerpt',
    formatExcerpt({ pre: 'a&', match: '<b>', post: '中文' }),
    'a&amp;<b>&lt;b&gt;</b>中文')
assertEqual('speech.parseSSIPLine', parseSSIPLine('702 200 OK\r\n'),
    { code: '702', end: true, text: '200 OK\r' })
assertEqual('speech.formatSpeakPayload', formatSpeakPayload('a\r\n.b\r\n.c'),
    'a\r\n..b\r\n.c\r\n.')
assertEqual('speech.parseVoiceRow', parseVoiceRow('voice\tja'), {
    name: 'voice', lang: 'ja', variant: undefined,
})
assertEqual('themes.themeFromJSON', themeFromJSON('custom.json', {
    light: { fg: '#1', bg: '#2', link: '#3' },
    dark: { fg: '#4', bg: '#5', link: '#6' },
}), {
    name: 'custom.json', label: 'custom',
    light: { fg: '#1', bg: '#2', link: '#3' },
    dark: { fg: '#4', bg: '#5', link: '#6' },
})
assertEqual('toc.tocParentIds',
    tocParentIds([{ id: 1, subitems: [{ id: 2 }] }], 2), [1, 2])
print('ibook-ffi GJS bridge: 19 checks passed')
