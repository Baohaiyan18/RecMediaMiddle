import test from 'node:test'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { setTimeout as delay } from 'node:timers/promises'
import assert from 'node:assert/strict'
import { openDesktop } from './desktop-session.mjs'

async function measureWb(page){
  const samples=[]
  let timeouts=0
  for(let i=0;i<40;i++){
    const wb=i%2?5500:5400
    const reply=await page.evaluate(async wb=>{
      const invoke=window.__TAURI_INTERNALS__.invoke
      const before=await invoke('snapshot')
      await invoke('set_wb',{id:2,session:before.cameras[1].session,wb,delayMs:50})
      const deadline=performance.now()+1000
      while(performance.now()<deadline){
        await new Promise(resolve=>setTimeout(resolve,10))
        const s=await invoke('snapshot')
        const ack=s.log.find(e=>e.operation>before.revision && e.camera===2 && e.message==='Đã xác nhận')
        if(ack)return {operation:ack.operation,us:ack.elapsed_us,wb:s.cameras[1].wb}
      }
    },wb)
    if(!reply){timeouts++;break}
    assert.equal(reply.wb,wb)
    assert.ok(Number.isFinite(reply.us) && reply.us>0)
    samples.push(reply)
    await delay(100)
  }
  const sorted=samples.map(s=>s.us).sort((a,b)=>a-b)
  return {samples,timeouts,count:samples.length,p95Us:sorted[Math.ceil(sorted.length*.95)-1]}
}

for (const size of [4,9]) test('Studio rehearsal with '+size+' tiles and one Windows output',async t=>{
  const {page,context,child}=await openDesktop(t)
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  const label=name=>page.getByLabel(name,{exact:name==='Thiết bị'})
  const cam=id=>page.locator('.camera').nth(id-1).click()
  const tile=id=>page.locator('.tile[data-cam="'+id+'"]')
  const read=async step=>{
    const s=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('snapshot'))
    t.diagnostic(JSON.stringify({time:new Date(),step,revision:s.revision,pgm:s.lab.pgm,
      cams:s.cameras.slice(0,4).map(c=>[c.id,c.wb,c.iris,c.speed,c.zoom_speed,c.cue?.bank,c.recording,c.video])}))
    return s
  }
  await click('Multi View · '+size)
  await click('Bật Link')
  await label('Panel WB (K)').fill('5549')
  await label('Panel iris').fill('7')
  await click('Gửi từ panel')
  await page.getByText(/ATEM · 5500 K · iris 7/).waitFor()
  await label('Đích 2').click()
  await label('Chép Iris').click()
  await click('Xem trước')
  await page.getByRole('button',{name:/Áp dụng bản/}).click()
  await tile(2).getByText(/Iris 7/).waitFor()
  assert.equal((await read('copy')).cameras[1].wb,5500)
  await click('Gán controller vào CAM 1')
  await click('Input 50%')
  await cam(2)
  await label('Thiết bị').selectOption('1')
  await label('Operator').selectOption('1')
  await label('Trục điều khiển').selectOption('1')
  await click('Gán controller vào CAM 2')
  await click('Input 50%')
  await cam(3)
  await label('Loại cue').selectOption('zoom')
  await click('Lưu cue')
  await click('Start cue')
  await cam(4)
  await click('Gán VISCA vào CAM 4')
  await click('VISCA pan 50')
  await click('Gán Canon XC vào CAM 4')
  await click('Canon XC zoom 50')
  await label('Nguồn xuất').selectOption('1')
  const opening=context.waitForEvent('page',{timeout:10000})
  await click('Xuất toàn màn hình')
  const out=await opening
  out.setDefaultTimeout(10000)
  const frames=out.locator('.playout[data-cam="1"] output[data-frame]')
  await frames.waitFor({state:'attached'})
  await label('Arm IP-SIM-01').click()
  await label('Arm HyperDeck A').click()
  await click('Start nhóm từ UI')
  await label('Input ATEM').selectOption('2')
  await click('Program CAM 2')
  await tile(2).getByText(/PGM/).waitFor()
  const cut=await read('cut')
  const [a,b,c,d]=cut.cameras
  assert.deepEqual([a.owner,b.zoom_owner,c.cue.bank,d.owner,d.zoom_owner],[0,1,1,3,4])
  assert.ok(a.recording && cut.recorders.devices['HyperDeck A'].recording)
  await delay(2000)
  const counters=()=>page.locator('.tile output').evaluateAll(nodes=>nodes.map(n=>Number(n.dataset.frame)))
  const before=await counters()
  const startOutput=Number(await frames.getAttribute('data-frame'))
  const [{stdout},wb]=await Promise.all([
    promisify(execFile)('pwsh.exe',['-NoProfile','-File','tests/load-samples.ps1','-RootProcess',String(child.pid)]),
    measureWb(page)
  ])
  const load=JSON.parse(stdout)
  const received=(await counters()).map((count,i)=>count-before[i])
  const outputFrames=Number(await frames.getAttribute('data-frame'))-startOutput
  const stats=await page.locator('.tile output').allTextContents()
  t.diagnostic(JSON.stringify({size,load,wb,received,outputFrames,stats}))
  assert.equal(wb.timeouts,0)
  assert.equal(wb.count,40)
  assert.equal(load.gpuMemoryBytes.length,8)
  assert.ok(load.gpuMemoryBytes.every(m=>m.Dedicated>=0 && m.Shared>=0 && m.Dedicated+m.Shared>0))
  assert.equal(received.length,size)
  assert.ok(received.every(count=>count>0) && outputFrames>0)
  assert.ok(Number.isFinite(load.cpuPercent) && load.gpuPercent.length===8)
  const loaded=await read('loaded')
  assert.ok(loaded.cameras[0].recording && loaded.recorders.devices['HyperDeck A'].recording)
  assert.deepEqual([loaded.cameras[0].speed,loaded.cameras[1].zoom_speed],[50,50])
  await tile(1).getByText('Ngắt hình').click()
  await out.getByText('Mất hình').waitFor()
  assert.equal(await frames.count(),0)
  const lost=await read('loss')
  assert.ok(lost.cameras[0].recording && lost.cameras[0].online)
  const start=performance.now()
  await tile(1).getByText('Nối hình').click()
  await frames.waitFor({state:'attached'})
  t.diagnostic('Recovery ms '+Math.round(performance.now()-start))
  await click('Ngắt VISCA')
  await click('Ngắt Canon XC')
  await cam(3)
  await click('Stop cue CAM 3')
  await click('Stop nhóm từ UI')
  for(const device of ['0','1']){
    await label('Thiết bị').selectOption(device)
    await click('Nhả cần')
  }
  const end=await read('stop')
  assert.ok(end.cameras.every(c=>!c.recording && !c.cue && !c.speed && !c.zoom_speed))
  assert.ok(Object.values(end.recorders.devices).every(d=>!d.recording))
  const closed=out.waitForEvent('close')
  await out.keyboard.press('Escape')
  await closed
})
