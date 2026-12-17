import IpControls from './IpControls.jsx'
import React,{useEffect,useState} from 'react'

const labels={wb:'WB (K)',iris:'Iris',shutter:'Shutter (1/s)'}
export default function Shading({camera:c,studio,act}){
 const [wb,setWb]=useState(c.wb)
 const [iris,setIris]=useState(c.iris)
 useEffect(()=>{setWb(c.wb);setIris(c.iris)},[c.wb,c.iris,c.link?.updates])
 const [targets,setTargets]=useState([])
 const [fields,setFields]=useState(['wb'])
 const [round,setRound]=useState(false)
 const tally=[studio.lab.pgm===c.id && 'PGM',studio.lab.pvw===c.id && 'PVW'].filter(Boolean)
 const p=studio.copy
 const [dismissed,dismiss]=useState(null)
 const current=p?.source===c.id && p.token!==dismissed
 const matches=current && p.round===round && p.rows.length===targets.length*fields.length &&
   p.rows.every(r=>targets.includes(r.id)&&fields.includes(r.field))
 const writable=matches?p.rows.filter(r=>!r.reason):[]
 const destinations=[...new Set(writable.map(r=>r.id))]
 const sourceChanged=matches && (p.session!==c.session || p.rows.some(r=>
   c[r.field]!==r.source || (r.field==='iris' && c.iris_auto)))
 const blocked=sourceChanged?'Nguồn đã đổi · xem trước lại':
   !c.online?'Mất kết nối nguồn':
   c.pending!=null || c.cue?.cue.kind==='sequence'?'CAM nguồn đang bận':''
 const firstTarget=React.useRef(null)
 const pendingFocus=React.useRef(null)
 function apply(button,row){
   if(blocked || (row==null && !writable.length)) return
   pendingFocus.current={button,row,token:p.token}
   act('apply_copy',{token:p.token,row})
 }
 React.useLayoutEffect(()=>{
   const pending=pendingFocus.current
   if(!pending || pending.button.isConnected) return
   pendingFocus.current=null
   if(!matches || pending.token!==p.token || document.activeElement!==document.body) return
   const target=pending.row==null
     ? document.querySelector('#copy tbody button, #copy [role="status"]')
     : document.getElementById('copy-result-'+pending.row)
   target?.focus()
 },[matches,p])
 const step=!matches?0:p.applied?2:1
 function check(key,title,items,set,ref){
   return <label key={key}><input ref={ref} type="checkbox" checked={items.includes(key)} onChange={e=>set(e.target.checked?[...items,key]:items.filter(x=>x!==key))}/>{title}</label>
 }
 return <>
 <fieldset id="link" tabIndex={-1}><legend>{studio.lab.settings.registry.bindings[c.id]?'ATEM Link · CAM '+c.id:`ATEM Link · ATEM-SIM / input ${c.id} ↔ ${c.serial}`}</legend>
 <IpControls scope="link" studio={studio} camera={c}/>
 <p>{studio.lab.settings.registry.bindings[c.id]?'Tally mô phỏng':'Tally'} · {!studio.lab.switcher?'Tally cũ':tally.join(' · ')||'—'}</p>
 {(!studio.lab.switcher || !c.online) && <p role="status">Dữ liệu cũ · mất {!c.online?'CAM '+c.id:'ATEM'}</p>}
 {c.id===9 ? <p>Generic VISCA · thiếu profile shading</p> :
 <button disabled={!studio.lab.switcher||!c.online} onClick={()=>act('link',{on:!c.link})}>{c.link?'Tắt':'Bật'} Link</button>}
 {c.link?<><label>Panel WB (K)<input type="number" value={wb} onChange={e=>setWb(+e.target.value)}/></label>
 <label>Panel iris<input type="number" value={iris} onChange={e=>setIris(+e.target.value)}/></label>
 <button disabled={c.pending!=null} onClick={()=>act('panel',{wb,iris})}>Gửi từ panel</button>
 <p>ATEM · {c.link.wb} K · iris {c.link.iris} · {c.link.updates} lần cập nhật {c.pending!=null && '· đang chờ camera'}</p>
 <table>
   <caption>Thay đổi đã xác nhận · CAM {c.id}</caption>
   <thead><tr><th>Tham số</th><th>Nguồn</th><th>Yêu cầu</th><th>Đọc lại</th></tr></thead>
   <tbody>{['wb','iris'].map(field=>{
     const requested=c.link['panel_'+field]
     const unit=field==='wb'?' K':''
     return <tr key={field}><th scope="row">{field==='wb'?'WB':'Iris'}</th>
       <td>{requested==null?'CAM '+c.id:'Panel ATEM'}</td>
       <td>{requested==null?'—':requested+unit}</td><td>{c.link[field]+unit}</td></tr>
   })}</tbody>
 </table></>:<p>Chưa đồng bộ · bật Link để đọc lại</p>}
 </fieldset>
 <fieldset id="copy" tabIndex={-1}><legend>Replicate Settings · nguồn CAM {c.id}</legend>
 <p aria-live="polite">{['1 Chọn','2 Xem trước','3 Kết quả'].map((name,i)=>
   <React.Fragment key={name}>{i>0 && ' → '}{step===i?<strong aria-current="step">{name}</strong>:name}</React.Fragment>)}</p>
 <label><input type="checkbox" checked={c.iris_auto} onChange={()=>act('exposure',{auto:!c.iris_auto,shutter:c.shutter})}/>Iris Auto</label>
 <label>Shutter (1/s)<select value={c.shutter} onChange={e=>act('exposure',{auto:c.iris_auto,shutter:+e.target.value})}>
 {[...new Set([50,60,125,130,250,c.shutter])].map(n=><option key={n}>{n}</option>)}</select></label>
 <p>Máy nhận</p>
 {studio.cameras.filter(t=>t.id!==c.id).map((t,i)=>check(t.id,'Đích '+t.id,targets,setTargets,i===0?firstTarget:null))}
 <p>Trường cần sao chép</p>
 {Object.entries(labels).map(([key,label])=>check(key,'Chép '+label,fields,setFields))}
 <label><input type="checkbox" checked={round} onChange={()=>setRound(!round)}/>Cho phép làm tròn</label>
 <button onClick={()=>act('preview',{targets,fields,round})}>Xem trước</button>
 {current && !matches && <p role="status">Lựa chọn đã đổi · cần xem trước lại</p>}
 {matches && <>
 <button onClick={()=>{dismiss(p.token);firstTarget.current.focus()}}>Chỉnh lựa chọn</button>
 {!p.applied && <p id="copy-scope" role="status">{destinations.length?
   destinations.map(id=>'CAM '+id).join(', ')+' · '+writable.length+' trường áp dụng':
   'Không có trường nào có thể áp dụng'} · {p.rows.length-writable.length} trường bỏ qua</p>}
 {blocked && (!p.applied || p.rows.some(r=>r.retry)) && <p id="copy-blocked" role="alert">{blocked}</p>}
 <table>
   <caption>Bản #{p.token} · CAM {c.id} · {targets.length} máy đã chọn</caption>
   <thead><tr><th>Đích · trường</th><th>Nguồn</th><th>Trước</th><th>Dự kiến</th><th>Đọc lại / lý do</th></tr></thead>
   <tbody>{p.rows.map((r,i)=><tr key={i}>
     <th scope="row">CAM {r.id} · {labels[r.field]}</th>
     <td>{r.source}</td><td>{r.before}</td><td>{r.value}</td>
     <td id={'copy-result-'+i} tabIndex={-1} aria-label={r.actual!=null?'CAM '+r.id+' · '+labels[r.field]+' · Đọc lại '+r.actual:undefined}>
       <span id={'copy-value-'+i}>{r.actual??r.reason??'Chờ áp dụng'}</span>
       {r.retry&&<button aria-disabled={!!blocked} aria-describedby={'copy-value-'+i+(blocked?' copy-blocked':'')} onClick={e=>apply(e.currentTarget,i)}>Thử lại CAM {r.id} {r.field}</button>}
     </td>
   </tr>)}</tbody>
 </table>
 {p.applied ? <p role="status" tabIndex={-1}>{p.rows.filter(r=>r.actual!=null).length} đã xác nhận · {p.rows.filter(r=>r.reason&&!r.retry).length} bỏ qua · {p.rows.filter(r=>r.retry).length} cần thử lại</p> :
 <button aria-disabled={!!blocked || !writable.length} aria-describedby={blocked?'copy-blocked':'copy-scope'}
   onClick={e=>apply(e.currentTarget)}>Áp dụng bản #{p.token} · {destinations.length} máy</button>}</>}
 </fieldset></>
}
