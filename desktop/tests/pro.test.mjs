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
 await page.locator('#cues').getByText('CAM 2 · Cần zoom motor').waitFor()
 assert.ok(await button('Start cue').isDisabled())
 await button('Start cue').press('Enter')
 assert.equal((await snap()).cameras[1].cue,null)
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
 const apply=page.getByRole('button',{name:/Áp dụng bản/})
 await page.locator('#copy').getByText(/Nguồn đã đổi/).waitFor({timeout:2000})
 assert.ok(await apply.isDisabled())
 await apply.press('Enter')
 assert.equal(await focusedDescription(page),'Nguồn đã đổi · xem trước lại')
 const {copy}=await snap()
 await assert.rejects(page.evaluate(token=>window.__TAURI_INTERNALS__.invoke('lab_action',{
   id:1,session:1,action:{type:'apply_copy',token,row:null}
 }),copy.token),/Nguồn đã đổi/)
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

test('UI-06 RTSP startup failure keeps the failed route and keyboard retry focus',async t=>{
 const previous=process.env.MIDDLE_FFMPEG
 process.env.MIDDLE_FFMPEG='missing-ffmpeg-for-ui06.exe'
 t.after(()=>{
   if(previous===undefined)delete process.env.MIDDLE_FFMPEG
   else process.env.MIDDLE_FFMPEG=previous
 })
 const {page,button,label}=await bench(t)
 const cdp=await page.context().newCDPSession(page)
 const start=button('Phát RTSP')
 const alert=page.locator('#video-output > [role=alert]')
 for(const [index,scale] of [1,1.5,2].entries()){
   await cdp.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
   const id=index+1
   await label('Nguồn xuất').selectOption(String(id))
   await start.press('Enter')
   await alert.filter({hasText:'CAM '+id+' →'}).waitFor({timeout:3000})
   const message=await alert.innerText()
   assert.ok(message.includes('CAM '+id+' → rtsp://127.0.0.1:8554/live · Không mở được FFmpeg'))
   await checkFocus(start)
   assert.equal(await focusedDescription(page),message)
   await label('Nguồn xuất').selectOption('4')
   await details(page,'Video Output',async dialog=>{
     assert.match(await dialog.innerText(),/Nguồn chọn · CAM 4/)
     assert.equal(await dialog.getByRole('alert').innerText(),message)
     assert.ok(await dialog.evaluate(e=>e.scrollWidth<=e.clientWidth))
   })
 }
})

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
 const retry=page.getByRole('button',{name:'Thử lại CAM 4 shutter'})
 await label('Shutter (1/s)').first().selectOption('60')
 await page.locator('#copy').getByText(/Nguồn đã đổi/).waitFor()
 assert.ok(await retry.isDisabled())
 await retry.press('Enter')
 assert.match(await focusedDescription(page),/Nguồn đã đổi/)
 assert.equal((await snap()).cameras[3].shutter,50)
})

test('UI-04 lost REC acknowledgement and reconnect require verified transport',async t=>{
 const {page,click,label,snap}=await bench(t)
 const tile=page.locator('[data-cam="1"]')
 const row=page.locator('.recorder').filter({hasText:'IP-SIM-01'})
 await click('Live View')
 await tile.locator('summary').click()
 await label('Mất phản hồi IP-SIM-01').click()
 await row.getByRole('checkbox',{name:'Mất phản hồi IP-SIM-01',checked:true}).waitFor()
 await click('Bật REC')
 await row.getByText(/Chưa xác nhận/).waitFor()
 assert.match(await tile.innerText(),/REC chưa xác nhận/)
 assert.match(await page.locator('.camera').first().innerText(),/REC chưa xác nhận/)
 assert.equal(await tile.getByText('Bật REC').count(),0)
 await click('Ngắt CAM 1')
 await tile.getByText(/Mất điều khiển/).waitFor()
 assert.ok(await row.getByRole('button',{name:/Đọc lại/}).isDisabled())
 await click('Nối lại CAM 1')
 await tile.getByText(/● REC/).waitFor()
 await click('Dừng REC')
 await row.getByRole('status').filter({hasText:'Idle'}).waitFor()
 assert.equal((await snap()).cameras[0].recording,false)
})

