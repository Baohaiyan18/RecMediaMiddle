import test from 'node:test'
import assert from 'node:assert/strict'
import net from 'node:net'
import { openDesktop } from './desktop-session.mjs'

function exchange(port,message) {
  return new Promise((resolve,reject)=>{
    const messages=Array.isArray(message)?message:[message]
    const socket=net.createConnection({host:'127.0.0.1',port},()=>socket.end(messages.map(m=>JSON.stringify(m)).join('\n')+'\n'))
    let reply=''
    socket.setTimeout(5000,()=>socket.destroy(new Error('TCP timeout')))
    socket.on('data',chunk=>reply+=chunk)
    socket.on('error',reject)
    socket.on('end',()=>{try{const rows=reply.trim().split('\n').map(s=>JSON.parse(s));resolve(Array.isArray(message)?rows:rows[0])}catch(e){reject(e)}})
  })
}

test('camera pairing, tally, controllers, persistent presets and TCP feedback', {timeout:90000},async t=>{
  const {page,configDir}=await openDesktop(t)
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  const card=id=>page.getByRole('button',{name:new RegExp('^CAM '+id+' ·')})
  const iris=page.getByLabel('Iris đọc lại')
  await click('Quét thiết bị mô phỏng')
  await page.getByText(/IP-SIM-01/).waitFor()
  await click('Ngắt CAM 1')
  await page.getByLabel('Endpoint').fill('192.0.2.11')
  await page.getByLabel('Mã ghép (SIM)').fill('sai')
  await click('Ghép CAM 1')
  await page.getByRole('alert').filter({hasText:'Sai endpoint'}).waitFor()
  await page.getByLabel('Mã ghép (SIM)').fill('SIM')
  await click('Ghép CAM 1')
  await card(1).getByText('Đã kết nối',{exact:true}).waitFor()
  await iris.selectOption('8')
  await page.getByLabel('Input ATEM').selectOption('2')
  await click('Preview CAM 2'); await click('Program CAM 2')
  await card(2).getByText('PGM · PVW').waitFor()
  assert.equal(await card(1).getAttribute('aria-pressed'),'true')
  await click('Ngắt ATEM')
  await card(2).getByText(/Tally cũ/).waitFor()
  await click('Nối ATEM')
  await card(2).click()
  await iris.selectOption('6')
  await click('Lưu slot 1')
  await iris.selectOption('12')
  await click('Mở TCP mô phỏng')
  const port=Number((await page.locator('output').filter({hasText:'127.0.0.1:'}).innerText()).split(':')[1])
  async function snap(){const r=await exchange(port,{command:'snapshot'});assert.equal(r.ok,true);return r.studio}
  const cam2=(await snap()).cameras[1]
  const replies=await exchange(port,[{command:'snapshot'},{command:'invalid'},{command:'snapshot'}])
  assert.deepEqual(replies.map(r=>r.ok),[true,false,true])
  assert.equal(cam2.iris,12)
  const send=action=>exchange(port,{command:'act',id:2,session:cam2.session,action})
  let r=await send({type:'recall',slot:1,shading:true,position:false})
  assert.equal(r.ok,true);assert.ok(r.studio.cameras[1].pending)
  await page.waitForFunction(()=>document.querySelector('select') && [...document.querySelectorAll('label')].find(l=>l.textContent.includes('Iris đọc lại')).querySelector('select').value==='6')
  assert.equal((await snap()).cameras[0].iris,8)
  await send({type:'record',on:true})
  assert.equal((await snap()).cameras[1].recording,true)
  r=await send({type:'record',on:false}); assert.equal(r.studio.cameras[1].recording,false)
  assert.equal((await send({type:'map',device:0,deadband:10,center:0,invert:false,button_slot:0})).ok,false)
  assert.equal((await exchange(port,{command:'act',id:2,session:0,action:{type:'record',on:true}})).ok,false)
  for(const device of [0,1,2]){
    await page.getByLabel('Thiết bị',{exact:true}).selectOption(String(device))
    await click('Gán controller vào CAM 2')
    await click('Input 5%')
    assert.equal((await snap()).cameras[1].speed,0)
    await click('Input 50%')
    assert.equal((await snap()).cameras[1].speed,50)
    await click('Rút controller')
    await click('Nối controller')
    assert.equal((await snap()).cameras[1].speed,0)
    if(device){const prior=(await snap()).cameras[1].iris;await click('Encoder + iris');assert.equal((await snap()).cameras[1].iris,prior+1)}
    await click('Phát nút controller')
  }
  await click('Lưu slot 1')
  await page.getByLabel('Nút controller').selectOption('1')
  await click('Gán controller vào CAM 2')
  const saved=(await snap()).cameras[1].iris
  await iris.selectOption('15')
  await click('Phát nút controller')
  await click('Stop CAM 2')
  await page.getByText('Bỏ qua phản hồi cũ',{exact:true}).first().waitFor()
  assert.equal((await snap()).cameras[1].iris,15)
  await page.getByLabel('Trục APC-R').selectOption('tilt')
  await page.getByLabel('Giới hạn tốc độ (%)').fill('50')
  await click('Cấu hình USB mô phỏng')
  await click('Input 50%')
  const moving=(await snap()).cameras[1]
  assert.equal(moving.speed,25)
  assert.ok(moving.tilt>0)
  await click('Tháo gimbal CAM 2')
  const detached=(await snap()).cameras[1]
  assert.ok(detached.apcr_lan && detached.online && !detached.gimbal)
  assert.equal(detached.speed,0)
  await click('Gắn gimbal CAM 2')
  await click('Quét thiết bị mô phỏng')
  await click('Đổi binding CAM 1 ↔ CAM 2')
  assert.equal((await snap()).cameras[1].serial,'IP-SIM-01')
  const second=await openDesktop(t,configDir)
  await second.page.getByRole('button',{name:'Mở TCP mô phỏng'}).click()
  const port2=Number((await second.page.getByText(/^127\.0\.0\.1:/).innerText()).split(':')[1])
  const restored=(await exchange(port2,{command:'snapshot'})).studio
  assert.equal(restored.lab.settings.slots['2/1'].iris,saved)
  assert.equal(restored.lab.settings.mappings[2].button_slot,1)
  assert.equal(restored.lab.settings.mappings[0].cam,2)
  assert.equal(restored.cameras[1].speed,0)
  assert.equal(restored.cameras[1].serial,'IP-SIM-01')
})
