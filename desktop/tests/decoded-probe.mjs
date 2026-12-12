import test from 'node:test'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { setTimeout as delay } from 'node:timers/promises'
import { openDesktop } from './desktop-session.mjs'

test('decode a counted VP8 clip with 1, 4 and 9 independent decoders', { timeout: 180000 }, async t => {
  const { page, child } = await openDesktop(t)
  await page.getByRole('heading', { name: 'Overview' }).waitFor()
  await page.evaluate(async () => {
    const source = new OffscreenCanvas(640,360)
    const ctx = source.getContext('2d')
    const chunks = []
    let failure
    const encoder = new VideoEncoder({output:chunk => chunks.push(chunk), error:e => {failure=e.message}})
    encoder.configure({codec:'vp8',width:640,height:360,framerate:25,bitrate:1500000})
    for (let i=0;i<25;i++) {
      ctx.fillStyle='#12201e'; ctx.fillRect(0,0,640,360)
      ctx.fillStyle='#afdc8e'; ctx.fillRect(i*24,120,18,120)
      ctx.font='48px monospace'; ctx.fillText(String(i),20,80)
      const frame = new VideoFrame(source,{timestamp:i*40000})
      encoder.encode(frame,{keyFrame:i===0})
      frame.close()
    }
    await encoder.flush(); encoder.close()
    if (failure || chunks.length!==25) throw Error(failure || 'incomplete VP8 clip')
    const grid=document.createElement('section')
    Object.assign(grid.style,{display:'grid',gridTemplateColumns:'repeat(3,1fr)',height:'96vh',alignContent:'start'})
    document.body.replaceChildren(grid)
    window.startGrid = n => {
      const tracks=[]
      const started=performance.now()
      for(let i=0;i<n;i++) {
        const canvas=document.createElement('canvas')
        canvas.width=640; canvas.height=360
        Object.assign(canvas.style,{width:'100%',maxHeight:'32vh',objectFit:'contain'})
        // The intrinsic bitmap stays 640 × 360 even in the small grid.
        grid.append(canvas)
        const ctx=canvas.getContext('2d')
        const state={frames:0,firstMs:null,backpressure:0,errors:[],next:0}
        const decoder=new VideoDecoder({output:frame=>{
          try {ctx.drawImage(frame,0,0); state.frames++; state.firstMs??=performance.now()-started}
          finally {frame.close()}
        },error:e=>state.errors.push(e.message)})
        decoder.configure({codec:'vp8',codedWidth:640,codedHeight:360})
        tracks.push({decoder,state})
      }
      grid.className='probe-grid'
      const timer=setInterval(()=>{
        for(const {decoder,state} of tracks) {
          if(decoder.state!=='configured') continue
          if(decoder.decodeQueueSize>=2) {state.backpressure++;continue}
          const chunk=chunks[state.next%chunks.length]
          const data=new Uint8Array(chunk.byteLength)
          chunk.copyTo(data)
          decoder.decode(new EncodedVideoChunk({type:chunk.type,timestamp:state.next++*40000,data}))
        }
      },40)
      window.gridStats=()=>tracks.map(({state})=>({...state}))
      window.stopGrid=()=>{clearInterval(timer); for(const {decoder} of tracks) if(decoder.state!=='closed') decoder.close();grid.replaceChildren()}
    }
  })
  for (const sources of [1,4,9]) {
    await page.evaluate(n=>window.startGrid(n),sources)
    await delay(2000)
    const before=await page.evaluate(()=>({t:performance.now(),rows:window.gridStats()}))
    const {stdout}=await promisify(execFile)('pwsh.exe',['-NoProfile','-File','tests/load-samples.ps1','-RootProcess',String(child.pid)])
    const after=await page.evaluate(()=>({t:performance.now(),rows:window.gridStats()}))
    const rows=after.rows.map((r,i)=>({fps:(r.frames-before.rows[i].frames)*1000/(after.t-before.t), firstMs:r.firstMs,
      backpressure:r.backpressure-before.rows[i].backpressure,errors:r.errors}))
    assert.ok(rows.every(r=>r.fps>0 && r.firstMs!=null && !r.errors.length))
    console.log(JSON.stringify({sources,load:JSON.parse(stdout),rows}))
    await page.evaluate(()=>window.stopGrid())
  }
})
