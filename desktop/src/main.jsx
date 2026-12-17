import IpControls from './IpControls'
import React, { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke, installGlobalHandlers } from './log.mjs'
import Guard from './Guard'
import Support from './Support'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './style.css'
import MediaProbe from './MediaProbe'
import GamepadInput from './GamepadInput'
import Cameras, { deviceAt, protocolLabel } from './Cameras'
import Lab from './Lab'
import Views, { Output, OutputControls } from './Views'

function Glyph({ code }) {
  return <span className="glyph" aria-hidden="true">{String.fromCodePoint(code)}</span>
}

function ThemeIcon({ light }) {
  return <span className="glyph" aria-hidden="true">{light
    ? <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>
    : <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>}
  </span>
}

function useTheme() {
  const [theme, setTheme] = useState(() => localStorage.getItem('theme') === 'light' ? 'light' : 'dark')
  useEffect(() => {
    document.documentElement.dataset.theme = theme
    localStorage.setItem('theme', theme)
  }, [theme])
  useEffect(() => {
    const sync = e => { if (e.key === 'theme' && (e.newValue === 'light' || e.newValue === 'dark')) setTheme(e.newValue) }
    window.addEventListener('storage', sync)
    return () => window.removeEventListener('storage', sync)
  }, [])
  return [theme, () => setTheme(t => t === 'light' ? 'dark' : 'light')]
}

function Sidebar({ studio, monitor, isMain, theme, toggleTheme }) {
  const [collapsed, toggle] = useState(() => matchMedia('(max-width: 840px)').matches)
  useEffect(() => {
    const narrow = matchMedia('(max-width: 840px)')
    const resize = () => toggle(narrow.matches)
    narrow.addEventListener('change', resize)
    return () => narrow.removeEventListener('change', resize)
  }, [])
  const [active, setActive] = useState(location.hash || '#cameras')
  useEffect(() => {
    const update = () => setActive(location.hash || '#cameras')
    addEventListener('hashchange', update)
    return () => removeEventListener('hashchange', update)
  }, [])
  function jump(id, title, icon) {
    return <button title={title} aria-label={title} aria-current={active==='#'+id?'location':undefined}
      onClick={()=>{ location.hash=id; document.getElementById(id).scrollIntoView() }}>
      <Glyph code={icon}/><span>{title}</span>
    </button>
  }
  function link(id, title, icon) {
    return <a href={'#'+id} title={title} aria-label={title} aria-current={active==='#'+id?'location':undefined}>
      <Glyph code={icon}/><span>{title}</span>
    </a>
  }
  const isLight = theme === 'light'
  const themeLabel = isLight ? 'Chế độ tối' : 'Chế độ sáng'
  return <aside className={collapsed?'compact':''}>
    <div className="sidebar-top">
      <a className="brand-link" href="#cameras" aria-label="RecMedia Middle Control">
        <img className="brand-logo" src={isLight ? '/recmedia-logo-light.png' : '/recmedia-logo-dark.png'} alt="RecMedia" />
        <img className="brand-mark" src="/recmedia-mark.png" alt="RecMedia" />
      </a>
      <button className="menu-toggle" aria-label="Menu" aria-expanded={!collapsed} onClick={()=>toggle(!collapsed)}><Glyph code={0xe700}/></button>
    </div>
    <nav aria-label="Điều hướng trạm" onClick={()=>{ if (matchMedia('(max-width: 840px)').matches) toggle(true) }}>
      <strong>Control</strong>
      {jump('overview','Overview',0xe9d5)}
      {link('cameras','Camera',0xe722)}
      {link('controllers','Motion',0xe7c2)}
      {link('presets','Presets',0xe7b3)}
      <strong>Controllers</strong>
      <Cameras studio={studio}/>
      {jump('mapping','Joystick mapping',0xe7fc)}
      {studio.pro && <>{link('visca','VISCA',0xe839)}{link('xc','Canon XC',0xe839)}</>}
      <strong>Monitoring</strong>
      {link('views',studio.pro?'Live / Multi View':'Live',0xe714)}
      {link('setup','Camera và ATEM',0xe710)}
      <strong>Setup</strong>
      {studio.pro && <>
        {link('cues','Automations',0xe768)}
        {link('recording','Record Center',0xe7c8)}
        {link('link','ATEM Link',0xe71b)}
        {link('copy','Replicate Settings',0xe8c8)}
        {isMain && link('video-output','Video Output',0xe7f4)}
      </>}
      {isMain && link('support','Hỗ trợ',0xe897)}
      {monitor}
    </nav>
    <div className="sidebar-footer">
      <button aria-label={themeLabel} title={themeLabel} aria-pressed={isLight} onClick={toggleTheme}>
        <ThemeIcon light={isLight}/><span>{themeLabel}</span>
      </button>
      <small>Trạm mô phỏng{!studio.pro && ' · Pro tắt'}</small>
    </div>
  </aside>
}

