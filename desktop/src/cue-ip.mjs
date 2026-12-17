// Zoom Loop and Camera Shake on IP routes. Each route only uses commands its driver accepts:
// absolute zoom positions, Sony jog velocity, or 150 ms Middle Control bursts.
const relay=r=>r==='companion'||r==='external'
const clamp=(v,lo,hi)=>Math.min(hi,Math.max(lo,v))

export function zoomPlan(route,cue){
  const speed=clamp(Math.round(cue.speed??50),1,100)
  const ends={52381:[0,16384],1259:[0,16384],aw:[0,100],xc:[0,100],bmd:[0,100],rest:[10,50]}[route]
  if(ends)return {mode:'absolute',op:'zoom',ends}
  if(route==='sdk')return {mode:'velocity',op:'zoom_jog',value:clamp(Math.round(speed*8/100),1,8)}
  if(relay(route))return {mode:'burst',op:'zoom',value:clamp(Math.round(speed*1024/100),1,1024)}
  return null
}

// Phase i of the loop: zoom toward one end for cue.seconds, then rest for cue.rest.
export function zoomStep(plan,cue,i){
  const tele=(i%2===0)!==!!cue.reverse
  if(plan.mode==='absolute')return [[plan.op,plan.ends[tele?1:0]]]
  return [[plan.op,tele?plan.value:-plan.value]]
}

export function shakePlan(route,cue){
  const axes=cue.axes??[]
  const amplitude=clamp(Math.round(cue.amplitude??10),1,100)
  // Half period: 2 s at speed 1 down to 0.2 s at speed 100.
  const half=clamp(Math.round(2000-(cue.speed??30)*18),200,2000)
  let moves=[], stop=null
  if(route==='52381'||route==='1259'){
    const step=clamp(Math.round(amplitude*64/100),1,64)
    moves=[['step_pan',step],['step_tilt',step]].filter((_,i)=>axes[i])
    stop=['stop',0]
  }else if(route==='aw'){
    moves=[['step_pan',16],['step_tilt',16]].filter((_,i)=>axes[i])
  }else if(route==='xc'){
    moves=[['step_pan',100],['step_tilt',100]].filter((_,i)=>axes[i])
  }else if(relay(route)){
    const v=clamp(Math.round(amplitude*1024/100),1,1024)
    moves=['pan','tilt','roll','zoom'].map(op=>[op,v]).filter((_,i)=>axes[i])
    stop=['stop',0]
  }
  return moves.length?{moves,stop,half}:null
}

// Alternate direction each half period so the camera returns near its start.
export function shakeStep(plan,i){
  const sign=i%2===0?1:-1
  return plan.moves.map(([op,v])=>[op,sign*v])
}
