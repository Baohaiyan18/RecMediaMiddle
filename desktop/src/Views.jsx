import { getCurrentWindow } from '@tauri-apps/api/window'
import React, { useEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import RouteDetails from './RouteDetails'

// Inspect the original pixels before applying any display-only adjustments.
function overlay(ctx, width, height, { focus, zebra, lut, scope }) {
  if (!focus && !zebra && !lut && !scope) return
  const image = ctx.getImageData(0, 0, width, height)
  const pixels = image.data
  const bins = new Uint32Array(32)
  const luma = i => (54 * pixels[i] + 183 * pixels[i+1] + 19 * pixels[i+2]) >> 8
  for (let i = 0; i < pixels.length; i += 4) {
    const y = luma(i)
    bins[y >> 3]++
    const x = (i / 4) % width
    const row = Math.floor(i / 4 / width)
    if (focus && ((x+1 < width && Math.abs(y-luma(i+4)) > 65) ||
      (row+1 < height && Math.abs(y-luma(i+4*width)) > 65))) {
      pixels[i] = 255; pixels[i+1] = 60; pixels[i+2] = 50
    } else if (zebra && y >= 230 && (x+row)%6 < 3) {
      pixels.fill(0, i, i+3)
    } else if (lut) {
      pixels.fill(contrast[y], i, i+3)
    }
  }
  ctx.putImageData(image, 0, 0)
  if (scope) {
    ctx.fillStyle = '#000c'
    ctx.fillRect(width-108, height-56, 108, 56)
    ctx.fillStyle = '#c0ed96'
    const max = Math.log1p(Math.max(...bins))
    bins.forEach((n,i) => ctx.fillRect(width-102+i*3, height-4, 2, -48*Math.log1p(n)/max))
  }
}

const contrast = Uint8ClampedArray.from({ length: 256 }, (_, y) => (y-128)*1.25+128)

function transport(url) {
  return url?.match(/^(rtsp|srt|rtp|udp):/i)?.[1].toUpperCase()
}

function Feed({ camera, profile, effects, refresh, playout, rtsp, frameCommand="rtsp_frame" }) {
  const canvas = useRef(null)
  const options = useRef(effects)
  options.current = effects
  const [stats, report] = useState(null)
  const [failed, fail] = useState(false)
  const { serial, video, id, session } = camera
  const [error,setError]=useState('')
  const source=transport(camera.feed?.[0]) && camera.feed[0]
  const feed=camera.feed?encodeURIComponent(JSON.stringify(camera.feed)):''
  const ready=!!stats && !stats.stale && video && !failed
  const status=!video || failed ? 'Mất hình' : ready ? 'Đang hiển thị' : 'Đang nhận hình'
  const onPaint=useRef(null)
  useEffect(()=>{
    if(!rtsp)return
    const black=document.createElement('canvas')
    black.width=640
    black.height=360
    black.getContext('2d').fillRect(0,0,640,360)
    let active=true, busy=false, fresh=true, retry
    function publish(){
      clearTimeout(retry)
      retry=undefined
      if(busy)return
      fresh=false
      busy=true
      const frame=ready?canvas.current:black
      frame.toBlob(async blob=>{
        try {
          const bytes=await blob.arrayBuffer()
          if(active)await invoke(frameCommand,bytes)
        } catch(e) {
          if(active)rtsp(String(e))
        } finally { busy=false }
      },'image/jpeg',0.9)
    }
    // Give a late frame half a period before repeating the previous picture.
    onPaint.current=()=>{
      fresh=true
      if(retry!==undefined)publish()
    }
    const timer=setInterval(()=>{
      if(!ready || fresh)publish()
      else retry=setTimeout(publish,20)
    },40)
    return ()=>{active=false;onPaint.current=null;clearInterval(timer);clearTimeout(retry)}
  },[rtsp,ready,frameCommand])
  useEffect(()=>{
    if(!playout) return
    const channel=new BroadcastChannel('video-output')
    let active=true
    async function publish(){
      const screen=await invoke('output_display').catch(String)
      if(active) channel.postMessage({id:camera.id,status,screen})
    }
    publish()
    const timer=setInterval(publish,1000)
    return ()=>{active=false;clearInterval(timer);channel.close()}
  },[playout,camera.id,status])
  useEffect(() => {
    fail(false)
    setError('')
    if (!video) {
      report(previous=>previous && {...previous,stale:true})
      return
    }
    report(null)
    // WebView2 can retain an unresponsive named worker after a reload.
    // Share its replacement with other windows, retrying only once per subscription.
    const key = 'feed/'+serial+'/'+profile
    const epoch = localStorage.getItem(key) || '0'
    let retried = false
    let worker
    function connect(version) {
      worker = new SharedWorker(new URL('./frame-worker.js', import.meta.url),
      { type: 'module', name: serial + '/' + profile + '/' + version + '/' + feed })
      worker.onerror = () => fail(true)
      worker.port.onmessage = paint
    }
    const ctx = canvas.current.getContext('2d', { willReadFrequently: true })
    let start = performance.now(), count = 0, last = start, fps = 0
    function disconnect() {
      worker.port.onmessage = null
      worker.port.postMessage('close')
      worker.port.close()
    }
    let stopped=false, timer, skipped=0
    async function poll(after) {
      try {
        const bytes=await invoke('video_frame',{id,session,source,after})
        if(stopped)return
        if(bytes.byteLength) {
          const number=new DataView(bytes).getUint32(0,true)
          const bitmap=await createImageBitmap(new Blob([new Uint8Array(bytes,4)],{type:'image/jpeg'}),
            {resizeWidth:ctx.canvas.width,resizeHeight:ctx.canvas.height})
          if(stopped){bitmap.close();return}
          if(after)skipped+=Math.max(0,number-after-1)
          paint({data:{bitmap,number,timestamp:Date.now(),dropped:skipped}})
          after=number
        }
        timer=setTimeout(()=>poll(after),20)
      } catch(e) {
        if(!stopped){setError(String(e));fail(true)}
      }
    }
    if(source)poll(0)
    else connect(epoch)
    const watchdog = setInterval(() => {
      if (performance.now()-last <= 2000) return
      fail(true)
      if (feed || retried) return
      retried = true
      disconnect()
      let next = localStorage.getItem(key) || '0'
      if (epoch === next) {
        next = String(Date.now())
        localStorage.setItem(key, next)
      }
      connect(next)
    }, 500)
    function paint({ data: { bitmap, number, timestamp, dropped } }) {
      fail(false)
      try {
        ctx.drawImage(bitmap, 0, 0)
        overlay(ctx, bitmap.width, bitmap.height, options.current)
        onPaint.current?.()
        last = performance.now()
        count++
        if (last-start >= 1000) {
          fps = Math.round(count*1000/(last-start))
          count = 0
          start = last
        }
        report({ number, timestamp, dropped, fps })
      } finally {
        bitmap.close()
        worker?.port.postMessage('ready')
      }
    }
    function close() {
      stopped=true
      clearTimeout(timer)
      clearInterval(watchdog)
      if(worker)disconnect()
    }
    window.addEventListener('pagehide', close, { once:true })
    return () => { window.removeEventListener('pagehide', close); close() }
  }, [serial, video, profile, refresh, feed, id, session, source])
  if(rtsp)return <>
    <canvas ref={canvas} width={640} height={360} hidden/>
    <span role="status">CAM {id} · {status}{!ready && ' · Xuất nền đen'}</span>
    {error && <span role="alert">{error}</span>}
  </>
  return <>
    <div className="picture">
      {video && <canvas ref={canvas} role="img" aria-label={'Hình CAM '+id} width={profile*16/9} height={profile} hidden={failed}/>}
      {(!video || failed) && <strong role="alert">CAM {id} · Mất hình</strong>}
    </div>
    {error && <p role="alert">{error}</p>}
    <output aria-live="off" data-frame={ready ? stats.number : undefined}>{stats
      ? `${ready ? '' : 'Frame cuối · '}#${stats.number} · ${new Date(stats.timestamp).toISOString().slice(11,23)} UTC · ${ready ? stats.fps : 0} FPS · Rơi ${stats.dropped}`
      : video && !failed ? 'Đang nhận hình…' : 'Chưa có frame'}</output>
  </>
}

function Tile({ studio, camera, active, select, assign, mode, label, setLabel }) {
  const { id, name, online, recording, session } = camera
  const unknown = studio.recorders.devices[camera.serial]?.unknown
  const { pgm, pvw, switcher } = studio.lab
  const registry=studio.lab.settings.registry
  const bound=registry.devices[registry.bindings[id]]
  const [profile, setProfile] = useState(() => Number(localStorage.getItem('profile/'+camera.serial))===180 ? 180 : 360)
  const [url,setUrl]=useState(camera.feed?.[0]??'')
  const [mjpeg,setMjpeg]=useState(camera.feed?.[1]??false)
  useEffect(()=>{setUrl(camera.feed?.[0]??'');setMjpeg(camera.feed?.[1]??false)},[camera.feed?.[0],camera.feed?.[1]])
  const [effects, setEffects] = useState({})
  const [slot, setSlot] = useState(1)
  const [refresh, restart] = useState(0)
  const title = mode==='serial' ? bound?(bound.hardware_id||bound.ip):camera.serial : label || bound?.name || name
  const [error, setError] = useState('')
  async function send(action) {
    setError('')
    try { await invoke('lab_action', { id, session, action }) }
    catch (e) { setError(String(e)) }
  }
  return <article aria-label={'CAM '+id+' · '+title} data-cam={id} className={'tile ' + (!switcher ? '' : pgm===id ? 'pgm' : pvw===id ? 'pvw' : '')}>
    <button className="source secondary" aria-pressed={active} onClick={() => select(id)}>
      CAM {id} · {title} {active && '◇ ACTIVE'}
    </button>
    {bound?<div>{bound.ip} · {profile}p · Điều khiển riêng trong Camera</div>:<div>{pgm===id && 'PGM '}{pvw===id && 'PVW '}{!switcher && 'Tally cũ '}
      {unknown ? 'REC chưa xác nhận ' : recording && '● REC '}
      {online ? 'Điều khiển OK' : 'Mất điều khiển'} · Iris {camera.iris} · {profile}p</div>}
    <Feed key={JSON.stringify(camera.feed)} camera={camera} profile={profile} effects={effects} refresh={refresh}/>
    <footer>
      {!bound&&<><select aria-label={'Slot CAM '+id} value={slot} onChange={e => setSlot(+e.target.value)}>
        {Array.from({length:8},(_,i) => <option key={i} value={i+1}>#{i+1}</option>)}
      </select>
      <button aria-label={'Gọi preset '+slot+' trên CAM '+id} disabled={!online || camera.pending!=null}
        onClick={() => send({type:'recall',slot,shading:true,position:true})}>◎ Preset</button></>}
      <button className="secondary" disabled={!!bound&&!camera.feed} onClick={() => send({type:'video',on:!camera.video})}>
        {camera.video ? 'Ngắt hình' : 'Nối hình'}</button>
    </footer>
    {error && <p role="alert">{error}</p>}
    <details><summary>Nguồn và OSD</summary><div>
      <small>{bound?bound.name+' · '+bound.ip:camera.model+' · '+camera.serial} · {camera.feed?transport(camera.feed[0]) || (camera.feed[1]?'MJPEG':'JPEG'):bound?'Chưa chọn nguồn':'SIM'}</small>
      <input aria-label="URL video" type="url" placeholder={bound?`rtsp://${bound.ip}/…`:"HTTP(S), RTSP, SRT, RTP, UDP"} value={url} onChange={e=>setUrl(e.target.value)}/>
      <label><input type="checkbox" disabled={!!transport(url)} checked={mjpeg} onChange={()=>setMjpeg(!mjpeg)}/>MJPEG</label>
      <button disabled={!url} onClick={()=>send({type:'feed',url,mjpeg})}>Nhận {transport(url)||'HTTP'}</button>
      <button onClick={()=>send({type:'feed',url:'',mjpeg:false})}>{bound?'Bỏ nguồn IP':'Nguồn SIM'}</button>
      {assign && <select aria-label="Nguồn" value={id} onChange={e => assign(+e.target.value)}>
        {studio.cameras.map(c => <option key={c.id} value={c.id}>CAM {c.id}</option>)}
      </select>}
      <input aria-label="Nhãn" placeholder={name} value={label} onChange={e => setLabel(e.target.value)}/>
      <select aria-label="Profile" value={profile} onChange={e => { localStorage.setItem('profile/'+camera.serial,e.target.value); setProfile(+e.target.value) }}>
        <option value="360">640 × 360</option><option value="180">320 × 180</option>
      </select>
      <button onClick={() => restart(refresh+1)}>Làm mới</button>
      {Object.entries({focus:'Viền nét',zebra:'Zebra',lut:'LUT đơn sắc',scope:'Scope'}).map(([key,text]) =>
        <button key={key} className="secondary" aria-pressed={!!effects[key]}
          onClick={() => setEffects({...effects,[key]:!effects[key]})}>{text}</button>)}
      {unknown
        ? <button disabled={!online} onClick={() => send({type:'query',serial:camera.serial})}>Đọc lại REC</button>
        : <button disabled={!online} onClick={() => send({type:'record',on:!recording})}>{recording?'Dừng REC':'Bật REC'}</button>}
    </div></details>
  </article>
}

export default function Views({ studio, selected, select }) {
  const [count, layout] = useState(0)
  const [mode, setMode] = useState('name')
  const [labels, setLabels] = useState({})
  const [order, reorder] = useState(() => studio.cameras.map(c => c.id))
  const ids = count===1 ? [selected] : order.slice(0,count)
  function assign(index, id) {
    const next = [...order]
    next[next.indexOf(id)] = next[index]
    next[index] = id
    reorder(next)
  }
  return <section className="views" id="views" tabIndex={-1}>
    <div className="viewbar">{['Live View','Multi View · 4','Multi View · 9'].slice(0,studio.pro ? 3 : 1).map((title,i) => {
      const size = (i+1)**2
      return <button className="secondary" key={size} aria-pressed={count===size}
        onClick={() => layout(count===size ? 0 : size)}>{title}</button>
    })}
      {count>1 && <label>Kiểu nhãn <select value={mode} onChange={e=>setMode(e.target.value)}>
        <option value="name">CAM + tên</option><option value="serial">CAM + serial</option>
      </select></label>}
    </div>
    <div className={'grid count'+count}>{ids.map((id,i) => {
      const camera=studio.cameras[id-1]
      return <Tile key={camera.serial} studio={studio} camera={camera} active={selected===id}
        mode={count>1 ? mode : 'name'} label={labels[camera.serial]??''}
        setLabel={value=>setLabels({...labels,[camera.serial]:value})}
        select={select} assign={count>1 ? target => assign(i,target) : select}/>
    })}</div>
  </section>
}

function Sdi({camera}){
  const [device,setDevice]=useState('')
  const [mode,setMode]=useState('1080p25')
  const [info,show]=useState('')
  const [sending,setSending]=useState(false)
  const [busy,setBusy]=useState(false)
  const fail=React.useCallback(e=>{
    setSending(false)
    show('CAM '+camera.id+' → '+device+' · '+e)
  },[camera.id,device])
  async function run(probe){
    setBusy(true)
    show('')
    try{
      if(probe)show(await invoke('sdi_probe',{device}))
      else {
        await invoke('sdi_output',{on:!sending,device,mode})
        setSending(!sending)
      }
    }catch(e){fail(String(e))}
    finally{setBusy(false)}
  }
  return <fieldset><legend>SDI · UltraStudio · UYVY 4:2:2</legend>
    <label>Tên đầu ra DeckLink<input disabled={busy||sending} value={device} onChange={e=>{setDevice(e.target.value);show('')}}/></label>
    <button disabled={busy||sending} onClick={()=>run(true)}>{device?'Đọc mode SDI':'Liệt kê đầu ra SDI'}</button>
    <label>Mode SDI<select disabled={busy||sending} value={mode} onChange={e=>setMode(e.target.value)}>
      <option>1080p25</option><option>1080p50</option><option>720p50</option>
    </select></label>
    <button disabled={busy||!device.trim()} onClick={()=>run(false)}>{sending?'Dừng SDI':'Phát SDI'}</button>
    <p role="status">CAM {camera.id} · {sending?'Đang gửi từ trạm':'Đã dừng'} · Nguồn 640 × 360, 25 FPS · 50p lặp khung</p>
    {info && <pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}} role="status">{info}</pre>}
    {sending && <Feed key={JSON.stringify([camera.serial,camera.session,camera.feed,camera.video])}
      camera={camera} profile={360} effects={{}} refresh={0} frameCommand="sdi_frame" rtsp={fail}/>}
  </fieldset>
}

export function OutputControls({selected,studio}){
  const [address,setAddress]=useState('127.0.0.1:8554')
  const rtspEndpoint='rtsp://'+address+'/live'
  const [streaming,stream]=useState(false)
  const [pending,busy]=useState(false)
  const [failure,fail]=useState('')
  const [locked,lock]=useState(0)
  const id=locked||selected
  const stopOnError=React.useCallback(message=>{
    stream(false)
    fail('CAM '+id+' → '+rtspEndpoint+' · '+message)
  },[id,rtspEndpoint])
  async function toggle(){
    if(pending)return
    busy(true)
    fail('')
    try {
      await invoke('rtsp_output',{on:!streaming,address})
      stream(!streaming)
    } catch(e){stopOnError(String(e))}
    finally {busy(false)}
  }
  const [screens,list]=useState([])
  const [display,choose]=useState('')
  const [error,report]=useState('')
  const [output,update]=useState(null)
  const camera=studio.cameras[id-1]
  useEffect(()=>{
    const channel=new BroadcastChannel('video-output')
    let timeout
    channel.onmessage=({data})=>{
      update(data)
      clearTimeout(timeout)
      timeout=setTimeout(()=>update(null),3000)
    }
    return ()=>{clearTimeout(timeout);channel.close()}
  },[])
  const refresh=()=>invoke('displays').then(names=>{
    list(names)
    choose(old=>names.includes(old)?old:names[0]??'')
  }).catch(e=>report(String(e)))
  useEffect(()=>{refresh()},[])
  useEffect(()=>{localStorage.setItem('output-cam',String(id))},[id])
  return <fieldset className="video-route" id="video-output" tabIndex={-1}><legend>Video Output · Windows · Esc để đóng</legend>
    <select aria-label="Nguồn xuất" value={locked} onChange={e=>lock(+e.target.value)}>
      <option value={0}>Theo Live View</option>
      {studio.cameras.map(c=><option key={c.id} value={c.id}>Khóa CAM {c.id}</option>)}
    </select>
    <select aria-label="Màn hình xuất" value={display} onChange={e=>choose(e.target.value)}>
      {screens.map(s=><option key={s}>{s}</option>)}
    </select>
    <button onClick={refresh}>Quét màn hình</button>
    <button disabled={!display} onClick={()=>{report('');invoke('open_output',{display}).catch(e=>report('CAM '+id+' → '+display+' · '+e))}}>Xuất toàn màn hình</button>
    <label>Relay MediaMTX (IPv4:cổng)<input disabled={pending||streaming} value={address} onChange={e=>{setAddress(e.target.value);fail('')}}/></label>
    <button aria-disabled={pending} aria-describedby={failure?'rtsp-error':undefined}
      onClick={toggle}>{streaming?'Dừng RTSP':'Phát RTSP'}</button>
    <span>{rtspEndpoint} · H.264 640 × 360 · 25 FPS mục tiêu</span>
    {streaming && <Feed key={JSON.stringify([camera.serial,camera.session,camera.feed,camera.video])}
      camera={camera} profile={360} effects={{}} refresh={0} rtsp={stopOnError}/>}
    {failure && <span id="rtsp-error" role="alert">{failure}</span>}
    <RouteDetails name="Video Output">
      <p>Nguồn chọn · CAM {id} · {camera.serial} · {camera.feed?transport(camera.feed[0]) || new URL(camera.feed[0]).origin:'Mô phỏng'}</p>
      <p>Đích chọn · {display||'Không có màn hình'}</p>
      {failure ? <p role="alert">{failure}</p> :
        <p role="status">RTSP · {pending?'Đang xử lý':streaming?'Đang gửi từ trạm':'Đã dừng'} · {rtspEndpoint}</p>}
      <p role="status">{output?'Cửa sổ xuất · CAM '+output.id+' → '+output.screen+' · '+output.status:'Chưa nhận phản hồi từ cửa sổ xuất'}</p>
      {error&&<p role="alert">{error}</p>}
    </RouteDetails>
    <Sdi camera={camera}/>
    <p>CAM {id} · {camera.video?(camera.feed?transport(camera.feed[0]) || 'Nguồn HTTP':'Nguồn mô phỏng · 25 FPS mục tiêu'):'Mất hình'}</p>
    {error&&<p role="alert">{error}</p>}
  </fieldset>
}

export function Output({studio}){
  const source=()=>studio.cameras.find(c=>String(c.id)===localStorage.getItem('output-cam'))?.id??1
  const [id,set]=useState(source)
  const camera=studio.cameras[id-1]
  const profile=()=>localStorage.getItem('profile/'+camera.serial)==='180'?180:360
  const [height,resize]=useState(profile)
  useEffect(()=>{
    function update(){set(source());resize(profile())}
    function close(e){if(e.key==='Escape')getCurrentWindow().close()}
    update()
    window.addEventListener('storage',update)
    window.addEventListener('keydown',close)
    return ()=>{window.removeEventListener('storage',update);window.removeEventListener('keydown',close)}
  },[camera.serial])
  return <div className="playout" data-cam={id}>
    <Feed key={camera.serial} camera={camera} profile={height} effects={{}} refresh={0} playout/>
  </div>
}
