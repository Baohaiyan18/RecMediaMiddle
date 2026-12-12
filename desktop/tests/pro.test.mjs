import test from 'node:test'
import assert from 'node:assert/strict'
import { openDesktop } from './desktop-session.mjs'

async function bench(t){
 const {page}=await openDesktop(t)
 const button=name=>page.getByRole('button',{name,exact:true})
 const click=name=>button(name).click()
 const label=name=>page.getByLabel(name)
 const snap=()=>page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('snapshot'))
 const cam=id=>page.locator('.camera').nth(id-1).click()
 return {page,button,click,label,snap,cam}
}

test('UI-03 independent cues, conflict and keyboard Stop',async t=>{
 const {page,button,click,label,snap,cam}=await bench(t)
 await click('Lưu slot 1')
 await label('Bank').selectOption('7')
 await click('Lưu cue')
 await click('Start cue')
 await cam(2)
 await label('Loại cue').selectOption('zoom')
 await click('Lưu cue')
 await click('Start cue')
 await cam(1)
 await click('Input 50%')
 await page.getByText(/cue đang giữ trục/).waitFor()
 await page.getByText(/CAM 1 · sequence · bank 7/).waitFor()
 await button('Start cue').evaluate(el=>el.disabled && el.previousElementSibling.focus())
 await page.keyboard.press('Tab')
 assert.equal(await page.evaluate(()=>document.activeElement.textContent),'Stop cue CAM 1')
 await page.keyboard.press('Enter')
 await page.waitForTimeout(400)
 const s=await snap()
 assert.equal(s.cameras[0].cue,null)
 assert.ok(s.cameras[1].zoom>500)
 await cam(2)
 await click('Tháo zoom motor')
 await click('Start cue')
 await page.getByText('Cần zoom motor').waitFor()
})

test('Link readback and copy preview reject stale source, skip auto iris',async t=>{
 const {page,click,label,snap,cam}=await bench(t)
 await click('Bật Link')
 await label('Panel WB (K)').fill('5549')
 await label('Panel iris').fill('7')
 await click('Gửi từ panel')
 await page.getByText(/ATEM · 5500 K · iris 7/).waitFor()
 await cam(2)
 await label('Iris Auto').click()
 await cam(1)
 await label('Đích 2').click()
 await label('Đích 3').click()
 await label('Chép Iris').click()
 await click('Xem trước')
 await page.getByText(/Iris khóa Auto/).waitFor()
 await label('Iris đọc lại').selectOption('8')
 await page.getByRole('button',{name:/Áp dụng bản/}).click()
 await page.getByText(/Nguồn đã đổi/).waitFor()
 assert.equal((await snap()).cameras[1].wb,5600)
 await click('Xem trước')
 await page.getByRole('button',{name:/Áp dụng bản/}).click()
 const {cameras}=await snap()
 assert.deepEqual(cameras.slice(1,3).map(c=>[c.wb,c.iris]),[[5500,4],[5500,8]])
 assert.equal(cameras[0].link.updates,3)
})

test('Record Center preserves membership across reload and queries lost reply',async t=>{
 const {page,click,label,snap}=await bench(t)
 await label('Arm HyperDeck A').click()
 await label('Arm ATEM Aux').click()
 await label('Arm IP-SIM-01').click()
 await label('Đầy ATEM Aux').click()
 await label('Mất phản hồi HyperDeck A').click()
 await click('Start nhóm từ UI')
 await page.locator('.recorder').filter({hasText:'Media đầy'}).waitFor()
 await page.reload()
 await page.getByText(/2 REC · 1 chưa xác nhận · 1 lỗi/).waitFor()
 await click('Đọc lại HyperDeck A')
 await click('Start HyperDeck B')
 await label('Arm HyperDeck A').click()
 await click('Stop nhóm từ Master')
 let s=await snap()
 assert.equal(s.recorders.devices['HyperDeck B'].recording,true)
 assert.equal(s.recorders.devices['HyperDeck A'].recording,false)
 assert.equal(s.cameras[0].recording,false)
 await click('Start nhóm từ Master')
 s=await snap()
 assert.ok(s.cameras[0].recording)
 assert.equal(s.recorders.devices['HyperDeck A'].recording,false)
 await click('Stop nhóm từ UI')
})


