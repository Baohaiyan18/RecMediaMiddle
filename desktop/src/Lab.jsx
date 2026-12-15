import IpControls from './IpControls'
import { deviceAt, protocolLabel } from './Cameras'
import Panels from './Panels'
import Shading from './Shading'
import RecordCenter from './RecordCenter'
import Automations from './Automations'
import React, { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

const devices = ['Gamepad','Middle Remote · Direct','Remote Pro · Glue']

export default function Lab({ camera, studio, cameraIds }) {
  const { lab, pro } = studio
  const apcr = lab.settings.registry.apcr_bindings[camera.id]
  const [device, deviceTo] = useState(0)
  const [endpoint, endpointTo] = useState('')
  const [code, codeTo] = useState('')
  const [scan, showScan] = useState(false)
  const [tallyCam, tallyTo] = useState(camera.id)
  const [axis, axisTo] = useState(camera.motion_axis)
  const [limit, limitTo] = useState(camera.motion_limit)
  const [deadband, deadbandTo] = useState(10)
  const [invert, invertTo] = useState(false)
  const [center, centerTo] = useState(0)
  const [buttonSlot, buttonSlotTo] = useState(0)
  const [slot, slotTo] = useState(1)
  const [shading, shadingTo] = useState(true)
  const [position, positionTo] = useState(true)
  const [port, portTo] = useState(null)
  const [error, errorTo] = useState('')
  const [master, setMaster] = useState(false)
  const [zoom, setZoom] = useState(false)
  const [operator, setOperator] = useState(0)
  const mapping = lab.settings.mappings[device]
  useEffect(() => {
    setMaster(mapping.master); setZoom(mapping.zoom); setOperator(mapping.operator)
    deadbandTo(mapping.deadband); invertTo(mapping.invert)
    centerTo(mapping.center); buttonSlotTo(mapping.button_slot)
  }, [device,mapping.master,mapping.zoom,mapping.operator,mapping.deadband,mapping.invert,mapping.center,mapping.button_slot])
  async function act(type, fields = {}, target = camera) {
    errorTo('')
    try { await invoke('lab_action', { id: target.id, session: target.session, action: {type, ...fields} }) }
    catch (e) { errorTo(String(e)) }
  }
  const target = pro && mapping.master ? camera : studio.cameras.find(c => c.id === mapping.cam)
  const owner = mapping.zoom ? target.zoom_owner : target.owner
  const axisName = mapping.zoom ? 'zoom' : target.motion_axis
  const heldAxis = !mapping.zoom && owner>=3 ? studio.panels[owner-3].axis : axisName
  const cue = target.cue?.cue
  const cueConflict = cue && (mapping.zoom ? cue.kind==='zoom' || cue.axes?.[3] : cue.kind!=='zoom')
  const input = (type, fields = {}) => act(type, { device, generation:lab.generations[device], ...fields }, target)
  return <section className="lab"><h2>Thiết bị mô phỏng · CAM {camera.id}</h2>
    {error && <p role="alert">{error}</p>}
    <fieldset id="setup" tabIndex={-1}><legend>Camera và ATEM</legend>
      <button onClick={() => showScan(true)}>Quét thiết bị mô phỏng</button>
      {scan && <><p>{studio.cameras.filter(c=>!lab.settings.registry.bindings[c.id]).map(c=>`${c.serial} · ${c.endpoint} · CAM ${c.id}`).join(' / ')}</p>
        <button onClick={()=>act('swap_bindings')}>Đổi binding CAM 1 ↔ CAM 2</button></>}
      {lab.settings.registry.bindings[camera.id] ? <p>Camera IP · {protocolLabel(deviceAt(studio,camera.id))}</p> : <>
      <label>Endpoint<input placeholder={camera.endpoint} value={endpoint} onChange={e => endpointTo(e.target.value)}/></label>
      <label>Mã ghép (SIM)<input value={code} onChange={e => codeTo(e.target.value)}/></label>
      <button onClick={() => act('pair',{endpoint,code})}>Ghép CAM {camera.id}</button></>}
      <label>Iris đọc lại<select disabled={!camera.online||camera.iris_auto} value={camera.iris} onChange={e => act('iris',{value:+e.target.value})}>
        {Array.from({length:camera.profile.iris_max-camera.profile.iris_min+1},(_,i) => <option key={i}>{i+camera.profile.iris_min}</option>)}</select></label>
      <label>Input ATEM<select value={tallyCam} onChange={e => tallyTo(+e.target.value)}>{studio.cameras.map(c=><option value={c.id} key={c.id}>CAM {c.id}</option>)}</select></label>
      <button onClick={() => act('tally',{program:true},studio.cameras[tallyCam-1])}>Program CAM {tallyCam}</button>
      <button onClick={() => act('tally',{program:false},studio.cameras[tallyCam-1])}>Preview CAM {tallyCam}</button>
      <button onClick={() => act('switcher',{online:!lab.switcher})}>{lab.switcher ? 'Ngắt ATEM' : 'Nối ATEM'}</button>
    </fieldset>
    <section id="controllers" tabIndex={-1}>
      <h1>Motion Control</h1>
      {cameraIds}
      <IpControls studio={studio} camera={camera} scope="motion"/>
      {!apcr && !deviceAt(studio,camera.id) && <div className="motion">
        <div className="card dial"><span>Pan {camera.pan/10}°</span><span>Tilt {camera.tilt/10}°</span></div>
        <div className="card">
          <label>Roll · {camera.roll/10}°<meter min="-180" max="180" value={camera.roll/10}/></label>
          <label>Zoom · {camera.zoom/10}%<meter min="0" max="100" value={camera.zoom/10}/></label>
          <label>{camera.motion_axis} · {camera.speed}%<meter min="-100" max="100" value={camera.speed}/></label>
        </div>
      </div>}
    </section>
    <fieldset id="mapping" tabIndex={-1}><legend>Controller và gimbal</legend>
      {pro && <table>
        <caption>Multi-Operator</caption>
        <thead><tr><th>Controller · Operator</th><th>Đích lệnh mới</th><th>Đang giữ</th></tr></thead>
        <tbody>{lab.settings.mappings.map((m,i)=>{
          const held = studio.cameras.find(c=>c.owner===i || c.zoom_owner===i)
          const zooming = held?.zoom_owner===i
          return <tr key={i}>
            <th scope="row">{devices[i]} · {'ABC'[m.operator]}{!lab.controllers[i] && ' · Mất kết nối'}</th>
            <td>{m.master?'Master':'Fixed ID'} · CAM {m.master?camera.id:m.cam}</td>
            <td>{held ? <>CAM {held.id} · {zooming?'zoom':held.motion_axis} {zooming?held.zoom_speed:held.speed}%</> : 'Không giữ trục'}</td>
          </tr>
        })}</tbody>
      </table>}
      <label>Trục APC-R<select value={axis} onChange={e=>axisTo(e.target.value)}>{['pan','tilt','roll'].map(x=><option key={x}>{x}</option>)}</select></label>
      <label>Giới hạn tốc độ (%)<input type="number" value={limit} min="1" max="100" onChange={e=>limitTo(+e.target.value)}/></label>
      <button onClick={()=>act('usb_setup',{axis,limit})}>Cấu hình USB mô phỏng</button>
      {apcr ? <span>LAN APC-R · Chưa xác minh</span> :
        <button onClick={()=>act('apcr',{online:!camera.apcr_lan})}>{camera.apcr_lan?'Ngắt':'Nối'} LAN APC-R</button>}
      <label>Thiết bị<select aria-label="Thiết bị" value={device} onChange={e => deviceTo(+e.target.value)}>
        {devices.map((name,i) => <option key={i} value={i}>{name}</option>)}</select></label>
      {pro && <><label>Operator<select value={operator} onChange={e=>setOperator(+e.target.value)}>
        {['A','B','C'].map((name,i)=><option key={i} value={i}>{name}</option>)}</select></label>
      <label>Chế độ đích<select value={+master} onChange={e=>setMaster(e.target.value==='1')}>
        <option value="0">Fixed ID</option><option value="1">Master</option></select></label></>}
      <label>Trục điều khiển<select value={+zoom} onChange={e=>setZoom(e.target.value==='1')}>
        <option value="0">Trục APC-R</option><option value="1">Zoom</option></select></label>
      <label>Deadband (%)<input type="number" min="0" max="99" value={deadband} onChange={e => deadbandTo(+e.target.value)}/></label>
      <label><input type="checkbox" checked={invert} onChange={e => invertTo(e.target.checked)}/> Đảo trục</label>
      <label>Tâm trục (%)<input type="number" min="-50" max="50" value={center} onChange={e=>centerTo(+e.target.value)}/></label>
      <label>Nút controller<select value={buttonSlot} onChange={e=>buttonSlotTo(+e.target.value)}>{Array.from({length:9},(_,i)=><option value={i} key={i}>{i ? `Recall slot ${i}` : 'Stop'}</option>)}</select></label>
      <button onClick={() => act('map',{device,master:pro && master,zoom,operator:pro ? operator : 0,deadband,invert,center,button_slot:buttonSlot})}>Gán controller vào CAM {camera.id}</button>
      <button onClick={() => act('controller',{device,online:!lab.controllers[device]})}>{lab.controllers[device] ? 'Rút controller' : 'Nối controller'}</button>
      {studio.cameras.filter(c=>c.owner!=null || c.zoom_owner!=null).map(c=>
        <p key={c.id}>CAM {c.id} · {[[c.owner,c.owner>=3?studio.panels[c.owner-3].axis:c.motion_axis,c.speed],[c.zoom_owner,'zoom',c.zoom_speed]]
          .filter(([id])=>id!=null).map(([id,axis,speed])=>
            axis+' '+speed+'% · '+(id>=3?['VISCA','Canon XC'][id-3]:(pro ? 'Operator '+'ABC'[lab.settings.mappings[id].operator]+' · ' : '')+'controller '+(id+1))).join(' / ')}</p>)}
      {cueConflict && <button onClick={()=>input('axis',{value:50,takeover:true})}>Tiếp quản cue CAM {target.id} · {cue.kind} → controller {device+1} · {axisName} (+50%)</button>}
      {pro && owner!=null && owner!==device && <button onClick={()=>input('axis',{value:50,takeover:true})}>
        Tiếp quản {heldAxis!==axisName && heldAxis+' → '}{axisName} CAM {target.id} · {owner>=3 ? ['VISCA','Canon XC'][owner-3]+' → controller ' : 'controller '+(owner+1)+' → '}{device+1} (+50%)</button>}
      <p>Đích CAM {target.id} · deadband {mapping.deadband}% · {mapping.invert ? 'đảo trục' : 'thuận trục'} · Pan {target.pan/10}° · Tilt {target.tilt/10}° · Roll {target.roll/10}° · tốc độ {target.speed}% · Zoom {target.zoom/10}% · {pro && mapping.master?'Master':'Fixed ID'}</p>
      {[-50,5,50,0].map(value => <button key={value} onClick={() => input('axis',{value})}>{value ? `Input ${value}%` : 'Nhả cần'}</button>)}
      <button onClick={() => input('button')}>Phát nút controller</button>
      {device > 0 && <><button onClick={() => input('encoder',{step:1})}>Encoder + iris</button>
        <output>{device===2?'OLED mô phỏng':'Feedback nút'} · {lab.controllers[device] ? `CAM ${target.id} · Iris ${target.iris} · ${mapping.button_slot ? 'Recall '+mapping.button_slot : 'Stop'}` : 'Remote mất kết nối'}</output></>}
      {apcr ? <span>Gimbal · Chưa xác minh</span> :
        <button onClick={() => act('gimbal',{online:!camera.gimbal})}>{camera.gimbal ? 'Tháo gimbal' : 'Gắn gimbal'} CAM {camera.id}</button>}
    </fieldset>
    <section id="presets" tabIndex={-1}>
      <h1>Camera &amp; Gimbal Presets</h1>
      {cameraIds}
      <IpControls studio={studio} camera={camera} scope="presets"/>
      <div className="card slots">
        <small>{(apcr || deviceAt(studio,camera.id)) ? "Mô phỏng · " : ""}Presets · CAM {camera.id}</small>
        {Array.from({length:8},(_,i)=><button key={i} aria-pressed={slot===i+1}
          title={lab.settings.slots[camera.id+'/'+(i+1)]?'Đã lưu':'Trống'}
          onClick={()=>slotTo(i+1)}>{camera.id}.{i+1}</button>)}
      </div>
    <fieldset><legend>Preset và Companion</legend>
      <label>Slot<select value={slot} onChange={e => slotTo(+e.target.value)}>{Array.from({length:8},(_,i) => <option key={i+1}>{i+1}</option>)}</select></label>
      <label><input type="checkbox" checked={shading} onChange={e => shadingTo(e.target.checked)}/> WB / iris</label>
      <label><input type="checkbox" checked={position} onChange={e => positionTo(e.target.checked)}/> Vị trí gimbal</label>
      <button onClick={() => act('save',{slot})}>Lưu slot {slot}</button>
      <button onClick={() => act('recall',{slot,shading,position})}>Recall CAM {camera.id}</button>
      <button onClick={() => act('stop')}>Stop CAM {camera.id}</button>
      <button onClick={() => invoke('open_companion').then(portTo).catch(e => errorTo(String(e)))}>Mở TCP mô phỏng</button>
      {port && <output>127.0.0.1:{port}</output>}
    </fieldset>
    </section>
    {pro && <>
    <Panels camera={camera} studio={studio} act={act}/>
    <Automations camera={camera} studio={studio} act={act}/>
    <Shading camera={camera} studio={studio} act={act}/>
    <RecordCenter camera={camera} studio={studio} act={act}/>
    </>}
  </section>
}
