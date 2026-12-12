import test from 'node:test'
import assert from 'node:assert/strict'
import { once } from 'node:events'
import { copyFile, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { openDesktop } from './desktop-session.mjs'

test('Back up simulation-v1, change a preset on the new build and restore the previous build', async t=>{
  const previous=process.env.MIDDLE_CONTROL_PREVIOUS_EXE
  assert.ok(previous && process.env.MIDDLE_CONTROL_EXE, 'Set both executable paths')
  assert.notEqual(previous,process.env.MIDDLE_CONTROL_EXE)
  const stop=async ({child})=>{
    const exit=once(child,'exit')
    child.kill()
    await exit
  }
  const save=async (page,iris)=>{
    await page.getByLabel('Iris đọc lại').selectOption(String(iris))
    await page.getByRole('button',{name:'Lưu slot 1',exact:true}).click()
    await page.waitForFunction(async value=>{
      const state=await window.__TAURI_INTERNALS__.invoke('snapshot')
      return state.lab.settings.slots['1/1']?.iris===value
    },iris)
  }
  const recall=async (page,iris)=>{
    await page.getByRole('button',{name:'Live View',exact:true}).click()
    await page.locator('.tile').getByRole('button',{name:/^(◎ Preset|Gọi preset 1 trên CAM 1)$/}).click()
    await page.locator('.tile').getByText(new RegExp('Iris '+iris+' ·')).waitFor()
  }
  const original=await openDesktop(t,undefined,previous)
  const dir=original.configDir
  const file=join(dir,'simulation-v1.json')
  const backup=file+'.bak'
  await save(original.page,7)
  await stop(original)
  await copyFile(file,backup)
  const upgraded=await openDesktop(t,dir)
  await recall(upgraded.page,7)
  await save(upgraded.page,9)
  await stop(upgraded)
  assert.equal(JSON.parse(await readFile(file,'utf8')).slots['1/1'].iris,9)
  await copyFile(backup,file)
  assert.deepEqual(await readFile(file),await readFile(backup))
  const restored=await openDesktop(t,dir,previous)
  await recall(restored.page,7)
})
