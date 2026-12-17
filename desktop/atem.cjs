// One ATEM transaction. Wait for initialization before asking Rust to authorize a write.
const {createInterface}=require('node:readline')
const {isIPv4}=require('node:net')
const {AtemSocketChild}=require('./atemSocketChild.cjs')

function packet(input, op, value, tint) {
  const wb=op==='wb'
  const param={focus:0,iris:3,zoom:8}
  if (!Number.isInteger(value)||!Number.isInteger(tint)||!Number.isInteger(input)||input<1||input>40||
      (wb ? value<2500||value>10000||Math.abs(tint)>50 : !Object.hasOwn(param,op)||value<0||value>100)) throw Error()
  const p=Buffer.alloc(32)
  p.writeUInt16BE(p.length)
  p.write('CCmd',4)
  p.set([input,wb?1:0,wb?2:param[op],0,wb?2:128],8)
  p.writeUInt16BE(wb?2:1,16)
  p.writeInt16BE(wb?value:Math.trunc(value*2048/100),24)
  if(wb)p.writeInt16BE(tint,26)
  return p
}

async function run(){
  const [host,slot]=process.argv.slice(2)
  const input=Number(slot)
  if(!isIPv4(host)||!Number.isInteger(input)||input<1||input>40) throw Error()
  const state={}
  let ready=false, sent=false
  const fail=()=>process.exit(1)
  setTimeout(fail,8000)
  const socket=new AtemSocketChild({address:host,port:9910,debugBuffers:false},async()=>fail(),async()=>{},
    async data=>{
      while(data.length>=8){
        const n=data.readUInt16BE()
        if(n<8||n>data.length)fail()
        const id=data.toString('ascii',4,8), p=data.subarray(8,n)
        data=data.subarray(n)
        if(id==='InPr' && p.length>=2 && p.readUInt16BE()===input)state.input=input
        if((id==='PrgI'||id==='PrvI')&&p.length>=4&&p[0]===0)state[id]=p.readUInt16BE(2)
        if(id==='CCdP'&&p.length>=18&&p[0]===input){
          if(p[1]===1&&p[2]===2&&p[3]===2&&p.length>=20&&p.readUInt16BE(6)>=2){
            state.wb=p.readInt16BE(16)
            state.tint=p.readInt16BE(18)
          }
          if(p[1]===0&&p[2]===3&&p[3]===128&&p.readUInt16BE(6)>0)state.iris=Math.round(p.readInt16BE(16)*100/2048)
        }
        if(id==='InCm'&&!ready){
          if(!state.input)fail()
          ready=true
          console.log(JSON.stringify(state))
        }
      }
    },async ids=>{
      if(sent&&ids.some(x=>x.trackingId===1))console.log('ACK')
    })
  const lines=createInterface({input:process.stdin})
  lines.on('close',()=>process.exit())
  lines.on('line',line=>{
    if(!ready||sent)fail()
    const {op,value,tint}=JSON.parse(line)
    sent=true
    socket.sendPackets([{payload:packet(input,op,value,tint),trackingId:1}])
  })
  await socket.connect(host,9910)
}
run().catch(()=>process.exit(1))
