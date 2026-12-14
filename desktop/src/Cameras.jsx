import React, { useEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { invoke } from '@tauri-apps/api/core'
import types from './camera-types.json'

export function deviceAt(studio, cam) {
  const { devices, bindings } = studio.lab.settings.registry
  return devices[bindings[cam]]
}

export default function Cameras({ studio }) {
  const [editing, open] = useState(null)
  const { devices } = studio.lab.settings.registry
  return <>
    <strong>APC-R devices</strong>
    <button disabled title="Chưa hỗ trợ APC-R qua IP">＋<span>Add APC-R by IP…</span></button>
    <strong>Cameras</strong>
    <button title="Add by IP…" aria-label="Add by IP…" onClick={()=>open(0)}>＋<span>Add by IP…</span></button>
    {Object.entries(devices).map(([id,d])=>
      <button key={id} title={d.name+' · '+d.ip} onClick={()=>open(Number(id))}>
        <span className="glyph" aria-hidden="true">&#xe722;</span><span>{d.ip}</span>
      </button>)}
    {(editing===0 || devices[editing]) && createPortal(<Editor key={editing} id={editing} studio={studio} open={open}/>, document.body)}
  </>
}

function Editor({ id, studio, open }) {
  const dialog = useRef(null)
  const { devices, bindings, version } = studio.lab.settings.registry
  const device = devices[id]
  const [ip, setIp] = useState(device?.ip ?? '')
  const [kind, setKind] = useState(device?.kind ?? types[0].code)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [confirm, setConfirm] = useState(null)
  const assigned = studio.cameras.find(c=>bindings[c.id]===id)
  const duplicate = Object.keys(devices).find(k=>Number(k)!==id && devices[k].ip===ip.trim())
  useEffect(()=>{ dialog.current.showModal() }, [])
  const dirty = device && (device.ip!==ip || device.kind!==kind)

  async function send(change, target=assigned ?? studio.cameras[0]) {
    if (busy) return
    setBusy(true)
    setError('')
    try {
      await invoke('lab_action', { id:target.id, session:target.session, action:{ type:'devices', version, change } })
      if (!id) open(version+1)
      else if (change.op==='remove') open(null)
      setConfirm(null)
    } catch (e) { setError(String(e)) }
    finally { setBusy(false) }
  }

  return <dialog className="ip-editor" ref={dialog} aria-labelledby="ip-title"
    onCancel={e=>{ e.preventDefault(); if (!busy) open(null) }}>
    <h2 id="ip-title">{device ? device.name+' · '+device.ip : 'Add camera by IP'}</h2>
    {device && <p>Chưa hỗ trợ giao thức · {assigned ? 'CAM '+assigned.id : 'Chưa gán CAM'}</p>}
    <form onSubmit={e=>{
      e.preventDefault()
      if (!duplicate) send({op:'save',device:id||null,ip,kind})
    }}>
      <fieldset disabled={busy || !!confirm}>
        <label>IP address<input autoFocus placeholder="192.168.10.84" value={ip}
          onChange={e=>{ setIp(e.target.value); setError('') }}/></label>
        {duplicate && <button type="button" onClick={()=>open(Number(duplicate))}>IP đã tồn tại · Mở {devices[duplicate].name}</button>}
        {error && <div role="alert">{error}</div>}
        <label>Camera type<select value={kind} onChange={e=>setKind(e.target.value)}>
          {types.map(t=><option key={t.code} value={t.code}>{t.label}</option>)}
        </select></label>
        <footer>
          <button type="button" onClick={()=>open(null)}>{device?'Đóng':'Cancel'}</button>
          <button className="primary" disabled={!!duplicate || (device && !dirty)}>{device?'Lưu':'Add'}</button>
        </footer>
      </fieldset>
    </form>
    {device && !confirm && <fieldset disabled={busy || dirty}>
      <label>Gán CAM<select value={assigned?.id ?? ''} onChange={e=>{
        const cam=studio.cameras.find(c=>c.id===Number(e.target.value))
        if (cam) setConfirm(cam)
        else send({op:'bind',device:id,cam:null})
      }}>
        <option value="">Bỏ gán</option>
        {studio.cameras.map(c=><option key={c.id} value={c.id}>CAM {c.id}</option>)}
      </select></label>
      <button onClick={()=>setConfirm('delete')}>Xóa thiết bị</button>
    </fieldset>}
    {confirm && <fieldset disabled={busy}>
      {confirm==='delete' ? <p>Xóa {device.ip} và bỏ gán CAM?</p> :
        <p>CAM {confirm.id} · Thay {deviceAt(studio,confirm.id)?.ip ?? confirm.name+' (SIM)'} bằng {device.ip}?</p>}
      <footer>
        <button onClick={()=>setConfirm(null)}>Hủy</button>
        {confirm==='delete' ? <button onClick={()=>send({op:'remove',device:id})}>Xác nhận xóa</button> :
          <button onClick={()=>send({op:'bind',device:id,cam:confirm.id},confirm)}>Thay camera</button>}
      </footer>
    </fieldset>}
  </dialog>
}
