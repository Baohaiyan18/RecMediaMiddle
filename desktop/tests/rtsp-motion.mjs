import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { createServer } from 'node:http'
import test from 'node:test'
import { setTimeout as delay } from 'node:timers/promises'
import { openDesktop } from './desktop-session.mjs'

test('P07 · moving 4:3 sources through a continuous RTSP receiver', {timeout:30000}, async t=>{
  const {page}=await openDesktop(t)
  const address='127.0.0.1:28554'
  const relay=spawn(process.env.MIDDLE_MEDIAMTX||'mediamtx',['mediamtx-local.yml'],{windowsHide:true,stdio:'inherit',env:{...process.env,MTX_RTSPADDRESS:address}})
  t.after(()=>relay.kill())
  await once(relay,'spawn')
  await page.getByText('Live View',{exact:true}).click()
  // The high bit identifies the camera. Never reuse a frame number in a run.
  const images=await page.evaluate(()=>{
    const c=document.createElement('canvas')
    c.width=480
    c.height=360
    const ctx=c.getContext('2d')
    return Array.from({length:1024},(_,id)=>{
      ctx.fillStyle='#808080'
      ctx.fillRect(0,0,480,360)
      for(let bit=0;bit<10;bit++){
        ctx.fillStyle=id & (1<<bit)?'white':'black'
        ctx.fillRect(bit*48,0,48,64)
      }
      ctx.fillStyle='white'
      ctx.fillRect((id%512)*12%480,160,12,80)
      return c.toDataURL('image/jpeg').split(',')[1]
    })
  })
  const frames=images.map(s=>Buffer.from(s,'base64'))
  const sent=[], peers=[new Set(),new Set()]
  const server=createServer((req,res)=>{
    const clients=peers[Number(req.url.slice(1))-1]
    res.writeHead(200,{'Access-Control-Allow-Origin':'*','Content-Type':'multipart/x-mixed-replace; boundary=frame'})
    clients.add(res)
    res.on('close',()=>clients.delete(res))
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  t.after(()=>{server.closeAllConnections();server.close()})
  let seq=0, timer
  const start=performance.now()
  function send(){
    if(seq>=512)return
    sent.push(performance.now())
    peers.forEach((clients,i)=>{
      const frame=frames[seq+512*i]
      for(const res of clients){
        res.write('--frame\r\nContent-Type: image/jpeg\r\nContent-Length: '+frame.length+'\r\n\r\n')
        res.write(frame)
        res.write('\r\n')
      }
    })
    seq++
    timer=setTimeout(send,Math.max(1,start+seq*40-performance.now()))
  }
  send()
  t.after(()=>clearTimeout(timer))
  await page.evaluate(async port=>{
    for(const id of [1,2])await window.__TAURI_INTERNALS__.invoke('lab_action',{id,session:1,
      action:{type:'feed',url:'http://127.0.0.1:'+port+'/'+id,mjpeg:true}})
  },server.address().port)
  assert.equal(relay.exitCode,null)
  await page.getByLabel('Relay MediaMTX').fill(address)
  await page.getByText('Phát RTSP',{exact:true}).click()
  await delay(1200)
  const client=spawn(process.env.MIDDLE_FFMPEG||'ffmpeg',['-nostdin','-loglevel','error','-rtsp_transport','tcp',
    '-probesize','32768','-analyzeduration','100000','-threads','1','-i','rtsp://'+address+'/live',
    '-fps_mode','passthrough','-pix_fmt','gray','-f','rawvideo','pipe:1'],
    {windowsHide:true,stdio:['ignore','pipe','inherit'],timeout:16000})
  t.after(()=>client.kill())
  const size=640*360
  let pending=Buffer.alloc(0), phase=0, switched=0, samples=[]
  const modes=['follow-1','follow-2','lock-1']
  for await(const chunk of client.stdout){
    pending=Buffer.concat([pending,chunk])
    while(pending.length>=size){
      const now=performance.now()
      const frame=pending.subarray(0,size)
      pending=pending.subarray(size)
      if(frame[100*640+320]<20){
        assert.equal(samples.length,0,'black frame in steady state')
        continue
      }
      let id=0
      for(let bit=0;bit<10;bit++){
        const y=frame[32*640+104+bit*48]
        assert.ok(y<20 || y>235)
        if(y>128)id|=1<<bit
      }
      const n=id%512, camera=1+(id>>9)
      if(camera!==[1,2,1][phase]){
        assert.equal(samples.length,0,'wrong camera after switch')
        continue
      }
      assert.ok(sent[n]>=0 && now>=sent[n])
      if(phase && sent[n]<switched)continue
      const row=100*640
      for(const x of [70,570])assert.ok(frame[row+x]<15,'black pillarbox')
      for(const x of [90,550])assert.ok(Math.abs(frame[row+x]-128)<15,'gray picture')
      assert.ok(frame[200*640+80+n*12%480+6]>230,'moving bar matches counter')
      assert.ok(!samples.length || n>=samples.at(-1).n)
      samples.push({n,sentMs:Math.round(sent[n]-start),ms:Math.round(now-sent[n])})
      if(samples.length<35)continue
      const steady=samples.slice(5)
      const times=steady.map(s=>s.ms).sort((a,b)=>a-b)
      const unique=new Set(steady.map(s=>s.n)).size
      t.diagnostic(JSON.stringify({mode:modes[phase],camera,p50:times[14],p95:times[28],repeated:30-unique,
        skipped:steady.at(-1).n-steady[0].n+1-unique,samples}))
      assert.ok(unique>1,'frozen picture')
      if(++phase===3)break
      samples=[]
      switched=performance.now()
      if(phase===1)await page.locator('.camera').nth(1).click()
      else await page.getByLabel('Nguồn xuất').selectOption('1')
    }
    if(phase===3)break
  }
  assert.equal(phase,3)
  client.kill()
  await page.getByText('Dừng RTSP',{exact:true}).click()
})
