import test from 'node:test'
import assert from 'node:assert/strict'
import {createServer} from 'node:net'
import {createSocket} from 'node:dgram'
import {once} from 'node:events'
import {setTimeout as delay} from 'node:timers/promises'
import {openDesktop} from './desktop-session.mjs'

test('VISCA over IP · UDP, replies, duplicate, handoff and timeout',{timeout:30000},async t=>{
  const {page}=await openDesktop(t)
  const snapshot=()=>page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('snapshot'))
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  const socket=createSocket('udp4')
  t.after(()=>socket.close())
  socket.bind(0,'127.0.0.1')
  await once(socket,'listening')
  await click('Gán VISCA vào CAM 1')
  const address=page.getByLabel('NIC VISCA')
  await address.fill('127.0.0.1:'+socket.address().port)
  await click('Mở UDP')
  await page.locator('#visca [role=alert]').waitFor()
  await address.fill('127.0.0.1:0')
  await click('Mở UDP')
  await page.getByRole('button',{name:'Đóng UDP'}).waitFor()
  const port=Number((await snapshot()).visca.address.split(':')[1])
  async function exchange(seq,data,expected){
    const request=Buffer.from([1,data[1]===9?16:0,0,data.length,0,0,0,seq,...data])
    const replies=[]
    const ready=new Promise(resolve=>{
      function receive(bytes){
        replies.push([...bytes])
        if(replies.length===expected.length){socket.off('message',receive);resolve()}
      }
      socket.on('message',receive)
    })
    socket.send(request,port,'127.0.0.1')
    await ready
    assert.deepEqual(replies,expected.map(d=>[1,17,0,d.length,0,0,0,seq,...d]))
  }
  const ok=[[144,65,255],[144,81,255]]
  const pan=[129,1,6,1,12,10,2,3,255]
  await exchange(1,pan,ok)
  await exchange(1,pan,ok)
  assert.equal((await snapshot()).cameras[0].pan,5)
  await exchange(2,[129,9,6,18,255],[[144,80,0,0,0,5,0,0,0,0,255]])
  await page.locator('.camera').nth(1).click()
  await click('Gán VISCA vào CAM 2')
  await exchange(3,pan,[[144,96,65,255]])
  assert.deepEqual((await snapshot()).cameras.slice(0,2).map(c=>c.speed),[0,0])
  await exchange(4,[129,1,6,1,1,1,3,3,255],ok)
  await exchange(5,pan,ok)
  assert.equal((await snapshot()).cameras[1].speed,50)
  await delay(1100)
  assert.equal((await snapshot()).cameras[1].speed,0)
  await exchange(6,[129,1,4,4,2,255],ok)
  await exchange(7,[129,1,4,3,3,255],ok)
  await exchange(8,[129,1,4,7,2,255],ok)
  await exchange(9,[129,1,6,1,1,1,3,3,255],ok)
  const cam=(await snapshot()).cameras[1]
  assert.deepEqual([cam.wb,cam.tint,cam.zoom_speed],[5700,-1,50])
  await exchange(10,[129,1,4,7,0,255],ok)
  assert.equal((await snapshot()).cameras[1].zoom_speed,0)
  await click('Đóng UDP')
  await page.getByRole('button',{name:'Mở UDP'}).waitFor()
})

test('Windows gamepad · neutral, disconnect and reconnect',{timeout:30000},async t=>{
  const {page}=await openDesktop(t)
  await page.getByText('Quét gamepad').waitFor()
  await page.evaluate(()=>{
    window.pad={connected:true,id:'Test USB',index:0,buttons:[{pressed:false}],axes:[.7]}
    Object.defineProperty(navigator,'getGamepads',{value:()=>[window.pad]})
    document.hasFocus=()=>true
  })
  await page.getByText('Quét gamepad').click()
  await page.getByText('Nối #1 · Test USB').click()
  await page.getByText('Nhả nút và đưa cần về giữa').waitFor()
  const speed=value=>page.waitForFunction(async expected=>(await window.__TAURI_INTERNALS__.invoke('snapshot')).cameras[0].speed===expected,value)
  await speed(0)
  await page.evaluate(()=>window.pad.axes[0]=0)
  await page.getByRole('group',{name:/^Gamepad Windows/}).getByText('Sẵn sàng',{exact:true}).waitFor()
  await page.evaluate(()=>window.pad.axes[0]=.7)
  await speed(70)
  await page.evaluate(()=>window.pad.connected=false)
  await speed(0)
  await page.getByText('Mất tay cầm',{exact:false}).waitFor()
  await page.evaluate(()=>window.pad.connected=true)
  await page.getByText('Nhả nút và đưa cần về giữa').waitFor()
  await speed(0)
  await page.getByText('Ngắt gamepad Windows').click()
})

