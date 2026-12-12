import test from 'node:test'
import assert from 'node:assert/strict'
import { openDesktop } from './desktop-session.mjs'

test('export RGBA from VideoFrame and copy the resulting pixel buffer', async t => {
  const { page } = await openDesktop(t)
  await page.getByRole('heading',{name:'Overview'}).waitFor()
  const measurement = await page.evaluate(async () => {
    const surface = new OffscreenCanvas(640,360)
    const ctx = surface.getContext('2d',{alpha:false})
    const bytes = surface.width * surface.height * 4
    const pixels = new Uint8Array(bytes)
    const duplicate = new Uint8Array(bytes)
    const samples = []
    for (let i=0;i<140;i++) {
      ctx.fillStyle = `rgb(${i}, 125, 32)`
      ctx.fillRect(0,0,surface.width,surface.height)
      const frame = new VideoFrame(surface,{timestamp:i*40000})
      try {
        const format = {format:'RGBA'}
        if(frame.allocationSize(format)!==bytes) throw Error('Unexpected RGBA size')
        const start = performance.now()
        await frame.copyTo(pixels,format)
        const exported = performance.now()
        // Batch memory-to-memory copies to resolve sub-millisecond durations.
        const repeats = 16
        for(let j=0;j<repeats;j++) duplicate.set(pixels)
        const copied = performance.now()
        if(Math.abs(duplicate[0]-i)>1 || duplicate[bytes-1]!==255) throw Error('RGBA readback mismatch')
        if(i>=20) samples.push({exportMs:exported-start,memcpyMs:(copied-exported)/repeats})
      } finally {frame.close()}
    }
    return {bytes, samples}
  })
  assert.equal(measurement.bytes,921600)
  assert.equal(measurement.samples.length,120)
  console.log(JSON.stringify(measurement))
})
