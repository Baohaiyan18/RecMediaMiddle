import assert from 'node:assert/strict'
import test from 'node:test'
import { spawn } from 'node:child_process'
import { mkdtemp, readFile, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from 'playwright-core'

test('Overview routes delayed replies, recovers after reload and rejects a stale session', { timeout: 90000 }, async t => {
  const profile = await mkdtemp(join(tmpdir(), 'middle-control-test-'))
  const exe = resolve(process.env.MIDDLE_CONTROL_EXE ?? 'src-tauri/target/debug/middle-control.exe')
  const child = spawn(exe, [], { windowsHide: true, env: {
    ...process.env, WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --remote-debugging-address=127.0.0.1',
  } })
  const closed = new Promise(resolve => { child.once('exit', resolve); child.once('error', resolve) })
  t.after(async () => {
    child.kill()
    await closed
    await rm(profile, { recursive: true, force: true, maxRetries: 15, retryDelay: 200 })
  })
  let port
  for (let attempt = 0; attempt < 120 && !port; attempt++) {
    assert.equal(child.exitCode, null, 'desktop exited during startup')
    try { port = (await readFile(join(profile, 'EBWebView', 'DevToolsActivePort'), 'utf8')).split(/\r?\n/)[0] }
    catch (e) { if (e.code !== 'ENOENT') throw e }
    if (!port) await delay(200)
  }
  assert.ok(port, 'WebView2 debug endpoint')
  const browser = await chromium.connectOverCDP('http://127.0.0.1:' + port)
  const context = browser.contexts()[0]
  const page = context.pages()[0] ?? await context.waitForEvent('page')
  page.setDefaultTimeout(10000)
  const a = page.getByRole('button', { name: /^CAM 1 / })
  const b = page.getByRole('button', { name: /^CAM 2 / })
  const wb = page.getByLabel('Cân bằng trắng (K)', { exact: true })
  assert.match(await a.innerText(), /Toàn cảnh/)
  assert.match(await b.innerText(), /Cận cảnh/)
  assert.equal(await page.getByText('Studio Sim', { exact: false }).count(), 2)
  assert.equal(await a.locator('.glyph').isVisible(), true)
  await b.focus()
  await page.keyboard.press('Enter')
  await page.getByRole('heading', { name: 'CAM 2 · Cận cảnh' }).waitFor()
  await page.getByRole('button', { name: 'Ngắt CAM 2' }).click()
  await b.getByText('Mất kết nối', { exact: true }).waitFor()
  await page.getByRole('button', { name: 'Nối lại CAM 2' }).click()
  await b.getByText('Đã kết nối', { exact: true }).waitFor()
  await a.click()
  await wb.fill('3200')
  await page.getByRole('button', { name: 'Gửi WB · CAM 1' }).click()
  await b.click()
  await page.getByText('WB 3200 K · Phiên 1', { exact: true }).waitFor()
  assert.match(await a.innerText(), /3200 K/)
  assert.match(await b.innerText(), /5600 K/)
  assert.equal(await b.getAttribute('aria-pressed'), 'true')
  await a.click()
  await page.getByLabel('Độ trễ phản hồi').selectOption('5000')
  await wb.fill('4300')
  await page.getByRole('button', { name: 'Gửi WB · CAM 1' }).click()
  await page.reload()
  await page.getByText(/Chờ phản hồi #/).waitFor()
  await page.getByRole('button', { name: 'Ngắt CAM 1' }).click()
  assert.equal(await page.getByRole('button', { name: 'Gửi WB · CAM 1' }).isDisabled(), true)
  await page.getByRole('button', { name: 'Nối lại CAM 1' }).click()
  await page.getByText('Bỏ qua phản hồi cũ', { exact: true }).waitFor()
  assert.match(await a.innerText(), /WB 3200 K · Phiên 3/)
  assert.match(await b.innerText(), /WB 5600 K · Phiên 3/)
  await page.getByRole('button', { name: 'Mở hình thử' }).click()
  const stats = page.locator('figcaption')
  await page.getByText(/^Frame \d+ ·/).waitFor()
  async function openMonitor() {
    const opened = context.waitForEvent('page')
    await page.getByRole('button', { name: 'Mở Monitor' }).click()
    return opened
  }
  const monitor = await openMonitor()
  await monitor.getByRole('button', { name: 'Mở hình thử' }).click()
  await monitor.getByText(/^Frame \d+ ·/).waitFor()
  console.log('Overview:', await stats.innerText(), 'Monitor:', await monitor.locator('figcaption').innerText())
  const frameNumber = async surface => Number((await surface.innerText()).match(/^Frame (\d+)/)[1])
  const display = await context.newCDPSession(monitor)
  for (const scale of [1, 1.5, 2]) {
    const previous = await frameNumber(monitor.locator('figcaption'))
    await display.send('Emulation.setDeviceMetricsOverride', {
      width: 500, height: 640, deviceScaleFactor: scale, mobile: false,
    })
    await monitor.waitForFunction(n => Number(document.querySelector('figcaption')?.textContent.match(/^Frame (\d+)/)?.[1]) > n, previous)
    const layout = await monitor.locator('canvas').evaluate(canvas => ({
      dpr: devicePixelRatio, width: canvas.clientWidth, viewport: innerWidth,
    }))
    assert.equal(layout.dpr, scale)
    assert.ok(layout.width > 0 && layout.width <= layout.viewport)
  }
  await display.send('Emulation.clearDeviceMetricsOverride')
  await display.detach()
  const before = await frameNumber(stats)
  const closedMonitor = monitor.waitForEvent('close')
  await monitor.getByRole('button', { name: 'Đóng Monitor' }).click()
  await closedMonitor
  await page.waitForFunction(n => Number(document.querySelector('figcaption')?.textContent.match(/^Frame (\d+)/)?.[1]) > n, before)
  const reopened = await openMonitor()
  await reopened.getByText('WB 3200 K · Phiên 3', { exact: true }).waitFor()
  await page.getByRole('button', { name: 'Đóng hình thử' }).click()
  assert.equal(await page.locator('canvas').count(), 0)
})
