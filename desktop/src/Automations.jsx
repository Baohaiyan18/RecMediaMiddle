import IpControls from './IpControls.jsx'
import React, { useRef, useState } from 'react'

const defaults = {
  sequence:{kind:'sequence',slots:[1],hold:1,speed:50},
  zoom:{kind:'zoom',reverse:false,seconds:10,rest:1,speed:50},
  shake:{kind:'shake',axes:[true,false,false,false],amplitude:10,speed:30}
}

export default function Automations({camera,studio,act}) {
  const [bank,select]=useState(1)
  const saved=i=>studio.lab.settings.cues[camera.id+'/'+i]??defaults.sequence
  const [cue,set]=useState(()=>saved(1))
  const errors=[]
  const invalidSlots=cue.kind==='sequence' && (cue.slots.length>64 || cue.slots.some(n=>!Number.isInteger(n)||n<1||n>8))
  if(invalidSlots) errors.push('Thứ tự preset cần 1–64 bước, mỗi slot là số nguyên 1–8')
  if(cue.kind==='shake' && !cue.axes.some(Boolean)) errors.push('Chọn ít nhất một trục')
  function field(key,label,min,max){
    const invalid=!Number.isInteger(cue[key]) || cue[key]<min || cue[key]>max
    if(invalid) errors.push(label+' cần số nguyên '+min+'–'+max)
    return <label>{label}<input type="number" min={min} max={max} value={cue[key]}
      aria-invalid={invalid} aria-describedby={invalid?'cue-errors':undefined}
      onChange={e=>set({...cue,[key]:e.target.value===''?'':+e.target.value})}/></label>
  }
  const run=camera.cue
  const stop=useRef(null)
  const stored=studio.lab.settings.cues[camera.id+'/'+bank]
  const savedCue=stored && Object.keys(cue).every(k=>JSON.stringify(stored[k])===JSON.stringify(cue[k]))
  const step=run?.bank===bank && cue.kind==='sequence' && JSON.stringify(run.cue.slots)===JSON.stringify(cue.slots) ? run.step : 0
  const missing=[]
  if(savedCue && !run && cue.kind==='sequence'){
    if(camera.iris_auto) missing.push('Iris khóa Auto')
    for(const slot of new Set(cue.slots)){
      if(!studio.lab.settings.slots[camera.id+'/'+slot]) missing.push('Slot '+slot+' trống')
    }
  }
  if(!camera.online) missing.push('Mất kết nối')
  if(savedCue && !run && camera.pending!=null) missing.push('Chờ phản hồi #'+camera.pending)
  if(cue.kind!=='zoom'){
    if(!camera.apcr_lan) missing.push('Cần kết nối LAN APC-R')
    if(!camera.gimbal) missing.push('Cần gimbal')
  }
  if((cue.kind==='zoom'||cue.axes?.[3])&&!camera.motor) missing.push('Cần zoom motor')
  function move(i,j){
    const slots=[...cue.slots]
    ;[slots[i],slots[j]]=[slots[j],slots[i]]
    set({...cue,slots})
  }
  return <fieldset id="cues" tabIndex={-1}><legend>Automations · CAM {camera.id}</legend>
    <label>Bank<select value={bank} onChange={e=>{select(+e.target.value);set(saved(+e.target.value))}}>
      {[1,2,3,4,5,6,7].map(i=><option key={i}>{i}</option>)}</select></label>
    <label>Loại cue<select value={cue.kind} onChange={e=>set(defaults[e.target.value])}>
      <option value="sequence">Preset Sequence</option><option value="zoom">Zoom Loop</option><option value="shake">Camera Shake</option>
    </select></label>
    {field('speed','Tốc độ cue (%)',1,100)}
    {cue.kind==='sequence' && <>
      <label>Thứ tự preset<input aria-invalid={invalidSlots} aria-describedby={invalidSlots?'cue-errors':undefined}
        value={cue.slots.map(n=>n||'').join(',')} onChange={e=>set({...cue,slots:e.target.value.split(',').map(Number)})}/></label>
      {field('hold','Giữ (s)',0,60)}
      {cue.slots.length>1 && cue.slots.length<=64 && <table>
        <caption>Thứ tự trong bank {bank}</caption>
        <thead><tr><th>Bước</th><th>Slot</th><th>Đổi thứ tự</th></tr></thead>
        <tbody>{cue.slots.map((slot,i)=><tr key={i} aria-current={step===i+1?'step':undefined}>
          <th scope="row">{i+1}</th><td>{slot||'—'} {step===i+1&&<strong>Đang chạy</strong>}</td>
          <td><button disabled={!i} aria-label={'Lên bước '+(i+1)} onClick={()=>move(i,i-1)}>↑ Lên</button>
          <button disabled={i===cue.slots.length-1} aria-label={'Xuống bước '+(i+1)} onClick={()=>move(i,i+1)}>↓ Xuống</button></td>
        </tr>)}</tbody>
      </table>}</>}
    {cue.kind==='zoom' && <>
      {field('seconds','Vòng (s)',1,60)}{field('rest','Nghỉ (s)',0,60)}
      <label><input type="checkbox" checked={cue.reverse} onChange={()=>set({...cue,reverse:!cue.reverse})}/>Thu nhỏ trước</label></>}
    {cue.kind==='shake' && <>{field('amplitude','Biên độ (0,1° / 0,1%)',1,100)}
      {['Pan','Tilt','Roll','Zoom'].map((axis,i)=><label key={axis}><input type="checkbox" checked={cue.axes[i]} onChange={()=>set({...cue,axes:cue.axes.map((v,j)=>i===j?!v:v)})}/>{axis}</label>)}</>}
    {savedCue&&cue.kind==='sequence'&&<IpControls key={bank} scope="sequence" {...{studio,camera,cue}}/>}
    <button onClick={()=>act('motor',{online:!camera.motor})}>{camera.motor?'Tháo':'Gắn'} zoom motor</button>
    {!!errors.length&&<span id="cue-errors" role="alert">CAM {camera.id} · bank {bank} · {errors.join(' · ')}</span>}
    <button aria-disabled={!!errors.length} aria-describedby={errors.length?'cue-errors':undefined}
      onClick={()=>{if(!errors.length) act('save_cue',{cue,bank})}}>Lưu cue</button>
    <button disabled={!!run || !savedCue}
      aria-disabled={missing.length?true:undefined} aria-describedby={missing.length?'cue-requirements':undefined}
      onBlur={e=>{if(e.currentTarget.disabled) stop.current.focus()}} onClick={()=>{if(!missing.length) act('start_cue',{bank})}}>Start cue</button>
    {!!missing.length&&<span id="cue-requirements" role="alert">CAM {camera.id} · {missing.join(' · ')}</span>}
    <button ref={stop} onClick={()=>act('stop_cue')}>Stop cue CAM {camera.id}</button>
    {studio.cameras.filter(c=>c.cue && c.id!==camera.id).map(c=>
      <button key={c.id} onClick={()=>{stop.current.focus();act('stop_cue',{},c)}}>Stop cue CAM {c.id}</button>)}
    <div>{studio.cameras.map(({id,cue:r})=><div key={id}>
      <span role="status" aria-atomic="true">{r&&<>CAM {id} · {r.cue.kind} · bank {r.bank} · bước {r.step}{r.cue.slots && '/'+r.cue.slots.length+' · slot '+r.cue.slots[r.step-1]}</>}</span>
      {r&&<> · {r.resting?'nghỉ':'chạy'} {(r.remaining_ms/1000).toFixed(1)} s · giữ {r.cue.kind==='sequence'?'pan, tilt, roll':r.cue.kind==='zoom'?'zoom':['pan','tilt','roll','zoom'].filter((_,i)=>r.cue.axes[i]).join(', ')}</>}
    </div>)}</div>
  </fieldset>
}
