import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { createSocket } from 'node:dgram'
import { once } from 'node:events'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import test from 'node:test'
import { setTimeout as delay } from 'node:timers/promises'
import { bridge, inputArgs } from '../media-bridge.mjs'
import { openDesktop } from './desktop-session.mjs'

test('Only explicit media sources, no credentials or listener options',()=>{
  for(const url of ['file:///test','rtsp://user:pass@localhost/live','srt://127.0.0.1:6001?mode=caller','udp://localhost:5000','rtp://127.0.0.1'])
    assert.throws(()=>inputArgs(url))
})

for(const direct of [true,false])
for(const [protocol,port,format] of [['udp',25800,'mpegts'],['rtp',25802,'rtp_mpegts'],['srt',25804,'mpegts'],['rtsp',25805,'rtsp']]){
  test((direct?'desktop ':'bridge ')+protocol+' · receive red, lose video, change iris and recover blue', {timeout:60000},async t=>{
    const {page,configDir}=await openDesktop(t,undefined,undefined,false)
    const source=protocol+'://127.0.0.1:'+port+(protocol==='rtsp'?'/live':'')
    if(protocol==='rtsp'){
      const config=join(configDir,'mediamtx.yml')
      await writeFile(config,[
        'logLevel: warn','rtspAddress: 127.0.0.1:'+port,'rtspTransports: [tcp]',
        'moq: no','rtmp: no','hls: no','webrtc: no','srt: no','paths:','  live:'
      ].join('\n'))
      const relay=spawn(process.env.MIDDLE_MEDIAMTX || 'mediamtx',[config],{windowsHide:true,stdio:'inherit'})
      t.after(()=>relay.kill())
      await once(relay,'spawn')
      await delay(500)
      assert.equal(relay.exitCode,null)
    }
    const click=name=>page.getByRole('button',{name,exact:true}).click()
    await click('Live View')
    await page.locator('.tile summary').click()
    if(direct){
      await page.getByLabel('URL video').fill(source)
      await click('Nhận '+protocol.toUpperCase())
      await page.getByLabel('Profile',{exact:true}).selectOption('180')
      await page.waitForFunction(()=>document.querySelector('.tile canvas').width===320)
    }else{
      const {server,route}=bridge(source)
      server.listen(0,'127.0.0.1')
      await once(server,'listening')
      t.after(()=>{server.close();server.closeAllConnections()})
      await page.getByLabel('URL video').fill('http://127.0.0.1:'+server.address().port+route)
      await page.getByLabel('MJPEG').click()
      await click('Nhận HTTP')
    }
    async function publish(color){
      const args=['-nostdin','-loglevel','error','-re','-f','lavfi','-i','color='+color+':size=320x180:rate=25',
        '-c:v','libx264','-preset','ultrafast','-tune','zerolatency','-g','10','-f',format]
      if(protocol==='rtsp')args.push('-rtsp_transport','tcp')
      const sender=spawn(process.env.MIDDLE_FFMPEG || 'ffmpeg',[...args,source],{windowsHide:true,stdio:'inherit'})
      t.after(()=>sender.kill())
      await once(sender,'spawn')
      await page.waitForFunction(red=>{
        const canvas=document.querySelector('.tile canvas')
        if(!canvas||canvas.hidden)return false
        const [r,g,b]=canvas.getContext('2d').getImageData(30,30,1,1).data
        return g<20 && (red ? r>230 && b<20 : b>230 && r<20)
      },color==='red',{timeout:18000})
      return sender
    }
    await delay(350)
    const first=await publish('red')
    const closed=once(first,'exit')
    first.kill()
    await closed
    await page.locator('.tile strong').filter({hasText:'Mất hình'}).waitFor()
    await page.getByLabel('Iris đọc lại').selectOption('9')
    await page.locator('.tile').getByText(/Iris 9/).waitFor()
    await delay(1700)
    await publish('blue')
    await click('Nguồn SIM')
  })
}