test('P08 media fills while recording, retry only the affected device',async t=>{
 const {page,click,label,snap}=await bench(t)
 const row=page.locator('.recorder').filter({hasText:'HyperDeck A'})
 await label('Arm HyperDeck A').click()
 await row.getByRole('checkbox',{name:'Arm HyperDeck A',checked:true}).waitFor()
 await click('Start nhóm từ UI')
 await row.getByText(/● REC/).waitFor()
 await row.getByText(/00:59:5[0-9]/).waitFor()
 await label('Đầy HyperDeck A').click()
 await row.getByText(/Media đầy/).waitFor()
 assert.match(await row.innerText(),/00:00:00/)
 const s=await snap()
 assert.equal(s.recorders.devices['HyperDeck A'].recording,false)
 assert.equal(s.recorders.devices['ATEM Master'].recording,true)
 await label('Đầy HyperDeck A').click()
 await row.getByText(/01:00:00/).waitFor()
 await click('Start HyperDeck A')
 await row.getByText(/● REC/).waitFor()
 assert.equal((await snap()).recorders.operation,s.recorders.operation)
 await click('Stop nhóm từ UI')
 await row.getByRole('status').filter({hasText:'Idle'}).waitFor()
 assert.ok(Object.values((await snap()).recorders.devices).every(d=>!d.recording))
})

test('UI-05 Record Center identifies pending devices and supports keyboard readback and Stop',async t=>{
 const {page,context}=await openDesktop(t)
 const center=page.getByRole('group',{name:'Record Center · mô phỏng'})
 const deck=center.getByRole('group',{name:'HyperDeck B'})
 await deck.getByLabel('Arm HyperDeck B').press('Space')
 await deck.getByRole('checkbox',{name:'Arm HyperDeck B',checked:true}).waitFor()
 const cdp=await context.newCDPSession(page)
 for(const scale of [1,1.5,2]){
   await cdp.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
   await deck.getByLabel('Mất phản hồi HyperDeck B').press('Space')
   await deck.getByRole('checkbox',{name:'Mất phản hồi HyperDeck B',checked:true}).waitFor()
   await center.getByRole('button',{name:'Start nhóm từ UI'}).press('Enter')
   await deck.getByRole('status').filter({hasText:'Chưa xác nhận'}).waitFor()
   await center.getByText(/Stop nhóm áp dụng cho ATEM Master, HyperDeck B/).waitFor()
   assert.equal(await center.getByRole('group').count(),13)
   assert.deepEqual(await center.locator('button, label, span, p').evaluateAll(nodes=>nodes.filter(e=>e.getBoundingClientRect().right>innerWidth).map(e=>e.textContent)),[])
   await deck.getByRole('button',{name:'Đọc lại HyperDeck B'}).press('Enter')
   await deck.getByRole('status').filter({hasText:'● REC'}).waitFor()
   const stop=center.getByRole('button',{name:'Stop nhóm từ UI'})
   await stop.focus()
   assert.equal(await focusedDescription(page),'Stop nhóm áp dụng cho ATEM Master, HyperDeck B')
   assert.ok(await stop.evaluate(e=>document.activeElement===e && e.getBoundingClientRect().top>=0 && e.getBoundingClientRect().bottom<=innerHeight))
   await page.keyboard.press('Enter')
   await deck.getByRole('status').filter({hasText:'Idle'}).waitFor()
 }
 await cdp.detach()
})

