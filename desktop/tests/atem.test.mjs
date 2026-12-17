import test from 'node:test'
import assert from 'node:assert/strict'
import {spawn} from 'node:child_process'
import {createSocket} from 'node:dgram'
import {once} from 'node:events'
import {createInterface} from 'node:readline'
import {createRequire} from 'node:module'
const require=createRequire(import.meta.url)
const {CameraControlCommand}=require('atem-connection/dist/commands/CameraControlCommand')

function block(name,data){
  const p=Buffer.alloc(8+data.length)
  p.writeUInt16BE(p.length)
  p.write(name,4)
  p.set(data,8)
  return p
}

test('ATEM helper waits for selected input, reads tally and sends one acknowledged camera command',{timeout:8000},async t=>{
  const server=createSocket('udp4')
  server.bind(9910,'127.0.0.1')
  await once(server,'listening')
  t.after(()=>server.close())
  const worker=spawn(process.execPath,['src-tauri/target/debug/atem/atem.cjs','127.0.0.1','4'],{windowsHide:true})
  t.after(()=>worker.kill())
  let sent
  server.on('message',(p,peer)=>{
    function reply(flags,seq,ack,body=Buffer.alloc(0)){
      const b=Buffer.alloc(12+body.length)
      b.writeUInt16BE((flags<<11)|b.length)
      b.writeUInt16BE(42,2)
      b.writeUInt16BE(ack,4)
      b.writeUInt16BE(seq,10)
      b.set(body,12)
      server.send(b,peer.port,peer.address)
    }
    if(p[0]>>3===2){
      reply(2,0,0)
      reply(1,1,0,Buffer.concat([block('InPr',[0,4]),block('PrgI',[0,0,0,4]),block('PrvI',[0,0,0,2]),block('InCm',[])]))
    }else if(p.toString('ascii',16,20)==='CCmd'){
      sent=p.subarray(20)
      reply(16,0,p.readUInt16BE(10))
    }
  })
  const out=createInterface({input:worker.stdout})[Symbol.asyncIterator]()
  assert.deepEqual(JSON.parse((await out.next()).value),{input:4,PrgI:4,PrvI:2})
  assert.equal(sent,undefined)
  worker.stdin.write(JSON.stringify({op:'wb',value:5600,tint:-5})+'\n')
  assert.equal((await out.next()).value,'ACK')
  assert.deepEqual(sent,new CameraControlCommand(4,1,2,{type:2,numberData:[5600,-5],relative:false}).serialize())
})
