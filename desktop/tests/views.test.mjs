import { spawnSync } from 'node:child_process'
import test from 'node:test'
import assert from 'node:assert/strict'
import { openDesktop } from './desktop-session.mjs'
import { createServer } from 'node:http'

test('HTTP 4/9 sources, isolated recovery, UI-05 labels and OSD pixels', async t => {
  const {page,context} = await openDesktop(t)
  await page.locator('.camera').first().waitFor()
  const levels = [250,4,32,60,90,120,150,180,210]
  const images = await page.evaluate(values => values.map(y => {
    const c=document.createElement('canvas')
    c.width=640
    c.height=360
    const ctx=c.getContext('2d')
    ctx.fillStyle=`rgb(${y},${y},${y})`
    ctx.fillRect(0,0,640,360)
    ctx.fillStyle='red'
    ctx.fillRect(320,0,64,64)
    return c.toDataURL('image/jpeg',1).split(',')[1]
  }), levels)
  const frames=images.map(s=>Buffer.from(s,'base64'))
  let lost=false
  const server=createServer((req,res)=>{
    const id=Number(req.url.slice(1))
    res.setHeader('Access-Control-Allow-Origin','*')
    if(lost && id===1){res.writeHead(503);res.end();return}
    res.setHeader('Content-Type','image/jpeg')
    res.end(frames[id-1])
  })
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
  t.after(()=>{server.closeAllConnections();server.close()})
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  await page.evaluate(async port=>{
    for(let id=1;id<=9;id++){
      const send=action=>window.__TAURI_INTERNALS__.invoke('lab_action',{id,session:1,action})
      await send({type:'feed',url:'http://127.0.0.1:'+port+'/'+id,mjpeg:false})
      if(id<=2) await send({type:'record',on:true})
    }
  },server.address().port)
  const check=size=>page.waitForFunction(values=>values.every((y,i)=>{
    const canvas=document.querySelectorAll('.tile canvas')[i]
    return canvas && !canvas.hidden && Math.abs(canvas.getContext('2d').getImageData(30,30,1,1).data[0]-y)<=2
  }),levels.slice(0,size))
  for(const size of [4,9]){
    await click('Multi View · '+size)
    await check(size)
  }
  const session=await context.newCDPSession(page)
  const tiles=page.locator('.tile')
  await page.getByLabel('Chế độ đích').selectOption('1')
  await click('Gán controller vào CAM 1')
  for(const scale of [1,1.5,2]){
    await session.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
    for(const i of [0,1]){
      const tile=tiles.nth(i)
      assert.match(await tile.innerText(),i===0?/CAM 1 .*ACTIVE[\s\S]*PGM .*REC/:/CAM 2 [\s\S]*PVW .*REC/)
      assert.ok(await tile.evaluate(e=>{
        const bottom=e.querySelector('.source').nextElementSibling.getBoundingClientRect().bottom
        const top=e.querySelector('canvas').getBoundingClientRect().top
        // WebView2 rounds offscreen coordinates independently at fractional Windows scaling.
        return e.scrollWidth<=e.clientWidth && bottom-top<0.01
      }))
      await page.locator('.camera').nth(i).click()
      await click('Input 50%')
      await page.locator('.lab p').filter({hasText:'CAM '+(i+1)+' · pan 50%'}).waitFor()
      await page.getByRole('button',{name:'Recall CAM '+(i+1),exact:true}).focus()
      await page.keyboard.press('Tab')
      const stop=page.getByRole('button',{name:'Stop CAM '+(i+1),exact:true})
      assert.ok(await stop.evaluate(e=>{
        const b=e.getBoundingClientRect()
        return e.matches(':focus-visible') && getComputedStyle(e).outlineStyle==='solid' &&
          b.left>=0 && b.top>=0 && b.right<=innerWidth && b.bottom<=innerHeight &&
          document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)===e
      }))
      await page.keyboard.press('Enter')
      await page.waitForFunction(async i=>{
        const c=(await window.__TAURI_INTERNALS__.invoke('snapshot')).cameras[i]
        return c.speed===0 && c.owner===null && c.recording
      },i,{timeout:2000})
      await check(9)
    }
    await page.locator('.camera').first().click()
  }
  await session.detach()
  lost=true
  await tiles.first().getByText('Mất hình').waitFor()
  const others=()=>tiles.locator('output').evaluateAll(nodes=>nodes.slice(1).map(e=>Number(e.dataset.frame)))
  await page.waitForFunction(before=>before.every((n,i)=>Number(document.querySelectorAll('.tile output')[i+1].dataset.frame)>n),await others())
  lost=false
  await check(9)
  await tiles.first().locator('summary').click()
  const pixel=(x,y,rgb)=>page.waitForFunction(([x,y,rgb])=>{
    const p=document.querySelector('.tile canvas').getContext('2d').getImageData(x,y,1,1).data
    return rgb.every((v,i)=>Math.abs(p[i]-v)<=2)
  },[x,y,rgb])
  for(const [name,x,y,color] of [
    ['Zebra',30,30,[0,0,0]],['Viền nét',319,30,[255,60,50]],
    ['LUT đơn sắc',350,30,[35,35,35]],['Scope',632,350,[192,237,150]]
  ]){
    await click(name)
    await pixel(x,y,color)
    await click(name)
    await pixel(x,y,x===350?[254,0,0]:[250,250,250])
  }
})

