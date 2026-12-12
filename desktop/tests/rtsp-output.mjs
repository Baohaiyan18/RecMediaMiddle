import test from 'node:test'
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { createServer } from 'node:http'
import { setTimeout as delay } from 'node:timers/promises'
import { openDesktop } from './desktop-session.mjs'

test('Pro off rejects RTSP publishing',async t=>{
  const {page}=await openDesktop(t,undefined,undefined,false)
  await page.locator('.camera').first().waitFor()
  await assert.rejects(page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('rtsp_output',{on:true})),/Pro đang tắt/)
})

test('RTSP follows Live View, holds a lock, blacks out on loss and isolates disconnections',{timeout:60000},async t=>{
  const {page}=await openDesktop(t)
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  async function startRelay(){
    const relay=spawn(process.env.MIDDLE_MEDIAMTX||'mediamtx',['mediamtx-local.yml'],{windowsHide:true,stdio:'inherit'})
    t.after(()=>relay.kill())
    await once(relay,'spawn')
    await delay(500)
    assert.equal(relay.exitCode,null)
    return relay
  }
  const relay=await startRelay()
  await click('Live View')
  const images=await page.evaluate(()=>['red','blue'].map(color=>{
    const c=document.createElement('canvas')
    c.width=640
    c.height=360
    const ctx=c.getContext('2d')
    ctx.fillStyle=color
    ctx.fillRect(0,0,640,360)
    return c.toDataURL('image/jpeg').split(',')[1]
  }))
  const server=createServer((req,res)=>{
    res.writeHead(200,{'Access-Control-Allow-Origin':'*','Content-Type':'image/jpeg'})
    res.end(Buffer.from(images[Number(req.url.slice(1))-1],'base64'))
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  t.after(()=>{server.closeAllConnections();server.close()})
  await page.evaluate(async port=>{
    for(const id of [1,2])await window.__TAURI_INTERNALS__.invoke('lab_action',{id,session:1,
      action:{type:'feed',url:'http://127.0.0.1:'+port+'/'+id,mjpeg:false}})
  },server.address().port)
  assert.equal(relay.exitCode,null)
  await click('Phát RTSP')
  await delay(1200)
  async function receive(color){
    const client=spawn(process.env.MIDDLE_FFMPEG||'ffmpeg',['-nostdin','-loglevel','error','-rtsp_transport','tcp',
      '-c:v','h264','-i','rtsp://127.0.0.1:8554/live','-frames:v','1','-c:v','ppm','-f','image2pipe','pipe:1'],
      {windowsHide:true,stdio:['ignore','pipe','inherit'],timeout:8000})
    t.after(()=>client.kill())
    const chunks=[]
    client.stdout.on('data',b=>chunks.push(b))
    const [code]=await once(client,'close')
    assert.equal(code,0,await page.locator('.video-route').innerText())
    const frame=Buffer.concat(chunks)
    const header='P6\n640 360\n255\n'
    assert.equal(frame.toString('ascii',0,header.length),header)
    assert.equal(frame.length,header.length+640*360*3)
    const center=header.length+(180*640+320)*3
    const pixel=[...frame.subarray(center,center+3)]
    t.diagnostic(JSON.stringify({color,pixel}))
    assert.equal(pixel.length,3)
    assert.ok(pixel.every((v,i)=>Math.abs(v-color[i])<20))
  }
  const red=[255,0,0],blue=[0,0,255]
  await receive(red)
  const frames=page.locator('.tile output')
  async function live(){
    const before=Number(await frames.getAttribute('data-frame'))
    await page.waitForFunction(n=>Number(document.querySelector('.tile output').dataset.frame)>n,before)
  }
  await live()
  await page.locator('.camera').nth(1).click()
  await live()
  await receive(blue)
  await page.getByLabel('Nguồn xuất').selectOption('1')
  await receive(red)
  await page.locator('.camera').first().click()
  await click('Ngắt hình')
  await receive([0,0,0])
  await click('Nối hình')
  await live()
  await receive(red)
  await click('Dừng RTSP')
  await live()
  await click('Phát RTSP')
  await delay(1200)
  await receive(red)
  const closed=once(relay,'exit')
  relay.kill()
  await closed
  const error=page.locator('#rtsp-error')
  await error.waitFor()
  assert.ok((await error.innerText()).includes('CAM 1 → rtsp://127.0.0.1:8554/live · RTSP bị nghẽn'))
  const details=page.getByRole('button',{name:'Chi tiết Video Output'})
  await details.press('Enter')
  const dialog=page.getByRole('dialog',{name:'Video Output'})
  assert.equal(await dialog.getByRole('alert').innerText(),await error.innerText())
  await page.keyboard.press('Escape')
  assert.ok(await details.evaluate(e=>e===document.activeElement))
  await live()
  await startRelay()
  const cdp=await page.context().newCDPSession(page)
  await cdp.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:2,mobile:false})
  await page.getByRole('button',{name:'Phát RTSP'}).press('Enter')
  const stop=page.getByRole('button',{name:'Dừng RTSP'})
  await stop.waitFor()
  assert.ok(await stop.evaluate(e=>e===document.activeElement && e.matches(':focus-visible')))
  assert.equal(await error.count(),0)
  await details.press('Enter')
  assert.ok((await dialog.innerText()).includes('Đang gửi từ trạm · rtsp://127.0.0.1:8554/live'))
  assert.equal(await dialog.getByRole('alert').count(),0)
  await page.keyboard.press('Escape')
  await delay(1200)
  await receive(red)
  await page.keyboard.press('Shift+Tab')
  assert.ok(await stop.evaluate(e=>{
    const box=e.getBoundingClientRect()
    return e===document.activeElement && box.top>=0 && box.bottom<=innerHeight
  }))
  await page.keyboard.press('Enter')
  await page.getByRole('button',{name:'Phát RTSP'}).waitFor()
  await details.press('Enter')
  assert.match(await dialog.innerText(),/RTSP · Đã dừng/)
})