test('WF-P06 Apply counts only writable cameras and explains skipped fields',async t=>{
 const {page,label,button,snap}=await bench(t)
 const apply=page.getByRole('button',{name:/Áp dụng bản/})
 await label('Đích 9').press('Space')
 await button('Xem trước').press('Enter')
 await apply.waitFor()
 assert.ok(await apply.isDisabled())
 await apply.press('Enter')
 assert.equal(await focusedDescription(page),'Không có trường nào có thể áp dụng · 1 trường bỏ qua')
 assert.equal((await snap()).copy.applied,false)
 await label('Đích 3').press('Space')
 await label('Chép Iris').press('Space')
 await button('Xem trước').press('Enter')
 await apply.waitFor()
 assert.match(await apply.textContent(),/· 1 máy$/)
 assert.match(await page.locator('#copy caption').textContent(),/· 2 máy đã chọn$/)
 await apply.focus()
 assert.equal(await focusedDescription(page),'CAM 3 · 2 trường áp dụng · 2 trường bỏ qua')
 await label('Iris Auto').press('Space')
 const warning=page.locator('#copy').getByRole('alert')
 await warning.waitFor()
 assert.ok(await apply.isDisabled())
 await label('Iris Auto').press('Space')
 await warning.waitFor({state:'detached'})
 await apply.focus()
 await page.keyboard.press('Enter')
 await page.getByText('2 đã xác nhận · 2 bỏ qua · 0 cần thử lại').waitFor()
 assert.deepEqual((await snap()).copy.rows.map(r=>r.actual),[null,null,5600,4])
})

test('UI-04 changed destinations, fields and rounding invalidate Apply',async t=>{
 const {page,label,click,snap}=await bench(t)
 await label('Shutter (1/s)').first().selectOption('125')
 await label('Đích 3').click()
 await label('Chép Shutter').click()
 await click('Xem trước')
 await page.getByText('Cần cho phép làm tròn',{exact:false}).waitFor()
 const apply=page.getByRole('button',{name:/Áp dụng bản/})
 for(const choice of ['Cho phép làm tròn','Chép WB','Đích 9']){
   await label(choice).click()
   assert.equal(await apply.count(),0,choice)
   await click('Xem trước')
   await apply.waitFor()
 }
 const table=page.getByRole('table',{name:/CAM 1/})
 assert.deepEqual(await table.locator('tbody tr').first().locator('th,td').allTextContents(),
   ['CAM 3 · Shutter (1/s)','125','50','130','Chờ áp dụng'])
 await table.getByText('Thiếu profile sao chép').waitFor()
 await apply.click()
 await page.getByText('1 đã xác nhận · 1 bỏ qua · 0 cần thử lại').waitFor()
 assert.deepEqual((await snap()).cameras.map(c=>c.shutter),[125,50,130,50,50,50,50,50,50])
})

test('UI-03 routing summary distinguishes Master target from held axis',async t=>{
 const {page,label,click,cam}=await bench(t)
 await label('Chế độ đích').selectOption('1')
 await click('Gán controller vào CAM 1')
 await click('Input 50%')
 await cam(2)
 const rows=page.getByRole('table',{name:'Multi-Operator'}).locator('tbody tr')
 assert.equal(await rows.count(),3)
 assert.deepEqual(await rows.first().locator('th,td').allTextContents(),
   ['Gamepad · A','Master · CAM 2','CAM 1 · pan 50%'])
 await rows.nth(1).getByText('Fixed ID · CAM 1').waitFor()
 await click('Nhả cần')
 await rows.first().getByText('Không giữ trục').waitFor()
})

