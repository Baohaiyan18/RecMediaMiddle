import React, { useEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { invoke } from '@tauri-apps/api/core'
import types from './camera-types.json'
import { networkHint, parseIPv4 } from './ipv4.mjs'

export function deviceAt(studio, cam) {
  const { devices, bindings } = studio.lab.settings.registry
  return devices[bindings[cam]]
}

export default function Cameras({ studio }) {
  const [editing, open] = useState(null)
  const [nic, selectNic] = useState(null)
  const { devices } = studio.lab.settings.registry
  function group(apcr, title, label) {
    return <>
    <strong>{title}</strong>
    <button title={label} aria-label={label} onClick={()=>open(apcr?'apcr':'camera')}><span className="glyph" aria-hidden="true">&#xE710;</span><span>{label}</span></button>
    {Object.entries(devices).filter(([,d])=>(d.kind==='apcr')===apcr).map(([id,d])=>
      <button key={id} title={d.name+' · '+d.ip} onClick={()=>open(Number(id))}>
        <span className="glyph" aria-hidden="true">&#xe722;</span><span>{d.ip}</span>
      </button>)}
    </>
  }
  return <>
    {group(true,'APC-R devices','Add APC-R by IP…')}
    {group(false,'Cameras','Add by IP…')}
    {editing && createPortal(<Editor key={editing} id={Number(editing)||0} apcr={editing==='apcr'||devices[editing]?.kind==='apcr'} studio={studio} open={open} nic={nic} selectNic={selectNic}/>, document.body)}
  </>
}

function Discovery({selected, devices, choose, review, current}) {
  const [results, setResults] = useState(null)
  const [scan, setScan] = useState(0)
  const [searching, setSearching] = useState(false)
  const [error, setError] = useState('')
  async function search() {
    choose?.(null)
    setSearching(true)
    setScan(n=>n+1)
    setResults(null)
    setError('')
    try {
      const {index,ip,prefix} = selected
      setResults(await invoke('discover_cameras',{index,ip,prefix}))
    } catch (e) {
      setError('Không tìm được camera. Vẫn có thể nhập IP thủ công. '+String(e))
    } finally { setSearching(false) }
  }
  const saved = Object.keys(devices)
  const device = devices[current]
  const pending = results?.map(camera=>{
    const {ip,onvif_uuid,conflicting_uuids=[]} = camera
    const byIp = saved.find(k=>devices[k].ip===ip)
    const byUuid = onvif_uuid && saved.find(k=>devices[k].onvif_uuid===onvif_uuid)
    if (device && Number(byIp)!==current && Number(byUuid)!==current && !conflicting_uuids.includes(device.onvif_uuid)) return null
    const match = byUuid || byIp
    const old = devices[match]
    const conflict = conflicting_uuids.length>0 || (byIp && byUuid && byIp!==byUuid) || devices[byIp]?.kind==='apcr'
      || (onvif_uuid && results.some(other=>other.ip!==ip && other.onvif_uuid===onvif_uuid))
      || (old && results.some(other=>other.ip!==ip && (other.ip===old.ip ||
        (old.onvif_uuid && (other.onvif_uuid===old.onvif_uuid || other.conflicting_uuids?.includes(old.onvif_uuid))))))
    const unchanged = byIp && (!onvif_uuid || byIp===byUuid)
    if (!device && !conflict && unchanged && !old.hardware_id) return null
    return {camera,match,conflict,unchanged}
  }).filter(Boolean)
  return <div className="discovery" aria-live="polite">
    <button type="button" disabled={!selected || searching} onClick={search}>
      {searching?'Đang tìm…':device?'Kiểm tra lại ONVIF':'Tìm camera ONVIF'}
    </button>
    {error}
    {pending?.length===0 && (device
      ? 'Không nhận được phản hồi khớp IP hoặc UUID trong 3 giây. Bản ghi vẫn được giữ.'
      : 'Không tìm thấy camera mới. Có thể nhập IP thủ công.')}
    {device && selected && !searching && !pending?.length &&
      <SavedCameraIdentity key={device.hardware_id} selected={selected} device={device}/>}
    {pending?.map(({camera,match,conflict,unchanged})=><div key={scan+'@'+camera.ip}>
      <strong>{camera.ip}</strong>
      {camera.onvif_uuid && <span>UUID · {camera.onvif_uuid}</span>}
      <CameraResult key={match+'@'+devices[match]?.hardware_id} {...{camera,match,conflict,unchanged,selected,review,choose}} saved={devices[match]}/>
    </div>)}
  </div>
}

function SavedCameraIdentity({selected,device}) {
  const {panel} = useCameraIdentity(selected,device.ip,device.hardware_id,false,'Đọc serial tại IP đã lưu')
  return panel
}

function useCameraIdentity(selected, target, expected, autoRead=false, label='Đọc serial ONVIF') {
  const [reading,setReading] = useState(autoRead)
  const [info,setInfo] = useState(null)
  const [error,setError] = useState('')
  const [mismatch,setMismatch] = useState(false)
  useEffect(()=>{
    if (autoRead) readIdentity()
  },[autoRead])
  async function readIdentity() {
    setReading(true)
    setInfo(null)
    setError('')
    try {
      const {index,ip,prefix} = selected
      const identity = await invoke('camera_identity',{index,ip,prefix,target})
      setInfo(identity)
      setMismatch(!!expected && expected!==identity.serial)
    } catch (e) { setError(String(e)) }
    finally { setReading(false) }
  }
  const panel = <>
    <button type="button" disabled={reading} onClick={readIdentity}>
      {reading?'Đang đọc…':label}
    </button>
    {error && <span role="alert">{error} {mismatch
      ? 'Lần đọc trước sai serial. Cần đọc lại khớp trước khi cập nhật.'
      : expected && 'Chưa đối chiếu được serial. Hãy kiểm tra nhãn camera.'}</span>}
    {info && <>
      <span>{info.model} · Firmware {info.firmware} · Serial {info.serial}</span>
      <span>{!expected?'Chưa lưu serial để đối chiếu.':mismatch
        ? 'Serial ONVIF khác bản ghi. Không thể cập nhật từ kết quả này.'
        : 'Serial ONVIF khớp bản ghi.'} Dữ liệu do camera tự khai báo.</span>
    </>}
  </>
  return {panel, blocked:reading || mismatch, matched:!!info && info.serial===expected}
}

function ConfirmBinding({device, previous, cam, nic, cancel, bind}) {
  const check = !!(device.hardware_id && nic)
  const identity = useCameraIdentity(nic,device.ip,device.hardware_id,check)
  return <>
    <p>CAM {cam.id} · Thay {previous?.ip ?? (device.kind==='apcr'?'APC-R':cam.name)+' (SIM)'} bằng {device.ip}?</p>
    {check ? <div className="discovery" aria-live="polite">
      <span>Kiểm tra {device.ip} qua {nic.name} · {nic.ip}</span>
      {identity.panel}
      {!identity.matched && <span>Chỉ có thể thay camera khi serial ONVIF khớp bản ghi.</span>}
    </div> : device.hardware_id && <p>Chưa chọn card mạng. Kiểm tra serial trên nhãn trước khi gán ngoại tuyến.</p>}
    <footer>
      <button onClick={cancel}>Hủy</button>
      <button disabled={check && (identity.blocked || !identity.matched)} onClick={bind}>
        {device.kind==='apcr'?'Thay APC-R':'Thay camera'}
      </button>
    </footer>
  </>
}

function CameraResult({camera,match,conflict,unchanged,selected,review,choose,saved}) {
  const autoRead = !!saved?.hardware_id && !conflict
  const {panel,blocked} = useCameraIdentity(selected,camera.ip,saved?.hardware_id,autoRead)
  return <>
    {!conflict && panel}
    {conflict ? <span>Xung đột IP hoặc UUID. Kiểm tra thiết bị trên mạng.</span> :
      unchanged ? <span>{camera.onvif_uuid
        ? 'IP và UUID khớp bản ghi. Chưa xác minh phần cứng.'
        : 'IP khớp nhưng thiếu UUID hợp lệ. Chưa xác minh danh tính.'}</span> :
      match ? <>
        <span>{saved.name} · {saved.ip!==camera.ip ? 'IP đã thay đổi' :
          saved.onvif_uuid ? 'UUID khác bản ghi đã lưu' : 'Chưa lưu UUID'}</span>
        <button type="button" disabled={blocked} onClick={()=>review(Number(match),camera)}>Đối chiếu camera</button>
      </> : <>
        <div>Found on the network — not added yet</div>
        <button type="button" onClick={()=>choose(camera)}>Add this camera</button>
      </>}
  </>
}

function NetworkCheck({ip, nic, selectNic, devices, choose, review, current}) {
  const [interfaces, setInterfaces] = useState([])
  const [loading, setLoading] = useState(false)
  const [message, setMessage] = useState('')
  const key = i=>i.index+'@'+i.ip+'/'+i.prefix
  async function refresh() {
    choose?.(null)
    setLoading(true)
    setMessage('')
    try {
      const items = await invoke('camera_interfaces')
      setInterfaces(items)
      if (!items.length) setMessage('Không có card IPv4 đang hoạt động. Vẫn có thể lưu IP thủ công.')
      else if (nic && !items.some(i=>key(i)===key(nic))) setMessage('Card đã chọn không còn khả dụng. Hãy chọn lại.')
    } catch {
      setInterfaces([])
      setMessage('Không đọc được card mạng. Vẫn có thể lưu IP thủ công.')
    } finally { setLoading(false) }
  }
  const selected = nic && interfaces.find(i=>key(i)===key(nic))
  return <details className="network-check" onToggle={e=>{ if (e.currentTarget.open) refresh() }}>
    <summary>Kiểm tra mạng IPv4</summary>
    <label>Card mạng<select value={selected?key(selected):''} disabled={loading || !interfaces.length}
      onChange={e=>{ choose?.(null); selectNic(interfaces.find(i=>key(i)===e.target.value) ?? null); setMessage('') }}>
      <option value="">Chọn card mạng…</option>
      {interfaces.map(i=><option key={key(i)} value={key(i)}>{i.name} · {i.ip}/{i.prefix}</option>)}
    </select></label>
    <div role="status">{loading?'Đang đọc card mạng…':message || networkHint(ip,selected) || (selected?'Đã chọn card mạng.':'Chọn card để kiểm tra mạng con.')}</div>
    <button type="button" disabled={loading} onClick={refresh}>Làm mới card mạng</button>
    {(choose || !!current) && !loading && <Discovery current={current} key={selected?key(selected):''} selected={selected} devices={devices} choose={choose} review={review}/>}
  </details>
}

function ConfirmUpdate({confirm, send, cancel, nic}) {
  const [serial, setSerial] = useState('')
  const {change, target, version, expected} = confirm
  const onvif = change.op==='confirm_onvif'
  const recheck = onvif && !!expected
  const identity = useCameraIdentity(nic,change.ip,expected,recheck)
  const mismatch = expected && serial.trim()!==expected
  return <>
    {onvif ? <>
      <strong>{confirm.name} · {target ? 'Giữ CAM '+target.id : 'Chưa gán CAM'}</strong>
      <div>Đã lưu · {change.old_ip}<br/>UUID · {change.old_uuid || 'Chưa lưu'}</div>
      <div>Phát hiện · {change.ip}<br/>UUID · {change.onvif_uuid}</div>
      <p>UUID do thiết bị tự khai báo. Kiểm tra camera trước khi cập nhật.</p>
      {recheck && <div className="discovery">
        <span>Kiểm tra lại {change.ip} qua {nic.name} · {nic.ip}</span>
        {identity.panel}
        {!identity.matched && <span>Cần đọc lại đúng serial ONVIF trước khi cập nhật. Nếu không đọc được, hãy hủy và kiểm tra IP thủ công.</span>}
      </div>}
    </> : <>
      <p>{target ? 'CAM '+target.id : 'Chưa gán CAM'} · Đổi IP từ {change.confirmed_ip} sang {change.ip}?</p>
      {confirm.clearUuid && <p>Đổi IP thủ công sẽ xóa UUID ONVIF đã lưu. Để giữ UUID, hãy hủy và dùng Kiểm tra lại ONVIF tại IP cũ.</p>}
      {expected && nic ? <div className="discovery">
        <span>Kiểm tra {change.ip} qua {nic.name} · {nic.ip}</span>
        {identity.panel}
      </div> : <p>Chưa xác minh danh tính thiết bị tại IP mới. {expected
        ? 'Để đọc serial ONVIF, bấm Hủy rồi chọn card trong Kiểm tra mạng IPv4.'
        : 'Kiểm tra địa chỉ trước khi lưu.'}</p>}
    </>}
    {expected && <label>Nhập serial trên nhãn camera tại {change.ip}
      <input maxLength={64} value={serial} onChange={e=>setSerial(e.target.value)}/>
      {mismatch && serial && <span role="alert">Serial không khớp với camera đã lưu</span>}
    </label>}
    <footer>
      <button onClick={cancel}>Hủy</button>
      <button disabled={!!mismatch || identity.blocked || (recheck && !identity.matched)} onClick={()=>send({...change,checked_serial:serial.trim()},target,version)}>
        {onvif?'Xác nhận cập nhật':'Xác nhận đổi IP'}
      </button>
    </footer>
  </>
}

const httpDrivers = {
  canon:'Canon XC',
  'canon-eos-r':'Canon CCAPI',
  'panasonic-aw-cx':'Panasonic AW CGI',
  lumix:'LUMIX CGI',
  blackmagic:'Blackmagic REST',
  sony:'Sony CGI',
  'sony-legacy':'Sony CGI',
  'z-cam':'Z CAM HTTP',
  birddog:'BirdDog REST',
  ptzoptics:'PTZOptics Move 4K / Link 4K',
}

const viscaProfiles={obsbot:'OBSBOT',aida:'AIDA',telycam:'Telycam'}

function driverLabel(kind) {
  if (kind==='apcr') return 'APC-R · UDP và REST'
  if (kind==='sony') return 'Sony CGI / SDK · Thử nghiệm'
  if (viscaProfiles[kind]) return viscaProfiles[kind]+' VISCA · Thử nghiệm'
  if (kind==='panasonic-aw-cx') return 'Panasonic AW CGI / CX P2 · Thử nghiệm'
  if (kind==='visca_ip') return 'VISCA thử nghiệm'
  return httpDrivers[kind] ? httpDrivers[kind]+' · Chỉ đọc' : 'Chọn giao thức để thử'
}

export function protocolLabel(device) {
  const label=driverLabel(device.kind)
  return label.replace(' · Chỉ đọc',' · Thử nghiệm')+' · Mở Controllers để kiểm tra'
}

function CameraProbe({id,device,version,nic,busy,setBusy}) {
  const driver=httpDrivers[device.kind]
  const apcr=device.kind==='apcr'
  const profile=viscaProfiles[device.kind]
  const [inquiry,setInquiry]=useState(profile?'profile':'zoom')
  const [protocol,setProtocol]=useState(apcr?'apcr':driver?'http':'')
  const [user,setUser]=useState('')
  const [password,setPassword]=useState('')
  const visca=['1259','52381'].includes(protocol)
  const p2=protocol==='p2'
  const sony=protocol==='sony'
  const [report,setReport]=useState(null)
  const [error,setError]=useState('')
  const [pending,setPending]=useState(false)
  const port=['canon-eos-r','birddog'].includes(device.kind)?8080:80
  const summary=visca && inquiry==='summary'
  function reset() { setReport(null); setError('') }
  async function read(connect=false) {
    const args={device:id,version,index:nic.index,ip:nic.ip,prefix:nic.prefix}
    let probe
    if (apcr) probe={driver:'apcr'}
    else if (p2) probe={driver:'p2',user:user.trim(),password}
    else if (sony) probe={driver:'sony',login:connect?{mac:report.values.find(([k])=>k==='MAC')[1],model:report.model,user:user.trim(),password}:null}
    else if (visca && inquiry==='profile') probe={driver:'visca',port:Number(protocol)}
    setPassword('')
    reset()
    setBusy(true)
    setPending(true)
    try {
      setReport(probe?await invoke('vendor_probe',{...args,probe}):await invoke('camera_probe',{...args,
        viscaPort:protocol==='http'?null:Number(protocol),...(summary?{summary:true}:{inquiry:protocol==='http'?null:inquiry})}))
    } catch(e) { setError(String(e)) }
    finally { setBusy(false); setPending(false) }
  }
  return <>
  <fieldset className="network-check" disabled={busy || !nic}>
    <strong>{apcr?'APC-R · UDP 2390 và REST HTTP 80':'Kiểm tra camera · Thử nghiệm, chỉ đọc'}</strong>
    {!nic ? <span>Chọn card trong Kiểm tra mạng IPv4 để đọc thiết bị.</span> : <>
      {!apcr && <label>Giao thức kiểm tra
        <select value={protocol} onChange={e=>{reset(); setUser(''); setPassword(''); setProtocol(e.target.value)}}>
          {!driver && <option value="">Chọn theo tài liệu của máy…</option>}
          {device.kind==='obsbot' && <option value="http">OBSBOT Tail 2 · REST HTTP 80</option>}
          {driver && <option value="http">{driver} · HTTP {port}</option>}
          {device.kind==='panasonic-aw-cx' && <option value="p2">Panasonic CX · P2 TCP 49152</option>}
          {device.kind==='sony' && <option value="sony">Sony Camera Remote SDK · HTTP 64321 / 18080</option>}
          <option value="1259">VISCA không header · UDP 1259</option>
          <option value="52381">VISCA over IP · UDP 52381</option>
        </select>
      </label>}
      {visca && <label>Thông số VISCA
        <select value={inquiry} onChange={e=>{reset(); setInquiry(e.target.value)}}>
          {profile && <option value="profile">Đọc theo cấu hình {profile}</option>}
          <option value="zoom">Vị trí zoom</option>
          <option value="focus">Vị trí focus</option>
          <option value="iris">Vị trí iris</option>
          <option value="wb">Mã cân bằng trắng (WB)</option>
          <option value="backlight">Bù sáng ngược</option>
          <option value="summary">Tổng hợp VISCA và firmware ONVIF</option>
          <option value="version">Mã hãng, model và ROM</option>
        </select>
      </label>}
      {summary && <span>Đọc model, firmware và serial qua ONVIF HTTP 80, sau đó gửi 6 truy vấn VISCA. Có thể mất 12 giây. Mã ROM do VISCA trả về.</span>}
      {visca && inquiry==='profile' && <span>ONVIF và 8 truy vấn VISCA. {device.kind==='aida' && 'Đọc thêm bảng iris, gain và shutter qua HTTP 80. '}Giá trị ≈ là ước tính theo bảng {profile}. Đối chiếu mã gốc trên máy.</span>}
      {(p2 || (sony && report)) && <>
        <span>{p2?'Dùng tài khoản P2 của máy CX trên mạng tin cậy.':'Kiểm tra MAC và model bên dưới. Để trống nếu ghép cặp không dùng SSH. SDK dùng tuyến mạng của Windows.'} Ứng dụng không lưu mật khẩu.</span>
        <label>Tài khoản {p2?'P2':'Sony'}<input value={user} autoComplete="off" maxLength={128} onChange={e=>setUser(e.target.value)}/></label>
        <label>Mật khẩu {p2?'P2':'Sony'}<input type="password" autoComplete="new-password" maxLength={256} value={password} onChange={e=>setPassword(e.target.value)}/></label>
      </>}
      <button type="button" disabled={!protocol || (p2 && (!user.trim() || !password))} onClick={()=>read()}>
        {apcr?'Đọc trạng thái APC-R':sony?'Đọc thông tin Sony':'Đọc trạng thái camera'}
      </button>
      {error && <div role="alert">{error}</div>}
      <div role="status" style={{overflowWrap:'anywhere'}}>{pending?'Đang kết nối…':report && <>
        <strong>Đã nhận phản hồi · {device.ip}</strong>
        {report.model && <div>Model · {report.model}</div>}
        {report.firmware && <div>Firmware · {report.firmware}</div>}
        {report.serial && <div>Serial · {report.serial}</div>}
        {report.values.map(([name,value])=><div key={name}>{name} · {value}</div>)}
        {device.hardware_id && !report.serial && <p>Phản hồi chưa xác minh serial đã lưu.</p>}
      </>}</div>
    </>}
    {sony && report && <button type="button" disabled={!!user.trim()!==!!password} onClick={()=>read(true)}>Thử kết nối Sony SDK</button>}
  </fieldset>
  {device.kind==='panasonic-aw-cx' && protocol==='http' && nic &&
    <AwFocusControl id={id} version={version} nic={nic} busy={busy} setBusy={setBusy}/>}
  </>
}

function AwFocusControl({id,version,nic,busy,setBusy}) {
  const [reading,setReading]=useState(null)
  const [initial,setInitial]=useState(null)
  const [error,setError]=useState('')
  const [pending,setPending]=useState(false)
  async function run(previous) {
    setError('')
    setReading(null)
    setBusy(true)
    setPending(true)
    try {
      const result=await invoke('camera_aw_focus',{device:id,version,index:nic.index,ip:nic.ip,prefix:nic.prefix,previous})
      setReading(result)
      if (!previous) setInitial(result.auto)
    } catch(e) { setError(String(e)) }
    finally { setBusy(false); setPending(false) }
  }
  const mode=auto=>auto?'tự động':'thủ công'
  return <fieldset className="network-check" disabled={busy}>
    <strong>Lấy nét Panasonic AW · HTTP 80</strong>
    <button type="button" onClick={()=>run(null)}>Đọc chế độ lấy nét</button>
    {error && <div role="alert">{error}</div>}
    <div role="status">{pending?'Đang kiểm tra camera…':reading &&
      <span>{reading.model} · Firmware {reading.firmware} · Lấy nét {mode(reading.auto)}</span>}</div>
    {reading && <>
      <p>Lệnh tác động trực tiếp đến camera AW. Kiểm tra đúng máy trước khi bấm. Khôi phục chế độ có thể làm thay đổi điểm nét.</p>
      <button type="button" onClick={()=>run(reading)}>
        {initial===reading.auto?'Chuyển sang':'Khôi phục'} lấy nét {mode(!reading.auto)}
      </button>
    </>}
  </fieldset>
}

function ViscaControl({id,version,nic,busy,setBusy}) {
  const [reading,setReading] = useState(null)
  const [initial,setInitial] = useState(null)
  const [error,setError] = useState('')
  const hex = n=>n.toString(16).toUpperCase().padStart(4,'0')
  const label = value=>value?'Bật':'Tắt'
  async function run(previous) {
    setBusy(true)
    setError('')
    try {
      const result = await invoke('camera_visca',{device:id,version,index:nic.index,ip:nic.ip,prefix:nic.prefix,previous})
      setReading(result)
      setInitial(first=>first ?? result.backlight)
    } catch(e) {
      setReading(null)
      setError(String(e)+(previous?' Kiểm tra lại giá trị trên máy trước khi tiếp tục.':''))
    } finally { setBusy(false) }
  }
  return <fieldset className="network-check" disabled={busy || !nic}>
    <strong>VISCA over IP · UDP 52381</strong>
    {!nic ? <span>Chọn card trong Kiểm tra mạng IPv4 để đọc camera.</span> : <>
      <span>{nic.name} · {nic.ip}</span>
      <button type="button" onClick={()=>run(null)}>Đọc VISCA</button>
      {error && <div role="alert">{error}</div>}
      <div role="status">{busy?'Đang kiểm tra VISCA…':reading && <>
        Hãng {hex(reading.vendor)} · Model {hex(reading.model)} · ROM {hex(reading.rom)}<br/>
        Bù sáng ngược · Ban đầu {label(initial)} · Vừa đọc {label(reading.backlight)}
      </>}</div>
      {reading && <>
        <p>Lệnh thay đổi hình ảnh trên camera thật. Kiểm tra đúng máy trước khi bấm. VISCA không xác minh serial.</p>
        <button type="button" onClick={()=>run(reading)}>
          {initial!==reading.backlight?'Khôi phục bù sáng · '+label(initial):label(!reading.backlight)+' bù sáng ngược'}
        </button>
      </>}
    </>}
  </fieldset>
}

function Editor({ id, apcr, studio, open, nic, selectNic }) {
  const dialog = useRef(null)
  const { devices, bindings, apcr_bindings, version } = studio.lab.settings.registry
  const links = apcr ? apcr_bindings : bindings
  const device = devices[id]
  const [ip, setIp] = useState(device?.ip ?? '')
  const [picked, setPicked] = useState(null)
  const [kind, setKind] = useState(device?.kind ?? (apcr?'apcr':types[0].code))
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [confirm, setConfirm] = useState(null)
  const assigned = studio.cameras.find(c=>links[c.id]===id)
  const duplicate = Object.keys(devices).find(k=>Number(k)!==id && devices[k].ip===ip.trim())
  useEffect(()=>{ dialog.current.showModal() }, [])
  const dirty = device && (device.ip!==ip || device.kind!==kind)

  async function send(change, target=assigned ?? studio.cameras[0], expectedVersion=version) {
    if (busy) return
    setBusy(true)
    setError('')
    try {
      await invoke('lab_action', { id:target.id, session:target.session, action:{ type:'devices', version:expectedVersion, change } })
      if (!id) open(change.device ?? version+1)
      else if (change.op==='confirm_onvif') setIp(change.ip)
      else if (change.op==='remove') open(null)
      setConfirm(null)
    } catch (e) { setConfirm(null); setError(String(e)) }
    finally { setBusy(false) }
  }

  return <dialog className="ip-editor" ref={dialog} aria-labelledby="ip-title"
    onCancel={e=>{ e.preventDefault(); if (!busy) open(null) }}>
    <h2 id="ip-title">{device ? device.name+' · '+device.ip : apcr?'Add APC-R by IP':'Add camera by IP'}</h2>
    {device && <p>{driverLabel(device.kind)} · {assigned ? 'CAM '+assigned.id : 'Chưa gán CAM'}</p>}
    {device?.onvif_uuid && <p>UUID ONVIF · {device.onvif_uuid}</p>}
    {device && apcr && !nic && <p>LAN APC-R · Chưa xác minh<br/>Gimbal · Chưa xác minh</p>}
    <form hidden={confirm?.change?.op==='confirm_onvif' || !!(confirm?.cam && device.hardware_id && nic)} onSubmit={e=>{
      e.preventDefault()
      if (duplicate || confirm) return
      const change = {op:'save',device:id||null,ip:ip.trim(),kind,onvif_uuid:picked?.onvif_uuid}
      if (parseIPv4(change.ip)===null) {
        setError('Nhập IPv4 hợp lệ, ví dụ 192.168.10.84')
        return
      }
      if ((assigned || device?.hardware_id || device?.onvif_uuid) && device.ip!==change.ip) {
        setError('')
        setConfirm({change:{...change,confirmed_ip:device.ip},target:assigned,version,expected:device.hardware_id,clearUuid:!!device.onvif_uuid})
      } else send(change)
    }}>
      <fieldset disabled={busy || !!confirm}>
        <label>IP address<input autoFocus placeholder="192.168.10.84" value={ip}
          onChange={e=>{ setPicked(null); setIp(e.target.value); setError('') }}/></label>
        {duplicate && <button type="button" onClick={()=>open(Number(duplicate))}>IP đã tồn tại · Mở {devices[duplicate].name}</button>}
        {error && <div role="alert">{error}</div>}
        <NetworkCheck key={device ? device.ip+'@'+device.onvif_uuid : 'new'} current={!apcr && !dirty ? id : 0} ip={ip} nic={nic} selectNic={selectNic} devices={devices}
          choose={!apcr && !id ? camera=>{
            if (camera) setIp(camera.ip)
            else if (picked) setIp('')
            setPicked(camera)
            setError('')
          } : null}
          review={(key,camera)=>{
            const old = devices[key]
            const target = studio.cameras.find(c=>bindings[c.id]===key)
            setError('')
            setConfirm({name:old.name,target,version,expected:old.hardware_id,change:{op:'confirm_onvif',device:key,
              old_ip:old.ip,old_uuid:old.onvif_uuid,...camera}})
          }}/>
        {picked?.onvif_uuid && <span>Sẽ lưu UUID ONVIF · {picked.onvif_uuid}</span>}
        {!apcr && <label>Camera type<select value={kind} onChange={e=>setKind(e.target.value)}>
          {types.map(t=><option key={t.code} value={t.code}>{t.label}</option>)}
        </select></label>}
        <footer>
          <button type="button" onClick={()=>open(null)}>{device?'Đóng':'Cancel'}</button>
          <button className="primary" disabled={!!duplicate || (device && !dirty)}>{device?'Lưu':'Add'}</button>
        </footer>
      </fieldset>
    </form>
    {device && !dirty && !confirm &&
      <CameraProbe key={id+'@'+version+'@'+nic?.index+'@'+nic?.ip+'/'+nic?.prefix} id={id} device={device} version={version} nic={nic} busy={busy} setBusy={setBusy}/>}
    {device?.kind==='visca_ip' && !dirty && !confirm &&
      <ViscaControl key={version+'@'+nic?.index+'@'+nic?.ip+'/'+nic?.prefix} id={id} version={version} nic={nic} busy={busy} setBusy={setBusy}/>}
    {device && !confirm && <fieldset disabled={busy || dirty}>
      {!apcr && <button style={{overflowWrap:'anywhere'}} onClick={()=>setConfirm({op:'set_serial',serial:device.hardware_id || '',version})}>
        {device.hardware_id?'Serial nhập tay · '+device.hardware_id:'Ghi serial camera'}
      </button>}
      <label>Gán CAM<select value={assigned?.id ?? ''} onChange={e=>{
        const cam=studio.cameras.find(c=>c.id===Number(e.target.value))
        if (cam) setConfirm({cam,version})
        else send({op:'bind',device:id,cam:null})
      }}>
        <option value="">Bỏ gán</option>
        {studio.cameras.map(c=><option key={c.id} value={c.id}>CAM {c.id}</option>)}
      </select></label>
      <button onClick={()=>setConfirm('delete')}>Xóa thiết bị</button>
    </fieldset>}
    {confirm?.op==='set_serial' ? <fieldset disabled={busy}>
      <label>Serial trên nhãn camera<input maxLength={64} value={confirm.serial}
        onChange={e=>setConfirm({...confirm,serial:e.target.value})}/></label>
      <p>Đối chiếu thủ công khi đổi IP hoặc UUID. Có thể đọc serial ONVIF trong kết quả tìm camera để so sánh.</p>
      <footer>
        <button onClick={()=>setConfirm(null)}>Hủy</button>
        <button disabled={confirm.serial.trim()===(device.hardware_id || '')}
          onClick={()=>send({op:'set_serial',device:id,serial:confirm.serial},assigned,confirm.version)}>
          {confirm.serial.trim()?'Lưu serial':'Xóa serial'}
        </button>
      </footer>
    </fieldset> : confirm?.change ? <fieldset disabled={busy}>
      <ConfirmUpdate nic={nic} confirm={confirm} send={send} cancel={()=>setConfirm(null)}/>
    </fieldset> : confirm && <fieldset disabled={busy}>
      {confirm==='delete' ? <>
        <p>Xóa {device.ip} và bỏ gán CAM?</p>
        <footer>
          <button onClick={()=>setConfirm(null)}>Hủy</button>
          <button onClick={()=>send({op:'remove',device:id})}>Xác nhận xóa</button>
        </footer>
      </> : <ConfirmBinding device={device} previous={devices[links[confirm.cam.id]]} cam={confirm.cam}
        nic={nic} cancel={()=>setConfirm(null)}
        bind={()=>send({op:'bind',device:id,cam:confirm.cam.id},confirm.cam,confirm.version)}/>}
    </fieldset>}
  </dialog>
}
