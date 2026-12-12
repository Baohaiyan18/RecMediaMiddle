import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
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

for(const [protocol,port,format] of [['udp',25800,'mpegts'],['rtp',25802,'rtp_mpegts'],['srt',25804,'mpegts'],['rtsp',25805,'rtsp']]){
  test(protocol+' · receive red, lose video, change iris and recover blue', {timeout:60000},async t=>{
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
    const {server,route}=bridge(source)
    server.listen(0,'127.0.0.1')
    await once(server,'listening')
    t.after(()=>{server.close();server.closeAllConnections()})
    const click=name=>page.getByRole('button',{name,exact:true}).click()
    await click('Live View')
    await page.locator('.tile summary').click()
    await page.getByLabel('URL video').fill('http://127.0.0.1:'+server.address().port+route)
    await page.getByLabel('MJPEG').click()
    await click('Nhận HTTP')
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
