import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'
import test from 'node:test'

import { formatLanguageMap } from '../src/pure-language-map.js'
import { themeFromJSON } from '../src/pure-themes.js'
import { tocParentIds } from '../src/pure-toc.js'
import { formatExcerpt } from '../src/pure-search.js'
import { normalizeDateInput, getRegionEmoji } from '../src/pure-format.js'
import { prepareHTML, finalizePangoMarkup } from '../src/pure-reader-markup.js'
import { camel } from '../src/pure-utils.js'
import { parseSSIPLine, formatSpeakPayload, parseVoiceRow } from '../src/pure-speech.js'
import { matchesFilter, formatFile, renderGResource } from '../src/pure-gresource.js'
import { applyZoom, applyRotation, actionAvailability } from '../src/pure-image-viewer.js'

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), 'characterization')

test('characterization fixtures are well-formed JSONL with fn and args', () => {
    const files = readdirSync(fixturesDir).filter(name => name.endsWith('.inputs.jsonl'))
    assert.ok(files.length >= 7)
    for (const file of files) {
        const text = readFileSync(join(fixturesDir, file), 'utf8')
        for (const [i, line] of text.trim().split('\n').entries()) {
            if (!line.trim()) continue
            const entry = JSON.parse(line)
            assert.equal(typeof entry.fn, 'string', `${file}:${i + 1} fn`)
            assert.ok(Array.isArray(entry.args), `${file}:${i + 1} args`)
        }
    }
})

test('book-info: formatLanguageMap handles maps, fallbacks and Unicode values', () => {
    assert.equal(formatLanguageMap('plain title'), 'plain title')
    assert.equal(formatLanguageMap('中文标题'), '中文标题')
    assert.equal(formatLanguageMap({ ja: '日本語のタイトル', en: 'English title' }), '日本語のタイトル')
    assert.equal(formatLanguageMap({ '2': 'numeric key first', b: 'letter key' }), 'numeric key first')
    assert.equal(formatLanguageMap({ '': 'empty key' }), 'empty key')
    assert.equal(formatLanguageMap({}), undefined)
    assert.equal(formatLanguageMap(null), '')
    assert.equal(formatLanguageMap(undefined), '')
    assert.equal(formatLanguageMap(''), '')
})

test('themes: themeFromJSON normalizes fields and defaults labels', () => {
    const normalized = themeFromJSON('custom.json', {
        light: { fg: '#111111', bg: '#fefefe', link: '#123456' },
        dark: { fg: '#eeeeee', bg: '#101010', link: '#abcdef' },
    })
    assert.deepEqual(normalized, {
        name: 'custom.json',
        label: 'custom',
        light: { fg: '#111111', bg: '#fefefe', link: '#123456' },
        dark: { fg: '#eeeeee', bg: '#101010', link: '#abcdef' },
    })
    assert.deepEqual(Object.keys(normalized), ['name', 'label', 'light', 'dark'])
    assert.deepEqual(Object.keys(normalized.light), ['fg', 'bg', 'link'])

    const unicode = themeFromJSON('日本語.json', {
        label: '和テーマ 😀',
        light: { fg: '#2e3440', bg: '#eceff4', link: '#5e81ac' },
        dark: { fg: '#d8dee9', bg: '#2e3440', link: '#88c0d0' },
    })
    assert.equal(unicode.label, '和テーマ 😀')
    assert.equal(unicode.name, '日本語.json')

    const missing = themeFromJSON('empty.json', { light: {}, dark: {} })
    assert.equal(missing.label, 'empty')
    assert.ok('fg' in missing.light)
    assert.equal(missing.light.fg, undefined)
    assert.equal(missing.dark.link, undefined)

    assert.throws(() => themeFromJSON('bad.json', null), TypeError)
})

