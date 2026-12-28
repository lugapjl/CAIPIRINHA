import assert from 'node:assert/strict'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launcherScript, statements } from './launcher-source.mjs'

test('home facts offer direct navigation and escape their displayed values', () => {
  const fn = statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === 'updateHomeFacts')
  assert.ok(fn)
  const script = launcherScript('const lastFacts = new Map();\n' + fn.getText().replace(/^export /, ''))
  const host = { innerHTML: '' }, hint = { textContent: '' }
  const ctx = {
    el: id => id === 'home-facts' ? host : hint,
    replaceContent: (element, html) => { element.innerHTML = html },
    graphicsParts: () => ['Series X', 'DLSS <Quality>', '3840×2160'],
    currentFit: () => ({ budget_gb: 12, verdict: 'tight' }),
    fitRange: () => '8–9 GB', settingValue: () => 'off', shadersReady: () => true,
    process: null, values: {}, listSeparator: () => ', ', t: (text, value) => text.replace('{0}', value ?? ''),
    esc: value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;'),
  }
  runInNewContext(script, ctx)
  ctx.updateHomeFacts()
  assert.match(host.innerHTML, /data-jump-settings="graphics"/)
  assert.match(host.innerHTML, /data-jump-settings="display"/)
  assert.match(host.innerHTML, /data-tab="System"/)
  assert.match(host.innerHTML, /id="home-fact-0"/)
  assert.match(host.innerHTML, /id="home-fact-1"/)
  assert.match(host.innerHTML, /title="Open Settings"/)
  assert.match(host.innerHTML, /title="Open System"/)
  assert.match(host.innerHTML, /DLSS &lt;Quality&gt;/)
  assert.doesNotMatch(host.innerHTML, /DLSS <Quality>/)
})

test('home exposes keyboard-accessible shortcuts to graphics, benchmark and system', () => {
  const fn = statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === 'home')
  assert.ok(fn)
  const context = { scene: () => '', icons: { settings: '', benchmark: '', setup: '' }, tx: value => value }
  runInNewContext(launcherScript(fn.getText()), context)
  const html = context.home()
  assert.match(html, /<nav class="home-shortcuts"/)
  assert.match(html, /<button type="button" data-jump-settings="graphics"/)
  assert.match(html, /<button type="button" data-tab="Benchmark"/)
  assert.match(html, /<button type="button" data-tab="System"/)
})

test('refreshing changing home facts restores keyboard focus to the same shortcut', () => {
  const names = ['updateHomeFacts', 'replaceContent']
  const functions = statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  assert.equal(functions.length, names.length)
  const script = launcherScript('const lastFacts = new Map();\n' + functions.map(fn => fn.getText().replace(/^export /, '')).join('\n'))
  const nodes = new Map()
  const document = { activeElement: null }
  class HTMLElement {
    constructor(id) { this.id = id; this.dataset = {} }
    focus(options) { assert.equal(options.preventScroll, true); document.activeElement = this }
  }
  const host = {
    contains: node => nodes.get(node.id) === node,
    set innerHTML(value) {
      nodes.clear()
      for (const [, id] of value.matchAll(/id="(home-fact-\d+)"/g)) nodes.set(id, new HTMLElement(id))
      document.activeElement = null
    },
  }
  const hint = { textContent: '' }
  let resolution = '1920×1080'
  const ctx = {
    HTMLElement, document, el: id => id === 'home-facts' ? host : id === 'home-hint' ? hint : nodes.get(id),
    closeDropdown() {}, syncDropdowns() {}, dropdownTarget: node => node,
    graphicsParts: () => ['Series X', 'DLSS', resolution], currentFit: () => ({ budget_gb: 0 }),
    settingValue: () => 'off', shadersReady: () => true, process: null, values: {},
    listSeparator: () => ', ', t: (text, value) => text.replace('{0}', value ?? ''), esc: String,
  }
  runInNewContext(script, ctx)
  ctx.updateHomeFacts()
  nodes.get('home-fact-1').focus({ preventScroll: true })
  resolution = '3840×2160'
  ctx.updateHomeFacts()
  assert.equal(document.activeElement, nodes.get('home-fact-1'))
})
