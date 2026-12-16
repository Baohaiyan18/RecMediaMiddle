import React, { useEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

const routes = {
  apcr_v2: 'APC-R · Telemetry V2 trực tiếp',
  apcr_status: 'APC-R · LAN và CAN trực tiếp',
  tracking: 'Tracking Telycam · HTTP', rest: 'Tail 2 · HTTP',
  52381: 'VISCA · UDP 52381', 1259: 'VISCA · UDP 1259',
  p2: 'CX · P2 TCP', sdk: 'Sony SDK',
  companion: 'Middle Control · TCP 11580', external: 'Middle Control · TCP 11584'
}
function paths(kind, scope) {
  const direct=[]
  if (kind==='telycam' && scope==='camera') direct.push('tracking')
  if (kind==='obsbot') direct.push('rest')
  if (['obsbot','aida','telycam'].includes(kind) && scope!=='record') direct.push('52381','1259')
  if (kind==='sony' && scope!=='presets') direct.push('sdk')
  if (kind==='panasonic-aw-cx' && ['camera','record'].includes(scope)) direct.push('p2')
  const options=[...direct,'companion','external']
  if(kind==='apcr' && scope==='motion') options.push('apcr_status','apcr_v2')
  return options
}
const identity = i => i.index+'@'+i.ip+'/'+i.prefix
export default function IpControls({studio,camera,scope}) {
  const reg=studio.lab.settings.registry
  const cam=camera.id
  const ids=[reg.bindings[cam]]
  if (['motion','presets'].includes(scope)) ids.push(reg.apcr_bindings[cam])
  return ids.map((id,index)=>{
    const device=reg.devices[id]
    if (!['panasonic-aw-cx','aida','obsbot','telycam','sony','apcr'].includes(device?.kind)) return null
    return <Panel key={[scope,cam,id,reg.version,index].join('/')} device={device} scope={scope}
      target={{device:id,cam,gimbal:index===1,version:reg.version}}/>
  })
}

function Panel({device,scope,target}) {
  const options=paths(device.kind,scope)
  const [route,choose]=useState(options[0])
  const [cards,list]=useState([])
  const [nic,select]=useState(null)
  const relay=['companion','external'].includes(route)
  const [notice,notify]=useState('')
  const [loading,load]=useState(false)
  async function refresh(){
    load(true)
    select(null)
    notify('')
    try {
      const items=await invoke('camera_interfaces')
      list(items)
      if(!items.length) notify('Không có card IPv4 phù hợp.')
    } catch (e) { list([]); notify(String(e)) }
    finally { load(false) }
  }
  return <div className="card ip-panel">
    <h2>CAM {target.cam} · {device.name} · {device.ip}</h2>
    <div>
      <label>Đường điều khiển<select value={route} onChange={e=>{choose(e.target.value);select(null)}}>
        {options.map(k=><option key={k} value={k}>{routes[k]}</option>)}
      </select></label>
      {!relay && <>
        <button disabled={loading} onClick={refresh}>Đọc card mạng</button>
        <label>Card gửi lệnh<select value={nic?identity(nic):''} onChange={e=>select(cards.find(i=>identity(i)===e.target.value))}>
          <option value="">Chọn card</option>
          {cards.map(i=><option key={identity(i)} value={identity(i)}>{i.name} · {i.ip}/{i.prefix}</option>)}
        </select></label>
      </>}
    </div>
    {!relay && notice && <p role="alert">{notice}</p>}
    {relay && <small>Ứng dụng Middle Control trên máy này chọn thiết bị theo số CAM. Hãy đối chiếu cả camera và gimbal trước khi gửi.</small>}
    {route==='apcr_v2'
      ? <Telemetry key={nic?identity(nic):''} nic={nic} target={target}/>
      : <Actions key={route+(nic?identity(nic):'')} {...{route,nic,scope,relay,target,kind:device.kind}}/>}
  </div>
}

function Telemetry({nic,target}) {
  const [live,watch]=useState(false)
  const [sample,report]=useState('')
  const [error,fail]=useState('')
  const {device,cam,version}=target
  useEffect(()=>{
    if(!live||!nic) return
    const session=crypto.randomUUID()
    const request={device,cam,version,gimbal:true,nic,route:'apcr_v2',session,value:0}
    let stopped=false, timer
    const close=()=>invoke('stop_apcr_v2',{token:session}).catch(()=>{})
    async function poll(op) {
      try {
        const data=await invoke('panel_command',{request:{...request,op}})
        if(stopped) return
        report(data)
        timer=setTimeout(()=>poll('status'),100)
      } catch(e) {
        if(stopped) return
        report('')
        fail(String(e))
        watch(false)
      } finally {
        if(stopped && op==='subscribe') close()
      }
    }
    poll('subscribe')
    return ()=>{stopped=true;clearTimeout(timer);close()}
  },[live,nic,device,cam,version])
  return <>
    <div>
      <label><input type="checkbox" disabled={!nic} checked={live} onChange={e=>{
        report('');fail('');watch(e.target.checked)
      }}/>Theo dõi telemetry V2</label>
      <small>UDP 2390 · nhận tại 11582 · 30 Hz · chỉ đọc</small>
    </div>
    {error&&<p role="alert">{error}</p>}
    {live&&<output aria-live="off">{sample||'Đang đăng ký…'}</output>}
  </>
}

function Actions({route,nic,scope,relay,target,kind}) {
  const [armed,arm]=useState(false)
  const [user,setUser]=useState('')
  const [password,setPassword]=useState('')
  const [result,report]=useState('')
  const [error,fail]=useState('')
  const [busy,setBusy]=useState(false)
  const [live,watch]=useState(false)
  const [slot,pick]=useState(1)
  const [confirm,ask]=useState(false)
  const [speed,change]=useState(128)
  const [position,setPosition]=useState(251)
  const [session,setSession]=useState(null)
  const [connected,markConnected]=useState(false)
  const owner=useRef(null)
  useEffect(()=>{
    owner.current=session
    return ()=>{
      owner.current=null
      if(session) invoke('close_sony',{token:session}).catch(()=>{})
    }
  },[session])
  const pending=useRef(false)
  const ready=relay||!!nic
  const locked=!ready||!armed||busy
  const monitor=route==='apcr_status'
  const tracking=route==='tracking'
  const rest=route==='rest'
  const sdk=route==='sdk'
  const tely=kind==='telycam'
  async function send(op,value=0) {
    if (pending.current || !ready || (op!=='status'&&!armed)) return
    pending.current=true
    setBusy(true)
    ask(false)
    fail('')
    if(!live) report('')
    setPassword('')
    try {
      const request={...target,nic,route,user,password,op,value}
      if (sdk) {
        const {index,ip,prefix}=nic
        const info=await invoke('vendor_probe',{device:target.device,version:target.version,index,ip,prefix,probe:{driver:'sony',login:null}})
        if(session!==owner.current) return
        request.session=session
        request.model=info.model
        request.mac=info.values.find(([k])=>k==='MAC')?.[1]
        if (!request.mac) throw Error('Thiếu MAC Sony')
      }
      try {
        report(await invoke('panel_command',{request}))
        if(session) markConnected(true)
      } finally {
        if(session && session!==owner.current) await invoke('close_sony',{token:session})
      }
    } catch(e) {
      report('')
      fail(String(e))
      watch(false)
      arm(false)
      setSession(null)
      markConnected(false)
    } finally {
      pending.current=false
      setBusy(false)
    }
  }
  useEffect(()=>{
    if (!live || busy) return
    const timer=setTimeout(()=>send('status'),monitor?2000:400)
    return ()=>clearTimeout(timer)
  },[live,busy,monitor])
  if(monitor) return <>
    <div>
      <button disabled={!ready||busy||live} onClick={()=>send('status')}>Đọc LAN và CAN</button>
      <label><input type="checkbox" checked={live} disabled={!ready} onChange={e=>watch(e.target.checked)}/>Theo dõi LAN và CAN</label>
    </div>
    {busy&&<small role="status">Đang đọc APC-R…</small>}
    {error&&<p role="alert">{error}</p>}
    {result&&<output>{result}</output>}
  </>
  const button=(op,label,v=0)=><button key={op+v} disabled={locked} onClick={()=>send(op,v)}>{label}</button>
  const toggle=(op,label)=><div key={op}><span>{label}</span>{button(op,'Bật',1)}{button(op,'Tắt')}</div>
  const range=(op,label,min,max,initial=min)=><Setting key={op} {...{op,label,min,max,initial,send,locked}}/>
  const auto=[['af','AF'],['auto_iris','Auto iris'],['auto_gain','Auto gain'],['auto_shutter','Auto shutter'],['auto_wb','Auto WB']]
  return <>
    {(tracking||sdk||route==='p2') && <div>
      {sdk&&<label><input type="checkbox" checked={!!session} disabled={!ready||busy}
        onChange={e=>{setSession(e.target.checked?crypto.randomUUID():null);markConnected(false);report('')}}/>Giữ phiên Sony sau lệnh</label>}
      <label>Tài khoản<input disabled={connected||busy} value={user} onChange={e=>setUser(e.target.value)} autoComplete="off"/></label>
      <label>Mật khẩu<input disabled={connected||busy} type="password" value={password} onChange={e=>setPassword(e.target.value)} autoComplete="off"/></label>
      <small>{tracking?'HTTP không mã hóa · chỉ dùng trong LAN tin cậy. ':''}{session?'Bỏ chọn để đóng phiên trước khi chuyển panel.':'Mật khẩu dùng một lần.'}</small>
    </div>}
    <div>
      <label><input type="checkbox" checked={armed} disabled={!ready||busy} onChange={e=>{arm(e.target.checked);ask(false);if(!e.target.checked){setSession(null);markConnected(false)}}}/>
        Đã đối chiếu {relay?'CAM '+target.cam+' trong Middle Control':'IP và thiết bị'}</label>
      {(relay||tracking)&&<button disabled={busy||!ready} onClick={()=>send('status')}>Đọc trạng thái</button>}
      {relay&&scope==='motion'&&<label><input type="checkbox" checked={live} onChange={e=>watch(e.target.checked)}/>Theo dõi telemetry</label>}
    </div>
    {busy&&!live&&<small role="status">Đang chờ thiết bị…</small>}
    {error&&<p role="alert">{error}</p>}
    {result&&<output>{result}</output>}
    {scope==='record'&&<div>{sdk&&<small>FX6</small>}{button('record','Bắt đầu ghi IP',1)}{button('record','Dừng ghi IP')}</div>}
    {scope==='presets'&&<div>
      {relay&&<small>Preset chung của CAM trong Middle Control</small>}
      <label>Preset thiết bị<select value={slot} onChange={e=>{pick(+e.target.value);ask(false)}}>
        {Array.from({length:rest?3:8},(_,i)=><option key={i}>{i+1}</option>)}
      </select></label>
      {button('recall','Gọi preset',slot)}
      {confirm?<>{button('save','Xác nhận ghi đè '+slot,slot)}<button onClick={()=>ask(false)}>Hủy</button></>
        :<button disabled={locked} onClick={()=>ask(true)}>Lưu preset</button>}
      {relay&&button('stop_preset','Dừng preset')}
    </div>}
    {scope==='motion'&&(relay?<div>
      <label>Bước 150 ms · {speed}<input type="range" min="1" max="1024" value={speed} onChange={e=>change(+e.target.value)}/></label>
      {['pan','tilt',...(target.gimbal?['roll']:[]),'zoom'].map(axis=><React.Fragment key={axis}>
        {button(axis,axis+' −',-speed)}{button(axis,axis+' +',speed)}
      </React.Fragment>)}
      {button('stop','Dừng chuyển động')}{button('center','Về giữa')}{button('track','Đổi ActiveTrack')}
      {target.gimbal&&<>{range('pan_pos','Pan × 0,1°',-1800,1800,0)}{range('tilt_pos','Tilt × 0,1°',-900,900,0)}{range('roll_pos','Roll × 0,1°',-450,450,0)}</>}
      {range('zoom_pos','Vị trí zoom',0,4096)}
    </div>:sdk?<div>{button('center','Về giữa · FR7 / BRC-AM7')}</div>:rest?range('zoom','Zoom × 0,1',10,50):<div>
      {button('step_pan','Pan −',-16)}{button('step_pan','Pan +',16)}
      {button('step_tilt','Tilt −',-16)}{button('step_tilt','Tilt +',16)}
      {button('stop','Dừng PT')}{button('center','Về giữa')}{range('zoom','Zoom',0,16384)}
    </div>)}
    {scope==='camera'&&(tracking?<div>
      {toggle('enable','Tracking')}{toggle('zoomLock','Khóa zoom')}{toggle('tiltLock','Khóa tilt')}
      {toggle('boardDetectEn','Nhận diện bảng')}{toggle('PTLimit','Giới hạn PT')}
      {range('mode','Chế độ',0,2)}{range('peoplePos','Vị trí',0,2)}{range('peopleRation','Tỷ lệ',0,2)}
      {range('switchTime','Mất mục tiêu × 0,1 s',1,300)}
    </div>:relay?<div>
      {range('wb','WB · K',2500,10000,5600)}{range('iris','Khẩu × 10',10,220,28)}
      {range('focus','Focus %',0,100)}{range('gain','Gain',-12,36,0)}
      {range('shutter','Shutter · 1/s',1,10000,50)}{range('tint','Tint',-100,100,0)}
      {range('red','Red gain',0,255)}{range('blue','Blue gain',0,255)}
      <div>{[0,4,16,64,256,1024].map(n=>button('nd','ND '+n,n))}</div>
      <div>{auto.map(([op,label])=>button(op,label))}
      {['bars','peaking','zebra','menu','left','up','down','right','ok'].map(op=>button(op,op.toUpperCase()))}</div>
    </div>:sdk?<div>{auto.map(([op,label])=>toggle(op,label))}{range('iris','Khẩu × 10',10,220,28)}</div>
    :route==='p2'?<div>{toggle('af','AF')}{toggle('auto_iris','Auto iris')}{toggle('shutter_on','Shutter')}</div>
    :rest?<div>{toggle('af','AF')}{toggle('only_me','Only Me')}{range('focus','Focus %',0,100)}
      <div>{['Tắt stream','NDI','RTSP','SRT'].map((s,i)=>button('stream',s,i))}</div></div>
    :<div>{tely&&<div>
        {button('switch_target','Mục tiêu bên trái')}{button('switch_target','Mục tiêu bên phải',1)}
        <label>Vị trí tracking<select value={position} onChange={e=>{setPosition(+e.target.value);ask(false)}}>
          <option value="251">Giới hạn trên trái · 251</option>
          <option value="253">Giới hạn dưới phải · 253</option>
          <option value="255">Vị trí 1 · 255</option>
          <option value="254">Vị trí 2 · 254 · thử nghiệm</option>
        </select></label>
        {confirm?<>{button('save_tracking','Xác nhận ghi đè '+position,position)}<button onClick={()=>ask(false)}>Hủy</button></>
          :<button disabled={locked} onClick={()=>ask(true)}>Lưu vị trí tracking</button>}
      </div>}
      {toggle('af','AF')}{toggle('backlight','Bù ngược sáng')}
      {range('wb_mode','WB · mã',0,5)}{range('iris','Iris · mã',1,tely?13:12)}
      {range('gain','Gain · mã',0,kind==='obsbot'?7:15)}{range('shutter','Shutter · mã',tely?5:1,tely?21:17)}
      {range('focus','Focus',0,49152)}</div>)}
  </>
}

function Setting({op,label,min,max,initial,send,locked}){
  const [value,edit]=useState(String(initial))
  return <div>
    <label>{label}<input type="number" min={min} max={max} value={value} onChange={e=>edit(e.target.value)}/></label>
    <button aria-label={'Gửi '+label} disabled={locked||!value||!Number.isInteger(+value)||+value<min||+value>max}
      onClick={()=>send(op,+value)}>Gửi</button>
  </div>
}