for (const pro of [false,true]) test(pro ? 'Live View, tile routing, independent video loss and UI-02' : 'Pro off · Live View, OSD, tally and recovery', { timeout:90000 }, async t => {
  const { page, context } = await openDesktop(t,undefined,undefined,pro)
  const tile = id => page.locator('[data-cam="'+id+'"]')
  const click = (name, root=page) => root.getByRole('button',{name,exact:true}).click()
  const snapshot = () => page.evaluate(() => window.__TAURI_INTERNALS__.invoke('snapshot'))
  const frame = id => tile(id).locator('output').getAttribute('data-frame').then(Number)
  const live = id => tile(id).locator('output').filter({hasText:/· [1-9]\d* FPS/}).waitFor()
  const iris = page.getByLabel('Iris đọc lại')
  await click('Live View')
  await live(1)
  const before = await snapshot()
  await tile(1).locator('summary').click()
  await tile(1).getByLabel('Profile').selectOption('180')
  for (const name of ['Viền nét','Zebra','Scope','LUT đơn sắc']) await click(name,tile(1))
  await live(1)
  const pixels = await tile(1).locator('canvas').evaluate(c => {
    const ctx = c.getContext('2d')
    return [c.width,ctx.getImageData(0,0,c.width,c.height).data.some((v,i,p) =>
      i%4===0 && v===255 && p[i+1]===60)]
  })
  assert.deepEqual(pixels,[320,true])
  assert.deepEqual(await snapshot(),before)
  await click('Ngắt hình',tile(1))
  await tile(1).getByText('Mất hình').waitFor()
  await iris.selectOption('7')
  await tile(1).getByText(/Iris 7/).waitFor()
  await click('Nối hình',tile(1))
  await live(1)
  await click('Ngắt ATEM')
  await tile(1).getByText(/Tally cũ/).waitFor()
  await click('Nối ATEM')
  if (!pro) {
    assert.equal(before.pro,false)
    assert.equal(await page.getByText(/Multi View/).count(),0)
    return
  }
  await tile(1).locator('summary').click()
  await click('Multi View · 4')
  await tile(4).locator('.source').click()
  await page.locator('.lab').getByLabel(/^Slot/).selectOption('2')
  await click('Lưu slot 2')
  assert.equal((await snapshot()).lab.settings.slots['4/2'].iris,4)
  await iris.selectOption('9')
  await tile(4).getByText(/Iris 9/).waitFor()
  await tile(1).locator('.source').click()
  for (const size of [4,9]) {
    if (size===9) await click('Multi View · 9')
    assert.equal(await page.locator('.tile').count(),size)
    const others = Array.from({length:size},(_,i)=>i+1).filter(id=>id!==3)
    await Promise.all(others.map(live))
    await click('Ngắt hình',tile(3))
    await tile(3).getByText('Mất hình').waitFor()
    const frames = await Promise.all(others.map(frame))
    const lost = await frame(3)
    await tile(4).getByLabel('Slot').selectOption('2')
    const prior = (await snapshot()).log.length
    await click('Gọi preset 2 trên CAM 4',tile(4))
    if (process.env.GRID_FFMPEG) {
      const shots = []
      for (let i=0;i<12;i++) shots.push(await page.locator('.grid').screenshot({type:'jpeg'}))
      const result = spawnSync(process.env.GRID_FFMPEG, ['-y','-f','image2pipe','-c:v','mjpeg','-r','6','-i','pipe:0',
        '-c:v','libvpx','-b:v','2M','../docs/grid-'+size+'.webm'], {input:Buffer.concat(shots)})
      assert.equal(result.status,0,result.stderr?.toString())
    }
    await tile(4).getByText(/Iris 4/).waitFor()
    await page.locator('ol li').nth(prior+1).waitFor()
    await page.locator('ol li').first().getByText('Đã xác nhận').waitFor()
    const state = await snapshot()
    assert.equal(state.log.length,prior+2)
    assert.equal(state.log[0].operation,state.log[1].operation)
    assert.equal(state.cameras[3].iris,4)
    assert.ok(state.log.every(e=>e.camera===4))
    assert.equal(await tile(1).locator('.source').getAttribute('aria-pressed'),'true')
    assert.equal(await frame(3),lost)
    for (const [i,id] of others.entries()) assert.ok(await frame(id)>frames[i])
    t.diagnostic(JSON.stringify({size,log:state.log,stats:await page.locator('.tile output').allTextContents()}))
    await click('Nối hình',tile(3))
    await live(3)
  }
  for (const id of [1,2]) {
    await tile(id).locator('summary').click()
    await click('Bật REC',tile(id))
    await tile(id).getByText(/● REC/).waitFor()
  }
  await tile(2).locator('.source').click()
  await click('Lưu slot 1')
  await iris.selectOption('11')
  await tile(2).getByText(/Iris 11/).waitFor()
  await click('Ngắt hình',tile(1))
  await tile(1).getByText('Mất hình').waitFor()
  assert.match(await tile(1).innerText(),/PGM .*REC/)
  assert.match(await tile(2).innerText(),/ACTIVE[\s\S]*PVW .*REC/)
  await click('Gọi preset 1 trên CAM 2',tile(2))
  await tile(2).getByText(/Iris 4/).waitFor()
  assert.equal((await snapshot()).log[0].camera,2)
  await click('Multi View · 9')
  assert.equal(await page.locator('canvas').count(),0)
  await page.reload()
  await click('Live View')
  await click('Nối hình',tile(1))
  await live(1)
  assert.equal(await tile(1).locator('canvas').getAttribute('width'),'320')
  const opening = context.waitForEvent('page')
  await click('Mở Monitor')
  const monitor = await opening
  await click('Multi View · 4',monitor)
  const other = monitor.locator('[data-cam="1"]')
  await other.locator('output').filter({hasText:/· [1-9]\d* FPS/}).waitFor()
  assert.equal(await other.locator('canvas').getAttribute('width'),'320')
  const current = await frame(1)
  assert.ok(Math.abs(current-Number(await other.locator('output').getAttribute('data-frame')))<10)
  await click('Ngắt hình',other)
  await tile(1).getByText('Mất hình').waitFor()
  await click('Nối hình',tile(1))
  await other.locator('output').filter({hasText:/· [1-9]\d* FPS/}).waitFor()
  const closing = monitor.waitForEvent('close')
  await click('Đóng Monitor',monitor)
  await closing
  const last = await frame(1)
  await page.waitForFunction(n=>Number(document.querySelector('.tile output').dataset.frame)>n,last)
  await click('Multi View · 4')
  await tile(1).locator('summary').click()
  await tile(1).getByLabel('Nguồn',{exact:true}).selectOption('9')
  await live(9)
  assert.equal(await page.locator('.tile').first().getAttribute('data-cam'),'9')
  await tile(9).locator('summary').click()
  await tile(9).getByLabel('Nhãn').fill('Bàn thử')
  await click('Làm mới',tile(9))
  await live(9)
  assert.match(await tile(9).locator('.source').innerText(),/Bàn thử/)
})

