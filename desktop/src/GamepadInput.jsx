import React, { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

export default function GamepadInput({studio,camera}){
  const [pads,list]=useState([])
  const [pad,select]=useState(null)
  const [axis,setAxis]=useState(0)
  const [button,setButton]=useState(0)
  const [status,report]=useState('')
  const {lab}=studio
  const mapping=lab.settings.mappings[0]
  const target=studio.pro && mapping.master ? camera : studio.cameras[mapping.cam-1]
  const generation=lab.generations[0]
  function scan(){
    const found=Array.from(navigator.getGamepads?.()??[]).filter(p=>p?.connected && p.axes.length && p.buttons.length)
    list(found)
    report(found.length?'Chọn tay cầm để bật input':'Nhấn nút trên tay cầm rồi quét lại')
  }
  useEffect(()=>{
    if(!pad)return
    const {id,session}=target
    const send=(type,fields={})=>invoke('lab_action',{id,session,action:{type,device:0,generation,...fields}})
    let armed=false, moving=false, busy=false, active=true, pressed=false
    function reset(message){
      armed=false
      if(moving)send('gamepad_axis',{value:0}).catch(()=>{})
      moving=false
      report(message)
    }
    function blur(){reset('Chờ cửa sổ chính và cần về giữa')}
    async function sample(){
      if(busy || !document.hasFocus())return
      const current=navigator.getGamepads()[pad.index]
      if(!current?.connected || current.id!==pad.id || !current.buttons[button] || !Number.isFinite(current.axes[axis])){
        reset('Mất tay cầm · chờ nối lại đúng cổng')
        return
      }
      const value=Math.round(current.axes[axis]*100)
      const down=current.buttons[button].pressed
      const neutral=Math.abs(value-mapping.center)<=mapping.deadband
      if(!armed){
        armed=neutral && !down
        pressed=down
        report(armed?'Sẵn sàng':'Nhả nút và đưa cần về giữa')
        return
      }
      busy=true
      try {
        if(down && !pressed){
          reset('Đã nhấn nút · nhả cần để tiếp tục')
          await send('button')
        } else if(moving || !neutral){
          moving=!neutral
          await send('gamepad_axis',{value:neutral?0:value})
        }
        pressed=down
      } catch(e){if(active)reset(String(e))}
      finally {busy=false}
    }
    const timer=setInterval(sample,100)
    window.addEventListener('blur',blur)
    return ()=>{
      active=false
      clearInterval(timer)
      window.removeEventListener('blur',blur)
      reset('')
    }
  },[pad,axis,button,target.id,target.session,target.online,generation])
  return <fieldset><legend>Gamepad Windows · CAM {target.id} mô phỏng</legend>
    {!pad && <button onClick={scan}>Quét gamepad</button>}
    {!pad && pads.map(p=><button key={p.index} disabled={!lab.controllers[0]} onClick={()=>{
      const [a,b]=(localStorage.getItem('pad/'+p.id)||'0,0').split(',').map(Number)
      setAxis(a<p.axes.length?a:0)
      setButton(b<p.buttons.length?b:0)
      select(p)
    }}>Nối #{p.index+1} · {p.id}</button>)}
    {pad && <>
      <span>{pad.id}</span>
      <label>Trục vật lý<select value={axis} onChange={e=>{
        setAxis(+e.target.value)
        localStorage.setItem('pad/'+pad.id,[e.target.value,button])
      }}>{Array.from(pad.axes,(_,i)=><option key={i}>{i}</option>)}</select></label>
      <label>Nút vật lý<select value={button} onChange={e=>{
        setButton(+e.target.value)
        localStorage.setItem('pad/'+pad.id,[axis,e.target.value])
      }}>{Array.from(pad.buttons,(_,i)=><option key={i}>{i}</option>)}</select></label>
      <button onClick={()=>select(null)}>Ngắt gamepad Windows</button>
    </>}
    <span role="status">{status}</span>
  </fieldset>
}
