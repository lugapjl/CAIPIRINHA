import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'

const source = readFileSync(new URL('../src/greetings.ts', import.meta.url), 'utf8')
const script = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText
const context = { exports: {} }
runInNewContext(script, context)
const { greetingFor } = context.exports
const languages = ['en', 'ar', 'zh-CN', 'zh-TW', 'es', 'pt-BR', 'fr', 'de', 'ru', 'it', 'pl', 'tr', 'ja', 'ko', 'vi']

test('every supported language has five distinct messages for each time period', () => {
  for (const lang of languages) {
    for (const hour of [0, 5, 12, 18]) {
      const options = Array.from({ length: 5 }, (_, choice) => greetingFor(lang, hour, choice))
      assert.ok(options.every(item => item.title && item.message), `${lang} ${hour}`)
      assert.equal(new Set(options.map(item => item.message)).size, 5, `${lang} ${hour}`)
      if (lang !== 'en') assert.notEqual(options[0].message, greetingFor('en', hour, 0).message, `${lang} ${hour}`)
    }
  }
})

test('time boundaries and unknown language fallback remain predictable', () => {
  for (const [hour, title] of [[0, 'Boa madrugada'], [4, 'Boa madrugada'], [5, 'Bom dia'], [11, 'Bom dia'], [12, 'Boa tarde'], [17, 'Boa tarde'], [18, 'Boa noite'], [23, 'Boa noite']]) {
    assert.equal(greetingFor('pt-BR', hour, 0).title, title)
  }
  assert.equal(greetingFor('unknown', 12, 2).message, greetingFor('en', 12, 2).message)
})
