import test from 'node:test'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { setTimeout as delay } from 'node:timers/promises'
import { openDesktop } from './desktop-session.mjs'

async function observe(page) {
  await page.evaluate(() => {
    window.samples = []
    const Original = window.SharedWorker
    window.SharedWorker = class extends Original {
      constructor(...args) {
        super(...args)
        this.port.addEventListener('message', ({ data }) => {
          window.samples.push({ prepare: data.prepareMs,
            delivery: performance.timeOrigin + performance.now() - data.readyAt })
        })
      }
    }
    const draw = CanvasRenderingContext2D.prototype.drawImage
    CanvasRenderingContext2D.prototype.drawImage = function (...args) {
      const start = performance.now()
      const result = draw.apply(this, args)
      if (window.samples.length) window.samples.at(-1).draw = performance.now() - start
      return result
    }
  })
}

test('Windows frame fan-out benchmark', { timeout: 180000 }, async t => {
  const { context, page, child } = await openDesktop(t)
  const pages = []
  for (const consumers of [0, 1, 2]) {
    if (consumers) {
      let view = page
      if (consumers === 2) {
        const opened = context.waitForEvent('page')
        await page.getByRole('button', { name: 'Mở Monitor' }).click()
        view = await opened
      }
      const button = view.getByRole('button', { name: 'Mở hình thử' })
      await button.waitFor()
      await observe(view)
      await button.click()
      await view.getByText(/^Frame \d+ ·/).waitFor()
      pages.push(view)
    }
    await delay(2000)
    for (const view of pages) await view.evaluate(() => { window.samples = [] })
    const { stdout } = await promisify(execFile)('pwsh.exe', ['-NoProfile', '-File', 'tests/load-samples.ps1', '-RootProcess', String(child.pid)])
    const load = JSON.parse(stdout)
    assert.ok(Number.isFinite(load.cpuPercent) && load.gpuPercent.length === 8)
    const timing = []
    for (const view of pages) {
      const samples = await view.evaluate(() => window.samples)
      assert.ok(samples.length > 25)
      const summary = { frames: samples.length }
      for (const key of ['prepare', 'delivery', 'draw']) {
        const sorted = samples.map(row => row[key]).sort((a,b) => a-b)
        assert.ok(sorted.every(Number.isFinite))
        summary[key] = { mean: sorted.reduce((a,b) => a+b,0)/sorted.length, p95: sorted[Math.ceil(.95*sorted.length)-1] }
      }
      timing.push(summary)
    }
    console.log(JSON.stringify({ consumers, load, timing }))
  }
})
