import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { mkdtemp, readFile, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from 'playwright-core'

export async function openDesktop(t, configDir, executable = process.env.MIDDLE_CONTROL_EXE, pro = true) {
  const profile = await mkdtemp(join(tmpdir(), 'middle-control-test-'))
  const exe = resolve(executable ?? 'src-tauri/target/debug/middle-control.exe')
  const child = spawn(exe, [], { windowsHide: true, env: {
    ...process.env, MIDDLE_CONTROL_PRO: pro ? "1" : "0", WEBVIEW2_USER_DATA_FOLDER: profile, MIDDLE_CONTROL_SIM_DIR: configDir ?? profile,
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
    catch (e) { if (e.code !== 'ENOENT' && e.code !== 'EBUSY') throw e }
    if (!port) await delay(200)
  }
  assert.ok(port, 'WebView2 debug endpoint')
  const browser = await chromium.connectOverCDP('http://127.0.0.1:' + port)
  const context = browser.contexts()[0]
  const page = context.pages()[0] ?? await context.waitForEvent('page')
  page.setDefaultTimeout(10000)
  return { child, browser, context, page, configDir: configDir ?? profile }
}
