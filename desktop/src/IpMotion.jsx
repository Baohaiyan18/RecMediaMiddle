import React,{useEffect,useRef,useState} from 'react'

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