function Controls({ camera, studio, select, command, cameraIds }) {
  const [wb, setWb] = useState(camera.wb)
  const [delay, setDelay] = useState(1200)
  const [error, setError] = useState('')
  useEffect(() => { setWb(camera.wb); setError('') }, [camera.id, camera.session, camera.wb])
  async function send(name, args) {
    setError('')
    try { await command(name, { id: camera.id, session: camera.session, ...args }) }
    catch (e) { setError(String(e)) }
  }
  const device = deviceAt(studio,camera.id)
  if (device) return <section className="controls" id="cameras" tabIndex={-1}>
    <h1>Camera Control</h1>
    {cameraIds}
    <div className="card"><h2>CAM {camera.id} · {device.name}</h2>
      <p>{device.ip} · {protocolLabel(device)}</p>
      <Views studio={studio} selected={camera.id} select={select}/>
    </div>
    <IpControls studio={studio} camera={camera} scope="camera"/>
  </section>
  const recorder = studio.recorders.devices[camera.serial]
  const locked = !camera.online || camera.pending != null
  const { wb_min, wb_max, wb_step } = camera.profile
  function record(on) {
    send('lab_action', { action: { type:'record', on } })
  }
  return <section className="controls" id="cameras" tabIndex={-1}>
    <h1>Camera Control</h1>
    {cameraIds}
    <div className="summary">
      <div className="card active">
        <div><small>Active camera</small><h2>CAM {camera.id} · {camera.name}</h2></div>
        <Views studio={studio} selected={camera.id} select={select}/>
      </div>
      <div className="card transport">
        <div><small>Recording</small>{studio.pro && <a href="#recording" aria-label="Recording settings"><Glyph code={0xe713}/></a>}</div>
        <div className="scope"><span>Current</span>{studio.pro && <a href="#recording" title="Record Center">All</a>}</div>
        <div>
          <button disabled={!camera.online || recorder?.unknown || camera.recording} onClick={()=>record(true)}><i/> Record</button>
          <button aria-label="Stop recording" disabled={!camera.online || recorder?.unknown || !camera.recording} onClick={()=>record(false)}>■</button>
        </div>
      </div>
    </div>
    <div className="card status"><Glyph code={camera.online?0xe946:0xe7ba}/>{camera.online?'Đã kết nối':'Mất kết nối'} · {camera.serial} · Trạm mô phỏng
      {recorder?.unknown?' · REC chưa xác nhận':camera.recording?' · REC':''}
      {camera.pending!=null && ' · Đang gửi WB'}
    </div>
    {error && <p role="alert">{error}</p>}
    <div className="values">
      <div className="card"><small>Shutter</small>1/{camera.shutter}</div>
      <div className="card balance">
        <div><small>Iris</small>f/{camera.iris}</div>
        {[-1,1].map(d=><button key={d} aria-label={d<0?'Giảm iris':'Tăng iris'}
          disabled={locked || camera.iris_auto || (d<0?camera.iris<=camera.profile.iris_min:camera.iris>=camera.profile.iris_max)}
          onClick={()=>send('lab_action',{ action:{ type:'iris', value:camera.iris+d } })}>{d<0?'−':'+'}</button>)}
      </div>
      <div className="card balance">
        <label><small>White balance</small><input aria-label="Cân bằng trắng (K)" type="number" min={wb_min} max={wb_max} step={wb_step} value={wb} onChange={e => setWb(e.target.value)} /></label>
        {[-1,1].map(d=><button key={d} aria-label={d<0?'Giảm WB':'Tăng WB'} disabled={locked || (d<0?wb<=wb_min:wb>=wb_max)}
          onClick={()=>setWb(Math.min(wb_max,Math.max(wb_min,Number(wb)+d*wb_step)))}>{d<0?'−':'+'}</button>)}
      </div>
      <div className="card"><small>WB · CAM {camera.id}</small>{camera.wb} K</div>
    </div>
    <div className="card actions">
    <label>Độ trễ phản hồi<select value={delay} onChange={e => setDelay(Number(e.target.value))}>
      <option value={0}>0 ms</option><option value={1200}>1.200 ms</option><option value={5000}>5.000 ms</option>
    </select></label>
    <button className="primary" disabled={!camera.online || camera.pending != null} onClick={() => send('set_wb', { wb: Number(wb), delayMs: delay })}>Gửi WB · CAM {camera.id}</button>
    <button className="secondary" onClick={() => send('set_connection', { online: !camera.online })}>{camera.online ? 'Ngắt' : 'Nối lại'} CAM {camera.id}</button>
    </div>
  </section>
}

