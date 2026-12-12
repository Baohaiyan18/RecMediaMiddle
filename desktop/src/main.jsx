import React, { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './style.css'
import MediaProbe from './MediaProbe'
import Lab from './Lab'
import Views, { Output, OutputControls } from './Views'

function Controls({ camera, command }) {
  const [wb, setWb] = useState(camera.wb)
  const [delay, setDelay] = useState(1200)
  const [error, setError] = useState('')
  async function send(name, args) {
    setError('')
    try { await command(name, { id: camera.id, session: camera.session, ...args }) }
    catch (e) { setError(String(e)) }
  }
  return <section className="controls">
    <div><small>ĐIỀU KHIỂN</small><h2>CAM {camera.id} · {camera.name}</h2></div>
    <label>Cân bằng trắng (K)<input type="number" min={camera.profile.wb_min} max={camera.profile.wb_max} step={camera.profile.wb_step} value={wb} onChange={e => setWb(e.target.value)} /></label>
    <label>Độ trễ phản hồi<select value={delay} onChange={e => setDelay(Number(e.target.value))}>
      <option value={0}>0 ms</option><option value={1200}>1.200 ms</option><option value={5000}>5.000 ms</option>
    </select></label>
    <button disabled={!camera.online || camera.pending != null} onClick={() => send('set_wb', { wb: Number(wb), delayMs: delay })}>Gửi WB · CAM {camera.id}</button>
    <button className="secondary" onClick={() => send('set_connection', { online: !camera.online })}>{camera.online ? 'Ngắt' : 'Nối lại'} CAM {camera.id}</button>
    {error && <p role="alert">{error}</p>}
  </section>
}

function Overview() {
  const window = getCurrentWindow()
  const [studio, setStudio] = useState(null)
  const [selected, select] = useState(1)
  const [error, setError] = useState('')
  useEffect(() => {
    let active = true
    let stop
    const accept = next => {
      if (active) setStudio(old => !old || next.revision > old.revision ? next : old)
    }
    async function subscribe() {
      stop = await listen('studio', event => accept(event.payload))
      if (!active) return stop()
      accept(await invoke('snapshot'))
    }
    subscribe().catch(e => { if (active) setError(String(e)) })
    return () => { active = false; stop?.() }
  }, [])
  const camera = studio?.cameras.find(c => c.id === selected)
  if(window.label==='output')return studio && <Output studio={studio}/>
  return <main>
    <header><strong>Middle Control</strong><span>Trạm mô phỏng{studio?.pro===false && ' · Pro tắt'}</span>
      {window.label === 'main'
        ? <button className="secondary" onClick={() => invoke('open_monitor').catch(e => setError(String(e)))}>Mở Monitor</button>
        : <button className="secondary" onClick={() => window.close().catch(e => setError(String(e)))}>Đóng Monitor</button>}
    </header>
    <h1>Overview</h1>
    {studio && <nav aria-label="Điều hướng trạm">
      <a href="#views">{studio.pro?'Live / Multi View':'Live'}</a>
      <a href="#cameras">Camera</a>
      <a href="#setup">Camera và ATEM</a>
      <a href="#controllers">{studio.pro?'Multi-Operator':'Controller'}</a>
      <a href="#presets">Presets</a>
      {studio.pro && <>
        <a href="#cues">Automations</a>
        <a href="#recording">Record Center</a>
        <a href="#link">ATEM Link</a>
        <a href="#copy">Replicate Settings</a>
        <a href="#visca">VISCA</a>
        <a href="#xc">Canon XC</a>
        {window.label==='main' && <a href="#video-output">Video Output</a>}
      </>}
    </nav>}
    {error && <p role="alert">{error}</p>}
    {!studio && !error && <p>Đang đọc trạng thái trạm…</p>}
    {studio && <><Views studio={studio} selected={selected} select={select}/><div className="workspace" id="cameras" tabIndex={-1}><div className="rack" role="group" aria-label="Danh sách camera">
      {studio.cameras.map(c => <button className="camera" key={c.id} aria-pressed={c.id === selected} onClick={() => select(c.id)}>
        <span className="camname">CAM {c.id} · {c.name}</span>
        <span><span className="glyph" aria-hidden="true">&#xE722;</span> {c.model}</span>
        <span>{c.online ? 'Đã kết nối' : 'Mất kết nối'}</span>
        <span className="readback">WB {c.wb} K · Phiên {c.session}</span>
        <span>{[studio.lab.pgm === c.id && 'PGM', studio.lab.pvw === c.id && 'PVW', !studio.lab.switcher && 'Tally cũ', studio.recorders.devices[c.serial]?.unknown ? 'REC chưa xác nhận' : c.recording && 'REC'].filter(Boolean).join(' · ')}</span>
        {c.pending != null && <span>Chờ phản hồi #{c.pending}</span>}
      </button>)}
    </div><Controls key={camera.id + '/' + camera.session} camera={camera} command={invoke}/></div>
    {studio.pro&&window.label==='main'&&<OutputControls selected={selected} studio={studio}/>}
    <section><h2>Nhật ký thao tác</h2>{studio.log.length === 0 ? <p>Chưa có lệnh nào được gửi.</p> :
      <ol>{studio.log.map((entry, i) => <li key={studio.revision + '-' + i}><b>#{entry.operation}</b><span>CAM {entry.camera} · Phiên {entry.session}</span><span>{entry.message}</span></li>)}</ol>}
    </section><MediaProbe/><Lab key={camera.id} camera={camera} studio={studio}/></>}
  </main>
}
createRoot(document.getElementById('root')).render(<Overview/>)