test('UI-05 keyboard navigation, panel accessibility tree and narrow tables',async t=>{
 const {page,context}=await openDesktop(t)
 const session=await context.newCDPSession(page)
 const links=page.getByRole('navigation').getByRole('link')
 await links.first().waitFor()
 assert.equal(await links.count(),12)
 await page.getByLabel('Thứ tự preset').fill('1,2,1')
 await page.getByLabel('Đầy HyperDeck A').press('Space')
 await page.getByLabel('Đích 9').click()
 await page.getByRole('button',{name:'Xem trước'}).click()
 await page.getByRole('button',{name:'Gán VISCA vào CAM 1'}).click()
 await page.getByRole('button',{name:'Gán Canon XC vào CAM 1'}).click()
 for(const scale of [1,1.5,2]){
   await session.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
   for(const link of await links.all()){
     const id=(await link.getAttribute('href')).slice(1)
     await link.focus()
     await page.keyboard.press('Enter')
     await page.waitForFunction(id=>document.activeElement.id===id,id,{timeout:2000})
     await page.keyboard.press('Tab')
     assert.ok(await page.evaluate(id=>document.getElementById(id).contains(document.activeElement),id),id)
   }
   assert.deepEqual(await page.locator('table,th,td').evaluateAll(nodes=>nodes.filter(e=>e.scrollWidth>e.clientWidth+1 || e.getBoundingClientRect().right>innerWidth).map(e=>e.textContent)),[])
   for(const name of ['VISCA','Canon XC','Video Output']){
     await details(page,name,async dialog=>{
       assert.ok(await dialog.evaluate(d=>{
         const rect=document.activeElement.getBoundingClientRect()
         return d.scrollWidth<=d.clientWidth && rect.top>=0 && rect.bottom<=innerHeight
       }))
     })
   }
   const {nodes}=await session.send('Accessibility.getFullAXTree')
   const buttons=nodes.filter(n=>n.role?.value==='button')
   assert.equal(buttons.filter(n=>!n.name?.value).length,0)
   for(const name of ['VISCA pan -50','Canon XC focus 50','Stop VISCA CAM 1','Stop Canon XC CAM 1',
     'Lên bước 2','Xuống bước 1','Chỉnh lựa chọn','Xem hàng lỗi · HyperDeck A']){
     assert.ok(buttons.some(n=>n.name.value===name),name)
   }
   for(const name of ['Lên bước 2','Chỉnh lựa chọn','Xem hàng lỗi · HyperDeck A']){
     const control=page.getByRole('button',{name,exact:true})
     await control.focus()
     assert.ok(await control.evaluate(e=>{
       const r=e.getBoundingClientRect()
       return e===document.activeElement && r.left>=0 && r.right<=innerWidth && r.top>=0 && r.bottom<=innerHeight
     }),name)
   }
 }
})

test('P02 ATEM loss requires fresh Link readback and unsupported CAM stays blocked',async t=>{
 const {page,label,button,click,cam}=await bench(t)
 await click('Bật Link')
 await page.getByText(/ATEM · 5600 K · iris 4/).waitFor()
 await click('Ngắt ATEM')
 await page.getByText(/Chưa đồng bộ/).waitFor()
 assert.ok(await button('Bật Link').isDisabled())
 assert.equal(await button('Gửi từ panel').count(),0)
 await label('Iris đọc lại').selectOption('8')
 await click('Nối ATEM')
 await click('Bật Link')
 await page.getByText(/ATEM · 5600 K · iris 8/).waitFor()
 assert.equal(await label('Panel iris').inputValue(),'8')
 await cam(9)
 await page.getByText('Generic VISCA · thiếu profile shading').waitFor()
 assert.equal(await button('Bật Link').count(),0)
})

test('UI-03 panel takeover keeps the independent zoom axis',async t=>{
 const {page,click,snap}=await bench(t)
 for(const name of ['VISCA','Canon XC']){
   await click('Gán '+name+' vào CAM 1')
   await click(name+' tilt -50')
   await click(name+' zoom 50')
   await click('Input 50%')
   const alert=page.locator('.lab > [role=alert]')
   await alert.waitFor()
   assert.match(await alert.innerText(),new RegExp(name+' đang giữ'))
   await click('Tiếp quản tilt → pan CAM 1 · '+name+' → controller 1 (+50%)')
   const c=(await snap()).cameras[0]
   assert.deepEqual([c.owner,c.speed,c.zoom_owner,c.zoom_speed],[0,50,name==='VISCA'?3:4,50])
   await click('Stop '+name+' CAM 1')
   const after=(await snap()).cameras[0]
   assert.deepEqual([after.owner,after.speed,after.zoom_owner,after.zoom_speed],[0,50,null,0])
   await click('Nhả cần')
 }
})

