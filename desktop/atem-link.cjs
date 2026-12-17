// Continuous ATEM camera-control link for one input, used for two-way sync.
// Out (one JSON per line): {"type":"ready",...state}, {"type":"change",field,value[,tint]},
// {"type":"ack",id}. In: {"id","op","value","tint"} sends one CCmd. Exits when stdin closes
// or the switcher connection is lost.
const FIXED={focus:0,iris:3,zoom:8}

function packet(input, op, value, tint) {
  const wb=op==='wb'
  if (!Number.isInteger(value)||!Number.isInteger(tint)||!Number.isInteger(input)||input<1||input>40||
      (wb ? value<2500||value>10000||Math.abs(tint)>50 : !Object.hasOwn(FIXED,op)||value<0||value>100)) throw Error('range')
  const p=Buffer.alloc(32)
  p.writeUInt16BE(p.length)
  p.write('CCmd',4)
  p.set([input,wb?1:0,wb?2:FIXED[op],0,wb?2:128],8)
  p.writeUInt16BE(wb?2:1,16)
  p.writeInt16BE(wb?value:Math.trunc(value*2048/100),24)
  if(wb)p.writeInt16BE(tint,26)
  return p
}

// Decode one CCdP payload for the selected input into a sync field.
function decode(p, input) {
  if(p.length<18||p[0]!==input||p.readUInt16BE(6)<1)return null
  if(p[1]===1&&p[2]===2&&p[3]===2&&p.length>=20&&p.readUInt16BE(6)>=2)
    return {field:'wb',value:p.readInt16BE(16),tint:p.readInt16BE(18)}
  if(p[1]===0&&p[3]===128)for(const [field,param] of Object.entries(FIXED))
    if(p[2]===param)return {field,value:Math.round(p.readInt16BE(16)*100/2048)}
  return null
}

function blocks(data, each) {
  while(data.length>=8){
    const n=data.readUInt16BE()
    if(n<8||n>data.length)throw Error('block')
    each(data.toString('ascii',4,8),data.subarray(8,n))
    data=data.subarray(n)
  }
}

async function run(){
  const {createInterface}=require('node:readline')
  const {isIPv4}=require('node:net')
  const {AtemSocketChild}=require('./atemSocketChild.cjs')
  const [host,slot]=process.argv.slice(2)
  const input=Number(slot)
  if(!isIPv4(host)||!Number.isInteger(input)||input<1||input>40) throw Error()
  const out=v=>process.stdout.write(JSON.stringify(v)+'\n')
  const state={type:'ready'}, last={}
  let ready=false, tracking=0
  const pending=new Map()
  const fail=()=>process.exit(1)
  const start=setTimeout(fail,8000)
  const socket=new AtemSocketChild({address:host,port:9910,debugBuffers:false},async()=>fail(),async()=>{},
    async data=>{
      blocks(data,(id,p)=>{
        if(id==='InPr' && p.length>=2 && p.readUInt16BE()===input)state.input=input
        if(id==='CCdP'){
          const c=decode(p,input)
          if(!c)return
          const key=JSON.stringify(c)
          if(last[c.field]===key)return
          last[c.field]=key
          if(ready)out({type:'change',...c})
          else state[c.field]=c.field==='wb'?[c.value,c.tint]:c.value
        }
        if(id==='InCm'&&!ready){
          if(!state.input)fail()
          ready=true
          clearTimeout(start)
          out(state)
        }
      })
    },async ids=>{
      for(const {trackingId} of ids)if(pending.has(trackingId)){out({type:'ack',id:pending.get(trackingId)});pending.delete(trackingId)}
    })
  const lines=createInterface({input:process.stdin})
  lines.on('close',()=>process.exit(0))
  lines.on('line',line=>{
    if(!ready)fail()
    const {id,op,value,tint=0}=JSON.parse(line)
    const t=++tracking
    pending.set(t,id)
    socket.sendPackets([{payload:packet(input,op,value,tint),trackingId:t}])
  })
  await socket.connect(host,9910)
}

module.exports={packet,decode,blocks}
if(require.main===module)run().catch(()=>process.exit(1))
