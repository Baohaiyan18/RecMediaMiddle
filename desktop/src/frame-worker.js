// Each named worker serves one camera/profile; consumers acknowledge each bitmap after paint.
const [serial, profile, , feed] = self.name.split('/')
const width = profile === '180' ? 320 : 640
const canvas = new OffscreenCanvas(width, width * 9 / 16)
const ctx = canvas.getContext('2d')
ctx.scale(width / 640, width / 640)
const outputs = new Map()
let sequence = 0
let timer, receiver

function remove(port) {
  outputs.delete(port)
  port.close()
  if (!outputs.size) { clearInterval(timer); timer = undefined; receiver?.abort(); receiver=undefined }
}

function frame() {
  const number = ++sequence
  const now = performance.now()
  ctx.fillStyle = '#12201e'
  ctx.fillRect(0, 0, 640, 360)
  ctx.fillStyle = '#a8cf80'
  ctx.fillRect(number * 4 % 640, 0, 8, 360)
  ctx.font = '48px monospace'
  ctx.fillText(String(number).padStart(6, '0'), 32, 180)
  if (profile) {
    ctx.font = '28px monospace'
    ctx.fillStyle = '#ffffff'
    ctx.fillText(serial, 32, 235)
  }
  broadcast(number, now)
}

function broadcast(number, now) {
  for (const [port, client] of outputs) {
    if (now - client.lastSeen > 30000) { remove(port); continue }
    if (client.busy) { client.dropped++; continue }
    client.busy = true
    const start = performance.now()
    createImageBitmap(canvas).then(bitmap => {
      if (!outputs.has(port)) { bitmap.close(); return }
      const ready = performance.now()
      port.postMessage({ bitmap, number, timestamp: performance.timeOrigin + now, dropped: client.dropped, prepareMs: ready - start,
        readyAt: performance.timeOrigin + ready }, [bitmap])
    }).catch(() => { client.busy = false; client.dropped++ })
  }
}

self.onconnect = ({ ports: [port] }) => {
  const client = { busy: false, dropped: 0, lastSeen: performance.now() }
  outputs.set(port, client)
  port.onmessage = ({ data }) => {
    if (data === 'close') return remove(port)
    client.lastSeen = performance.now()
    client.busy = false
  }
  if (!feed) timer ??= setInterval(frame, 1000 / 25)
  else if (!receiver) {
    receiver=new AbortController()
    receive(receiver.signal,...JSON.parse(decodeURIComponent(feed)))
  }
}

// Scan JPEG markers across HTTP chunk boundaries. Limit each compressed frame to 8 MiB.
async function receive(signal,url,mjpeg) {
  const buffer=new Uint8Array(8*1024*1024)
  while (!signal.aborted) {
    const request=new AbortController()
    const abort=()=>request.abort()
    signal.addEventListener('abort',abort,{once:true})
    let watchdog=setTimeout(abort,3000)
    try {
      const response=await fetch(url,{signal:request.signal,cache:'no-store',credentials:'omit',redirect:'error'})
      if (!response.ok) throw Error(response.status)
      const reader=response.body.getReader()
      let previous=0, size=0
      frames: while (!signal.aborted) {
        const {done,value}=await reader.read()
        if (done) break
        for (const byte of value) {
          if (!size && previous===255 && byte===216) buffer[size++]=255
          if (size) {
            if (size===buffer.length) throw Error('JPEG too large')
            buffer[size++]=byte
            if (previous===255 && byte===217) {
              const image=await createImageBitmap(new Blob([buffer.subarray(0,size)],{type:'image/jpeg'}))
              if (signal.aborted) {image.close();return}
              const scale=Math.min(640/image.width,360/image.height)
              const w=image.width*scale,h=image.height*scale
              ctx.fillStyle='black'
              ctx.fillRect(0,0,640,360)
              ctx.drawImage(image,(640-w)/2,(360-h)/2,w,h)
              image.close()
              broadcast(++sequence,performance.now())
              if (!mjpeg) break frames
              size=0
              clearTimeout(watchdog)
              watchdog=setTimeout(abort,3000)
            }
          }
          previous=byte
        }
      }
    } catch {
      // The consumer reports loss by frame age. Retry without interrupting camera control.
    } finally {
      clearTimeout(watchdog)
      signal.removeEventListener('abort',abort)
      abort()
    }
    if (!signal.aborted) await new Promise(resolve=>setTimeout(resolve,mjpeg?500:250))
  }
}