test('UI-03 keyboard stops a background cue without changing active camera',async t=>{
 const {page,click,label,button,snap,cam}=await bench(t)
 await label('Loại cue').selectOption('zoom')
 await click('Lưu cue')
 await click('Start cue')
 await page.getByText(/CAM 1 · zoom · bank/).waitFor()
 assert.equal(await page.getByRole('button',{name:/Tiếp quản cue/}).count(),0)
 await click('Input 50%')
 await cam(2)
 await click('Lưu slot 1')
 await click('Lưu cue')
 await click('Start cue')
 await button('Stop cue CAM 2').focus()
 await page.keyboard.press('Tab')
 assert.equal(await page.evaluate(()=>document.activeElement.textContent),'Stop cue CAM 1')
 await page.keyboard.press('Enter')
 await page.getByText(/CAM 1 · zoom · bank/).waitFor({state:'hidden'})
 const {cameras}=await snap()
 assert.equal(cameras[0].cue,null)
 assert.equal(cameras[0].speed,50)
 assert.equal(cameras[1].cue.cue.kind,'sequence')
 assert.equal(await button('Stop cue CAM 2').evaluate(el=>el===document.activeElement),true)
})

test('WF-P02 separates requested WB from readback and clears stale values',async t=>{
 const {page,click,label,cam}=await bench(t)
 await click('Bật Link')
 await label('Panel WB (K)').fill('5549')
 await label('Panel iris').fill('7')
 await click('Gửi từ panel')
 await page.getByText(/ATEM · 5500 K · iris 7/).waitFor()
 const link=page.locator('#link')
 const rows=link.locator('tbody tr')
 assert.deepEqual(await rows.first().locator('th,td').allTextContents(),['WB','Panel ATEM','5549 K','5500 K'])
 await link.getByText('Tally · PGM').waitFor()
 await click('Preview CAM 1')
 await link.getByText('Tally · PGM · PVW').waitFor()
 await label('Iris đọc lại').selectOption('8')
 await rows.last().getByText('8',{exact:true}).waitFor()
 assert.deepEqual(await rows.last().locator('th,td').allTextContents(),['Iris','CAM 1','—','8'])
 await cam(2)
 await cam(1)
 assert.match(await rows.first().innerText(),/5549 K/)
 await click('Ngắt ATEM')
 await link.getByText(/Dữ liệu cũ · mất ATEM/).waitFor()
 assert.equal(await rows.count(),0)
 await click('Nối ATEM')
 await click('Bật Link')
 await rows.first().getByText('5500 K').waitFor()
 assert.deepEqual(await rows.first().locator('th,td').allTextContents(),['WB','CAM 1','—','5500 K'])
 await click('Ngắt CAM 1')
 await link.getByText(/Dữ liệu cũ · mất CAM 1/).waitFor()
 assert.equal(await rows.count(),0)
})

test('WF-P04 reorder presets by keyboard and follow the running slot',async t=>{
 const {page,label,button,click,snap}=await bench(t)
 await click('Lưu slot 1')
 await page.locator('#presets select').selectOption('2')
 await click('Lưu slot 2')
 await label('Thứ tự preset').fill('1,2,1')
 assert.equal(await button('Lên bước 2').count(),1)
 await button('Lên bước 2').press('Enter')
 assert.equal(await label('Thứ tự preset').inputValue(),'2,1,1')
 assert.ok(await button('Lên bước 1').isDisabled())
 assert.ok(await button('Xuống bước 3').isDisabled())
 await button('Xuống bước 1').press('Enter')
 assert.equal(await label('Thứ tự preset').inputValue(),'1,2,1')
 await button('Lên bước 2').press('Enter')
 await click('Lưu cue')
 await click('Start cue')
 await page.getByText(/CAM 1 · sequence · bank 1 · bước 1\/3 · slot 2/).waitFor()
 assert.deepEqual((await snap()).cameras[0].cue.cue.slots,[2,1,1])
 await page.getByText(/CAM 1 · sequence · bank 1 · bước 2\/3 · slot 1/).waitFor()
 await button('Stop cue CAM 1').press('Enter')
 await page.locator('#cues').getByText(/CAM 1 · sequence/).waitFor({state:'hidden'})
})