test('HyperDeck TCP · identity, lost Start reply, group Stop and slot readback',{timeout:30000},async t=>{
  let recording=false, loseReply=true, remaining=3900
  const commands=[]
  const server=createServer(socket=>{
    socket.write('500 connection info:\r\nprotocol version: 1.12\r\n\r\n')
    let input=''
    socket.on('data',chunk=>{
      input+=chunk
      if(!input.endsWith('\n'))return
      const command=input.trim()
      commands.push(command)
      input=''
      if(command==='device info')socket.write('204 device info:\r\nunique id: deck01\r\n\r\n')
      else if(command==='transport info')socket.write('208 transport info:\r\nstatus: '+(recording?'record':'stopped')+'\r\n\r\n')
      else if(command==='slot info')socket.write('202 slot info:\r\nslot id: 2\r\nstatus: mounted\r\nrecording time: '+remaining+'\r\n\r\n')
      else if(command==='record'){
        recording=true
        if(loseReply)socket.end()
        else socket.write('200 ok\r\n')
      }
      else if(command==='stop'){recording=false;socket.write('200 ok\r\n')}
      else socket.destroy()
    })
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  t.after(()=>server.close())
  const {page}=await openDesktop(t)
  const click=name=>page.getByRole('button',{name,exact:true}).click()
  const row=page.getByRole('group',{name:'HyperDeck A',exact:true})
  async function bind(uid){
    const toggle=row.getByRole('button',{name:'Kết nối TCP · HyperDeck A'})
    if(await toggle.getAttribute('aria-expanded')==='false')await toggle.click()
    await page.getByLabel('IPv4:cổng HyperDeck A').fill('127.0.0.1:'+server.address().port)
    await page.getByLabel('Unique ID HyperDeck A').fill(uid)
    await click('Dùng thiết bị thật · HyperDeck A')
  }
  await bind('wrong')
  await row.getByText(/Sai unique ID/).waitFor()
  assert.deepEqual(commands,['device info'])
  await click('Về mô phỏng HyperDeck A')
  await bind('deck01')
  await row.getByText('Slot 2 · 01:05:00').waitFor()
  await page.getByLabel('Arm HyperDeck A').click()
  await row.getByRole('checkbox',{name:'Arm HyperDeck A',checked:true}).waitFor()
  await click('Start nhóm từ UI')
  await row.getByText(/Mất phản hồi HyperDeck/).waitFor()
  assert.match(await row.innerText(),/Chưa xác nhận/)
  assert.ok(recording)
  await click('Đọc lại HyperDeck A')
  await row.getByText(/● REC/).waitFor()
  await page.getByLabel('Arm HyperDeck A').click()
  await row.getByRole('checkbox',{name:'Arm HyperDeck A',checked:false}).waitFor()
  await click('Stop nhóm từ UI')
  await row.getByText(/Idle/).waitFor()
  assert.equal(recording,false)
  assert.deepEqual(commands.filter(c=>['record','stop'].includes(c)),['record','stop'])
  remaining=0
  await click('Đọc lại HyperDeck A')
  await row.getByText(/Media đầy/).waitFor()
  assert.ok(await row.getByRole('button',{name:'Start HyperDeck A'}).isDisabled())
  remaining=3600
  loseReply=false
  await click('Đọc lại HyperDeck A')
  await row.getByText('Slot 2 · 01:00:00').waitFor()
  await click('Start HyperDeck A')
  await row.getByText(/● REC/).waitFor()
  await click('Stop HyperDeck A')
  await row.getByText(/Idle/).waitFor()
  assert.deepEqual(commands.filter(c=>['record','stop'].includes(c)),['record','stop','record','stop'])
})

test('Video Output rejects public relay and reports missing SDI dependency',async t=>{
  const old=process.env.MIDDLE_FFMPEG
  process.env.MIDDLE_FFMPEG='missing-decklink-test-ffmpeg.exe'
  let page
  try { ({page}=await openDesktop(t)) }
  finally {
    if(old===undefined)delete process.env.MIDDLE_FFMPEG
    else process.env.MIDDLE_FFMPEG=old
  }
  await page.getByLabel('Relay MediaMTX').fill('8.8.8.8:8554')
  await page.getByRole('button',{name:'Phát RTSP'}).click()
  await page.locator('#rtsp-error').filter({hasText:'relay nội bộ'}).waitFor()
  await page.getByRole('button',{name:'Liệt kê đầu ra SDI'}).click()
  const route=page.getByRole('group',{name:/^SDI · UltraStudio/})
  await route.getByText(/Không mở được FFmpeg/).waitFor()
  await page.getByLabel('Tên đầu ra DeckLink').fill('UltraStudio Monitor 3G')
  await page.getByRole('button',{name:'Phát SDI'}).click()
  await route.getByText(/CAM 1 → UltraStudio Monitor 3G · Không mở được FFmpeg/).waitFor()
  assert.match(await page.locator('#rtsp-error').innerText(),/relay nội bộ/)
})