function Overview() {
  const window = getCurrentWindow()
  const [theme, toggleTheme] = useTheme()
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
  if(window.label==='output')return studio && <Guard name="Output"><Output studio={studio}/></Guard>
  const cameraIds = studio && (
    <div className="card ids"><small>Camera ID</small><div>
      {studio.cameras.map(c=><button key={c.id} title={c.name} aria-pressed={camera.id===c.id} onClick={()=>select(c.id)}>{c.id}</button>)}
      {Array.from({length:15-studio.cameras.length},(_,i)=><button key={i} disabled>{studio.cameras.length+i+1}</button>)}
    </div></div>
  )
  return <div className="station">
    {studio && <Sidebar isMain={window.label==='main'} studio={studio} theme={theme} toggleTheme={toggleTheme} monitor={window.label==='main'
      ? <button aria-label="Mở Monitor" title="Mở Monitor" onClick={() => invoke('open_monitor').catch(e => setError(String(e)))}><Glyph code={0xe7f4}/><span>Mở Monitor</span></button>
      : <button aria-label="Đóng Monitor" title="Đóng Monitor" onClick={() => window.close().catch(e => setError(String(e)))}><Glyph code={0xe8bb}/><span>Đóng Monitor</span></button>}/>}
    <main>
    {error && <p role="alert">{error}</p>}
    {!studio && !error && <p>Đang đọc trạng thái trạm…</p>}
    {studio && <><Guard name="Controls"><Controls cameraIds={cameraIds} camera={camera} studio={studio} select={select} command={invoke}/></Guard>
    <section id="overview" tabIndex={-1}><h1>Overview</h1><p>Every paired device at a glance</p><div className="rack" role="group" aria-label="Danh sách camera">
      {studio.cameras.map(c => <button className="camera" key={c.id} aria-pressed={c.id === selected} onClick={() => { select(c.id); location.hash="cameras"; document.getElementById("cameras").scrollIntoView() }}>
        <span className="camname">CAM {c.id} · {deviceAt(studio,c.id)?.name ?? c.name}</span>
        <span><span className="glyph" aria-hidden="true">&#xE722;</span> {deviceAt(studio,c.id)?.ip ?? c.model}</span>
        <span>{deviceAt(studio,c.id) ? protocolLabel(deviceAt(studio,c.id)) : c.online ? 'Đã kết nối' : 'Mất kết nối'}</span>
        <span className="readback">{!deviceAt(studio,c.id) && `WB ${c.wb} K · `}Phiên {c.session}</span>
        {(() => {
          const tags = [studio.lab.pgm === c.id && 'PGM', studio.lab.pvw === c.id && 'PVW', !studio.lab.switcher && 'Tally cũ', studio.recorders.devices[c.serial]?.unknown ? 'REC chưa xác nhận' : c.recording && 'REC'].filter(Boolean).join(' · ')
          return tags ? <span>{tags}</span> : null
        })()}
        {c.pending != null && <span>Chờ phản hồi #{c.pending}</span>}
      </button>)}
    </div></section>
    {studio.pro&&window.label==='main'&&<Guard name="Output Controls"><OutputControls selected={selected} studio={studio}/></Guard>}
    <section><h2>Nhật ký thao tác</h2>{studio.log.length === 0 ? <p>Chưa có lệnh nào được gửi.</p> :
      <ol>{studio.log.map((entry, i) => <li key={studio.revision + '-' + i}><b>#{entry.operation}</b><span>CAM {entry.camera} · Phiên {entry.session}</span><span>{entry.message}</span></li>)}</ol>}
    </section><Guard name="Media Probe"><MediaProbe/></Guard>{window.label==='main'&&<Guard name="Gamepad"><GamepadInput studio={studio} camera={camera}/></Guard>}<Guard name="Lab" key={camera.id}><Lab cameraIds={cameraIds} camera={camera} studio={studio}/></Guard>{window.label==='main'&&<Guard name="Hỗ trợ"><Support/></Guard>}</>}
  </main></div>
}
installGlobalHandlers(getCurrentWindow().label)
createRoot(document.getElementById('root')).render(<Guard name="Middle Control"><Overview/></Guard>)