test('WF-P06 keyboard edit discards the preview and keeps choices',async t=>{
 const {page,label,button}=await bench(t)
 const step=page.locator('#copy [aria-current="step"]')
 assert.equal(await step.textContent({timeout:1500}),'1 Chọn')
 await label('Đích 2').press('Space')
 await button('Xem trước').press('Enter')
 await button('Chỉnh lựa chọn').waitFor()
 assert.equal(await step.textContent(),'2 Xem trước')
 await button('Chỉnh lựa chọn').press('Enter')
 assert.ok(await label('Đích 2').isChecked())
 assert.ok(await label('Đích 2').evaluate(e=>e===document.activeElement))
 assert.equal(await page.getByRole('button',{name:/Áp dụng bản/}).count(),0)
 await button('Xem trước').press('Enter')
 await page.getByRole('button',{name:/Áp dụng bản/}).press('Enter')
 const summary=page.getByText(/1 đã xác nhận · 0 bỏ qua/)
 await summary.waitFor()
 await checkFocus(summary)
 assert.equal(await step.textContent(),'3 Kết quả')
})

test('WF-P08 keyboard jumps to each failed device without changing transport',async t=>{
 const {page,label,button,snap}=await bench(t)
 for(const deck of ['HyperDeck A','HyperDeck B']) await label('Đầy '+deck).press('Space')
 await page.getByText(/· 2 lỗi/).waitFor()
 for(const deck of ['HyperDeck B','HyperDeck A']){
   const jump=button('Xem hàng lỗi · '+deck)
   assert.equal(await jump.count(),1)
   await jump.press('Enter')
   const row=page.getByRole('group',{name:deck,exact:true})
   assert.ok(await row.evaluate(e=>e===document.activeElement && e.matches(':focus-visible')))
   await row.getByText(/Media đầy/).waitFor()
   await label('Đầy '+deck).press('Space')
   await jump.waitFor({state:'hidden'})
 }
 assert.equal((await snap()).recorders.operation,0)
})

async function focusedDescription(page){
 const session=await page.context().newCDPSession(page)
 try{
   const {root}=await session.send('DOM.getDocument')
   const {nodeId}=await session.send('DOM.querySelector',{nodeId:root.nodeId,selector:':focus'})
   const {nodes}=await session.send('Accessibility.getPartialAXTree',{nodeId,fetchRelatives:false})
   return nodes[0].description?.value??''
 }finally{await session.detach()}
}

async function checkFocus(button){
 assert.ok(await button.evaluate(e=>{
   const box=e.getBoundingClientRect()
   return e===document.activeElement && e.matches(':focus-visible') &&
     box.top>=0 && box.bottom<=innerHeight && box.left>=0 && box.right<=innerWidth
 }),await button.textContent())
}

test('UI-05 starting a cue puts keyboard focus on the matching Stop',async t=>{
 const {page,button,click,snap}=await bench(t)
 await click('Lưu slot 1')
 await click('Lưu cue')
 await button('Start cue').and(page.locator(':enabled')).waitFor()
 await button('Start cue').press('Enter')
 await page.getByText(/CAM 1 · sequence · bank 1/).waitFor()
 await checkFocus(button('Stop cue CAM 1'))
 await page.keyboard.press('Enter')
 await page.getByText(/CAM 1 · sequence · bank 1/).waitFor({state:'hidden'})
 assert.equal((await snap()).cameras[0].cue,null)
})

test('UI-05 group transport keeps keyboard focus on the same source',async t=>{
 const {page,button,snap}=await bench(t)
 const cdp=await page.context().newCDPSession(page)
 for(const scale of [1,1.5,2]){
   await cdp.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
   for(const source of ['UI','Master']){
     const start=button('Start nhóm từ '+source)
     await start.press('Enter')
     const scope=page.getByText(/Stop nhóm áp dụng cho ATEM Master/)
     await scope.waitFor()
     await checkFocus(button('Stop nhóm từ '+source))
     assert.equal(await focusedDescription(page),await scope.textContent())
     await page.keyboard.press('Enter')
     await scope.waitFor({state:'hidden'})
     await checkFocus(start)
     assert.deepEqual((await snap()).recorders.members,[])
   }
 }
 await cdp.detach()
})