test('UI-05 · named camera groups, quiet frame counters and keyboard recovery', async t => {
  const {page,context}=await openDesktop(t)
  const session=await context.newCDPSession(page)
  await page.getByText('Multi View · 9',{exact:true}).click()
  const rack=page.getByRole('group',{name:'Danh sách camera'})
  await rack.getByRole('button',{name:/CAM 9 ·/}).focus({timeout:2500})
  await page.keyboard.press('Enter')
  await rack.locator('[aria-pressed=true]').filter({hasText:'CAM 9'}).waitFor()
  for(const scale of [1,1.5,2]){
    await session.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
    for(let id=1;id<=9;id++){
      const tile=page.getByRole('article',{name:new RegExp('^CAM '+id+' ·')})
      await tile.locator('output[data-frame][aria-live=off]').waitFor()
      await tile.getByRole('img',{name:'Hình CAM '+id,exact:true}).waitFor()
    }
    const last=page.getByRole('article',{name:/^CAM 9 ·/})
    const toggle=last.getByRole('button',{name:'Ngắt hình'})
    await toggle.focus()
    await page.keyboard.press('Enter')
    await last.getByRole('alert').filter({hasText:'CAM 9 · Mất hình'}).waitFor()
    assert.equal(await page.getByRole('alert').filter({hasText:/Mất hình/}).count(),1)
    assert.ok(await last.getByRole('button',{name:'Nối hình'}).evaluate(el=>{
      const rect=el.getBoundingClientRect()
      return document.activeElement===el && rect.top>=0 && rect.bottom<=innerHeight
    }))
    await page.keyboard.press('Enter')
    await last.getByRole('img',{name:'Hình CAM 9'}).waitFor()
    await last.locator('output[data-frame]').waitFor()
    assert.equal(await last.getByRole('alert').count(),0)
  }
})