test('toc: tocParentIds follows last duplicate id and preserves ancestor order', () => {
    const toc = [
        {
            id: 1, label: 'Chapter 1 第一章', subitems: [
                { id: 2, label: '第一节', subitems: [{ id: 3, label: '😀 footnote' }] },
                { id: 2, label: 'duplicate id', subitems: [{ id: 4, label: 'dupe parent' }] },
            ],
        },
        { id: 5, label: '第二部', subitems: [{ id: 6, label: 'زاوية' }] },
    ]
    assert.deepEqual(tocParentIds(toc, 3), [1, 2, 3])
    assert.deepEqual(tocParentIds(toc, 4), [1, 2, 4])
    assert.deepEqual(tocParentIds(toc, 2), [1, 2])
    assert.deepEqual(tocParentIds(toc, 6), [5, 6])
    assert.deepEqual(tocParentIds(toc, 0), [])
    assert.deepEqual(tocParentIds(toc, 99), [])
    assert.deepEqual(tocParentIds(null, 1), [])
    assert.deepEqual(tocParentIds(undefined, 1), [])
    assert.deepEqual(tocParentIds([{ id: 1 }], undefined), [])
    assert.deepEqual(tocParentIds([{ id: 0, subitems: [{ id: -1 }] }], -1), [0, -1])
    assert.deepEqual(tocParentIds([{ id: 1 }], 1.5), [])
    assert.throws(() => tocParentIds([null], 1), TypeError)
})

test('search: formatExcerpt escapes Pango markup characters only', () => {
    assert.equal(formatExcerpt({ pre: '', match: '', post: '' }), '<b></b>')
    assert.equal(
        formatExcerpt({ pre: 'A & B < C > D " E \' F', match: '<script>', post: 'α &amp; β' }),
        'A &amp; B &lt; C &gt; D &quot; E &apos; F<b>&lt;script&gt;</b>α &amp;amp; β',
    )
    assert.equal(
        formatExcerpt({ pre: '日本語の前文', match: '検索結果', post: '後文 😀' }),
        '日本語の前文<b>検索結果</b>後文 😀',
    )
    assert.equal(
        formatExcerpt({ pre: 'line\nbreak\u2028sep', match: '\u00a0"quoted"', post: '\tend' }),
        'line\nbreak\u2028sep<b>\u00a0&quot;quoted&quot;</b>\tend',
    )
})

test('format: normalizeDateInput and getRegionEmoji match source behavior', () => {
    assert.deepEqual(normalizeDateInput('2024'), {
        date: '+002024', isBCE: false, yearOnly: true, yearMonthOnly: false,
    })
    assert.deepEqual(normalizeDateInput('2024-02'), {
        date: '+002024-02', isBCE: false, yearOnly: false, yearMonthOnly: true,
    })
    assert.deepEqual(normalizeDateInput('2024-02-29'), {
        date: '+002024-02-29', isBCE: false, yearOnly: false, yearMonthOnly: false,
    })
    assert.deepEqual(normalizeDateInput('-0044-03-15'), {
        date: '-000044-03-15', isBCE: true, yearOnly: false, yearMonthOnly: false,
    })
    assert.deepEqual(normalizeDateInput('--2024--05--'), {
        date: '-002024-05', isBCE: true, yearOnly: false, yearMonthOnly: true,
    })
    assert.deepEqual(normalizeDateInput('0000'), {
        date: '+000000', isBCE: false, yearOnly: true, yearMonthOnly: false,
    })
    assert.deepEqual(normalizeDateInput('abc-def'), {
        date: '+000abc-def', isBCE: false, yearOnly: false, yearMonthOnly: true,
    })
    assert.throws(() => normalizeDateInput('-'), TypeError)
    assert.throws(() => normalizeDateInput(''), TypeError)

    assert.equal(getRegionEmoji('US'), '🇺🇸')
    assert.equal(getRegionEmoji('cn'), '🇨🇳')
    assert.equal(getRegionEmoji('GB'), '🇬🇧')
    assert.equal(getRegionEmoji('e\u0301'), String.fromCodePoint(127397 + 69, 127397 + 0x301))
    assert.equal(getRegionEmoji('中文'), String.fromCodePoint(127397 + 0x4e2d, 127397 + 0x6587))
    assert.equal(getRegionEmoji('😀'), String.fromCodePoint(127397 + 0xd83d))
    assert.equal(getRegionEmoji('U'), '')
    assert.equal(getRegionEmoji(''), '')
})

