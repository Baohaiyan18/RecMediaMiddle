// Two-way ATEM ↔ IP camera sync. ATEM camera control uses WB in K with tint, and focus, iris
// and zoom in percent. Each camera route accepts only the fields it can express in its own unit.
const percent=(v,max)=>Math.round(v*max/100)
const routes={
  bmd:{wb:v=>v,iris:v=>v,focus:v=>v},
  aw:{iris:v=>v,focus:v=>v,zoom:v=>v},
  xc:{focus:v=>v,zoom:v=>v},
  52381:{focus:v=>percent(v,49152),zoom:v=>percent(v,16384)},
  1259:{focus:v=>percent(v,49152),zoom:v=>percent(v,16384)},
  companion:{wb:v=>v,focus:v=>v},
  external:{wb:v=>v,focus:v=>v}
}
export const syncRoutes=Object.keys(routes)
export const fields=['wb','iris','focus','zoom']
export function supports(route,field){return !!routes[route]?.[field]}

// ATEM value → [op, value] for the camera route, or null when unsupported.
export function toCamera(route,field,value){
  const f=routes[route]?.[field]
  if(!f||!Number.isInteger(value))return null
  if(field==='wb'?value<2500||value>10000:value<0||value>100)return null
  return [field,f(value)]
}

// Sends the latest value per field, one call at a time. Older values that were never sent
// are dropped, so a turning knob does not build a backlog.
export function coalesce(send){
  const latest=new Map()
  let busy=false, closed=false
  async function pump(){
    if(busy||closed)return
    const next=latest.entries().next()
    if(next.done)return
    const [field,value]=next.value
    latest.delete(field)
    busy=true
    try{await send(field,value)}catch{}
    finally{busy=false}
    pump()
  }
  return {
    push(field,value){if(closed)return;latest.set(field,value);pump()},
    close(){closed=true;latest.clear()},
    get pending(){return latest.size+(busy?1:0)}
  }
}