test('WF-P01 labels follow the source across layouts and retain last frame on video loss',async t=>{
  const {page,context}=await openDesktop(t)
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  await click('Multi View · 9')
  const tile=page.locator('[data-cam="9"]')
  await tile.locator('summary').click()
  await tile.getByLabel('Nhãn',{exact:true}).fill('Bàn đạo diễn')
  await click('Multi View · 4')
  await click('Multi View · 9')
  assert.match(await tile.locator('.source').innerText(),/CAM 9 · Bàn đạo diễn/)
  const mode=page.getByLabel('Kiểu nhãn')
  await mode.selectOption('serial')
  const serial=await page.evaluate(async ()=>(await window.__TAURI_INTERNALS__.invoke('snapshot')).cameras[8].serial)
  assert.ok((await tile.locator('.source').innerText()).includes(serial))
  await tile.locator('output[data-frame]').waitFor()
  await tile.getByText('Ngắt hình').click()
  await tile.getByRole('alert').waitFor()
  const last=await tile.locator('output').innerText()
  assert.equal(await tile.locator('output[data-frame]').count(),0)
  assert.match(last,/Frame cuối · #\d+ · .* UTC · 0 FPS/)
  await mode.selectOption('name')
  const session=await context.newCDPSession(page)
  for(const scale of [1,1.5,2]){
    await session.send('Emulation.setDeviceMetricsOverride',{width:480,height:560,deviceScaleFactor:scale,mobile:false})
    assert.equal(await tile.locator('output').innerText(),last)
    assert.ok(await tile.evaluate(e=>e.scrollWidth<=e.clientWidth))
    await tile.getByRole('button',{name:/CAM 9 · Bàn đạo diễn/}).waitFor()
  }
  await tile.getByText('Nối hình').click()
  await tile.locator('output[data-frame]').filter({hasText:/· [1-9]\d* FPS/}).waitFor()
  assert.doesNotMatch(await tile.locator('output').innerText(),/Frame cuối/)
})

test('A bound IP camera shows real HTTP frames without enabling simulated control',async t=>{
  const {page}=await openDesktop(t)
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  await click('Add by IP…')
  const editor=page.locator('.ip-editor')
  await editor.getByLabel('Camera type').selectOption('canon')
  await editor.getByLabel('IP address').fill('127.0.0.1')
  await editor.getByRole('button',{name:'Add',exact:true}).click()
  await editor.getByLabel('Gán CAM').selectOption('1')
  await editor.getByRole('button',{name:'Thay camera'}).click()
  await editor.getByText(/· CAM 1$/).first().waitFor()
  await editor.getByRole('button',{name:'Đóng',exact:true}).click()
  const frame=Buffer.from(await page.evaluate(()=>{
    const c=document.createElement('canvas')
    c.width=320;c.height=180
    const ctx=c.getContext('2d')
    ctx.fillStyle='blue';ctx.fillRect(0,0,320,180)
    return c.toDataURL('image/jpeg').split(',')[1]
  }),'base64')
  const server=createServer((_,res)=>{
    res.writeHead(200,{'Access-Control-Allow-Origin':'*','Content-Type':'image/jpeg'})
    res.end(frame)
  })
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
  t.after(()=>{server.closeAllConnections();server.close()})
  await click('Live View')
  const tile=page.locator('.tile[data-cam="1"]')
  await tile.locator('summary').click()
  await tile.getByLabel('URL video').fill('http://127.0.0.2/frame')
  await click('Nhận HTTP')
  await tile.getByText(/tại IP camera đã gán/).waitFor()
  await tile.getByLabel('URL video').fill('http://127.0.0.1:'+server.address().port+'/frame')
  await click('Nhận HTTP')
  await page.waitForFunction(()=>{
    const canvas=document.querySelector('.tile[data-cam="1"] canvas')
    return canvas&&!canvas.hidden&&canvas.getContext('2d').getImageData(32,32,1,1).data[2]>240
  })
  const camera=await page.evaluate(async()=> (await window.__TAURI_INTERNALS__.invoke('snapshot')).cameras[0])
  assert.equal(camera.online,false)
  assert.equal(camera.video,true)
  await click('Bỏ nguồn IP')
  await tile.getByText(/Chưa chọn nguồn/).waitFor()
  assert.equal(await tile.locator('canvas').count(),0)
})