test('UI-05 disconnecting a panel restores focus and identifies the lost route',async t=>{
 const {page,button,cam}=await bench(t)
 for(const panel of ['VISCA','Canon XC']){
   await cam(1)
   await button('Gán '+panel+' vào CAM 1').press('Enter')
   const disconnect=button('Ngắt '+panel)
   await disconnect.waitFor()
   await cam(2)
   const assign=button('Gán '+panel+' vào CAM 2')
   await disconnect.press('Enter')
   await disconnect.waitFor({state:'hidden'})
   await checkFocus(assign)
   await page.getByRole('status').filter({hasText:panel+' · Đã ngắt · CAM 1'}).waitFor()
   assert.equal(await focusedDescription(page),panel+' · Đã ngắt · CAM 1')
   await assign.press('Enter')
   await disconnect.waitFor()
   assert.equal(await focusedDescription(page),'')
 }
})

test('UI-05 recorder live messages identify each failed deck',async t=>{
 const {page,label}=await bench(t)
 for(const deck of ['HyperDeck A','HyperDeck B']){
   await label('Đầy '+deck).press('Space')
   const status=page.getByRole('group',{name:deck,exact:true}).getByRole('status')
   await status.filter({hasText:'Media đầy'}).waitFor()
   assert.match(await status.ariaSnapshot(),new RegExp(deck+' .*Media đầy'))
   assert.equal(await status.getAttribute('aria-atomic'),'true')
 }
 for(const deck of ['HyperDeck B','HyperDeck A']){
   await page.getByRole('button',{name:'Xem hàng lỗi · '+deck}).press('Enter')
   assert.match(await focusedDescription(page),new RegExp(deck+' .*Media đầy'))
 }
})

test('UI-04 keyboard focus follows copy failures and the retried field',async t=>{
 const {page,label,button,snap}=await bench(t)
 const cdp=await page.context().newCDPSession(page)
 const connection=(online,session)=>page.evaluate(args=>window.__TAURI_INTERNALS__.invoke('set_connection',args),{id:4,session,online})
 await label('Đích 4').press('Space')
 await label('Chép Iris').press('Space')
 let session=1
 for(const scale of [1,1.5,2]){
   await cdp.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
   const iris=scale===1.5?8:10
   await label('Iris đọc lại').selectOption(String(iris))
   await button('Xem trước').press('Enter')
   const apply=page.getByRole('button',{name:/Áp dụng bản/})
   await apply.waitFor()
   await connection(false,session++)
   await apply.press('Enter')
   const wb=button('Thử lại CAM 4 wb')
   await wb.waitFor()
   await checkFocus(wb)
   assert.equal(await focusedDescription(page),'Phiên đã đổi')
   await page.keyboard.press('Tab')
   const retry=button('Thử lại CAM 4 iris')
   await checkFocus(retry)
   await page.keyboard.press('Enter')
   await page.locator('#copy').getByText('Mất kết nối',{exact:false}).waitFor()
   await checkFocus(retry)
   assert.equal(await focusedDescription(page),'Mất kết nối')
   await connection(true,session++)
   await page.keyboard.press('Enter')
   await retry.waitFor({state:'detached'})
   const result=page.locator('#copy tr').filter({hasText:'CAM 4 · Iris'}).locator('td').last()
   await checkFocus(result)
   assert.equal(await result.textContent(),String(iris))
   assert.equal(await result.getAttribute('aria-label'),'CAM 4 · Iris · Đọc lại '+iris)
   assert.equal((await snap()).cameras[3].iris,iris)
   assert.ok(await wb.isVisible())
 }
})

test('UI-06 both connected panels identify a lost CAM and resume without replay',async t=>{
 const {page,click,button,cam,snap}=await bench(t)
 const panels=['VISCA','Canon XC']
 for(const name of panels) await click('Gán '+name+' vào CAM 1')
 await click('VISCA pan 50')
 await click('Canon XC zoom 50')
 await click('Ngắt CAM 1')
 await cam(2)
 for(const name of panels){
   const group=page.getByRole('group',{name:new RegExp('^'+name+' · panel')})
   await group.getByText(/Panel online · CAM 1 offline/).waitFor()
   assert.ok(await button(name+' pan 50').isDisabled())
   assert.ok(await button('Enquiry '+name).isDisabled())
   assert.ok(await button('Ngắt '+name).isEnabled())
   assert.match(await group.getByRole('status').innerText(),new RegExp(name+' · Panel online · CAM 1 offline'))
   assert.match(await group.innerText(),/Dữ liệu cũ · Pan/)
 }
 await cam(1)
 await click('Nối lại CAM 1')
 for(const name of panels){
   await button('Enquiry '+name).press('Enter')
   const group=page.getByRole('group',{name:new RegExp('^'+name+' · panel')})
   await group.getByText(/Panel online · CAM 1 online .*lệnh enquiry/).waitFor()
   assert.doesNotMatch(await group.innerText(),/Dữ liệu cũ|offline/)
 }
 const c=(await snap()).cameras[0]
 assert.deepEqual([c.pan,c.speed,c.zoom_speed],[5,0,0])
})

