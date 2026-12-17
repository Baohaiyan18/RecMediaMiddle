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
  async function firmware(){
    check(true)
    identify('')
    try{identify(await invoke('panel_command',{request:{...target,nic,route:'apcr_status',op:'status',value:0}}))}
    catch(e){identify(String(e))}
    finally{check(false)}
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
