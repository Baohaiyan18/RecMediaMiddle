import React from 'react'
import RouteDetails from './RouteDetails'

export default function Panels({studio,camera,act}){
 return studio.panels.map((p,i)=>{
  const xc=!!i
  const name=xc?'Canon XC':'VISCA'
  const target=studio.cameras[p.cam-1]
  const send=(command,value=0)=>act('panel_input',{xc,generation:p.generation,command,value},target)
  return <fieldset key={name} id={xc?'xc':'visca'} tabIndex={-1}><legend>{name} · panel mô phỏng {xc&&'CR-N400'}</legend>
    <button aria-describedby={!p.online && target ? 'panel-status-'+i : undefined}
      onClick={()=>act('panel_session',{xc,online:true})}>Gán {name} vào CAM {camera.id}</button>
    <RouteDetails name={name}>
      <p>Panel mô phỏng · {p.online?'Đã kết nối':'Đã ngắt'} · Phiên {p.generation}</p>
      {target ? <>
        <p>{p.online?'Đích':'Đích cuối'} · CAM {target.id} · {target.serial} · {target.endpoint}</p>
        <p>{target.online?'Camera online':'Mất điều khiển'} · Lệnh cuối {p.last}</p>
      </> : <p>Chưa gán CAM</p>}
    </RouteDetails>
    <div id={'panel-status-'+i} role="status">
      {!p.online && target && name+' · Đã ngắt · CAM '+p.cam}
      {p.online && !target.online && name+' · Panel online · CAM '+p.cam+' offline · '+target.serial+' · lệnh '+p.last}
    </div>
    {p.online&&<>
      <button onClick={e=>{
        const assign=e.currentTarget.closest('fieldset').querySelector('button')
        assign.focus()
        assign.scrollIntoView({block:'center'})
        act('panel_session',{xc,online:false},target)
      }}>Ngắt {name}</button>
      {target.online && <p>Panel online · CAM {p.cam} online · {target.serial} · lệnh {p.last}</p>}
      {['pan','tilt','zoom',...(xc?['focus','iris']:['blue','red'])].map(key=>
        <span key={key}>{key==='blue'?'Blue Gain → WB':key==='red'?'Red Gain → Tint':key}
          {[-50,50].map(v=><button key={v} disabled={!target.online} title={name+' · CAM '+p.cam+' · '+key+' '+v} aria-label={name+' '+key+' '+v} onClick={()=>send(key,v)}>{v>0?'+':'−'}</button>)}</span>)}
      <button disabled={!target.online} onClick={()=>send('stop')}>Stop {name} CAM {p.cam}</button>
      <button disabled={!target.online} onClick={()=>send('enquiry')}>Enquiry {name}</button>
      <p>{!target.online && 'Dữ liệu cũ · '}Pan {target.pan/10}° · Tilt {target.tilt/10}° · Zoom {target.zoom/10}% · Focus {target.focus/10}% · WB {target.wb} K · Tint {target.tint} · Iris {target.iris}</p>
    </>}
  </fieldset>
 })
}