test('reader/markup helpers match JS trim, newline and entity rules', () => {
    assert.equal(prepareHTML('  Hello   world  '), 'Hello world')
    assert.equal(
        prepareHTML('<p>中文\r\n段落</p>\r\n<p>第二段  文本</p>'),
        '<p>中文 段落</p> <p>第二段 文本</p>',
    )
    assert.equal(prepareHTML('\u00a0\u3000<p>全角　空白</p>\ufeff'), '<p>全角　空白</p>')
    assert.equal(
        prepareHTML('line1\nline2\t\tline3\rline4\r\nline5'),
        'line1 line2 line3\rline4 line5',
    )
    assert.equal(prepareHTML('😀  emoji   family 👨‍👩‍👧‍👦'), '😀 emoji family 👨‍👩‍👧‍👦')
    assert.equal(prepareHTML('\u2028\u2029\u2003\u2002x\u2003\u2002'), 'x')
    assert.equal(prepareHTML(''), '')
    assert.equal(prepareHTML('   \n\t  '), '')
    assert.equal(prepareHTML('a\r\nb\rc\nd'), 'a b\rc d')

    assert.equal(finalizePangoMarkup('  hello\n\n\n\nworld  '), 'hello\n\nworld')
    assert.equal(
        finalizePangoMarkup('&lt;b&gt; &amp; &gt; &quot; &#39; plain &'),
        '&amp;lt;b&amp;gt; &amp;amp; &amp;gt; &quot; &#39; plain &',
    )
    assert.equal(
        finalizePangoMarkup('中文\n\n\n😀 &amp; عربي'),
        '中文\n\n😀 &amp;amp; عربي',
    )
    assert.equal(finalizePangoMarkup('\r\n\n\n\r\n'), '')
    assert.equal(
        finalizePangoMarkup('&amp;lt; &notlt; &AMP; &amp;amp;'),
        '&amp;amp;lt; &notlt; &AMP; &amp;amp;amp;',
    )
    assert.equal(
        finalizePangoMarkup('</b><i>x</i>\n\n\n<b>y</b>'),
        '</b><i>x</i>\n\n<b>y</b>',
    )
})

test('utils: camel handles separators, expansions and Unicode case rules', () => {
    assert.equal(camel('foo-bar'), 'fooBar')
    assert.equal(camel('FOO-BAR:BAZ'), 'fooBarBaz')
    assert.equal(camel('match-case'), 'matchCase')
    assert.equal(camel('alreadyCamel'), 'alreadycamel')
    assert.equal(camel('-leading'), 'Leading')
    assert.equal(camel('trailing-'), 'trailing-')
    assert.equal(camel('a--b'), 'a-b')
    assert.equal(camel('a::b'), 'a:b')
    assert.equal(camel('-:'), ':')
    assert.equal(camel(''), '')
    assert.equal(camel('İSTANBUL-İ'), 'i\u0307stanbulI\u0307')
    assert.equal(camel('ΟΣ-ΣΟΣ'), 'οςΣος')
    assert.equal(camel('Straße-ẞ'), 'straßeSS')
    assert.equal(camel('中文-标题'), '中文标题')
    assert.equal(camel('a-😀-b'), 'a😀B')
    assert.equal(camel('a-ß-😀'), 'aSS😀')
    assert.equal(camel('\u00a0-X'), '\u00a0X')
    assert.equal(camel('-e\u0301'), 'E\u0301')
})