test('WF-P04 hardware requirements follow the selected axes and reconnect requires Start',async t=>{
 const {page,button,click,label,snap}=await bench(t)
 const start=button('Start cue')
 await label('Loại cue').selectOption('shake')
 await click('Lưu cue')
 await click('Start cue')
 await page.getByText(/CAM 1 · shake · bank 1/).waitFor()
 for(const [remove,restore,reason] of [
   ['Ngắt LAN APC-R','Nối LAN APC-R','Cần kết nối LAN APC-R'],
   ['Tháo gimbal CAM 1','Gắn gimbal CAM 1','Cần gimbal'],
   ['Tháo zoom motor','Gắn zoom motor','Cần zoom motor']
 ]){
   if(remove==='Tháo zoom motor'){
     await click(remove)
     assert.ok((await snap()).cameras[0].cue)
     await click('Stop cue CAM 1')
     await page.locator('#cues').getByLabel('Zoom',{exact:true}).check()
     await click('Lưu cue')
   }else await click(remove)
   await button(restore).waitFor()
   await button('Lưu cue').focus()
   await page.keyboard.press('Tab')
   await checkFocus(start)
   assert.equal(await focusedDescription(page),'CAM 1 · '+reason)
   assert.ok(await start.isDisabled())
   await page.keyboard.press('Enter')
   assert.equal((await snap()).cameras[0].cue,null)
   await click(restore)
   await button(remove).waitFor()
   assert.equal((await snap()).cameras[0].cue,null)
   await start.press('Enter')
   await page.getByText(/CAM 1 · shake · bank 1/).waitFor()
   await checkFocus(button('Stop cue CAM 1'))
 }
 await page.keyboard.press('Enter')
 assert.equal((await snap()).cameras[0].cue,null)
})

test('WF-P08 preview describes the next group and keeps Stop bound to current members',async t=>{
 const {page,button,label,snap}=await bench(t)
 await label('Arm HyperDeck B').click()
 await label('Arm HyperDeck B').and(page.locator(':checked')).waitFor()
 for(const source of ['UI','Master']){
   const start=button('Start nhóm từ '+source)
   await start.focus()
   assert.equal(await focusedDescription(page),'Start nhóm · 2 đích · ATEM Master, HyperDeck B')
 }
 await page.keyboard.press('Enter')
 const stop=button('Stop nhóm từ Master')
 await page.locator('#recording-scope').waitFor()
 await label('Arm HyperDeck B').click()
 await label('Arm ATEM Aux').click()
 await label('Arm ATEM Aux').and(page.locator(':checked')).waitFor()
 await stop.focus()
 assert.equal(await focusedDescription(page),'Stop nhóm áp dụng cho ATEM Master, HyperDeck B')
 await page.keyboard.press('Enter')
 await page.locator('#recording-preview').waitFor()
 await checkFocus(button('Start nhóm từ Master'))
 assert.equal(await focusedDescription(page),'Start nhóm · 2 đích · ATEM Master, ATEM Aux')
 assert.deepEqual((await snap()).recorders.members,[])
 await button('Start nhóm từ UI').press('Enter')
 await page.locator('#recording-scope').waitFor()
 assert.deepEqual((await snap()).recorders.members,['ATEM Aux','ATEM Master'])
 await button('Stop nhóm từ UI').press('Enter')
 await page.locator('#recording-preview').waitFor()
})