async function details(page,name,check,key='Escape'){
 const trigger=page.getByRole('button',{name:'Chi tiết '+name})
 await trigger.press('Enter')
 const dialog=page.getByRole('dialog',{name})
 await dialog.waitFor()
 const close=dialog.getByRole('button',{name:'Đóng'})
 assert.ok(await close.evaluate(e=>e===document.activeElement))
 await check(dialog)
 await page.keyboard.press(key)
 await dialog.waitFor({state:'hidden'})
 assert.ok(await trigger.evaluate(e=>e===document.activeElement))
}

test('UI-06 panel details track the assigned CAM and restore keyboard focus',async t=>{
 const {page,click,cam}=await bench(t)
 for(const name of ['VISCA','Canon XC']){
   await cam(1)
   await click('Gán '+name+' vào CAM 1')
   await cam(2)
   await details(page,name,d=>d.getByText(/Đích · CAM 1 .*192\.0\.2\.11/).waitFor())
   await click('Ngắt '+name)
   await details(page,name,async d=>{
     await d.getByText(/Đã ngắt/).waitFor()
     await d.getByText(/Đích cuối · CAM 1/).waitFor()
   },'Enter')
 }
})

test('Output follows active CAM, locks and recovers after video loss',async t=>{
 const {page,context}=await openDesktop(t)
 const open=context.waitForEvent('page',{timeout:10000})
 await page.getByRole('button',{name:'Xuất toàn màn hình'}).click()
 const out=await open
 out.setDefaultTimeout(6000)
 const live=id=>out.locator('.playout[data-cam="'+id+'"] output[data-frame]').waitFor({state:'attached'})
 await live(1)
 await page.locator('.camera').nth(1).click()
 await live(2)
 await page.getByLabel('Nguồn xuất').selectOption('3')
 await live(3)
 const display=await page.getByLabel('Màn hình xuất').inputValue()
 const verify=status=>details(page,'Video Output',d=>d.getByText('Cửa sổ xuất · CAM 3 → '+display+' · '+status,{exact:true}).waitFor())
 await verify('Đang hiển thị')
 await page.locator('.camera').nth(0).click()
 await live(3)
 const video=on=>page.evaluate(on=>window.__TAURI_INTERNALS__.invoke('lab_action',{id:3,session:1,action:{type:'video',on}}),on)
 await video(false)
 await out.getByText('Mất hình').waitFor()
 await verify('Mất hình')
 await video(true)
 await live(3)
 await verify('Đang hiển thị')
 const closed=out.waitForEvent('close')
 await out.keyboard.press('Escape')
 await closed
 await details(page,'Video Output',d=>d.getByText(/Chưa nhận phản hồi/).waitFor())
})

test('Panel retarget stops old CAM and keeps independent feedback',async t=>{
 const {page,click,snap,cam}=await bench(t)
 await click('Gán VISCA vào CAM 1')
 await click('VISCA blue 50')
 await click('VISCA red -50')
 await click('VISCA pan 50')
 await cam(2)
 await click('Gán VISCA vào CAM 2')
 let {cameras}=await snap()
 assert.deepEqual([cameras[0].wb,cameras[0].tint,cameras[0].pan,cameras[0].speed,cameras[1].speed],[5700,-1,5,0,0])
 await click('VISCA tilt -50')
 await click('Gán Canon XC vào CAM 2')
 await click('Canon XC zoom 50')
 await click('Canon XC focus -50')
 await click('Canon XC iris 50')
 await click('Ngắt VISCA')
 const c=(await snap()).cameras[1]
 assert.deepEqual([c.tilt,c.speed,c.zoom_speed,c.focus,c.iris],[-5,0,50,495,5])
 await click('Stop Canon XC CAM 2')
 assert.equal((await snap()).cameras[1].zoom_speed,0)
 await click('Ngắt CAM 2')
 await page.getByText(/Panel online · CAM 2 offline/).waitFor()
})

