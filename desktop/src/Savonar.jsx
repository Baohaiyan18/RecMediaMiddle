import React,{useEffect,useState} from 'react'
import {invoke} from '@tauri-apps/api/core'

// Sony Savonar over the Sony SDK route. Every move has an explicit stop because a pending
// command blocks the next one; a held button could otherwise leave the lens moving.
export function SavonarMotion({send,locked}){
  const [speed,change]=useState(3)
  const jog=(op,label,max)=><div key={op}>
    <span>{label}</span>
    <button disabled={locked} onClick={()=>send(op,-Math.min(speed,max))}>−</button>
    <button disabled={locked} onClick={()=>send(op,Math.min(speed,max))}>+</button>
    <button disabled={locked} onClick={()=>send(op,0)}>Dừng</button>
  </div>
  return <div>
    <label>Tốc độ jog · {speed}<input type="range" min="1" max="8" value={speed} onChange={e=>change(+e.target.value)}/></label>
    {jog('zoom_jog','Zoom Savonar',8)}{jog('focus_jog','Focus Savonar',7)}
    <small>Savonar · thử nghiệm. Bấm Dừng sau mỗi lần chạy.</small>
  </div>
}

const menu=['▲','▼','◀','▶','OK','MENU']
const areas=['Wide','Zone','Center','Flexible spot M','Tracking spot S']
const touch=['Focus + AE','Tracking + AE','Tracking']

export function Savonar({send,locked,range,nic,target,session}){
  const [assign,pick]=useState(1)
  const [x,setX]=useState('500')
  const [y,setY]=useState('500')
  const [forward,setForward]=useState('5004')
  const [relay,open]=useState(null)
  const [note,report]=useState('')
  useEffect(()=>()=>{if(session)invoke('savonar_relay_stop',{token:session}).catch(()=>{})},[session])
  const point=[x,y].every(v=>Number.isInteger(+v)&&+v>=0&&+v<=999&&v!=='')
  async function start(){
    report('')
    try{
      const port=await invoke('savonar_relay',{request:{token:session,device:target.device,version:target.version,
        index:nic.index,local:nic.ip,prefix:nic.prefix,forward:+forward}})
      open(port)
      if(!await send('stream',port)){await invoke('savonar_relay_stop',{token:session});open(null)}
      else report('Nhận RTP tại UDP '+port+' · chuyển tới 127.0.0.1:'+forward)
    }catch(e){report(String(e));open(null)}
  }
  async function stop(){
    await send('stream',0)
    await invoke('savonar_relay_stop',{token:session}).catch(()=>{})
    open(null)
    report('')
  }
  return <div className="savonar">
    <small>Sony Savonar · thử nghiệm theo bản 4.2.0. Kiểm tra kết quả trên thân máy.</small>
    <div><span>Menu</span>{menu.map((label,i)=><button key={i} disabled={locked} onClick={()=>send('menu',i)}>{label}</button>)}</div>
    <div>
      <label>Nút gán<select value={assign} onChange={e=>pick(+e.target.value)}>
        {Array.from({length:9},(_,i)=><option key={i}>{i+1}</option>)}</select></label>
      <button disabled={locked} onClick={()=>send('assign',assign)}>Nhấn nút gán</button>
    </div>
    <div>
      <span>Shutter</span>
      <button disabled={locked} onClick={()=>send('shutter_step',-1)}>Chậm hơn</button>
      <button disabled={locked} onClick={()=>send('shutter_step',1)}>Nhanh hơn</button>
      <button disabled={locked} onClick={()=>send('shutter_kind',0)}>Tốc độ</button>
      <button disabled={locked} onClick={()=>send('shutter_kind',1)}>Góc</button>
    </div>
    {range('shutter_ecs','ECS · Hz × 1000',1000,10000000,50000)}
    <div>
      <span>Vùng lấy nét</span>{areas.map((label,i)=><button key={i} disabled={locked} onClick={()=>send('focus_area',i)}>{label}</button>)}
    </div>
    <div>
      <span>Chạm</span>{touch.map((label,i)=><button key={i} disabled={locked} onClick={()=>send('touch_mode',i)}>{label}</button>)}
      <label>X ‰<input type="number" min="0" max="999" value={x} onChange={e=>setX(e.target.value)}/></label>
      <label>Y ‰<input type="number" min="0" max="999" value={y} onChange={e=>setY(e.target.value)}/></label>
      <button disabled={locked||!point} onClick={()=>send('tap_focus',+x*1000+ +y)}>Chạm lấy nét</button>
      <button disabled={locked} onClick={()=>send('cancel_touch')}>Hủy chạm</button>
    </div>
    <div><span>Tally</span>{['Tắt','Đỏ','Xanh','Vàng'].map((label,i)=><button key={i} disabled={locked} onClick={()=>send('tally',i)}>{label}</button>)}</div>
    <div>
      <span>FR7 / BRC-AM7</span>
      {range('preset_recall','Gọi preset',1,100,1)}
      <button disabled={locked} onClick={()=>send('ptz_reset')}>Reset PTZ</button>
      <button disabled={locked} onClick={()=>send('standby',1)}>Ngủ · FR7</button>
      <button disabled={locked} onClick={()=>send('standby',0)}>Đánh thức · FR7</button>
    </div>
    <div>
      <label>Chuyển RTP tới 127.0.0.1:<input type="number" min="1024" max="65535" value={forward} disabled={!!relay} onChange={e=>setForward(e.target.value)}/></label>
      {relay?<button onClick={stop}>Dừng live RTP</button>
        :<button disabled={locked||!session||!nic||!(+forward>=1024&&+forward<=65535)} onClick={start}>Mở live RTP</button>}
      {!session&&<small>Cần giữ phiên Sony để phát live.</small>}
      {note&&<output>{note}</output>}
    </div>
  </div>
}
