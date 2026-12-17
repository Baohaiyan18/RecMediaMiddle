import React, { useEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

const actions = [
  ['center','Về giữa'],['track','Đổi ActiveTrack'],['calibrate','Hiệu chỉnh gimbal'],
  ['sleep','Ngủ'],['wake','Đánh thức'],['ble_rescan','Quét lại BLE']
]
const holdKey = e => e.key===' ' || e.key==='Enter'

export default function ApcrMotion({nic,target}) {
  const [session,connect]=useState(null)
  const [identity,identify]=useState('')
  const [checking,check]=useState(false)
  const [reference,refer]=useState(null)
  const [index,setIndex]=useState(()=>localStorage.getItem('apcr-firmware-index')??'')
  const [updater,askUpdater]=useState(false)
  const [fwNote,noteFw]=useState('')
  async function firmware(){
    check(true)
    identify('')
    try{
      const text=await invoke('panel_command',{request:{...target,nic,route:'apcr_status',op:'status',value:0}})
      identify(text)
      const device=/Firmware ([0-9.]+)/.exec(text)?.[1]??null
      refer(await invoke('apcr_firmware_reference',{body:null,device}))
    }
    catch(e){identify(String(e))}
    finally{check(false)}
  }
  // The index is fetched here like ApcrFirmwareIndex in the original; Rust parses and caches it.
  async function refreshIndex(){
    noteFw('')
    try{
      if(!/^https:\/\/[^\s]+$/.test(index))throw Error('Nhập URL HTTPS của chỉ mục firmware.')
      localStorage.setItem('apcr-firmware-index',index)
      const res=await fetch(index,{headers:{Accept:'application/json'},signal:AbortSignal.timeout(10000)})
      if(!res.ok)throw Error('HTTP '+res.status)
      refer(await invoke('apcr_firmware_reference',{body:await res.text(),device:reference?.device??null}))
    }catch(e){noteFw(String(e))}
  }
  async function openUpdater(){
    askUpdater(false)
    connect(null)
    try{noteFw(await invoke('open_middle_updater'))}catch(e){noteFw(String(e))}
  }
  const [sample,report]=useState(null)
  const [error,fail]=useState('')
  const [notice,notify]=useState('')
  const [armed,arm]=useState(false)
  const [speed,change]=useState(20)
  const [confirm,ask]=useState('')
  const [busy,wait]=useState(false)
  const [moving,mark]=useState(false)
  const input=useRef(null)
  const {device,cam,version}=target
  useEffect(()=>{
    if(!session||!nic) return
    const request={device,cam,version,gimbal:true,nic,route:'apcr_v2',session,value:0}
    let stopped=false, timer, pending=false, press=0, wasReady=false
    const held=new Map()
    const close=()=>invoke('stop_apcr_v2',{token:session}).catch(()=>{})
    function halt(force=false) {
      if(!held.size&&!force) return
      held.clear()
      mark(false)
      invoke('halt_apcr_v2',{token:session,press,force}).catch(e=>{
        if(!stopped){fail(String(e));connect(null)}
      })
    }
    function reset(){
      halt()
      ask('')
      arm(false)
    }
    async function poll(start=false) {
      if(pending||stopped) return
      clearTimeout(timer)
      pending=true
      const began=performance.now()
      const axes=[0,0,0,0]
      for(const [axis,value] of held.values()) axes[axis]+=value
      const drive=held.size?{press,axes}:null
      try {
        const data=await invoke('panel_command',{request:{...request,op:start?'subscribe':drive?'velocity':'status',drive}})
        if(stopped) return
        report(data)
        if(!data.ble || (wasReady&&!data.ready) || (held.size && (!data.ready || data.released>=press))) reset()
        wasReady=data.ready
        timer=setTimeout(()=>poll(),Math.max(0,(held.size?66:100)-(performance.now()-began)))
      } catch(e) {
        if(stopped) return
        fail(String(e))
        connect(null)
      } finally {
        pending=false
        if(stopped && start) close()
      }
    }
    input.current={
      hold(id,axis,value){
        if([...held.values()].some(([i])=>i===axis)) return
        if(!held.size) press++
        held.set(id,[axis,value])
        mark(true)
        ask('')
        notify('')
        poll()
      },
      release(id){
        if(!held.delete(id)) return
        if(!held.size) halt(true)
      },
      halt,
      reset,
      async action(op){
        if(held.size) return
        wait(true)
        ask('')
        notify('')
        fail('')
        try {
          const message=await invoke('panel_command',{request:{...request,op}})
          if(!stopped) notify(message)
        } catch(e){
          if(!stopped){fail(String(e));reset()}
        } finally {
          if(!stopped) wait(false)
        }
      }
    }
    const escape=e=>{if(e.key==='Escape') reset()}
    window.addEventListener('blur',reset)
    window.addEventListener('keydown',escape)
    document.addEventListener('visibilitychange',reset)
    poll(true)
    return ()=>{
      stopped=true
      clearTimeout(timer)
      window.removeEventListener('blur',reset)
      window.removeEventListener('keydown',escape)
      document.removeEventListener('visibilitychange',reset)
      reset()
      input.current=null
      report(null)
      wait(false)
      notify('')
      close()
    }
  },[session,nic,device,cam,version])

  const locked=!armed||!sample?.ready||busy
  function button(label,axis,sign){
    const value=sign*(axis===3?Math.trunc(2048*(speed/100)**3):Math.round(2024*speed/100))
    return <button key={label} className="apcr-hold" disabled={locked}
      onPointerDown={e=>{
        if(e.button!==0) return
        e.currentTarget.setPointerCapture(e.pointerId)
        input.current?.hold(e.pointerId,axis,value)
      }}
      onLostPointerCapture={e=>input.current?.release(e.pointerId)}
      onPointerUp={e=>input.current?.release(e.pointerId)}
      onContextMenu={e=>e.preventDefault()}
      onPointerCancel={e=>input.current?.release(e.pointerId)}
      onKeyDown={e=>{
        if(!holdKey(e)) return
        e.preventDefault()
        if(!e.repeat) input.current?.hold(label,axis,value)
      }}
      onKeyUp={e=>{if(holdKey(e)) input.current?.release(label)}}
      onBlur={()=>input.current?.release(label)}>{label}</button>
  }
  return <>
    <div>
      <button disabled={!nic||checking||!!session} onClick={firmware}>Đối chiếu firmware APC-R</button>
      {identity&&<small>{identity}</small>}
      {reference&&<output>Firmware tham chiếu {reference.latest} · {({index:'chỉ mục',cache:'bộ nhớ đệm',built_in:'mặc định bản 4.2.0'})[reference.source]}
        {reference.device&&<> · thiết bị {reference.device} · {reference.newer===true?'Có firmware mới hơn':reference.newer===false?'Đang dùng bản mới nhất':'Chưa đủ chi tiết để so sánh'}</>}</output>}
    </div>
    <div>
      <label>Chỉ mục firmware (HTTPS)<input value={index} onChange={e=>setIndex(e.target.value)} placeholder="https://"/></label>
      <button disabled={!index} onClick={refreshIndex}>Cập nhật chỉ mục</button>
      {updater?<><button onClick={openUpdater}>Xác nhận · dừng APC-R V2 và mở Middle Updater</button><button onClick={()=>askUpdater(false)}>Hủy</button></>
        :<button onClick={()=>askUpdater(true)}>Nạp firmware bằng Middle Updater</button>}
      {fwNote&&<small role="status">{fwNote}</small>}
      <small>Nạp firmware qua USB theo quy trình F06. Tháo gimbal và chỉ nối một APC-R.</small>
      <label><input type="checkbox" disabled={!nic||checking} checked={!!session} onChange={e=>{
        fail('');connect(e.target.checked?crypto.randomUUID():null)
      }}/>Theo dõi telemetry V2</label>
      <small>UDP 2390 · nhận tại 11582 · 30 Hz</small>
    </div>
    {error&&<p role="alert">{error}</p>}
    {session&&<>
      <output aria-live="off">{sample?.text||'Đang đăng ký…'}</output>
      <div>
        <label><input type="checkbox" disabled={!sample?.ble||busy} checked={armed}
          onChange={e=>e.target.checked?arm(true):input.current?.reset()}/>Đã đối chiếu APC-R và vùng chuyển động</label>
        <button disabled={!armed&&!moving} onClick={()=>{input.current?.halt(true);input.current?.reset()}}>Dừng APC-R</button>
      </div>
      <div>
        <label>Tốc độ · {speed}%<input type="range" min="8" max="100" disabled={moving} value={speed} onChange={e=>change(+e.target.value)}/></label>
        <small>Giữ để chạy, nhả để dừng. Esc dừng các trục.</small>
      </div>
      <div>{['Pan','Tilt','Roll','Zoom'].map((label,i)=><React.Fragment key={label}>
        {button(label+' −',i,-1)}{button(label+' +',i,1)}
      </React.Fragment>)}</div>
      <div><small>REST · HTTP 80</small>
        {actions.map(([op,label])=><button key={op} disabled={!armed||moving||busy||sample?.stopping||
          !(op==='wake'?sample?.wake:op==='ble_rescan'?sample?.ble:sample?.ready)}
          onClick={()=>confirm===op?input.current?.action(op):ask(op)}>
          {confirm===op?'Xác nhận · '+label:label}
        </button>)}
        {confirm&&<button onClick={()=>ask('')}>Hủy</button>}
      </div>
      {busy&&<small role="status">Đang chờ APC-R…</small>}
      {notice&&<small role="status">{notice}</small>}
    </>}
  </>
}
