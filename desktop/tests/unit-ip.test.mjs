import test from 'node:test'
import assert from 'node:assert/strict'
import {createRequire} from 'node:module'
import {zoomPlan,zoomStep,shakePlan,shakeStep} from '../src/cue-ip.mjs'
import {toCamera,supports,coalesce} from '../src/atem-sync.mjs'
const require=createRequire(import.meta.url)
const {packet,decode,blocks}=require('../atem-link.cjs')
const {CameraControlCommand}=require('atem-connection/dist/commands/CameraControlCommand')

test('Zoom Loop picks a command style per IP route and alternates direction',()=>{
  const cue={speed:50,seconds:2,rest:0,reverse:false}
  assert.deepEqual(zoomPlan('52381',cue),{mode:'absolute',op:'zoom',ends:[0,16384]})
  assert.deepEqual(zoomStep(zoomPlan('aw',cue),cue,0),[['zoom',100]])
  assert.deepEqual(zoomStep(zoomPlan('aw',cue),{...cue,reverse:true},0),[['zoom',0]])
  assert.deepEqual(zoomPlan('sdk',cue),{mode:'velocity',op:'zoom_jog',value:4})
  assert.deepEqual(zoomStep(zoomPlan('sdk',cue),cue,1),[['zoom_jog',-4]])
  assert.equal(zoomPlan('companion',{speed:100}).value,1024)
  assert.equal(zoomPlan('p2',cue),null)
  assert.equal(zoomPlan('rest',cue).ends[1],50)
})

test('Camera Shake keeps only supported axes and returns to the start direction',()=>{
  const cue={axes:[true,true,false,false],amplitude:50,speed:30}
  const v=shakePlan('1259',cue)
  assert.deepEqual(v.moves,[['step_pan',32],['step_tilt',32]])
  assert.deepEqual(v.stop,['stop',0])
  assert.equal(v.half,1460)
  assert.deepEqual(shakeStep(v,1),[['step_pan',-32],['step_tilt',-32]])
  assert.equal(shakePlan('aw',{...cue,axes:[false,false,true,false]}),null)
  assert.deepEqual(shakePlan('external',{...cue,axes:[false,false,true,true]}).moves,[['roll',512],['zoom',512]])
  assert.equal(shakePlan('xc',cue).stop,null)
  assert.equal(shakePlan('sdk',cue),null)
  assert.equal(shakePlan('1259',{...cue,speed:100}).half,200)
})

test('ATEM values map to each camera route unit',()=>{
  assert.deepEqual(toCamera('bmd','wb',5600),['wb',5600])
  assert.deepEqual(toCamera('52381','zoom',50),['zoom',8192])
  assert.deepEqual(toCamera('1259','focus',100),['focus',49152])
  assert.equal(toCamera('xc','iris',40),null)
  assert.equal(toCamera('bmd','wb',2000),null)
  assert.equal(toCamera('aw','zoom',101),null)
  assert.ok(supports('companion','wb'))
  assert.ok(!supports('sdk','wb'))
})

test('Sync queue sends only the latest value per field, one at a time',async()=>{
  const sent=[]
  let release
  const q=coalesce((f,v)=>{sent.push([f,v]);return new Promise(r=>{release=r})})
  q.push('iris',10)
  q.push('iris',20)
  q.push('iris',30)
  q.push('wb',5600)
  assert.deepEqual(sent,[['iris',10]])
  release();await new Promise(r=>setTimeout(r))
  assert.deepEqual(sent,[['iris',10],['iris',30]])
  release();await new Promise(r=>setTimeout(r))
  assert.deepEqual(sent.at(-1),['wb',5600])
  q.close()
  release();await new Promise(r=>setTimeout(r))
  q.push('zoom',1)
  assert.equal(sent.length,3)
})

test('ATEM link encodes CCmd like atem-connection and decodes CCdP for one input',()=>{
  const wb=packet(3,'wb',5600,-4)
  assert.deepEqual(wb.subarray(8),new CameraControlCommand(3,1,2,{type:2,numberData:[5600,-4],relative:false}).serialize())
  assert.throws(()=>packet(3,'iris',101,0))
  assert.throws(()=>packet(41,'zoom',10,0))
  const fixed=(input,param,raw)=>{const p=Buffer.alloc(24);p.set([input,0,param,128]);p.writeUInt16BE(1,6);p.writeInt16BE(raw,16);return p}
  assert.deepEqual(decode(fixed(3,3,1024),3),{field:'iris',value:50})
  assert.deepEqual(decode(fixed(3,8,2048),3),{field:'zoom',value:100})
  assert.equal(decode(fixed(4,8,2048),3),null)
  assert.equal(decode(fixed(3,5,2048),3),null)
  const w=Buffer.alloc(24);w.set([3,1,2,2]);w.writeUInt16BE(2,6);w.writeInt16BE(3200,16);w.writeInt16BE(7,18)
  assert.deepEqual(decode(w,3),{field:'wb',value:3200,tint:7})
  const seen=[]
  const block=(name,body)=>{const b=Buffer.alloc(8+body.length);b.writeUInt16BE(b.length);b.write(name,4);body.copy(b,8);return b}
  blocks(Buffer.concat([block('CCdP',w),block('InCm',Buffer.alloc(0))]),(id,p)=>seen.push([id,p.length]))
  assert.deepEqual(seen,[['CCdP',24],['InCm',0]])
  assert.throws(()=>blocks(Buffer.from([0,4,0,0,0,0,0,0]),()=>{}))
})