for (const mjpeg of [false,true]) test((mjpeg?'MJPEG':'JPEG polling')+' receives, disconnects and recovers on HTTP',async t=>{
 const {createServer}=await import('node:http')
 const {page,click,label,snap}=await bench(t)
 await click('Live View')
 const jpeg=Buffer.from(await page.evaluate(()=>{
   const canvas=document.createElement('canvas')
   canvas.width=320;canvas.height=180
   const ctx=canvas.getContext('2d')
   ctx.fillStyle='red';ctx.fillRect(0,0,320,180)
   return canvas.toDataURL('image/jpeg').split(',')[1]
 }),'base64')
 let online=true,requests=0
 const server=createServer((req,res)=>{
   requests++
   res.setHeader('Access-Control-Allow-Origin','*')
   if(!online){res.writeHead(503);res.end();return}
   if(!mjpeg){res.setHeader('Content-Type','image/jpeg');res.end(jpeg);return}
   res.setHeader('Content-Type','multipart/x-mixed-replace; boundary=cam')
   const timer=setInterval(()=>{
     if(!online){res.destroy();return}
     res.write('--cam\r\nContent-Type: image/jpeg\r\n\r\n')
     res.write(jpeg.subarray(0,1))
     res.write(jpeg.subarray(1))
     res.write('\r\n')
   },150)
   res.on('close',()=>clearInterval(timer))
 })
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 t.after(()=>{server.closeAllConnections();server.close()})
 await page.locator('.tile summary').click()
 await label('URL video').fill('http://127.0.0.1:'+server.address().port+'/cam')
 if(mjpeg)await label('MJPEG').click()
 await click('Nhận HTTP')
 const red=()=>page.waitForFunction(()=>{
   const canvas=document.querySelector('.tile canvas')
   if(!canvas||canvas.hidden)return false
   const [r,g]=canvas.getContext('2d').getImageData(30,30,1,1).data
   return r>240&&g<10
 })
 await red()
 await page.waitForFunction(()=>Number(document.querySelector('.tile output').dataset.frame)>2)
 assert.ok(mjpeg?requests===1:requests>=3)
 online=false
 await page.locator('.tile strong').filter({hasText:'Mất hình'}).waitFor()
 await label('Iris đọc lại').selectOption('9')
 assert.equal((await snap()).cameras[0].iris,9)
 online=true
 await red()
 await click('Nguồn SIM')
 await page.locator('.tile small').filter({hasText:'· SIM'}).waitFor()
})

test('Narrow layout keeps controls and Stop within viewport at three scales',async t=>{
 const {page,context}=await openDesktop(t)
 await page.getByRole('button',{name:'Gán VISCA vào CAM 1'}).click()
 await page.getByRole('button',{name:'Multi View · 9'}).click()
 await page.locator('.tile summary').first().click()
 const session=await context.newCDPSession(page)
 for(const scale of [1,1.5,2]){
   await session.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
   const outside=await page.evaluate(()=>[...document.querySelectorAll('button,select,input,canvas')].filter(e=>e.getBoundingClientRect().right>innerWidth).map(e=>e.textContent||e.ariaLabel))
   assert.deepEqual(outside,[])
   const stop=page.getByRole('button',{name:'Stop VISCA CAM 1'})
   await stop.focus()
   assert.ok(await stop.evaluate(e=>document.activeElement===e && e.getBoundingClientRect().bottom<=innerHeight))
 }
 await session.detach()
})

test('UI-04 retry after reconnect is restricted to one field',async t=>{
 const {page,label,click,snap}=await bench(t)
 await label('Iris đọc lại').selectOption('10')
 await label('Shutter (1/s)').first().selectOption('125')
 await label('Đích 4').click()
 await label('Chép Iris').click()
 await label('Chép Shutter').click()
 await click('Xem trước')
 const connection=(online,session)=>page.evaluate(args=>window.__TAURI_INTERNALS__.invoke('set_connection',args),{id:4,session,online})
 await connection(false,1)
 await page.getByRole('button',{name:/Áp dụng bản/}).click()
 await connection(true,2)
 await click('Thử lại CAM 4 iris')
 const c=(await snap()).cameras[3]
 assert.deepEqual([c.iris,c.shutter],[10,50])
 await page.getByRole('button',{name:'Thử lại CAM 4 shutter'}).waitFor()
})
