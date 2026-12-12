// Each named worker serves one camera/profile; consumers acknowledge each bitmap after paint.
const [serial, profile] = self.name.split('/')
const width = profile === '180' ? 320 : 640
const canvas = new OffscreenCanvas(width, width * 9 / 16)
const ctx = canvas.getContext('2d')
ctx.scale(width / 640, width / 640)
const outputs = new Map()
let sequence = 0
let timer

function remove(port) {
  outputs.delete(port)
  port.close()
  if (!outputs.size) { clearInterval(timer); timer = undefined }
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
  timer ??= setInterval(frame, 1000 / 25)
}