test('speech: SSIP line, payload and voice-row helpers preserve UTF-16 slicing', () => {
    assert.deepEqual(parseSSIPLine('702 200 OK\r\n'), { code: '702', end: true, text: '200 OK\r' })
    assert.deepEqual(parseSSIPLine('701-1 200 OK\r\n'), { code: '701', end: false, text: '1 200 OK\r' })
    assert.deepEqual(parseSSIPLine('700 1 0 中文 😀\r\n'),
        { code: '700', end: true, text: '1 0 中文 😀\r' })
    assert.deepEqual(parseSSIPLine('702 200 OK'), { code: '702', end: true, text: '200 O' })
    assert.deepEqual(parseSSIPLine(''), { code: '', end: false, text: '' })
    assert.deepEqual(parseSSIPLine('abc '), { code: 'abc', end: true, text: '' })

    assert.equal(formatSpeakPayload('Hello'), 'Hello\r\n.')
    assert.equal(formatSpeakPayload('a\r\n.b\r\n.c'), 'a\r\n..b\r\n.c\r\n.')
    assert.equal(formatSpeakPayload('中文\r\n.😀'), '中文\r\n..😀\r\n.')
    assert.equal(formatSpeakPayload(''), '\r\n.')

    assert.deepEqual(parseVoiceRow('voice\tja\tvariant'),
        { name: 'voice', lang: 'ja', variant: 'variant' })
    assert.deepEqual(parseVoiceRow('voice'), { name: 'voice', lang: undefined, variant: undefined })
    assert.deepEqual(parseVoiceRow('voice\tja\t'), { name: 'voice', lang: 'ja', variant: '' })
    assert.deepEqual(parseVoiceRow('\t日本語\t😀'), { name: '', lang: '日本語', variant: '😀' })
    assert.deepEqual(parseVoiceRow('voice\tja\tvariant\textra'),
        { name: 'voice', lang: 'ja', variant: 'variant' })
})

test('generate-gresource helpers match filter, compression and XML layout rules', () => {
    assert.equal(matchesFilter('app.js', ['generate-gresource.js', 'main.js'], ['.js']), true)
    assert.equal(matchesFilter('main.js', ['generate-gresource.js', 'main.js'], ['.js']), undefined)
    assert.equal(matchesFilter('中文.js', [], ['.js']), true)
    assert.equal(matchesFilter('x.mjs', [], ['.js']), undefined)
    assert.equal(matchesFilter('', [], ['']), true)
    assert.equal(formatFile('app.js', false), '<file>app.js</file>')
    assert.equal(formatFile('中文/日本語.js', true),
        '<file compressed="true">中文/日本語.js</file>')
    assert.equal(formatFile('a&b<c>.html', false), '<file>a&b<c>.html</file>')
    const xml = renderGResource(['<file>a.js</file>', '<file>中文.js</file>'])
    assert.ok(xml.startsWith('<?xml version="1.0" encoding="UTF-8"?>\n<gresources>\n'))
    assert.ok(xml.includes('\n    <file>a.js</file>\n    <file>中文.js</file>\n  </gresource>'))
    assert.ok(xml.endsWith('</gresources>\n'))
    assert.equal(renderGResource([]), `<?xml version="1.0" encoding="UTF-8"?>
<gresources>
  <gresource prefix="/com/github/johnfactotum/Foliate">

  </gresource>
</gresources>
`)
})

test('image-viewer helpers match zoom, rotation and action thresholds', () => {
    assert.equal(applyZoom(1, 0.25), 1.25)
    assert.equal(applyZoom(1, -0.25), 0.75)
    assert.equal(applyZoom(2.5, undefined), 1)
    assert.equal(applyZoom(2.5, null), 1)
    assert.equal(applyRotation(0, 90), 90)
    assert.equal(applyRotation(270, 90), 0)
    assert.equal(applyRotation(0, -90), -90)
    assert.equal(applyRotation(400, -45), 355)
    assert.ok(Number.isNaN(applyRotation(NaN, 10)))
    assert.deepEqual(actionAvailability(1),
        { zoomIn: true, zoomOut: true, zoomRestore: false })
    assert.deepEqual(actionAvailability(0.25),
        { zoomIn: true, zoomOut: false, zoomRestore: true })
    assert.deepEqual(actionAvailability(3),
        { zoomIn: false, zoomOut: true, zoomRestore: true })
    assert.deepEqual(actionAvailability(NaN),
        { zoomIn: false, zoomOut: false, zoomRestore: true })
})
