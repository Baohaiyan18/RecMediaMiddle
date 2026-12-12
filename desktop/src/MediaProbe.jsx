import React, { useEffect, useRef, useState } from 'react'

export default function MediaProbe() {
  const surface = useRef(null)
  const [enabled, setEnabled] = useState(false)
  const [stats, setStats] = useState('')
  useEffect(() => {
    if (!enabled) return
    const worker = new SharedWorker(new URL('./frame-worker.js', import.meta.url), { type: 'module', name: 'probe' })
    const ctx = surface.current.getContext('2d')
    const start = performance.now()
    let first, last = start, count = 0
    worker.onerror = () => setStats('Lỗi nguồn frame')
    worker.port.onmessage = ({ data: { bitmap, number, dropped } }) => {
      ctx.drawImage(bitmap, 0, 0)
      bitmap.close()
      const now = performance.now()
      first ??= Math.round(now - start)
      count++
      if (now - last >= 1000) {
        setStats(`Frame ${number} · ${Math.round(count * 1000 / (now - last))} FPS · Rơi ${dropped} · Frame đầu ${first} ms`)
        last = now
        count = 0
      }
      worker.port.postMessage('ready')
    }
    const close = () => { worker.port.postMessage('close'); worker.port.close() }
    window.addEventListener('pagehide', close, { once: true })
    return () => { window.removeEventListener('pagehide', close); close() }
  }, [enabled])
  return <section><h2>Nguồn hình thử</h2>
    <button className="secondary" aria-expanded={enabled} onClick={() => { setStats(''); setEnabled(!enabled) }}>{enabled ? 'Đóng hình thử' : 'Mở hình thử'}</button>
    {enabled && <figure><canvas ref={surface} width="640" height="360" aria-label="Nguồn mô phỏng 640 × 360 với bộ đếm frame"/><figcaption>{stats || 'Đang chờ frame đầu…'}</figcaption></figure>}
  </section>
}
