import React,{useEffect,useRef,useState} from 'react'
import {invoke} from '@tauri-apps/api/core'
import {listen} from '@tauri-apps/api/event'
import {syncRoutes,supports,toCamera,coalesce,fields} from './atem-sync.mjs'

const names={wb:'WB · K',iris:'Iris %',focus:'Focus %',zoom:'Zoom %'}
const limits={wb:[2500,10000,5600],iris:[0,100,50],focus:[0,100,50],zoom:[0,100,50]}

// Continuous two-way link: ATEM panel changes go to the camera on the chosen route, and values
// the camera accepted are written back to the ATEM (zoom and focus only when feedback is on).
export default function AtemSync({target,nic,routes,ip,input}){
  const choices=routes.filter(r=>syncRoutes.includes(r))
  const [route,choose]=useState(choices[0])
  const [token,open]=useState(null)
  const [armed,arm]=useState(false)
  const [feedback,setFeedback]=useState({zoom:true,focus:true})
  const [values,setValues]=useState({})
  const [log,setLog]=useState([])
  const [error,fail]=useState('')
  const [draft,edit]=useState(()=>Object.fromEntries(fields.map(f=>[f,String(limits[f][2])])))
  const relay=['companion','external'].includes(route)
  const ready=!!nic&&!!ip&&Number.isInteger(+input)&&+input>=1&&+input<=40&&!!route
  const live=useRef({})
  live.current={route,feedback,token}
  const note=text=>setLog(l=>[new Date().toLocaleTimeString()+' · '+text,...l].slice(0,8))

  async function camera(field,value){
    const mapped=toCamera(live.current.route,field,value)
    if(!mapped)return false
    const [op,v]=mapped
    await invoke('panel_command',{request:{...target,gimbal:false,nic:relay?null:nic,route:live.current.route,op,value:v,user:'',password:''}})
    return true
  }
  async function atem(field,value,tint=0){
    const {token}=live.current
    if(!token)return
    await invoke('atem_link_send',{token,op:field,value,tint})
  }

  useEffect(()=>{
    if(!token)return
    let off=null, closed=false
    const queue=coalesce(async(field,value)=>{
      try{
        if(await camera(field,value)){note('ATEM → camera · '+names[field]+' '+value);setValues(v=>({...v,[field]:value}))}
      }catch(e){note('Camera từ chối '+names[field]+' · '+e)}
    })
    listen('atem-link',({payload:p})=>{
      if(closed||p.token!==token)return
      if(p.type==='lost'){fail('Mất liên kết ATEM. Bật lại để đọc lại trạng thái.');queue.close();open(null);return}
      if(p.type==='change'&&supports(live.current.route,p.field))queue.push(p.field,p.value)
    }).then(f=>{if(closed)f();else off=f})
    return ()=>{closed=true;queue.close();off?.();invoke('atem_link_stop',{token}).catch(()=>{})}
  },[token])

  async function start(){
    fail('')
    const id=crypto.randomUUID()
    try{
      const state=await invoke('atem_link_start',{request:{token:id,cam:target.cam,device:target.device,version:target.version,
        index:nic.index,local:nic.ip,prefix:nic.prefix,ip,input:+input}})
      const read={}
      if(Array.isArray(state.wb))read.wb=state.wb[0]
      for(const f of ['iris','focus','zoom'])if(Number.isInteger(state[f]))read[f]=state[f]
      setValues(read)
      open(id)
      note('Đã mở liên kết input '+input)
    }catch(e){fail(String(e))}
  }
  // Camera-side change from this panel. Write to the camera first, then mirror to the ATEM.
  async function write(field){
    const value=+draft[field]
    fail('')
    try{
      if(!await camera(field,value))return
      setValues(v=>({...v,[field]:value}))
      if(field==='wb'||field==='iris'||feedback[field]){await atem(field,value);note('Camera → ATEM · '+names[field]+' '+value)}
    }catch(e){fail(String(e))}
  }
  return <div className="atem-sync">
    <label>Đường điều khiển camera<select value={route??''} disabled={!!token} onChange={e=>choose(e.target.value)}>
      {choices.map(r=><option key={r} value={r}>{r}</option>)}
    </select></label>
    {!choices.length&&<small>Loại camera này chưa có đường điều khiển hỗ trợ đồng bộ.</small>}
    <label><input type="checkbox" checked={armed} disabled={!ready} onChange={e=>{arm(e.target.checked);if(!e.target.checked)open(null)}}/>Đã đối chiếu ATEM, input và camera</label>
    {token?<button onClick={()=>open(null)}>Tắt đồng bộ hai chiều</button>
      :<button disabled={!armed||!ready||!choices.length} onClick={start}>Bật đồng bộ hai chiều liên tục</button>}
    <label><input type="checkbox" checked={feedback.zoom} onChange={e=>setFeedback(f=>({...f,zoom:e.target.checked}))}/>Phản hồi zoom về ATEM</label>
    <label><input type="checkbox" checked={feedback.focus} onChange={e=>setFeedback(f=>({...f,focus:e.target.checked}))}/>Phản hồi focus về ATEM</label>
    {error&&<p role="alert">{error}</p>}
    {token&&<table>
      <caption>Đồng bộ · CAM {target.cam} ↔ input {input}</caption>
      <thead><tr><th>Tham số</th><th>Giá trị cuối</th><th>Gửi từ camera</th></tr></thead>
      <tbody>{fields.filter(f=>supports(route,f)).map(f=><tr key={f}>
        <th scope="row">{names[f]}</th><td>{values[f]??'—'}</td>
        <td><input type="number" aria-label={names[f]} min={limits[f][0]} max={limits[f][1]} value={draft[f]} onChange={e=>edit(d=>({...d,[f]:e.target.value}))}/>
          <button disabled={!Number.isInteger(+draft[f])||+draft[f]<limits[f][0]||+draft[f]>limits[f][1]} onClick={()=>write(f)}>Gửi</button></td>
      </tr>)}</tbody>
    </table>}
    {log.length>0&&<ul aria-label="Nhật ký đồng bộ">{log.map((l,i)=><li key={i}>{l}</li>)}</ul>}
    <small>Thử nghiệm · ATEM xác nhận đã nhận lệnh, kết quả cuối cùng cần kiểm tra trên camera.</small>
  </div>
}
