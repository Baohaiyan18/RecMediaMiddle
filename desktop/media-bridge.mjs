import { spawn } from 'node:child_process'
import { randomUUID } from 'node:crypto'
import { createServer } from 'node:http'
import { isIPv4 } from 'node:net'

// One trusted lab source per process. Only a local viewer with the printed URL can start it.
export function inputArgs(source) {
  const u = new URL(source)
  if (!u.hostname || u.username || u.password || u.hash) throw Error('Dùng nguồn không kèm tài khoản')
  if (u.protocol === 'rtsp:') return ['-rtsp_transport','tcp','-i',source]
  if (!isIPv4(u.hostname) || !Number(u.port) || u.pathname || u.search)
    throw Error('Cần địa chỉ IPv4 và cổng nhận')
  switch (u.protocol) {
    case 'srt:': return ['-f','mpegts','-i',source+'?mode=listener']
    case 'udp:': return ['-f','mpegts','-i',source+'?localaddr='+u.hostname]
    case 'rtp:': return ['-f','rtp','-i',source+'?localaddr='+u.hostname]
    default: throw Error('Dùng rtsp://, srt://, udp:// hoặc rtp://')
  }
}

export function bridge(source) {
  const input = inputArgs(source)
  const route = '/'+randomUUID()
  const clients = new Set()
  let decoder
  const server = createServer((req,res)=>{
    if (req.url !== route || req.method !== 'GET') return res.writeHead(404).end()
    res.writeHead(200,{'Content-Type':'multipart/x-mixed-replace; boundary=ffmpeg',
      'Access-Control-Allow-Origin':'*','Cache-Control':'no-store'})
    clients.add(res)
    res.on('close',()=>{
      clients.delete(res)
      if (!clients.size) decoder?.kill()
    })
    if (decoder) return
    decoder = spawn(process.env.MIDDLE_FFMPEG || 'ffmpeg', [
      '-nostdin','-loglevel','error','-analyzeduration','300000','-probesize','65536',
      ...input,'-an','-vf','scale=640:360:force_original_aspect_ratio=decrease',
      '-c:v','mjpeg','-q:v','4','-f','mpjpeg','pipe:1'
    ],{windowsHide:true,stdio:['ignore','pipe','inherit']})
    decoder.on('error',err=>console.error(err.message))
    decoder.stdout.on('data',chunk=>{
      for (const client of clients) {
        if (client.writableLength > 1024*1024) client.destroy()
        else client.write(chunk)
      }
    })
    decoder.on('close',()=>{
      decoder = null
      for (const client of clients) client.end()
      clients.clear()
    })
  })
  return {server,route}
}

if (import.meta.main) {
  const {server,route} = bridge(process.argv[2])
  server.listen(0,'127.0.0.1',()=>console.log('http://127.0.0.1:'+server.address().port+route))
  process.on('SIGINT',()=>{ server.close(); server.closeAllConnections() })
}
