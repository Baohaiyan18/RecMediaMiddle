import React, { useEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import {IpStick,IpSequence,IpZoomLoop,IpShake} from './IpMotion.jsx'
import {zoomPlan,shakePlan} from './cue-ip.mjs'
import ApcrMotion from './ApcrMotion.jsx'
import {Savonar,SavonarMotion} from './Savonar.jsx'
import AtemSync from './AtemSync.jsx'

const routes = {
  atem:'ATEM · UDP 9910', sync:'ATEM ↔ camera · hai chiều liên tục',
  apcr_v2: 'APC-R · Motion và telemetry V2',
  apcr_status: 'APC-R · LAN và CAN trực tiếp',
  tracking: 'Tracking Telycam · HTTP', rest: 'Tail 2 · HTTP',
  52381: 'VISCA · UDP 52381', 1259: 'VISCA · UDP 1259',
  ccapi:'Canon CCAPI · HTTP 8080', lumix:'LUMIX CGI · HTTP 80',
  bmd:'Blackmagic REST · HTTP 80', zcam:'Z CAM E2 · HTTP 80',
  bird:'BirdDog REST · HTTP 8080', legacy:'Sony CGI · thử nghiệm',
  xc: 'Canon XC · HTTP 80', aw: 'Panasonic AW · HTTP 80',
  p2: 'CX · P2 TCP', sdk: 'Sony SDK',
  companion: 'Middle Control · TCP 11580', external: 'Middle Control · TCP 11584'
}
function paths(kind, scope) {
  if(scope==='link')return kind==='blackmagic'?['atem','sync']:['sync']
  if(scope==='sequence')return paths(kind,'presets')
  if(scope==='zoom')return paths(kind,'motion').filter(r=>zoomPlan(r,{}))
  if(scope==='shake')return paths(kind,'motion').filter(r=>shakePlan(r,{axes:[true,true,true,true]}))
  const direct=[]
  if (kind==='telycam' && ['camera','record'].includes(scope)) direct.push('tracking')
  if (kind==='obsbot') direct.push('rest')
  if (['obsbot','aida','telycam'].includes(kind) && scope!=='record') direct.push('52381','1259')
  if (kind==='sony' && scope!=='presets') direct.push('sdk')
  if (kind==='panasonic-aw-cx' && ['camera','record'].includes(scope)) direct.push('p2')
  if (kind==='canon') direct.push('xc')
  if (kind==='blackmagic' && scope!=='presets') direct.push('bmd')
  if (kind==='z-cam' && ['camera','record'].includes(scope)) direct.push('zcam')
  if (kind==='birddog' && scope==='presets') direct.push('bird')
  if (['camera','record'].includes(scope) && kind==='canon-eos-r') direct.push('ccapi')
  if (scope==='record' && kind==='lumix') direct.push('lumix')
  if (kind==='panasonic-aw-cx' && scope!=='record') direct.push('aw')
  const options=[...direct,'companion','external']
  if(scope!=='record' && ['ptzoptics','visca_ip','birddog'].includes(kind)) options.push('1259','52381')
  if(scope==='camera' && ['sony-legacy','sony'].includes(kind)) options.push('legacy')
  if(kind==='apcr' && scope==='motion') options.push('apcr_status','apcr_v2')
  return options
}
const identity = i => i.index+'@'+i.ip+'/'+i.prefix
export default function IpControls({studio,camera,scope,cue}) {
  const reg=studio.lab.settings.registry
  const cam=camera.id
  const ids=[reg.bindings[cam]]
  if (['motion','presets'].includes(scope)||(scope==='sequence'&&cue?.kind==='shake')) ids.push(reg.apcr_bindings[cam])
  return ids.map((id,index)=>{
    const device=reg.devices[id]
    if (!device) return null
    return <Panel key={[scope,cam,id,reg.version,index].join('/')} device={device} scope={scope} cue={cue}
      target={{device:id,cam,gimbal:index===1,version:reg.version}}/>
  })
}

function Panel({device,scope,target,cue}) {
  const [ip,setIp]=useState('')
  const [input,setInput]=useState(target.cam)
  const options=paths(device.kind,scope==='sequence'&&cue&&cue.kind!=='sequence'?cue.kind:scope)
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
        {options.map(k=><option key={k} value={k}>{scope==='record'&&k==='tracking'?'Telycam · Ghi hình HTTP':routes[k]}</option>)}
      </select></label>
      {!relay && <>
        <button disabled={loading} onClick={refresh}>Đọc card mạng</button>
        <label>Card gửi lệnh<select value={nic?identity(nic):''} onChange={e=>select(cards.find(i=>identity(i)===e.target.value))}>
          <option value="">Chọn card</option>
          {cards.map(i=><option key={identity(i)} value={identity(i)}>{i.name} · {i.ip}/{i.prefix}</option>)}
        </select></label>
      </>}
    </div>
    {(route==='atem'||route==='sync')&&<div>
      <label>IPv4 ATEM<input value={ip} onChange={e=>setIp(e.target.value)}/></label>
      <label>Input vật lý<input type="number" min="1" max="40" value={input} onChange={e=>setInput(e.target.value)}/></label>
      <small>Đối chiếu dây và số input. ATEM không xác minh IP camera.</small>
    </div>}
    {!relay && notice && <p role="alert">{notice}</p>}
    {relay && <small>Ứng dụng Middle Control trên máy này chọn thiết bị theo số CAM. Hãy đối chiếu cả camera và gimbal trước khi gửi.</small>}
    {route==='sync'
      ? <AtemSync key={nic?identity(nic):''} {...{nic,target,ip,input}} routes={paths(device.kind,'camera')}/>
      : route==='apcr_v2'
      ? <ApcrMotion key={nic?identity(nic):''} nic={nic} target={target}/>
      : <Actions key={JSON.stringify([route,nic&&identity(nic),ip,input,cue])} {...{route,nic,scope,relay,target,cue,ip,input,kind:device.kind}}/>}
  </div>
}

function Actions({route,nic,scope,relay,target,kind,cue,ip,input}) {
  const [tint,changeTint]=useState('0')
  const atem=route==='atem'
  const [armed,arm]=useState(false)
  const [user,setUser]=useState('')
  const [saved,useSaved]=useState(false)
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
  const ready=relay||!!nic&&(!atem||!!ip&&Number.isInteger(+input)&&+input>=1&&+input<=40)
  const locked=!ready||!armed||busy||!!(route==='atem'&&(!tint||!Number.isInteger(+tint)||Math.abs(+tint)>50))
  const monitor=route==='apcr_status'
  const tracking=route==='tracking'
  const rest=route==='rest'
  const lens=route==='aw'||route==='xc'
  const sdk=route==='sdk'
  const tely=kind==='telycam'
  const poll=!relay&&!monitor&&!sdk&&!tracking&&route!=='p2'
  const visca=['52381','1259'].includes(route)
  async function send(op,value=0) {
    const account=op==='remember'||op==='forget'
    if (pending.current || !ready || (!account&&op!=='status'&&!armed)) return
    pending.current=true
    setBusy(true)
    ask(false)
    fail('')
    if(!live) report('')
    setPassword('')
    try {
      const request={...target,nic,route,user,password,op,value,saved_password:saved}
      if (tracking&&scope==='record'&&op==='status') request.op='record_status'
      if(atem)request.switcher={ip,input:+input,tint:op==='wb'?+tint:0}
      if (account) {
        report(await invoke('panel_command',{request}))
        useSaved(op==='remember')
        return
      }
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
        return true
      } finally {
        if(session && session!==owner.current) await invoke('close_sony',{token:session})
      }
    } catch(e) {
      report('')
      fail(String(e))
      if (!poll || op!=='status') watch(false)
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
    const timer=setTimeout(()=>send('status'),poll?(error?5000:2000):monitor?2000:400)
    return ()=>clearTimeout(timer)
  },[live,busy,monitor,poll,error])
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
      <label>Tài khoản<input disabled={connected||busy} value={user} onChange={e=>{setUser(e.target.value);useSaved(false);setPassword("")}} autoComplete="off"/></label>
      <label>Mật khẩu<input disabled={connected||busy||saved} type="password" value={password} onChange={e=>setPassword(e.target.value)} autoComplete="off"/></label>
      <label><input type="checkbox" checked={saved} disabled={!user||connected||busy} onChange={e=>{useSaved(e.target.checked);setPassword('')}}/>Dùng mật khẩu Windows đã lưu</label>
      <button disabled={!ready||!user||!password||connected||busy} onClick={()=>send('remember')}>Lưu mật khẩu Windows</button>
      <button disabled={!ready||!user||!saved||connected||busy} onClick={()=>send('forget')}>Xóa mật khẩu Windows</button>
      <small>{tracking?'HTTP không mã hóa · chỉ dùng trong LAN tin cậy. ':''}{session?'Bỏ chọn để đóng phiên trước khi chuyển panel.':saved?'Theo IP và tài khoản đã chọn.':'Mật khẩu dùng một lần.'}</small>
    </div>}
    <div>
      <label><input type="checkbox" checked={armed} disabled={!ready||busy} onChange={e=>{arm(e.target.checked);ask(false);if(!e.target.checked){setSession(null);markConnected(false)}}}/>
        Đã đối chiếu {relay?'CAM '+target.cam+' trong Middle Control':atem?'ATEM và input':'IP và thiết bị'}</label>
      {scope!=='sequence'&&(relay||tracking||poll)&&<button disabled={busy||!ready} onClick={()=>send('status')}>Đọc trạng thái</button>}
      {poll&&scope!=='sequence'&&<label><input type="checkbox" disabled={!ready} checked={live} onChange={e=>watch(e.target.checked)}/>Theo dõi trạng thái · tự đọc lại khi mất mạng</label>}
      {relay&&scope==='motion'&&<label><input type="checkbox" checked={live} onChange={e=>watch(e.target.checked)}/>Theo dõi telemetry</label>}
    </div>
    {busy&&!live&&<small role="status">Đang chờ thiết bị…</small>}
    {error&&<p role="alert">{error}</p>}
    {result&&<output>{result}</output>}
    {scope==='link'&&<div>
      <label>Tint<input type="number" min="-50" max="50" value={tint} onChange={e=>changeTint(e.target.value)}/></label>
      {range('wb','WB · K',2500,10000,5600)}
      {range('iris','Iris mở %',0,100,50)}{range('focus','Vị trí nét %',0,100,50)}{range('zoom','Vị trí zoom %',0,100,50)}
    </div>}
    {scope==='sequence'&&armed&&!live&&cue.kind==='sequence'&&<IpSequence {...{cue,send,locked}} limit={rest?3:8}/>}
    {scope==='sequence'&&armed&&!live&&cue.kind==='zoom'&&zoomPlan(route,cue)&&<IpZoomLoop {...{cue,send,locked}} plan={zoomPlan(route,cue)}/>}
    {scope==='sequence'&&armed&&!live&&cue.kind==='shake'&&(shakePlan(route,cue)
      ?<IpShake {...{send,locked}} plan={shakePlan(route,cue)}/>:<small>Đường này không hỗ trợ trục đã chọn.</small>)}
    {scope==='motion'&&armed&&!live&&(lens||visca)&&<IpStick send={send} armed={armed} step={route==='xc'?100:16}/>}
    {scope==='record'&&<div>{sdk&&<small>FX6</small>}{tracking&&<small>Ghi hình Telycam · kiểm tra thẻ nhớ và trạng thái trên máy.</small>}{button('record','Bắt đầu ghi IP',1)}{button('record','Dừng ghi IP')}</div>}
    {scope==='presets'&&<div>
      {relay&&<small>Preset chung của CAM trong Middle Control</small>}
      <label>Preset thiết bị<select value={slot} onChange={e=>{pick(+e.target.value);ask(false)}}>
        {Array.from({length:rest?3:8},(_,i)=><option key={i}>{i+1}</option>)}
      </select></label>
      {button('recall','Gọi preset',slot)}
      {route==='xc'&&<small>Ghi tất cả thông số của preset XC. Kiểm tra tốc độ gọi preset trên máy.</small>}
      {(confirm?<>{button('save','Xác nhận ghi đè '+slot,slot)}<button onClick={()=>ask(false)}>Hủy</button></>
        :<button disabled={locked} onClick={()=>ask(true)}>Lưu preset</button>)}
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
    </div>:lens||route==='bmd'?<div>
      {lens&&['step_pan','step_tilt'].map((op,i)=>{
        const step=route==='aw'?16:100
        return <React.Fragment key={op}>{button(op,(i?'Tilt':'Pan')+' −',-step)}{button(op,(i?'Tilt':'Pan')+' +',step)}</React.Fragment>
      })}
      {range('zoom','Vị trí zoom %',0,100,50)}
    </div>:sdk?<div>{button('center','Về giữa · FR7 / BRC-AM7')}<SavonarMotion {...{send,locked}}/></div>:rest?range('zoom','Zoom × 0,1',10,50):<div>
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
    </div>:route==='legacy'?<div>
      <small>Chỉ dùng với máy hỗ trợ Sony SRG CGI. Kiểm tra từng chế độ sau khi đổi.</small>
      {toggle('af','AF')}{toggle('auto_wb','Auto WB')}{toggle('auto_exp','Phơi sáng tự động')}
    </div>
    :route==='bmd'?<div>
      {range('wb','WB · K',2500,10000,5600)}{range('tint','Tint',-50,50,0)}
      {range('iris','Vị trí iris %',0,100,50)}{range('focus','Vị trí nét %',0,100,50)}
      {button('af','AF một lần')}{button('wb_auto','WB tự động')}
    </div>:route==='zcam'||route==='ccapi'?<div>
      <small>Lùi hoặc tiến một mục theo danh sách của camera.</small>
      {['iso','wb',...(route==='ccapi'?['av','tv']:['iris'])].map(k=><React.Fragment key={k}>
        {button(k,k.toUpperCase()+' trước',-1)}{button(k,k.toUpperCase()+' tiếp',1)}
      </React.Fragment>)}
      {route==='zcam'&&<>{button('af','AF một lần')}{button('focus_step','Nét −',-1)}{button('focus_step','Nét +',1)}</>}
    </div>:lens?<div>
      {toggle('af','AF')}
      {range('focus','Vị trí nét %',0,100,50)}
      {toggle('auto_iris','Auto iris')}{toggle('auto_shutter','Auto shutter')}
      {route==='aw'?<>
        {range('iris','Vị trí iris %',0,100,50)}{range('gain','Gain · dB',-6,12,0)}
        {toggle('shutter_on','Shutter')}
        {['AWB A','AWB B','3200 K','5600 K','VAR'].map((s,i)=>button('wb_mode',s,i))}
      </>:<>
        {button('wb_auto','WB tự động')}{toggle('auto_exp','Phơi sáng tự động')}{toggle('auto_gain','Auto gain')}
        {range('iris','Khẩu × 100',100,3200,280)}{range('gain','Gain × 10',-60,420,0)}
        {range('shutter','Shutter · 1/s',1,10000,60)}
        {[0,400,1600,6400].map(n=>button('nd','ND '+n,n))}
      </>}
    </div>:sdk?<div>{auto.map(([op,label])=>toggle(op,label))}{range('iris','Khẩu × 10',10,220,28)}{range('iso','ISO · trừ FX6',100,102400,800)}
      <Savonar {...{send,locked,nic,target,session}} range={range}/></div>
    :route==='p2'?<div>{toggle('af','AF')}{toggle('auto_iris','Auto iris')}{toggle('shutter_on','Shutter')}{toggle('auto_gain','Auto gain')}</div>
    :rest?<div>{toggle('af','AF')}{toggle('only_me','Only Me')}{toggle('human_track','Theo dõi người')}{['Toàn cảnh','Khuôn mặt','Tiền cảnh'].map((s,i)=>button('track_mode',s,i))}{range('focus','Focus %',0,100)}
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
      {kind==='aida'&&<small>Đọc trạng thái để xem bảng mã trên máy. Nhập mã theo hệ thập phân.</small>}
      {toggle('af','AF')}{toggle('backlight','Bù ngược sáng')}
      {range('wb_mode','WB · mã',0,5)}{range('iris','Iris · mã',kind==='aida'?0:1,tely||kind==='aida'?13:12,1)}
      {range('gain','Gain · mã',0,kind==='obsbot'?7:15)}{range('shutter','Shutter · mã',tely?5:1,tely||kind==='aida'?21:17)}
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
