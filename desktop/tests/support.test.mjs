import assert from 'node:assert/strict'
import test from 'node:test'
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { openDesktop } from './desktop-session.mjs'

test('Hỗ trợ exports a diagnostic bundle with system info, logs and notes', async t => {
  const exportDir = await mkdtemp(join(tmpdir(), 'middle-control-export-'))
  t.after(() => rm(exportDir, { recursive: true, force: true }))
  process.env.MIDDLE_EXPORT_DIR = exportDir
  try {
    const { page } = await openDesktop(t, undefined, undefined, false)
    await page.getByRole('link', { name: 'Hỗ trợ' }).click()
    const section = page.locator('#support')
    await section.getByText(/^Phiên bản 0\.1\.0 · build \S+/).waitFor()
    await section.getByRole('button', { name: 'Xuất gói chẩn đoán' }).click()
    const saved = section.getByRole('status').filter({ hasText: 'Đã lưu' })
    await saved.waitFor()
    const path = await saved.locator('b').textContent()
    assert.match(path, /MiddleControl-chan-doan-\d{8}-\d{6}\.zip$/)
    assert.deepEqual(await readdir(exportDir), [path.split('\\').pop()])
    // Tên mục trong zip nằm ở header dạng văn bản thuần.
    const bytes = (await readFile(path)).toString('latin1')
    for (const entry of ['system.txt', 'logs/middle-control.log', 'ghi-chu.txt']) assert.ok(bytes.includes(entry), entry)
    await assert.rejects(page.evaluate(() => window.__TAURI_INTERNALS__.invoke('reveal_export', { path: 'C:\\Windows\\System32\\cmd.exe' })), /Không tìm thấy gói chẩn đoán/)
    assert.equal(await section.getByRole('alert').count(), 0)
  } finally {
    delete process.env.MIDDLE_EXPORT_DIR
  }
})