test('Missing FFmpeg reports recovery steps and SIM still works',async t=>{
  const previous=process.env.MIDDLE_FFMPEG
  process.env.MIDDLE_FFMPEG=join(process.cwd(),'missing-decoder.exe')
  t.after(()=>{
    if(previous===undefined) delete process.env.MIDDLE_FFMPEG
    else process.env.MIDDLE_FFMPEG=previous
  })
  const {page}=await openDesktop(t,undefined,undefined,false)
  await page.getByText('Live View',{exact:true}).click()
  await page.locator('.tile summary').click()
  await page.getByLabel('URL video').fill('udp://127.0.0.1:25806')
  await page.getByText('Nhận UDP',{exact:true}).click()
  await page.locator('.tile [role=alert]').filter({hasText:'MIDDLE_FFMPEG'}).waitFor()
  await page.getByText('Nguồn SIM',{exact:true}).click()
  await page.locator('.tile output[data-frame]').waitFor()
  assert.equal(await page.locator('.tile [role=alert]').count(),0)
})

test('Closing desktop releases the waiting UDP listener',async t=>{
  const {page,child}=await openDesktop(t,undefined,undefined,false)
  await page.getByText('Live View',{exact:true}).click()
  await page.locator('.tile summary').click()
  await page.getByLabel('URL video').fill('udp://127.0.0.1:25806')
  await page.getByText('Nhận UDP',{exact:true}).click()
  async function available(){
    const socket=createSocket('udp4')
    try{
      socket.bind(25806,'127.0.0.1')
      await once(socket,'listening')
      return true
    }catch(e){
      if(e.code!=='EADDRINUSE')throw e
      return false
    }finally{socket.close()}
  }
  await delay(700)
  assert.equal(await available(),false)
  const exit=once(child,'exit')
  child.kill()
  await exit
  await delay(300)
  assert.equal(await available(),true)
})

test('Direct UDP grids preserve CAM identity and isolate loss', {timeout:60000},async t=>{
  const {page}=await openDesktop(t)
  const levels=[12,36,60,84,108,132,156,180,204]
  const urls=levels.map((_,i)=>'udp://127.0.0.1:'+(25810+i))
  const senders=[]
  async function publish(i){
    const rgb=levels[i].toString(16).padStart(2,'0').repeat(3)
    const sender=spawn(process.env.MIDDLE_FFMPEG || 'ffmpeg',[
      '-nostdin','-loglevel','error','-re','-f','lavfi','-i','color=0x'+rgb+':size=320x180:rate=10',
      '-c:v','libx264','-threads','1','-preset','ultrafast','-tune','zerolatency','-g','5','-f','mpegts',urls[i]
    ],{windowsHide:true,stdio:'inherit'})
    t.after(()=>sender.kill())
    await once(sender,'spawn')
    senders[i]=sender
  }
  await page.locator('.camera').first().waitFor()
  await page.evaluate(async urls=>{
    for(const [i,url] of urls.entries()){
      await window.__TAURI_INTERNALS__.invoke('lab_action',{id:i+1,session:1,action:{type:'feed',url,mjpeg:false}})
    }
  },urls)
  const check=size=>page.waitForFunction(values=>values.every((level,i)=>{
    const canvas=document.querySelector('.tile[data-cam="'+(i+1)+'"] canvas')
    return canvas && !canvas.hidden && Math.abs(canvas.getContext('2d').getImageData(30,30,1,1).data[0]-level)<=5
  }),levels.slice(0,size),{timeout:16000})
  for(const size of [4,9]){
    await page.getByRole('button',{name:'Multi View · '+size,exact:true}).click()
    for(let i=senders.length;i<size;i++)await publish(i)
    await check(size)
  }
  senders[0].kill()
  await page.locator('.tile').first().getByText('Mất hình').waitFor()
  const before=await page.locator('.tile output').evaluateAll(nodes=>nodes.slice(1).map(e=>Number(e.dataset.frame)))
  await page.waitForFunction(prev=>prev.every((n,i)=>Number(document.querySelectorAll('.tile output')[i+1].dataset.frame)>n),before)
  levels[0]=240
  await publish(0)
  await check(9)
})
