import React,{useEffect,useRef,useState} from 'react'
import {zoomStep,shakeStep} from './cue-ip.mjs'

// A deflection issues one finite move. Holding a stick never queues additional moves.
export function IpStick({send,armed,step}){
  const [pad,choose]=useState(null)
  const [note,report]=useState('')
  const latest=useRef(send)
  latest.current=send
  useEffect(()=>{
    if(!armed||!pad)return
    let neutral=false
    const cancel=()=>{choose(null);report('Đã ngắt tay cầm IP.')}
    const timer=setInterval(()=>{
      const current=navigator.getGamepads?.()[pad.index]
      if(!document.hasFocus()||!current?.connected||current.id!==pad.id)return cancel()
      const [x,y]=current.axes
      if(!Number.isFinite(x)||!Number.isFinite(y))return cancel()
      const max=Math.max(Math.abs(x),Math.abs(y))
      if(max<0.2){neutral=true;report('Sẵn sàng · trục 0 và 1')}
      else if(neutral&&max>=0.65){
        neutral=false
        const pan=Math.abs(x)>Math.abs(y)
        latest.current(pan?'step_pan':'step_tilt',Math.sign(pan?x:-y)*step)
        report('Đưa cần về giữa để tiếp tục.')
      }
    },80)
    window.addEventListener('blur',cancel)
    return ()=>{clearInterval(timer);window.removeEventListener('blur',cancel)}
  },[armed,pad,step])
  function connect(){
    const pads=Array.from(navigator.getGamepads?.()??[]).filter(p=>p?.connected&&p.axes.length>=2)
    if(pads.length!==1)return report('Kết nối một tay cầm và nhấn nút để nhận diện.')
    choose({index:pads[0].index,id:pads[0].id})
    report('Đưa cần về giữa.')
  }
  return <div><button disabled={!armed} onClick={()=>pad?choose(null):connect()}>
    {pad?'Ngắt tay cầm IP':'Nối tay cầm IP'}</button>
    <small>{pad?.id} {note} Mỗi lần gạt gửi một bước.</small></div>
}

export function IpSequence({cue,send,locked,limit}){
  const [step,show]=useState(0)
  const run=useRef(null)
  function stop(){
    clearTimeout(run.current?.timer)
    run.current=null
    show(0)
  }
  useEffect(()=>{
    window.addEventListener('blur',stop)
    return ()=>{window.removeEventListener('blur',stop);stop()}
  },[])
  function start(){
    if(locked||run.current)return
    const current={}
    run.current=current
    async function next(i){
      if(run.current!==current)return
      show(i+1)
      const ok=await send('recall',cue.slots[i])
      if(run.current!==current)return
      if(!ok||i+1===cue.slots.length)return stop()
      current.timer=setTimeout(()=>next(i+1),1000*Math.max(1,cue.hold))
    }
    next(0)
  }
  const valid=cue.slots.every(n=>n>=1&&n<=limit)
  return <div>
    <button disabled={locked||!!step||!valid} onClick={start}>Chạy chuỗi preset IP</button>
    <button disabled={!step} onClick={stop}>Hủy các bước tiếp</button>
    <small>{valid?'Chạy một lượt theo tốc độ của máy. Khoảng chờ tối thiểu 1 giây. Hủy không dừng chuyển động đã gửi.':'Chỉ dùng preset 1–'+limit+'.'}</small>
    {!!step&&<output>Bước {step}/{cue.slots.length} · preset {cue.slots[step-1]}</output>}
  </div>
}

// Zoom Loop and Camera Shake on an IP route. One command at a time; Stop cancels the next
// phase and sends the route's stop command when it has one.
function useLoop(send,phase,halt){
  const [step,show]=useState(0)
  const run=useRef(null)
  const latest=useRef({send,phase,halt})
  latest.current={send,phase,halt}
  // A wait ends early on Stop. Only the loop sends, so the stop command never collides
  // with a command that is still pending.
  const wait=(current,ms)=>new Promise(resolve=>{
    current.wake=resolve
    current.timer=setTimeout(resolve,ms)
  })
  function stop(){
    const current=run.current
    if(!current)return
    current.stopped=true
    clearTimeout(current.timer)
    current.wake?.()
  }
  useEffect(()=>{
    window.addEventListener('blur',stop)
    return ()=>{window.removeEventListener('blur',stop);stop()}
  },[])
  async function start(){
    if(run.current)return
    const current={stopped:false}
    run.current=current
    for(let i=0;!current.stopped;i++){
      show(i+1)
      if(!await latest.current.phase(i,current,wait))break
    }
    const h=latest.current.halt
    if(current.stopped&&h)await latest.current.send(...h)
    run.current=null
    show(0)
  }
  return {step,start,stop}
}

export function IpZoomLoop({cue,plan,send,locked}){
  async function phase(i,current,wait){
    const [[op,value]]=zoomStep(plan,cue,i)
    const end=Date.now()+1000*cue.seconds
    if(!await send(op,value))return false
    if(plan.mode==='burst')while(Date.now()<end&&!current.stopped){
      await wait(current,150)
      if(!await send(op,value))return false
    }else await wait(current,Math.max(0,end-Date.now()))
    if(current.stopped)return false
    if(plan.mode==='velocity'&&!await send(op,0))return false
    if(cue.rest>0&&!current.stopped)await wait(current,1000*cue.rest)
    return true
  }
  const {step,start,stop}=useLoop(send,phase,plan.mode==='velocity'?[plan.op,0]:null)
  const out=step&&zoomStep(plan,cue,step-1)[0]
  return <div>
    <button disabled={locked||!!step} onClick={start}>Chạy Zoom Loop IP</button>
    <button disabled={!step} onClick={stop}>Dừng Zoom Loop IP</button>
    <small>{plan.mode==='absolute'?'Chuyển giữa hai đầu zoom theo tốc độ của máy.':plan.mode==='velocity'?'Jog zoom Sony, gửi dừng sau mỗi vòng.':'Bước 150 ms qua Middle Control.'}</small>
    {!!step&&<output>Vòng {step} · {out[0]} {out[1]}</output>}
  </div>
}

export function IpShake({plan,send,locked}){
  async function phase(i,current,wait){
    for(const [op,value] of shakeStep(plan,i))if(current.stopped||!await send(op,value))return false
    await wait(current,plan.half)
    return true
  }
  const {step,start,stop}=useLoop(send,phase,plan.stop)
  return <div>
    <button disabled={locked||!!step} onClick={start}>Chạy Camera Shake IP</button>
    <button disabled={!step} onClick={stop}>Dừng Camera Shake IP</button>
    <small>Đảo chiều mỗi {plan.half} ms · {plan.moves.map(m=>m[0]).join(', ')}. Kiểm tra vùng chuyển động trước khi chạy.</small>
    {!!step&&<output>Nhịp {step}</output>}
  </div>
}
